use super::{check_pin_protocol, lab_ids};
use crate::{
    Selection,
    evidence::tests::{WINDOW, bound, controls, write_epoch},
    loopback::variable::Reader,
    replay::Inventory,
    spool::{Start, existing_lock},
};
use arrow_array::{Int64Array, RecordBatch};
use marketforge_engine::historical::merge::CanonicalParquetReader;
use parquet::arrow::ArrowWriter;
use std::{fs, path::Path, sync::Arc};

fn reject(reader: &Reader, root: &Path, all: &[Selection]) {
    assert!(reader.discover(root).is_err());
    assert!(reader.pin(root, all).is_err());
    assert!(reader.retire(root, all).is_err());
    for item in all {
        existing_lock(&item.dir(root).join("pin.lock"))
            .unwrap()
            .try_lock()
            .unwrap();
    }
}

#[test]
fn incompatible_root_and_foreign_tail_fail_before_any_move() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = bound();
    write_epoch(root, &source, Start::Fresh, &[&[1], &[2, 3]]);
    let reader = Reader::for_source(&source);
    let tail = root.join("committed/1/2/manifest.json");
    let original = fs::read(&tail).unwrap();
    let binding = root.join("writer.lock");
    let root_bytes = fs::read(&binding).unwrap();

    for other in controls() {
        let foreign = tempfile::tempdir().unwrap();
        write_epoch(foreign.path(), &other, Start::Fresh, &[&[1], &[2, 3]]);
        let alternate = Reader::for_source(&other);
        let valid = alternate.discover(foreign.path()).unwrap();
        alternate.pin(foreign.path(), &valid).unwrap();
        let all = reader.discover(root).unwrap();
        reject(&alternate, root, &all);

        // A root-only change must invalidate the original reader even
        // though its selected manifests and payloads are untouched.
        fs::copy(foreign.path().join("writer.lock"), &binding).unwrap();
        reject(&reader, root, &all);
        fs::write(&binding, &root_bytes).unwrap();
        reader.pin(root, &all).unwrap();

        // Same coordinates, stream, IDs and revision. Replace just the
        // last manifest and check fresh discovery and prior selections.
        fs::copy(foreign.path().join("committed/1/2/manifest.json"), &tail).unwrap();
        reject(&reader, root, &all);
        assert_eq!(fs::read(&binding).unwrap(), root_bytes);
        fs::write(&tail, &original).unwrap();
    }
}

#[test]
fn decoded_interior_row_must_match_source_and_original_window() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = bound();
    write_epoch(root, &source, Start::Fresh, &[&[8], &[1, 2, 3]]);
    let reader = Reader::for_source(&source);
    let all = reader.discover(root).unwrap();
    let held = reader.pin(root, &all).unwrap();
    let path = held.paths()[2].clone();
    assert_eq!(lab_ids(&held, &[1; 4]), [8, 1, 2, 3]);
    let row = CanonicalParquetReader::default()
        .read_range(&path, 0, 1)
        .unwrap()
        .remove(0);
    drop(held);

    for (column, value, reason) in [
        (
            0,
            WINDOW.end as i64,
            "execution outside bound spot interval",
        ),
        (3, 4, "unexpected spot identity or side"),
    ] {
        let mut columns = row.columns().to_vec();
        columns[column] = Arc::new(Int64Array::from(vec![value]));
        let changed = RecordBatch::try_new(row.schema(), columns).unwrap();
        let mut writer =
            ArrowWriter::try_new(fs::File::create(&path).unwrap(), row.schema(), None).unwrap();
        writer.write(&changed).unwrap();
        writer.close().unwrap();
        // Re-discover so snapshot invalidation cannot mask a row check.
        let current = reader.discover(root).unwrap();
        assert_eq!(
            reader.pin(root, &current).err().unwrap().to_string(),
            reason
        );
        for item in current {
            existing_lock(&item.dir(root).join("pin.lock"))
                .unwrap()
                .try_lock()
                .unwrap();
        }
    }
}

#[test]
fn replay_original_terms_across_a_gap_and_repeated_ids() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = bound();
    write_epoch(root, &source, Start::Fresh, &[&[11], &[9], &[7, 2]]);
    write_epoch(root, &source, Start::Restart, &[&[7]]);
    let reader = Reader::for_source(&source);
    check_pin_protocol(root, Inventory::VariableMultiEpoch(source.0), 4);
    let all = reader.discover(root).unwrap();
    let held = reader.pin(root, &all).unwrap();
    assert_eq!(reader.retire(root, &all).unwrap().blocked, all);
    drop(held);
    assert_eq!(reader.retire(root, &all[1..2]).unwrap().removed, all[1..2]);
    assert!(reader.pin(root, &all).is_err());
    assert!(reader.retire(root, &all).is_err());
    let remaining = reader.discover(root).unwrap();
    assert_eq!(
        remaining
            .iter()
            .map(|s| (s.epoch, s.positions()))
            .collect::<Vec<_>>(),
        [(1, 1..=1), (1, 3..=4), (2, 1..=1)]
    );
    let pinned = reader.pin(root, &remaining).unwrap();
    assert_eq!(lab_ids(&pinned, &[1; 4]), [11, 7, 2, 7]);
}
