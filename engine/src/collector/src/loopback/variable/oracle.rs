//! Independent Lab checks use peer expectations and original C04 receipts.
use super::super::oracle::financial::schema;
use super::{Expected, pin_prefix};
use arrow_array::{Array, Decimal256Array, Int64Array, RecordBatch, StringArray};
use marketforge_engine::historical::merge::CanonicalParquetReader;
use marketforge_numerical::Decimal;
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    path::Path,
    sync::Arc,
};

const STREAM: &str = "binance.spot.spot.BTCUSDT.trades";

// Avoid decimal multiplication, which can round or overflow at scale 28.
fn coefficient(value: Decimal) -> String {
    let mut digits = value.mantissa().to_string();
    digits.push_str(&"0".repeat(28 - value.scale() as usize));
    digits
}

fn check(batch: &RecordBatch, i: usize, row: &Expected, receipt: i64) {
    assert_eq!(batch.schema().as_ref(), &schema());
    for (j, column) in batch.columns().iter().enumerate() {
        assert_eq!(column.is_null(i), matches!(j, 7 | 11..=17), "column {j}");
    }
    let int = |j| {
        batch
            .column(j)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap()
            .value(i)
    };
    let text = |j| {
        batch
            .column(j)
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap()
            .value(i)
    };
    let raw = |j| {
        batch
            .column(j)
            .as_any()
            .downcast_ref::<Decimal256Array>()
            .unwrap()
            .value(i)
            .to_string()
    };
    assert_eq!((int(0), int(1), int(3)), (row.event_ns, receipt, 4));
    assert_eq!((text(2), text(4), text(5)), ("binance", "BTCUSDT", STREAM));
    assert_eq!(text(6), row.id.to_string());
    assert_eq!(text(8), if row.sell { "sell" } else { "buy" });
    assert_eq!(raw(9), coefficient(row.price));
    assert_eq!(raw(10), coefficient(row.quantity));
}

pub(super) fn verify(
    root: &Path,
    expected: &[Expected],
    receipts: &[i64],
    layout: Option<&[usize]>,
) -> usize {
    assert_eq!(expected.len(), receipts.len());
    let held = pin_prefix(root, expected, receipts).unwrap();
    let mut counts = Vec::new();
    for path in held.paths() {
        let reader = ParquetRecordBatchReaderBuilder::try_new(File::open(path).unwrap()).unwrap();
        let metadata = reader.metadata();
        let footer = metadata.file_metadata().num_rows();
        if layout.is_some() && counts.is_empty() {
            assert_eq!(
                metadata
                    .row_groups()
                    .iter()
                    .map(|g| g.num_rows())
                    .collect::<Vec<_>>(),
                [2, 2, 1]
            );
        }
        let count: usize = reader.build().unwrap().map(|b| b.unwrap().num_rows()).sum();
        assert!(count > 0);
        assert_eq!(count as i64, footer);
        counts.push(count);
    }
    assert_eq!(counts.iter().sum::<usize>(), expected.len());
    if let Some(layout) = layout {
        assert_eq!(counts, layout);
    }
    let lab = CanonicalParquetReader::new(3).unwrap();
    let mut index = 0;
    for (ordinal, (path, count)) in held.paths().iter().zip(counts).enumerate() {
        let start = index;
        let segment = root.join("committed/1").join((ordinal + 1).to_string());
        assert_eq!(path, &segment.join("part-000000.parquet"));
        let m: Value =
            serde_json::from_slice(&fs::read(segment.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(
            m,
            json!({
                "version":1,"epoch":1,"ordinal":ordinal+1,
                "identity":{"stream_id":STREAM,"instrument_id":4,"revision":23,"generation":7},
                "feed":"BinanceTrade","symbol":"BTCUSDT","granularity":"individual","schema":"trade/1",
                "normalization":"spot-json/1","integrity":"TradeGate/1","coverage":"unknown","durable":false,
                "first":start+1,"last":start+count,"rows":count,
                "first_id":expected[start].id.to_string(),"last_id":expected[start+count-1].id.to_string(),
                "files":[{"path":"part-000000.parquet","rows":count}]
            })
        );
        for batch in lab.read_range(path, 0, count as u64).unwrap() {
            for i in 0..batch.num_rows() {
                check(&batch, i, &expected[index], receipts[index]);
                index += 1;
            }
        }
        assert_eq!(index - start, count);
    }
    index
}

pub(super) fn corrupt(root: &Path, expected: &[Expected], receipts: &[i64]) {
    let mut stale = receipts.to_vec();
    stale[0] += 1;
    assert!(pin_prefix(root, expected, &stale).is_err());
    let mut altered = expected.to_vec();
    altered[0].sell = !altered[0].sell;
    assert!(pin_prefix(root, &altered, receipts).is_err());

    let held = pin_prefix(root, expected, receipts).unwrap();
    let pins: Vec<_> = held
        .paths()
        .iter()
        .map(|p| p.with_file_name("pin.lock"))
        .collect();
    let path = held.paths().last().unwrap().clone();
    let rejected = || {
        assert!(pin_prefix(root, expected, receipts).is_err());
        for pin in &pins {
            // A second shared read would not detect a leaked reader.
            super::spool::existing_lock(pin)
                .unwrap()
                .try_lock()
                .unwrap();
        }
    };
    let lab = CanonicalParquetReader::default();
    let row = |i| lab.read_range(&path, i, 1).unwrap().remove(0);
    let first = row(0);
    let last = row(1);
    let original = fs::read(&path).unwrap();
    for pin in &pins {
        assert!(matches!(
            super::spool::existing_lock(pin).unwrap().try_lock(),
            Err(fs::TryLockError::WouldBlock)
        ));
    }
    drop(held);
    let mut columns = last.columns().to_vec();
    columns[8] = Arc::new(StringArray::from(vec![if expected.last().unwrap().sell {
        "buy"
    } else {
        "sell"
    }]));
    let changed = RecordBatch::try_new(last.schema(), columns).unwrap();
    for rows in [
        vec![&first, &changed],
        vec![&last, &first],
        vec![&first],
        vec![&first, &last, &last],
    ] {
        let mut writer =
            ArrowWriter::try_new(File::create(&path).unwrap(), first.schema(), None).unwrap();
        for batch in rows {
            writer.write(batch).unwrap();
        }
        writer.close().unwrap();
        rejected();
    }
    fs::remove_file(&path).unwrap();
    rejected();
    fs::write(&path, original).unwrap();
    assert!(pin_prefix(root, expected, receipts).is_ok());
}
