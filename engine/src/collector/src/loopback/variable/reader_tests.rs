//! Independent variable-spool replay. Only a spool path crosses the process boundary.
use super::tests::{Case, catalog, exercise, variable_reader};
use super::*;
use arrow_array::{Array, StringArray};
use marketforge_engine::historical::merge::CanonicalParquetReader;
use std::{
    env, fs,
    process::{self, Command},
    thread,
};

fn lab_ids(held: &crate::Pinned, counts: &[u64]) -> Vec<u64> {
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
    let inventory = replay::Inventory::Variable(identity());
    let all = inventory.discover(root).unwrap();
    let pins: Vec<_> = all
        .iter()
        .map(|s| spool::existing_lock(&s.dir(root).join("pin.lock")).unwrap())
        .collect();
    assert_eq!(pins.len(), 3);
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
