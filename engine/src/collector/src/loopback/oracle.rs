//! Independent offline oracle. No collector manifest types or encoder helpers.
use std::{fs::File, path::Path, sync::Arc};

use super::pin_trace;
use arrow_array::{RecordBatch, StringArray};
#[path = "../../tests/support/financial.rs"]
pub(super) mod financial;
use marketforge_engine::historical::merge::CanonicalParquetReader;
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};

const IDS: [&str; 7] = ["18446744073709551615", "17", "82", "3", "101", "66", "8"];
const STREAM: &str = "fixture.loopback.binance.trade";

fn matches_row(b: &RecordBatch, index: usize, receipt: i64) -> bool {
    financial::matches_row(b, STREAM, IDS[index], ["sell", "buy"][index % 2], receipt)
}

pub(super) fn verify(root: &Path, receipts: &[i64]) -> usize {
    let held = pin_trace(root, receipts).unwrap();
    let mut counts = Vec::new();
    for path in held.paths() {
        let reader = ParquetRecordBatchReaderBuilder::try_new(File::open(path).unwrap()).unwrap();
        let metadata = reader.metadata();
        let rows = metadata.file_metadata().num_rows();
        if receipts.len() == IDS.len() && counts.is_empty() {
            assert_eq!(
                metadata
                    .row_groups()
                    .iter()
                    .map(|g| g.num_rows())
                    .collect::<Vec<_>>(),
                [2, 2, 1]
            );
        }
        let decoded: usize = reader.build().unwrap().map(|b| b.unwrap().num_rows()).sum();
        assert!(decoded > 0);
        assert_eq!(decoded as i64, rows);
        counts.push(decoded);
    }
    assert_eq!(counts.iter().sum::<usize>(), receipts.len());
    if receipts.len() == IDS.len() {
        assert_eq!(counts, [5, 1, 1]);
    }
    let lab = CanonicalParquetReader::new(3).unwrap();
    let mut index = 0;
    for (path, rows) in held.paths().iter().zip(counts) {
        let start = index;
        for batch in lab.read_range(path, 0, rows as u64).unwrap() {
            for i in 0..batch.num_rows() {
                assert!(
                    matches_row(&batch.slice(i, 1), index, receipts[index]),
                    "row {index}"
                );
                index += 1;
            }
        }
        assert_eq!(index - start, rows);
    }
    index
}

pub(super) fn corrupt(root: &Path, receipts: &[i64]) {
    // Change only the last side. Keep the same schema, count and ID.
    let held = pin_trace(root, receipts).unwrap();
    let path = held.paths().last().unwrap().clone();
    let batch = CanonicalParquetReader::default()
        .read_range(&path, 0, 1)
        .unwrap()
        .remove(0);
    assert!(matches_row(&batch, 6, receipts[6]));
    drop(held);
    let mut columns = batch.columns().to_vec();
    columns[8] = Arc::new(StringArray::from(vec!["buy"]));
    let wrong = RecordBatch::try_new(batch.schema(), columns).unwrap();
    let mut writer =
        ArrowWriter::try_new(File::create(path).unwrap(), batch.schema(), None).unwrap();
    writer.write(&wrong).unwrap();
    writer.close().unwrap();
    assert!(pin_trace(root, receipts).is_err());
}
