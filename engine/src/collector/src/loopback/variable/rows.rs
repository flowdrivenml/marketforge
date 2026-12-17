//! Structural checks for the bounded synthetic Binance spot prefix.
use super::MAX_ROWS;
use crate::Identity;
use arrow_array::{Array, Decimal256Array, Int64Array, RecordBatch, StringArray};
use marketforge_engine::storage::parquet::i256_to_decimal;
use marketforge_numerical::Decimal;
use std::io;

fn column<T: Array + 'static>(batch: &RecordBatch, i: usize) -> io::Result<&T> {
    batch
        .column(i)
        .as_any()
        .downcast_ref::<T>()
        .ok_or_else(|| io::Error::other(format!("unexpected spot column {i}")))
}

/// The reader has checked trade_schema(). Add IDs only if the entire batch
/// is valid. Position follows file order, independent of ID and clock order.
pub(super) fn check(batch: &RecordBatch, seen: &mut Vec<u64>, source: &Identity) -> io::Result<()> {
    let n = batch.num_rows();
    if n == 0 || n > MAX_ROWS.saturating_sub(seen.len()) || batch.num_columns() != 18 {
        return Err(io::Error::other("invalid spot batch dimensions"));
    }
    for (i, c) in batch.columns().iter().enumerate() {
        let nulls = if matches!(i, 7 | 11..=17) { n } else { 0 };
        if c.null_count() != nulls {
            return Err(io::Error::other(format!(
                "unexpected nulls in spot column {i}"
            )));
        }
    }

    let event = column::<Int64Array>(batch, 0)?;
    let receipt = column::<Int64Array>(batch, 1)?;
    let exchange = column::<StringArray>(batch, 2)?;
    let instrument = column::<Int64Array>(batch, 3)?;
    let symbol = column::<StringArray>(batch, 4)?;
    let stream = column::<StringArray>(batch, 5)?;
    let ids = column::<StringArray>(batch, 6)?;
    let side = column::<StringArray>(batch, 8)?;
    let price = column::<Decimal256Array>(batch, 9)?;
    let quantity = column::<Decimal256Array>(batch, 10)?;

    let mut pending = [0; MAX_ROWS];
    for i in 0..n {
        if exchange.value(i) != "binance"
            || instrument.value(i) != source.instrument_id
            || symbol.value(i) != crate::ROUTE.symbol
            || stream.value(i) != source.stream_id
            || !matches!(side.value(i), "buy" | "sell")
        {
            return Err(io::Error::other("unexpected spot identity or side"));
        }
        // Binance T is unsigned milliseconds. C04 samples elapsed time
        // since the Unix epoch, with no cross-clock ordering guarantee.
        if event.value(i) < 0 || event.value(i) % 1_000_000 != 0 || receipt.value(i) < 0 {
            return Err(io::Error::other("invalid spot timestamp"));
        }
        if !source.allows_event(event.value(i)) {
            return Err(io::Error::other("execution outside bound spot interval"));
        }
        for value in [price.value(i), quantity.value(i)] {
            if i256_to_decimal(value).map_err(io::Error::other)? <= Decimal::ZERO {
                return Err(io::Error::other("nonpositive spot price or base quantity"));
            }
        }
        let text = ids.value(i);
        if text.len() > 20 || text.starts_with('+') || (text != "0" && text.starts_with('0')) {
            return Err(io::Error::other("noncanonical spot trade ID"));
        }
        let id = text.parse::<u64>().map_err(io::Error::other)?;
        if seen.contains(&id) || pending[..i].contains(&id) {
            return Err(io::Error::other("duplicate spot trade ID"));
        }
        pending[i] = id;
    }
    seen.extend_from_slice(&pending[..n]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use marketforge_engine::{canonical::Trade, storage::parquet::TradeBatchBuilder};

    fn check(batch: &RecordBatch, seen: &mut Vec<u64>) -> io::Result<()> {
        super::check(batch, seen, &super::super::identity())
    }

    fn row(id: u64) -> Trade {
        let source = super::super::identity();
        let wire = crate::wire(id, true);
        source
            .project(source.settings().unwrap(), wire.as_bytes(), 1)
            .unwrap()
            .1
    }

    fn batch(rows: impl IntoIterator<Item = Trade>) -> RecordBatch {
        let mut b = TradeBatchBuilder::new();
        for row in rows {
            b.push(row);
        }
        b.finish().unwrap().unwrap()
    }

    #[test]
    fn bounded_ids_in_file_order() {
        let mut seen = Vec::new();
        check(&batch([row(u64::MAX), row(0)]), &mut seen).unwrap();
        for bad in [[1, 0], [1, 1]] {
            assert!(check(&batch(bad.map(row)), &mut seen).is_err());
            assert_eq!(seen, [u64::MAX, 0]);
        }
        check(&batch((1..(MAX_ROWS as u64 - 1)).map(row)), &mut seen).unwrap();
        assert_eq!(seen.len(), MAX_ROWS);
        assert!(check(&batch([row(99)]), &mut seen).is_err());
        assert_eq!(seen.len(), MAX_ROWS);
    }

    #[test]
    fn invalid_tail_leaves_no_ids() {
        let invalid = |trade: Trade| {
            let mut seen = Vec::new();
            assert!(check(&batch([row(1), trade]), &mut seen).is_err());
            assert!(seen.is_empty());
        };
        let mut wrong = row(2);
        wrong.envelope.event_timestamp_ns += 1;
        invalid(wrong);
        let mut wrong = row(2);
        wrong.envelope.system_timestamp_ns = None;
        invalid(wrong);
        let mut wrong = row(2);
        wrong.envelope.system_timestamp_ns = Some(-1);
        invalid(wrong);
        let mut wrong = row(2);
        wrong.envelope.instrument_id += 1;
        invalid(wrong);
        for id in ["02", "+2", "-1", "", "18446744073709551616"] {
            invalid(Trade {
                trade_id: Some(id.into()),
                ..row(2)
            });
        }
        invalid(Trade {
            price: Decimal::ZERO,
            ..row(2)
        });
        invalid(Trade {
            quantity_base: None,
            ..row(2)
        });
        invalid(Trade {
            quantity_base: Some(Decimal::ZERO),
            ..row(2)
        });
        invalid(Trade {
            quantity_quote: Some(Decimal::ONE),
            ..row(2)
        });
    }

    #[test]
    fn reject_invalid_stored_fields_outside_the_projection() {
        use marketforge_engine::storage::parquet::{
            DECIMAL_PRECISION, DECIMAL_SCALE, decimal_to_i256,
        };
        use std::sync::Arc;

        let valid = batch([row(1)]);
        let reject = |index: usize, value: arrow_array::ArrayRef| {
            let mut columns = valid.columns().to_vec();
            columns[index] = value;
            let changed = RecordBatch::try_new(valid.schema(), columns).unwrap();
            assert!(check(&changed, &mut Vec::new()).is_err());
        };
        for (index, text) in [(2, "other"), (4, "ETHUSDT"), (5, "foreign"), (8, "unknown")] {
            reject(index, Arc::new(StringArray::from(vec![text])));
        }
        // A positive Decimal256 coefficient with a significant final digit
        // cannot be rounded to fit the projection's smaller mantissa.
        let coefficient =
            decimal_to_i256(Decimal::MAX).unwrap() + decimal_to_i256(Decimal::new(1, 28)).unwrap();
        let value = Decimal256Array::from(vec![coefficient])
            .with_precision_and_scale(DECIMAL_PRECISION, DECIMAL_SCALE)
            .unwrap();
        reject(9, Arc::new(value));
    }
}
