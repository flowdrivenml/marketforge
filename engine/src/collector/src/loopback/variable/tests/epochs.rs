//! Keep the writer's test evidence outside the spool. The reader child
//! starts in the spool itself and uses only its own trusted binding.
use super::*;
use crate::{
    Selection,
    process_tests::{MODE, Peer, await_signal, signal},
};
use std::{env, process};

fn reader() -> Reader {
    Reader::multi_epoch(&catalog("collector-spot.json"), SYNTHETIC).unwrap()
}

fn coordinates(items: &[Selection]) -> Vec<(u64, u64, std::ops::RangeInclusive<u64>)> {
    items
        .iter()
        .map(|s| (s.epoch, s.ordinal, s.positions()))
        .collect()
}

pub(super) fn child_if_requested() {
    let Ok(mode) = env::var(MODE) else { return };
    if mode == "reader-pinned" {
        let root = Path::new(".");
        assert!(!root.join("receipts.json").try_exists().unwrap());
        let reader = reader();
        let all = reader.discover(root).unwrap();
        assert_eq!(
            coordinates(&all),
            [(1, 1, 1..=5), (2, 1, 1..=5), (2, 2, 6..=8), (2, 3, 9..=10)]
        );
        let held = reader.pin(root, &all).unwrap();
        let counts: Vec<_> = all.iter().flat_map(Selection::file_rows).collect();
        assert_eq!(counts, [5, 5, 3, 2]);
        assert_eq!(
            reader_tests::lab_ids(&held, &counts),
            [
                905,
                22,
                44,
                31,
                9,
                905,
                22,
                44,
                31,
                9,
                u64::MAX,
                19,
                88,
                112,
                3
            ]
        );
        signal(&mode);
        await_signal("release-reader");
        drop(held);
        panic!("reader should have been interrupted");
    }

    let root = Path::new("spool");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    match mode.as_str() {
        "first-writer" => {
            let case = Case::Interrupt(Path::new("receipts.json"));
            runtime.block_on(drive(root, case, Start::Fresh));
            panic!("interruption fixture returned normally");
        }
        "restart" => {
            let out = runtime.block_on(drive(root, Case::Complete, Start::Restart));
            let epoch = out.epoch.unwrap();
            fs::write(
                format!("run-{epoch}.json"),
                serde_json::to_vec(&out.receipts).unwrap(),
            )
            .unwrap();
            eprintln!("epoch {epoch}: {out:?}");
        }
        _ => panic!("unexpected variable collector child mode"),
    }
    process::exit(86);
}

fn receipts(path: &Path) -> Vec<i64> {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

pub(super) fn interrupted_run(dir: &Path) -> Vec<i64> {
    Peer::spawn(dir, "first-writer").finish();
    let observed = receipts(&dir.join("receipts.json"));
    assert_eq!(observed.len(), 6);
    assert!(dir.join("spool/staging/1/2").is_dir());
    assert!(!dir.join("spool/committed/1/2").exists());
    observed
}

#[test]
fn variable_restart_and_pinned_lab_replay() {
    child_if_requested();
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let root = &dir.join("spool");
    let first = interrupted_run(dir);
    let expected = trace();
    let prefix = (1, &expected[..5], &first[..5]);
    let reader = reader();
    let prior = reader.discover(root).unwrap();
    assert_eq!(coordinates(&prior), [(1, 1, 1..=5)]);
    let old = reader.pin(root, &prior).unwrap();
    Peer::spawn(dir, "restart").finish();
    assert!(root.join("trash/staging-1/2").is_dir());
    assert_eq!(oracle::check_epochs(&old, &prior, &[prefix]), Ok(5));
    drop(old);

    let second = receipts(&dir.join("run-2.json"));
    let all = reader.discover(root).unwrap();
    assert_eq!(all[..1], prior);
    let held = reader.pin(root, &all).unwrap();
    let runs = [prefix, (2, &expected, &second)];
    assert_eq!(oracle::check_epochs(&held, &all, &runs), Ok(15));
    let mut stale = second.clone();
    stale[5] += 1;
    let mut wrong = expected.clone();
    wrong[3].sell = !wrong[3].sell;
    let check = |rows: &[Expected], times: &[i64]| {
        oracle::check_epochs(&held, &all, &[prefix, (2, rows, times)])
    };
    assert_eq!(check(&expected, &stale), Err((2, 6)));
    assert_eq!(check(&wrong, &second), Err((2, 4)));
    drop(held);

    // The only remaining pins are in a process with no writer-side evidence.
    let child = Peer::start(root, "reader-pinned");
    let report = reader.retire(root, &all).unwrap();
    assert_eq!(report.blocked, all);
    assert!(report.removed.is_empty());
    child.interrupt();
    assert_eq!(reader.retire(root, &all[2..3]).unwrap().removed, all[2..3]);
    assert!(reader.pin(root, &all).is_err());
    assert!(reader.retire(root, &all).is_err());
    let rest = reader.discover(root).unwrap();
    assert_eq!(
        coordinates(&rest),
        [(1, 1, 1..=5), (2, 1, 1..=5), (2, 3, 9..=10)]
    );
    let surviving = reader.pin(root, &rest).unwrap();
    assert_eq!(oracle::check_epochs(&surviving, &rest, &runs), Ok(12));
    drop(surviving);

    assert_eq!(reader.retire(root, &rest[1..]).unwrap().removed, rest[1..]);
    Peer::spawn(dir, "restart").finish();
    assert!(root.join("committed/2").is_dir());
    let third = receipts(&dir.join("run-3.json"));
    let last = reader.discover(root).unwrap();
    assert_eq!(
        last.iter().map(|s| s.epoch).collect::<Vec<_>>(),
        [1, 3, 3, 3]
    );
    let held = reader.pin(root, &last).unwrap();
    assert_eq!(
        oracle::check_epochs(&held, &last, &[prefix, (3, &expected, &third)]),
        Ok(15)
    );
}

#[tokio::test]
async fn restart_after_failed_seal_and_capacity_retirement() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    exercise(root, Case::Idle).await;
    let reader = reader();
    let expected = trace();
    for (epoch, case, count) in [
        (2, Case::Failure, 5),
        (3, Case::Events, 2),
        (4, Case::Bytes, 2),
    ] {
        let out = drive(root, case, Start::Restart).await;
        assert_eq!(out.epoch, Some(epoch));
        let all = reader.discover(root).unwrap();
        assert_eq!(all.len() as u64, epoch);
        let current = &all[all.len() - 1..];
        let held = reader.pin(root, current).unwrap();
        let run = (epoch, &expected[..count], &out.receipts[..count]);
        assert_eq!(oracle::check_epochs(&held, current, &[run]), Ok(count));
    }
    assert!(root.join("trash/staging-2/2").is_dir());
}
