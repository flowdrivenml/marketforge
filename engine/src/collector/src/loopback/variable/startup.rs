use super::*;
use crate::evidence::tests::bound;
use std::net::TcpListener;
use tokio::time::timeout;

fn unopened(root: &Path, peer: &TcpListener, out: Outcome, expected: Retirement, mode: Start) {
    assert_eq!(out.epoch, None);
    assert_eq!(out.reason, expected);
    assert_eq!((out.early_rows, out.accepted, out.committed), (0, 0, 0));
    assert!(out.receipts.is_empty());
    assert_eq!(root.try_exists().unwrap(), matches!(mode, Start::Restart));
    if matches!(mode, Start::Restart) {
        assert_eq!(spool::last_epoch(root).unwrap(), 1);
        assert!(root.join("staging/1").is_dir());
        spool::existing_lock(&root.join("writer.lock"))
            .unwrap()
            .try_lock()
            .unwrap();
    }
    peer.set_nonblocking(true).unwrap();
    assert_eq!(peer.accept().unwrap_err().kind(), io::ErrorKind::WouldBlock);
}

#[tokio::test]
async fn retired_before_spawn_leaves_no_spool_or_connection() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let peer = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = Some(peer.local_addr().unwrap());
    let catalog = tests::catalog("collector-spot.json");
    for mode in [Start::Fresh, Start::Restart] {
        if matches!(mode, Start::Restart) {
            initialize(&root);
        }
        for reason in [Retirement::Stopped, Retirement::StopSenderDropped] {
            let (tx, stop) = oneshot::channel();
            retire(tx, &reason);
            let result = async {
                match mode {
                    Start::Fresh => run(&root, addr, Some(&catalog), Some(SYNTHETIC), stop).await,
                    Start::Restart => {
                        restart(&root, addr, Some(&catalog), Some(SYNTHETIC), stop).await
                    }
                }
            };
            let out = timeout(Duration::from_secs(8), result)
                .await
                .unwrap()
                .unwrap();
            unopened(&root, &peer, out, reason, mode);
        }
    }
}

#[test]
fn stop_while_writer_queued_joins_without_initialization() {
    for reason in [Retirement::Stopped, Retirement::StopSenderDropped] {
        for observed in [false, true] {
            queued(reason.clone(), Start::Fresh, observed);
            queued(reason.clone(), Start::Restart, observed);
        }
    }
}

fn initialize(root: &Path) {
    spool::Spool::open(root, Start::Fresh, &identity().binding().unwrap()).unwrap();
}

fn retire(tx: oneshot::Sender<()>, reason: &Retirement) {
    if *reason == Retirement::Stopped {
        tx.send(()).unwrap();
    } else {
        drop(tx);
    }
}

async fn startup(
    root: &Path,
    addr: Option<SocketAddr>,
    h: Arc<Handoff>,
    stop: oneshot::Receiver<()>,
    mode: Start,
    observed: bool,
) -> io::Result<Outcome> {
    if !observed {
        return capture(root, addr, identity(), h, stop, mode).await;
    }
    let report = bound().observe(root, addr, stop, 32, mode, h).await?;
    assert!(!report.started && !report.confirmed);
    assert_eq!(report.acquisition.as_ref(), Some(&report.outcome.reason));
    assert_eq!((report.delivered, report.messages().len()), (0, 0));
    assert_eq!(
        report.writer,
        if report.outcome.epoch.is_some() {
            WriterStatus::Finished
        } else {
            WriterStatus::NotStarted
        }
    );
    Ok(report.outcome)
}

fn initialize_for(root: &Path, observed: bool) {
    if observed {
        spool::Spool::open(root, Start::Fresh, &bound().0.binding().unwrap()).unwrap();
    } else {
        initialize(root);
    }
}

fn queued(reason: Retirement, mode: Start, observed: bool) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let peer = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = Some(peer.local_addr().unwrap());
    if matches!(mode, Start::Restart) {
        initialize_for(&root, observed);
    }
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
            let run = startup(&root, addr, h.clone(), stop, mode, observed);
            tokio::pin!(run);
            assert!(futures_util::poll!(run.as_mut()).is_pending());
            retire(tx, &reason);
            // The producer closes immediately, but the join waits for the pool.
            assert!(futures_util::poll!(run.as_mut()).is_pending());
            assert!(h.state.lock().unwrap().closing);
            release.send(()).unwrap();
            blocker.await.unwrap();
            let out = timeout(delay, run).await.unwrap().unwrap();
            unopened(&root, &peer, out, reason, mode);
        });
}

#[tokio::test]
async fn cancelled_after_reservation_joins_without_connecting_or_reusing_epoch() {
    for observed in [false, true] {
        after_reservation(observed).await;
    }
}

async fn after_reservation(observed: bool) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    initialize_for(root, observed);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = Some(listener.local_addr().unwrap());
    for (epoch, reason) in [(2, Retirement::Stopped), (3, Retirement::StopSenderDropped)] {
        let h = Arc::new(Handoff::new(8, 8192));
        let (tx, stop) = oneshot::channel();
        let run = startup(root, addr, h.clone(), stop, Start::Restart, observed);
        tokio::pin!(run);
        // Block reservation through the first poll. Then keep readiness
        // unpolled until both the reservation and stop are observable.
        let inventory = spool::inventory_lock(root).unwrap();
        assert!(futures_util::poll!(run.as_mut()).is_pending());
        drop(inventory);
        let delay = Duration::from_secs(8);
        timeout(delay, h.until(|s| s.outcome.epoch.is_some()))
            .await
            .unwrap();
        retire(tx, &reason);
        let out = timeout(delay, run).await.unwrap().unwrap();
        assert_eq!(out.reason, reason);
        assert_eq!(out.epoch, Some(epoch));
        assert_eq!((out.accepted, out.committed), (0, 0));
        assert_eq!(spool::last_epoch(root).unwrap(), epoch);
        spool::existing_lock(&root.join("writer.lock"))
            .unwrap()
            .try_lock()
            .unwrap();
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }
}
