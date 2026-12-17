//! Independent Lab checks use peer or accepted inputs and original C04 receipts.
mod run_tests;
use super::super::oracle::financial::schema;
use super::{Expected, pin_prefix, tests::variable_reader};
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

fn matches_row(
    batch: &RecordBatch,
    i: usize,
    row: &Expected,
    receipt: i64,
    instrument_id: i64,
) -> bool {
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
    assert_eq!((text(2), text(4), text(5)), ("binance", "BTCUSDT", STREAM));
    (int(0), int(1), int(3)) == (row.event_ns, receipt, instrument_id)
        && text(6) == row.id.to_string()
        && text(8) == if row.sell { "sell" } else { "buy" }
        && raw(9) == coefficient(row.price)
        && raw(10) == coefficient(row.quantity)
}

/// Check independently captured inputs at their original coordinates,
/// even if an earlier segment has been retired. Report the first mismatch.
pub(super) fn check_epochs(
    held: &crate::Pinned,
    selection: &[crate::Selection],
    runs: &[(u64, &[Expected], &[i64])],
) -> Result<usize, (u64, u64)> {
    check_source(held, selection, runs, 4)
}

pub(super) fn check_source(
    held: &crate::Pinned,
    selection: &[crate::Selection],
    runs: &[(u64, &[Expected], &[i64])],
    instrument_id: i64,
) -> Result<usize, (u64, u64)> {
    let lab = CanonicalParquetReader::new(3).unwrap();
    let mut paths = held.paths().iter();
    let mut count = 0;
    for segment in selection {
        let (_, expected, receipts) = runs.iter().find(|r| r.0 == segment.epoch).unwrap();
        assert_eq!(expected.len(), receipts.len());
        let mut positions = segment.positions();
        for rows in segment.file_rows() {
            let before = count;
            for batch in lab.read_range(paths.next().unwrap(), 0, rows).unwrap() {
                for i in 0..batch.num_rows() {
                    let position = positions.next().unwrap();
                    let j = position as usize - 1;
                    if !matches_row(&batch, i, &expected[j], receipts[j], instrument_id) {
                        return Err((segment.epoch, position));
                    }
                    count += 1;
                }
            }
            assert_eq!(count - before, rows as usize);
        }
        assert!(positions.next().is_none());
    }
    assert!(paths.next().is_none());
    Ok(count)
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum ComparisonError {
    NoReservation,
    MissingEpoch(u64),
    MissingPublication(u64),
    UnexpectedPublication(u64),
    MissingEvidence(u64),
    InvalidEvidence(u64),
    Mismatch(u64),
    Read(String),
}

impl From<std::io::Error> for ComparisonError {
    fn from(error: std::io::Error) -> Self {
        Self::Read(error.to_string())
    }
}

/// Verify a completed run. Only the committed prefix needs original inputs.
/// Errors after epoch selection identify the first affected accepted position.
pub(super) fn verify_run<'a>(
    root: &Path,
    source: &crate::evidence::Source,
    out: &crate::loopback::Outcome,
    mut messages: impl Iterator<Item = &'a [u8]>,
) -> Result<usize, ComparisonError> {
    use ComparisonError::*;

    let epoch = out.epoch.ok_or(NoReservation)?;
    // Empty reservations have no discovery entries. Reservations are permanent,
    // so release inventory protection before the reader takes its own lock.
    let last = crate::replay::inventory_for(root, &source.0)?.1;
    if !(1..=last).contains(&epoch) {
        return Err(MissingEpoch(epoch));
    }
    let reader = super::Reader::for_source(source);
    let mut selection = reader.discover(root)?;
    selection.retain(|segment| segment.epoch == epoch);
    let mut positions = selection.iter().flat_map(crate::Selection::positions);
    for position in 1..=out.committed {
        if positions.next() != Some(position) {
            return Err(MissingPublication(position));
        }
    }
    if let Some(position) = positions.next() {
        return Err(UnexpectedPublication(position));
    }
    if out.committed == 0 {
        return Ok(0);
    }

    let held = reader.pin(root, &selection)?;
    let mut expected = Vec::new();
    for position in 1..=out.committed {
        if expected.len() >= out.receipts.len() {
            return Err(MissingEvidence(position));
        }
        let bytes = messages.next().ok_or(MissingEvidence(position))?;
        let value = serde_json::from_slice(bytes).map_err(|_| InvalidEvidence(position))?;
        expected.push(super::archive::trade(&value).map_err(|_| InvalidEvidence(position))?);
    }
    let run = (epoch, expected.as_slice(), &out.receipts[..expected.len()]);
    check_source(&held, &selection, &[run], source.0.instrument_id)
        .map_err(|(_, position)| Mismatch(position))
}

pub(super) fn verify(
    root: &Path,
    expected: &[Expected],
    receipts: &[i64],
    layout: Option<&[usize]>,
) -> usize {
    assert_eq!(expected.len(), receipts.len());
    let reader = variable_reader();
    let selection = reader.discover(root).unwrap();
    let held = reader.pin(root, &selection).unwrap();
    // Keep the exact E04.5 check separate from structural validation.
    let peer = pin_prefix(root, expected, receipts).unwrap();
    assert_eq!(held.paths(), peer.paths());
    drop(peer);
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
                assert!(
                    matches_row(&batch, i, &expected[index], receipts[index], 4),
                    "unexpected trade at index {index}"
                );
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
    let middle = held.paths()[1].clone();
    let reader = variable_reader();
    let rejected = |structurally_invalid: bool| {
        if structurally_invalid {
            // Rediscover the changed file. A stale snapshot alone would
            // fail before the independent payload checks run.
            let selected = reader.discover(root).unwrap();
            assert!(reader.pin(root, &selected).is_err());
        }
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
    let middle_original = fs::read(&middle).unwrap();
    let mut group: Vec<_> = (0..3)
        .map(|i| lab.read_range(&middle, i, 1).unwrap().remove(0))
        .collect();
    for pin in &pins {
        assert!(matches!(
            super::spool::existing_lock(pin).unwrap().try_lock(),
            Err(fs::TryLockError::WouldBlock)
        ));
    }
    drop(held);

    // Copy an ID from segment one into the interior of segment two.
    // Endpoints and counts still match. Only a combined read can see it.
    let mut columns = group[1].columns().to_vec();
    let repeated = expected[0].id.to_string();
    columns[6] = Arc::new(StringArray::from(vec![repeated.as_str()]));
    group[1] = RecordBatch::try_new(group[1].schema(), columns).unwrap();
    let mut writer =
        ArrowWriter::try_new(File::create(&middle).unwrap(), group[0].schema(), None).unwrap();
    for batch in &group {
        writer.write(batch).unwrap();
    }
    writer.close().unwrap();
    let current = reader.discover(root).unwrap();
    drop(reader.pin(root, &current[1..2]).unwrap());
    rejected(true);
    fs::write(&middle, middle_original).unwrap();

    let mut columns = last.columns().to_vec();
    columns[8] = Arc::new(StringArray::from(vec![if expected.last().unwrap().sell {
        "buy"
    } else {
        "sell"
    }]));
    let changed = RecordBatch::try_new(last.schema(), columns).unwrap();
    for (rows, structurally_invalid) in [
        // A plausible different side is detectable by peer evidence alone.
        (vec![&first, &changed], false),
        (vec![&last, &first], true),
        (vec![&first], true),
        (vec![&first, &last, &last], true),
    ] {
        let mut writer =
            ArrowWriter::try_new(File::create(&path).unwrap(), first.schema(), None).unwrap();
        for batch in rows {
            writer.write(batch).unwrap();
        }
        writer.close().unwrap();
        rejected(structurally_invalid);
    }
    fs::remove_file(&path).unwrap();
    assert!(reader.discover(root).is_err());
    rejected(false);
    fs::write(&path, original).unwrap();
    assert!(pin_prefix(root, expected, receipts).is_ok());
}

#[tokio::test]
async fn reject_inconsistent_row_groups_even_when_file_total_matches() {
    use super::tests::{Case, exercise};
    use parquet::file::metadata::ParquetMetaDataWriter;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    exercise(root, Case::Uninterrupted).await;
    let path = root.join("committed/1/1/part-000000.parquet");
    let original = ParquetRecordBatchReaderBuilder::try_new(File::open(&path).unwrap()).unwrap();
    let mut footer = original.metadata().as_ref().clone().into_builder();
    let mut groups = footer.take_row_groups();
    // Lab uses these lengths for range offsets. Keep the original data
    // pages, column counts, total and endpoint IDs, but shift a boundary.
    for (group, rows) in groups.iter_mut().zip([3, 1]) {
        *group = group
            .clone()
            .into_builder()
            .set_num_rows(rows)
            .build()
            .unwrap();
    }
    let changed = footer.set_row_groups(groups).build();
    let file = File::options().append(true).open(&path).unwrap();
    ParquetMetaDataWriter::new(file, &changed).finish().unwrap();

    let altered = ParquetRecordBatchReaderBuilder::try_new(File::open(&path).unwrap()).unwrap();
    assert_eq!(altered.metadata().file_metadata().num_rows(), 5);
    assert_eq!(altered.metadata().row_group(0).num_rows(), 3);
    let reader = variable_reader();
    let current = reader.discover(root).unwrap();
    assert!(reader.pin(root, &current).is_err());
}
