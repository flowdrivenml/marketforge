//! Separate writer and reader processes. Only the parent oracle has the
//! original receipt files, which stay outside the spool.
use super::*;
use crate::{
    Selection,
    evidence::{
        Source,
        tests::{WINDOW, bound, controls, definition, resolve as fixture, write_epoch},
    },
    process_tests::{MODE, Peer, await_signal, signal},
};
use std::{env, process};

async fn child(mode: &str) -> ! {
    if mode == "pinned-source" {
        let root = Path::new(".");
        let reader = Reader::for_source(&bound());
        let all = reader.discover(root).unwrap();
        let held = reader.pin(root, &all).unwrap();
        let counts: Vec<_> = all.iter().flat_map(Selection::file_rows).collect();
        assert_eq!(counts, [5, 1, 5, 3, 2]);
        assert_eq!(
            reader_tests::lab_ids(&held, &counts),
            [
                905,
                22,
                44,
                31,
                9,
                u64::MAX,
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
        signal(mode);
        await_signal("release-source");
        drop(held);
    } else {
        let (case, start, epoch) = match mode {
            "first-source" => (Case::EndOfWindow, Start::Fresh, 1),
            "second-source" => (Case::Complete, Start::Restart, 2),
            _ => panic!("unexpected source child mode"),
        };
        let out = drive_source(Path::new("spool"), case, start, bound().0).await;
        assert_eq!(out.epoch, Some(epoch));
        fs::write(
            format!("run-{epoch}.json"),
            serde_json::to_vec(&out.receipts).unwrap(),
        )
        .unwrap();
        eprintln!("source epoch {epoch} {out:?}");
    }
    process::exit(86)
}

async fn refused_restart(root: &Path, source: Option<&Source>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let peer = Some(listener.local_addr().unwrap());
    let (_tx, stop) = oneshot::channel();
    let outcome = timeout(Duration::from_secs(8), async {
        if let Some(source) = source {
            source.restart(root, peer, stop).await
        } else {
            restart(
                root,
                peer,
                Some(&catalog("collector-spot.json")),
                Some(SYNTHETIC),
                stop,
            )
            .await
        }
    })
    .await
    .unwrap()
    .unwrap();
    assert!(matches!(outcome.reason, Retirement::Sink(_)));
    assert_eq!(outcome.epoch, None);
    assert_eq!((outcome.accepted, outcome.committed), (0, 0));
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    assert!(!root.join("committed/2").exists());
}

#[tokio::test]
async fn source_evidence_across_writer_and_reader_processes() {
    if let Ok(mode) = env::var(MODE) {
        child(&mode).await;
    }
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let root = &dir.join("spool");
    Peer::spawn(dir, "first-source").finish();
    for other in controls() {
        refused_restart(root, Some(&other)).await;
    }
    Peer::spawn(dir, "second-source").finish();
    let reader = Reader::for_source(&bound());
    let all = reader.discover(root).unwrap();
    let positions: Vec<_> = all
        .iter()
        .map(|s| (s.epoch, s.ordinal, s.positions()))
        .collect();
    assert_eq!(
        positions,
        [
            (1, 1, 1..=5),
            (1, 2, 6..=6),
            (2, 1, 1..=5),
            (2, 2, 6..=8),
            (2, 3, 9..=10)
        ]
    );
    let receipts = |epoch| -> Vec<i64> {
        serde_json::from_slice(&fs::read(dir.join(format!("run-{epoch}.json"))).unwrap()).unwrap()
    };
    let first = receipts(1);
    let second = receipts(2);
    let rows = trace();
    let prefix = (1, &rows[..6], first.as_slice());
    let runs = [prefix, (2, &rows, second.as_slice())];
    let held = reader.pin(root, &all).unwrap();
    assert_eq!(oracle::check_source(&held, &all, &runs, 57), Ok(16));
    assert_eq!(oracle::check_source(&held, &all, &runs, 4), Err((1, 1)));
    let mut stale = second.clone();
    stale[9] += 1;
    assert_eq!(
        oracle::check_source(&held, &all, &[prefix, (2, &rows, &stale)], 57),
        Err((2, 10))
    );
    drop(held);

    let child = Peer::start(root, "pinned-source");
    let report = reader.retire(root, &all).unwrap();
    assert_eq!(report.blocked, all);
    assert!(report.removed.is_empty());
    fs::File::create_new(root.join("release-source")).unwrap();
    child.finish();
    assert_eq!(reader.retire(root, &all).unwrap().removed, all);
    assert!(reader.discover(root).unwrap().is_empty());
}

#[tokio::test]
async fn identical_numeric_fields_cannot_cross_formats() {
    let v1 = tempfile::tempdir().unwrap();
    let v2 = tempfile::tempdir().unwrap();
    let mut reference = definition();
    reference.instrument_id = 4;
    reference.revision = 23;
    let source = fixture(&reference, WINDOW);
    assert_eq!(source.0.generation, 7);
    drive(v1.path(), Case::Complete, Start::Fresh).await;
    write_epoch(v2.path(), &source, Start::Fresh, &[&[905, 22]]);
    refused_restart(v1.path(), Some(&source)).await;
    refused_restart(v2.path(), None).await;

    let old = Reader::multi_epoch(&catalog("collector-spot.json"), SYNTHETIC).unwrap();
    let new = Reader::for_source(&source);
    for (root, own, other) in [(v1.path(), &old, &new), (v2.path(), &new, &old)] {
        let items = own.discover(root).unwrap();
        assert!(!items.is_empty());
        assert!(other.discover(root).is_err());
        assert!(other.pin(root, &items).is_err());
        assert!(other.retire(root, &items).is_err());
        drop(own.pin(root, &items).unwrap());
        assert_eq!(own.retire(root, &items).unwrap().removed, items);
    }
}
