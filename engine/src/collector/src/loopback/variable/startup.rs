use super::*;
use std::net::TcpListener;
use tokio::time::timeout;

fn unopened(root: &Path, peer: &TcpListener, out: Outcome, expected: Retirement) {
    assert_eq!(out.reason, expected);
    assert_eq!((out.early_rows, out.accepted, out.committed), (0, 0, 0));
    assert!(out.receipts.is_empty());
    assert!(!root.try_exists().unwrap());
    peer.set_nonblocking(true).unwrap();
    assert_eq!(peer.accept().unwrap_err().kind(), io::ErrorKind::WouldBlock);
}

#[tokio::test]
async fn retired_before_spawn_leaves_no_spool_or_connection() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let peer = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = Some(peer.local_addr().unwrap());
    let catalog = InstrumentCatalog::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../live/tests/support/collector-spot.json"),
    )
    .unwrap();
    for reason in [Retirement::Stopped, Retirement::StopSenderDropped] {
        let (tx, stop) = oneshot::channel();
        if reason == Retirement::Stopped {
            tx.send(()).unwrap();
        } else {
            drop(tx);
        }
        let result = run(&root, addr, Some(&catalog), Some(SYNTHETIC), stop);
        let out = timeout(Duration::from_secs(8), result)
            .await
            .unwrap()
            .unwrap();
        unopened(&root, &peer, out, reason);
    }
}

#[test]
fn stop_while_writer_queued_joins_without_initialization() {
    for reason in [Retirement::Stopped, Retirement::StopSenderDropped] {
        queued(reason);
    }
}

fn queued(reason: Retirement) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let peer = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = Some(peer.local_addr().unwrap());
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap()
        .block_on(async {
            let delay = Duration::from_secs(8);
            let (held, started) = oneshot::channel();
            let (release, wait) = std::sync::mpsc::channel();
            let blocker = tokio::task::spawn_blocking(move || {
                held.send(()).unwrap();
                wait.recv_timeout(delay).unwrap();
            });
            timeout(delay, started).await.unwrap().unwrap();
            let h = Arc::new(Handoff::new(8, 8192));
            let (tx, stop) = oneshot::channel();
            let run = capture(&root, addr, identity(), h.clone(), stop);
            tokio::pin!(run);
            assert!(futures_util::poll!(run.as_mut()).is_pending());
            if reason == Retirement::Stopped {
                tx.send(()).unwrap();
            } else {
                drop(tx);
            }
            // The producer closes immediately, but the join waits for the pool.
            assert!(futures_util::poll!(run.as_mut()).is_pending());
            assert!(h.state.lock().unwrap().closing);
            release.send(()).unwrap();
            blocker.await.unwrap();
            let out = timeout(delay, run).await.unwrap().unwrap();
            unopened(&root, &peer, out, reason);
        });
}
