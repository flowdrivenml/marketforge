use super::*;
use futures_util::{SinkExt, StreamExt};
use marketforge_websocket::Message;
use std::{fs, os::unix::fs::MetadataExt};
use tests::{Case, catalog, exercise, frame, subscribed, trace};
use tokio::{net::TcpListener, time::timeout};

const LIMIT: Duration = Duration::from_secs(8);

#[tokio::test]
async fn restart_refusals_do_not_connect_or_move_staging() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = Some(listener.local_addr().unwrap());
    let good = catalog("collector-spot.json");
    let wrong = catalog("collector-wrong-units.json");
    let binding = identity().binding().unwrap();
    let writer = spool::Spool::open(root, Start::Fresh, &binding).unwrap();
    let pending = writer.stage(1).unwrap().join("payload");
    fs::write(&pending, b"tail").unwrap();
    let refused = async |fresh: bool| {
        let (_tx, stop) = oneshot::channel();
        let out = timeout(LIMIT, async {
            if fresh {
                run(root, addr, Some(&good), Some(SYNTHETIC), stop).await
            } else {
                restart(root, addr, Some(&good), Some(SYNTHETIC), stop).await
            }
        })
        .await
        .unwrap()
        .unwrap();
        assert!(matches!(out.reason, Retirement::Sink(_)));
        assert_eq!(out.epoch, None);
        assert_eq!((out.accepted, out.committed), (0, 0));
        assert!(out.receipts.is_empty());
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert!(!root.join("committed/2").exists());
    };
    refused(false).await;
    drop(writer);
    refused(true).await;
    for (peer, cat, declaration) in [
        (None, &good, Some(SYNTHETIC)),
        (Some("127.0.0.1:0".parse().unwrap()), &good, Some(SYNTHETIC)),
        (addr, &wrong, Some(SYNTHETIC)),
        (addr, &good, None),
        (
            addr,
            &good,
            Some(Declaration {
                revision: 24,
                ..SYNTHETIC
            }),
        ),
    ] {
        let (_tx, stop) = oneshot::channel();
        assert!(
            timeout(LIMIT, restart(root, peer, Some(cat), declaration, stop))
                .await
                .unwrap()
                .is_err()
        );
    }
    fs::write(root.join("writer.lock"), b"foreign").unwrap();
    refused(false).await;
    fs::write(root.join("writer.lock"), binding).unwrap();
    fs::write(root.join("inventory.lock"), b"x").unwrap();
    refused(false).await;
    fs::write(root.join("inventory.lock"), b"").unwrap();
    for invalid in [
        "committed/01",
        "committed/3",
        "staging/2",
        "trash/staging-1",
    ] {
        fs::create_dir(root.join(invalid)).unwrap();
        refused(false).await;
        fs::remove_dir(root.join(invalid)).unwrap();
    }
    assert_eq!(fs::read(&pending).unwrap(), b"tail");
    fs::rename(root.join("staging/1"), root.join("saved")).unwrap();
    fs::remove_dir(root.join("committed/1")).unwrap();
    refused(false).await;
    assert!(!root.join("committed/1").exists());
}

#[tokio::test]
async fn empty_restart_keeps_files_and_locks_and_resets_admission() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let first = exercise(root, Case::Idle).await;
    assert_eq!(first.epoch, Some(1));
    let segment = root.join("committed/1/1");
    let snapshot = || {
        let mut files = vec![root.join("writer.lock"), root.join("inventory.lock")];
        files.extend(fs::read_dir(&segment).unwrap().map(|e| e.unwrap().path()));
        files.sort();
        files
            .into_iter()
            .map(|path| {
                let m = path.metadata().unwrap();
                let bytes = fs::read(&path).unwrap();
                (path, m.dev(), m.ino(), bytes)
            })
            .collect::<Vec<_>>()
    };
    let before = snapshot();
    let catalog = catalog("collector-spot.json");
    for epoch in [2, 3] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let (tx, stop) = oneshot::channel();
        let peer = async {
            let mut ws = subscribed(&listener).await;
            if epoch == 2 {
                tx.send(()).unwrap();
            } else {
                ws.send(Message::text(r#"{"id":1,"result":null}"#))
                    .await
                    .unwrap();
                let mut row = trace().remove(0);
                ws.send(frame(&row)).await.unwrap();
                ws.send(frame(&row)).await.unwrap();
                row.sell = !row.sell;
                ws.send(frame(&row)).await.unwrap();
            }
            assert!(matches!(
                ws.next().await,
                None | Some(Err(_)) | Some(Ok(Message::Close(_)))
            ));
        };
        let (_, result) = timeout(LIMIT, async {
            tokio::join!(
                peer,
                restart(root, addr, Some(&catalog), Some(SYNTHETIC), stop)
            )
        })
        .await
        .unwrap();
        let out = result.unwrap();
        assert_eq!(out.epoch, Some(epoch));
        assert_eq!(out.receipts.len(), out.accepted);
        assert_eq!(snapshot(), before);
        if epoch == 2 {
            assert_eq!(out.reason, Retirement::Stopped);
            assert_eq!(
                (out.accepted, out.committed, out.peak_events, out.peak_bytes),
                (0, 0, 0, 0)
            );
            assert_eq!(out.max_commit_lag, None);
            assert_eq!(fs::read_dir(root.join("committed/2")).unwrap().count(), 0);
            assert!(pin_prefix(root, &trace()[..1], &first.receipts).is_err());
        } else {
            assert_eq!(out.reason, Retirement::Admission);
            assert_eq!((out.accepted, out.committed, out.suppressed), (1, 1, 1));
            assert_eq!(out.peak_events, 1);
            assert!((1..=8192).contains(&out.peak_bytes));
            let m = manifest::validate_for(&root.join("committed/3/1"), 3, 1, &identity()).unwrap();
            assert_eq!((m.first, m.last), (1, 1));
            assert_eq!(m.first_id, trace()[0].id.to_string());
        }
    }
}

#[tokio::test]
async fn evidence_limit_applies_independently_to_each_epoch() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for (mode, epoch) in [(Start::Fresh, 1), (Start::Restart, 2)] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let h = Arc::new(Handoff::new(8, 8192));
        h.state.lock().unwrap().manual = Some(0);
        let (_tx, stop) = oneshot::channel();
        let peer = async {
            let mut ws = subscribed(&listener).await;
            ws.send(Message::text(r#"{"id":1,"result":null}"#))
                .await
                .unwrap();
            for id in 1..=32 {
                ws.send(Message::text(wire(id, true))).await.unwrap();
                h.until(|s| s.outcome.accepted == id as usize && s.charged == 0)
                    .await;
            }
            ws.send(Message::text(wire(33, true))).await.unwrap();
            assert!(matches!(
                ws.next().await,
                None | Some(Err(_)) | Some(Ok(Message::Close(_)))
            ));
        };
        let (_, result) = timeout(LIMIT, async {
            tokio::join!(peer, capture(root, addr, identity(), h.clone(), stop, mode))
        })
        .await
        .unwrap();
        let out = result.unwrap();
        assert_eq!(out.epoch, Some(epoch));
        assert_eq!(out.reason, Retirement::Capacity);
        assert_eq!((out.accepted, out.committed, out.suppressed), (32, 32, 0));
        assert_eq!(out.receipts.len(), 32);
        assert_eq!(out.peak_events, 1);
        assert!((1..=8192).contains(&out.peak_bytes));
        assert!(out.max_commit_lag.is_some());
    }
}
