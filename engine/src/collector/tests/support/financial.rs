//! Independent canonical Binance fixture schema and financial values.
use arrow_array::{Array, Decimal256Array, Int64Array, RecordBatch, StringArray};
use arrow_schema::{DataType::*, Field, Schema};
pub fn schema() -> Schema {
    let money = Decimal256(76, 28);
    Schema::new(vec![
        Field::new("event_timestamp_ns", Int64, false),
        Field::new("system_timestamp_ns", Int64, true),
        Field::new("exchange", Utf8, false),
        Field::new("instrument_id", Int64, false),
        Field::new("symbol", Utf8, false),
        Field::new("stream_id", Utf8, false),
        Field::new("trade_id", Utf8, true),
        Field::new("sequence", UInt64, true),
        Field::new("side", Utf8, false),
        Field::new("price", money.clone(), false),
        Field::new("quantity_base", money.clone(), true),
        Field::new("quantity_quote", money.clone(), true),
        Field::new("quantity_contracts", money.clone(), true),
        Field::new("is_rpi", Boolean, true),
        Field::new("trade_iv", money.clone(), true),
        Field::new("mark_iv", money.clone(), true),
        Field::new("index_price", money.clone(), true),
        Field::new("mark_price", money, true),
    ])
}

pub fn matches_row(b: &RecordBatch, stream: &str, id: &str, side: &str, receipt: i64) -> bool {
    if b.num_rows() != 1
        || b.schema().as_ref() != &schema()
        || b.columns()
            .iter()
            .enumerate()
            .any(|(i, c)| c.is_null(0) != matches!(i, 7 | 11..=17))
    {
        return false;
    }
    let int = |i| {
        b.column(i)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap()
            .value(0)
    };
    let text = |i| {
        b.column(i)
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap()
            .value(0)
    };
    let raw = |i| {
        b.column(i)
            .as_any()
            .downcast_ref::<Decimal256Array>()
            .unwrap()
            .value(0)
            .to_string()
    };
    // T is execution time. E (1700000000127 ms) is neither T nor receipt.
    int(0) == 1_700_000_000_123_000_000
        && int(1) == receipt
        && text(2) == "binance"
        && int(3) == 41
        && text(4) == "BTCUSDT"
        && text(5) == stream
        && text(6) == id
        && text(8) == side
        && raw(9) == "123456700000000000000000000000000"
        && raw(10) == "1"
}
