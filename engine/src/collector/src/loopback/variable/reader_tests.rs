//! Independent variable-spool replay. Only a spool path crosses the process boundary.
mod evidence;
use super::tests::{Case, catalog, exercise, variable_reader};
use super::*;
use arrow_array::{Array, StringArray};
use marketforge_engine::historical::merge::CanonicalParquetReader;
use std::{
    env, fs,
    process::{self, Command},
    thread,
};

pub(super) fn lab_ids(held: &crate::Pinned, counts: &[u64]) -> Vec<u64> {
    let lab = CanonicalParquetReader::new(2).unwrap();
    let mut ids = Vec::new();
    assert_eq!(held.paths().len(), counts.len());
    for (path, &rows) in held.paths().iter().zip(counts) {
        let start = ids.len();
        for batch in lab.read_range(path, 0, rows).unwrap() {
            let trades = batch
                .column(6)
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap();
            for i in 0..batch.num_rows() {
                assert!(!trades.is_null(i));
                ids.push(trades.value(i).parse::<u64>().unwrap());
            }
        }
        assert_eq!((ids.len() - start) as u64, rows);
    }
    ids
}

#[test]
fn fresh_process_reads_variable_segments_without_receipt_sidecar() {
    const CHILD: &str = "MARKETFORGE_E046_READ_SPOOL";
    if let Some(path) = env::var_os(CHILD) {
        let root = Path::new(&path);
        let reader = variable_reader();
        let all = reader.discover(root).unwrap();
        assert_eq!(
            all.iter()
                .map(crate::Selection::positions)
                .collect::<Vec<_>>(),
            [1..=5, 6..=8, 9..=10]
        );
        let held = reader.pin(root, &all).unwrap();
        assert_eq!(
            lab_ids(&held, &[5, 3, 2]),
            [905, 22, 44, 31, 9, u64::MAX, 19, 88, 112, 3]
        );
        drop(held);
        // Exit zero would also accept a child whose exact test filter matched nothing.
        process::exit(86);
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(exercise(root, Case::Complete));
    assert!(!root.join("receipts.json").try_exists().unwrap());
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", thread::current().name().unwrap(), "--nocapture"])
        .env(CHILD, root)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert_eq!(status.code(), Some(86));
            break;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            child.wait().unwrap();
            panic!("independent variable replay deadline");
        }
        thread::sleep(Duration::from_millis(5));
    }
}

#[tokio::test]
async fn first_decode_holds_every_pin_but_releases_inventory() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    exercise(root, Case::Complete).await;
    check_pin_protocol(root, replay::Inventory::Variable(identity()), 3);
    write_epoch(root, Start::Restart, &[&[1], &[2]]);
    check_pin_protocol(root, replay::Inventory::VariableMultiEpoch(identity()), 5);
}

fn check_pin_protocol(root: &Path, inventory: replay::Inventory, count: usize) {
    let all = inventory.discover(root).unwrap();
    let pins: Vec<_> = all
        .iter()
        .map(|s| spool::existing_lock(&s.dir(root).join("pin.lock")).unwrap())
        .collect();
    assert_eq!(pins.len(), count);
    let result = inventory.pin_with(root, &all, |_, _| {
        let lock = spool::existing_lock(&root.join("inventory.lock")).unwrap();
        lock.try_lock().unwrap();
        for pin in &pins {
            assert!(matches!(pin.try_lock(), Err(fs::TryLockError::WouldBlock)));
        }
        Err(io::Error::other("injected first decode failure"))
    });
    assert_eq!(
        result.err().unwrap().to_string(),
        "injected first decode failure"
    );
    for pin in pins {
        pin.try_lock().unwrap();
    }
}

#[tokio::test]
async fn variable_operations_recheck_binding_and_single_epoch() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    exercise(root, Case::Uninterrupted).await;
    let reader = variable_reader();
    let all = reader.discover(root).unwrap();
    let rejected = || {
        assert!(reader.discover(root).is_err());
        assert!(reader.pin(root, &all).is_err());
        assert!(reader.retire(root, &all).is_err());
    };
    let writer = root.join("writer.lock");
    let original = fs::read(&writer).unwrap();
    fs::write(&writer, crate::source().binding().unwrap()).unwrap();
    rejected();
    fs::write(&writer, original).unwrap();
    assert_eq!(reader.discover(root).unwrap(), all);
    fs::create_dir(root.join("committed/2")).unwrap();
    rejected();
    fs::remove_dir(root.join("committed/2")).unwrap();
    assert_eq!(reader.discover(root).unwrap(), all);
}

#[tokio::test]
async fn variable_selection_is_revalidated_and_retention_exposes_gaps() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    exercise(root, Case::Complete).await;
    let reader = variable_reader();
    assert!(Reader::new(&catalog("collector-wrong-units.json"), SYNTHETIC).is_err());
    let wrong = Declaration {
        revision: SYNTHETIC.revision + 1,
        ..SYNTHETIC
    };
    assert!(Reader::new(&catalog("collector-spot.json"), wrong).is_err());
    let mut all = reader.discover(root).unwrap();
    assert_eq!(all.len(), 3);
    assert!(reader.pin(root, &[]).is_err());
    all.reverse();
    assert!(reader.pin(root, &all).is_err());
    assert!(reader.retire(root, &all).is_err());
    all.reverse();
    assert_eq!(reader.discover(root).unwrap(), all);
    let duplicate = [all[0].clone(), all[0].clone()];
    assert!(reader.pin(root, &duplicate).is_err());
    assert!(reader.retire(root, &duplicate).is_err());
    let foreign = tempfile::tempdir().unwrap();
    crate::fixture(foreign.path()).unwrap();
    let fixed = crate::discover(foreign.path()).unwrap();
    assert!(reader.discover(foreign.path()).is_err());
    assert!(reader.pin(root, &fixed).is_err());
    assert!(reader.retire(root, &fixed).is_err());

    // Equivalent manifest bytes on a new inode still invalidate a discovery snapshot.
    let tail = root.join("committed/1/3/manifest.json");
    let replacement = root.join("replacement");
    fs::copy(&tail, &replacement).unwrap();
    fs::rename(replacement, &tail).unwrap();
    assert!(reader.pin(root, &all).is_err());
    assert!(reader.retire(root, &all).is_err());
    // Adjacent ordinals cannot skip a position. Keep the row count valid.
    let bytes = fs::read(&tail).unwrap();
    let mut shifted: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    shifted["first"] = 10.into();
    shifted["last"] = 11.into();
    fs::write(&tail, serde_json::to_vec(&shifted).unwrap()).unwrap();
    assert!(reader.discover(root).is_err());
    fs::write(&tail, bytes).unwrap();
    let current = reader.discover(root).unwrap();
    assert_eq!(current.len(), 3);
    let held = reader.pin(root, &current).unwrap();
    let report = reader.retire(root, &current).unwrap();
    assert!(report.removed.is_empty());
    assert_eq!(report.blocked, current);
    assert_eq!(lab_ids(&held, &[5, 3, 2]).len(), 10);
    drop(held);

    let report = reader.retire(root, &current[1..2]).unwrap();
    assert_eq!(report.removed, current[1..2]);
    assert!(report.blocked.is_empty());
    assert!(reader.pin(root, &current).is_err());
    assert!(reader.retire(root, &current).is_err());
    let rest = reader.discover(root).unwrap();
    assert_eq!(rest, [current[0].clone(), current[2].clone()]);
    assert_eq!(rest[0].positions(), 1..=5);
    assert_eq!(rest[1].positions(), 9..=10);
    let held = reader.pin(root, &rest).unwrap();
    assert_eq!(lab_ids(&held, &[5, 2]), [905, 22, 44, 31, 9, 112, 3]);
    drop(held);
    assert_eq!(reader.retire(root, &rest).unwrap().removed, rest);
    assert!(reader.discover(root).unwrap().is_empty());
}

// Bypass admission to exercise reader validation independently. The fixed
// fixture's tiny Parquet targets give one file per row, even within a segment.
fn write_epoch(root: &Path, start: Start, segments: &[&[u64]]) {
    let source = identity();
    let settings = source.settings().unwrap();
    let mut writer = storage::Writer::new(root, source.clone(), LIMITS, start).unwrap();
    let mut position = 0;
    for segment in segments {
        for &id in *segment {
            let frame = wire(id, matches!(start, Start::Restart));
            let (_, row) = source.project(settings, frame.as_bytes(), RECEIPT).unwrap();
            position += 1;
            writer.append(row, position, 1, 0).unwrap();
        }
        writer.seal().unwrap();
    }
}

fn multi_reader() -> Reader {
    Reader::multi_epoch(&catalog("collector-spot.json"), SYNTHETIC).unwrap()
}

#[test]
fn numeric_order_and_id_history_follow_selected_epochs() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let reader = multi_reader();
    let descending: Vec<_> = (1..=32).rev().collect();
    write_epoch(root, Start::Fresh, &[&descending]);
    let first = reader.discover(root).unwrap();
    write_epoch(root, Start::Restart, &[&[32]]);
    for _ in 3..10 {
        write_epoch(root, Start::Restart, &[]);
    }
    write_epoch(
        root,
        Start::Restart,
        &[
            &[32],
            &[2],
            &[3],
            &[4],
            &[5],
            &[6],
            &[7],
            &[8],
            &[9],
            &[11, 1],
        ],
    );
    // Later publication alone leaves earlier snapshots valid.
    reader.pin(root, &first).unwrap();
    let all = reader.discover(root).unwrap();
    assert_eq!(all.len(), 12);
    assert_eq!(all[..1], first);
    assert_eq!(all[1].epoch, 2);
    for (i, item) in all[2..].iter().enumerate() {
        assert_eq!((item.epoch, item.ordinal), (10, i as u64 + 1));
    }
    let subset = [
        all[0].clone(),
        all[1].clone(),
        all[2].clone(),
        all[11].clone(),
    ];
    assert_eq!(subset[0].positions(), 1..=32);
    assert_eq!(subset[3].positions(), 10..=11);
    let held = reader.pin(root, &subset).unwrap();
    let counts: Vec<_> = subset.iter().flat_map(Selection::file_rows).collect();
    assert_eq!(counts, [1; 36]);
    let mut expected = descending;
    // Equal timestamps throughout. ID 32 changes side after epoch 1 and
    // recurs with identical content in epochs 2 and 10.
    expected.extend([32, 32, 11, 1]);
    assert_eq!(lab_ids(&held, &counts), expected);
    let report = reader.retire(root, &all).unwrap();
    assert_eq!(report.blocked, subset);
    assert_eq!(report.removed, all[3..11]);
    assert_eq!(reader.discover(root).unwrap(), subset);
    drop(held);
    assert_eq!(reader.retire(root, &subset).unwrap().removed, subset);
    assert!(reader.discover(root).unwrap().is_empty());
    assert_eq!(spool::last_epoch(root).unwrap(), 10);
}

#[test]
fn reject_duplicate_interior_ids_across_a_gap_only_within_the_same_epoch() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    write_epoch(root, Start::Fresh, &[&[4]]);
    write_epoch(root, Start::Restart, &[&[6, 4, 2], &[5], &[7, 4, 3]]);
    let reader = multi_reader();
    let mut all = reader.discover(root).unwrap();
    // Simulate interruption between detachment and cleanup of ordinal 2.
    let detached = all.remove(2);
    let trash = root.join("trash/segment-2-2");
    fs::rename(detached.dir(root), &trash).unwrap();
    assert_eq!(reader.discover(root).unwrap(), all);
    reader.pin(root, &all[..2]).unwrap();
    reader.pin(root, &all[2..]).unwrap();
    assert_eq!(
        reader.pin(root, &all).err().unwrap().to_string(),
        "duplicate spot trade ID"
    );
    assert_eq!(reader.retire(root, &all).unwrap().removed, all);
    assert!(reader.discover(root).unwrap().is_empty());
    assert!(trash.join("manifest.json").is_file());
}

#[test]
fn reject_impossible_positions_after_retention() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    write_epoch(root, Start::Fresh, &[]);
    write_epoch(root, Start::Restart, &[&[1, 2], &[3], &[4, 5]]);
    let reader = multi_reader();
    let all = reader.discover(root).unwrap();
    reader.retire(root, &all[1..2]).unwrap();
    let tail = all[2].dir(root).join("manifest.json");
    let manifest: serde_json::Value = serde_json::from_slice(&fs::read(&tail).unwrap()).unwrap();
    let shift = |first: u64, last: u64| {
        let mut shifted = manifest.clone();
        shifted["first"] = first.into();
        shifted["last"] = last.into();
        fs::write(&tail, shifted.to_string()).unwrap();
    };
    shift(3, 4); // no room for ordinal 2
    assert!(reader.discover(root).is_err());
    reader.retire(root, &all[..1]).unwrap();
    shift(31, 32);
    let remaining = reader.discover(root).unwrap();
    assert_eq!(remaining[0].positions(), 31..=32);
    reader.pin(root, &remaining).unwrap();
    for (first, last) in [(32, 33), (2, 3), (4, 3), (u64::MAX, 0)] {
        shift(first, last);
        assert!(reader.discover(root).is_err());
    }
}

#[test]
fn multi_epoch_preflight_and_last_payload_failure_release_all_pins() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    write_epoch(root, Start::Fresh, &[&[1]]);
    write_epoch(root, Start::Restart, &[&[2, 3]]);
    let reader = multi_reader();
    let all = reader.discover(root).unwrap();
    let reject = |items: &[Selection]| {
        assert!(reader.pin(root, items).is_err());
        assert!(reader.retire(root, items).is_err());
    };
    reject(&[all[1].clone(), all[0].clone()]);
    reject(&[all[0].clone(), all[1].clone(), all[1].clone()]);
    let binding = root.join("writer.lock");
    fs::write(&binding, crate::source().binding().unwrap()).unwrap();
    assert!(reader.discover(root).is_err());
    reject(&all);
    fs::write(&binding, identity().binding().unwrap()).unwrap();

    let tail = all[1].dir(root);
    let busy = spool::existing_lock(&tail.join("pin.lock")).unwrap();
    busy.try_lock().unwrap();
    assert!(reader.pin(root, &all).is_err());
    spool::existing_lock(&all[0].dir(root).join("pin.lock"))
        .unwrap()
        .try_lock()
        .unwrap();
    busy.unlock().unwrap();

    let payload = tail.join("part-000001.parquet");
    let replacement = root.join("replacement");
    fs::copy(&payload, &replacement).unwrap();
    fs::rename(replacement, &payload).unwrap();
    reject(&all);
    let current = reader.discover(root).unwrap();
    assert_eq!(current.len(), 2);
    reader.pin(root, &current).unwrap();
    let occupied = root.join("trash/segment-2-1");
    fs::create_dir(&occupied).unwrap();
    assert_eq!(
        reader.retire(root, &current).unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(reader.discover(root).unwrap(), current);
    fs::remove_dir(occupied).unwrap();

    fs::write(&payload, b"broken parquet").unwrap();
    let corrupt = reader.discover(root).unwrap();
    assert!(reader.pin(root, &corrupt).is_err());
    assert_eq!(reader.retire(root, &corrupt).unwrap().removed, corrupt);
}
