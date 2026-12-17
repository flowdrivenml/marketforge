//! Independent offline oracle. No collector manifest types or encoder helpers.
use std::{
    fs::{self, File},
    path::Path,
    sync::Arc,
};

use arrow_array::{Array, Decimal256Array, Int64Array, RecordBatch, StringArray};
use arrow_schema::{DataType::*, Field, Schema};
use marketforge_engine::historical::merge::CanonicalParquetReader;
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use serde_json::{Value, json};

const IDS: [&str; 5] = ["1", "2", "3", "4", "18446744073709551615"];
const STREAM: &str = "fixture.binance.spot.trade";

fn schema() -> Schema {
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

fn matches_row(b: &RecordBatch, index: usize) -> bool {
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
        && int(1) == 1_700_000_000_135_123_456 + index as i64
        && text(2) == "binance"
        && int(3) == 41
        && text(4) == "BTCUSDT"
        && text(5) == STREAM
        && text(6) == IDS[index]
        && text(8) == ["sell", "buy", "sell", "buy", "sell"][index]
        && raw(9) == "123456700000000000000000000000000"
        && raw(10) == "1"
}

fn names(dir: &Path) -> Vec<String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    entries.sort();
    entries
}

fn verify(root: &Path) -> Result<(), &'static str> {
    let epoch = root.join("committed/1");
    if names(&epoch) != ["1", "2", "3"] {
        return Err("segments");
    }
    let mut paths = Vec::new();
    for (ordinal, first, last) in [(1, 1, 2), (2, 3, 4), (3, 5, 5)] {
        let dir = epoch.join(ordinal.to_string());
        let rows = last - first + 1;
        let mut files = Vec::new();
        let mut members = vec!["manifest.json".to_owned(), "pin.lock".to_owned()];
        for i in 0..rows {
            let name = format!("part-{i:06}.parquet");
            members.push(name.clone());
            paths.push(dir.join(&name));
            files.push(json!({"path":name,"rows":1}));
        }
        members.sort();
        if names(&dir) != members {
            return Err("membership");
        }
        let manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        if manifest
            != json!({
                "version":1,"epoch":1,"ordinal":ordinal,"identity":{
                    "stream_id":STREAM,"instrument_id":41,"revision":7,"generation":1
                },"feed":"BinanceTrade","symbol":"BTCUSDT","granularity":"individual",
                "schema":"trade/1","normalization":"spot-json/1","integrity":"TradeGate/1",
                "coverage":"unknown","durable":false,"first":first,"last":last,"rows":rows,
                "first_id":IDS[first-1],"last_id":IDS[last-1],"files":files
            })
        {
            return Err("manifest");
        }
    }
    // A one-row selection alone would silently hide trailing rows.
    for path in &paths {
        let builder = ParquetRecordBatchReaderBuilder::try_new(File::open(path).unwrap()).unwrap();
        let count = builder.metadata().file_metadata().num_rows();
        let actual: usize = builder
            .build()
            .unwrap()
            .map(|batch| batch.unwrap().num_rows())
            .sum();
        if count != 1 || actual != 1 {
            return Err("row count");
        }
    }
    let reader = CanonicalParquetReader::new(1).unwrap();
    for (i, path) in paths.iter().enumerate() {
        let batches = reader.read_range(path, 0, 1).unwrap();
        if !matches!(batches.as_slice(), [batch] if matches_row(batch,i)) {
            return Err("row");
        }
    }
    Ok(())
}

#[test]
fn exact_lab_readback_across_files_and_segments() {
    let temp = tempfile::tempdir().unwrap();
    assert_eq!(marketforge_collector::fixture(temp.path()).unwrap(), (5, 5));
    verify(temp.path()).unwrap();
}

#[test]
fn reject_extra_missing_reordered_and_modified_rows() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    marketforge_collector::fixture(root).unwrap();
    verify(root).unwrap();
    let dir = root.join("committed/1/1");
    let path = dir.join("part-000000.parquet");
    let second = dir.join("part-000001.parquet");
    let original = fs::read(&path).unwrap();
    let batch = CanonicalParquetReader::default()
        .read_range(&path, 0, 1)
        .unwrap()
        .remove(0);
    let write = |b: &RecordBatch, n: usize| {
        let mut writer =
            ArrowWriter::try_new(File::create(&path).unwrap(), b.schema(), None).unwrap();
        for _ in 0..n {
            writer.write(b).unwrap();
        }
        writer.close().unwrap();
    };
    for count in [0, 2] {
        write(&batch, count);
        assert_eq!(verify(root), Err("row count"));
    }
    let mut columns = batch.columns().to_vec();
    columns[8] = Arc::new(StringArray::from(vec!["buy"]));
    write(&RecordBatch::try_new(batch.schema(), columns).unwrap(), 1);
    assert_eq!(verify(root), Err("row"));
    fs::copy(&second, &path).unwrap();
    fs::write(&second, original).unwrap();
    assert_eq!(verify(root), Err("row"));
    fs::remove_file(&path).unwrap();
    assert_eq!(verify(root), Err("membership"));
}

#[test]
fn reject_stale_binding_and_reordered_manifest() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    marketforge_collector::fixture(root).unwrap();
    verify(root).unwrap();
    let path = root.join("committed/1/2/manifest.json");
    let original: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let reject = |m: Value| {
        fs::write(&path, m.to_string()).unwrap();
        assert_eq!(verify(root), Err("manifest"));
    };
    for (key, value) in [
        ("revision", json!(6)),
        ("generation", json!(2)),
        ("stream_id", json!("other")),
        ("instrument_id", json!(42)),
    ] {
        let mut m = original.clone();
        m["identity"][key] = value;
        reject(m);
    }
    let mut m = original;
    m["files"].as_array_mut().unwrap().reverse();
    reject(m);
}
