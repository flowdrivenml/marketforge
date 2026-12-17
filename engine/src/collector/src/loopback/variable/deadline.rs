//! Exercise the real session with the acquisition clock controlled independently
//! from the writer's rotation clock and the outer test watchdog.
use super::*;
use crate::evidence::tests::bound;
use futures_util::{SinkExt, StreamExt};
use marketforge_websocket::Message;
use tests::{frame, subscribed, trace};
use tokio::{net::TcpListener, time::timeout};

const WATCHDOG: Duration = Duration::from_secs(30);
const BOUNDS: AcquisitionLimits = AcquisitionLimits {
    duration: Duration::from_secs(4),
    messages: 16,
    bytes: 4096,
};

fn ack() -> Message {
    Message::text(r#"{"id":1,"result":null}"#)
}

async fn expire() {
    tokio::time::pause();
    tokio::time::advance(BOUNDS.duration).await;
    tokio::time::resume();
}

#[tokio::test]
async fn preflight_and_pre_stop_leave_no_spool_or_connection() {
    let source = bound();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = Some(listener.local_addr().unwrap());
    for (peer, limits) in [
        (None, BOUNDS),
        (Some("127.0.0.1:0".parse().unwrap()), BOUNDS),
        (Some("192.0.2.1:80".parse().unwrap()), BOUNDS),
        (
            addr,
            AcquisitionLimits {
                messages: 0,
                ..BOUNDS
            },
        ),
        (addr, AcquisitionLimits { bytes: 0, ..BOUNDS }),
        (
            addr,
            AcquisitionLimits {
                duration: Duration::ZERO,
                ..BOUNDS
            },
        ),
        (
            addr,
            AcquisitionLimits {
                duration: Duration::MAX,
                ..BOUNDS
            },
        ),
    ] {
        let (_tx, stop) = oneshot::channel();
        assert!(
            timeout(WATCHDOG, source.run_limited(&root, peer, stop, 0, limits))
                .await
                .unwrap()
                .is_err()
        );
    }
    for reason in [Retirement::Stopped, Retirement::StopSenderDropped] {
        let (tx, stop) = oneshot::channel();
        if reason == Retirement::Stopped {
            tx.send(()).unwrap();
        } else {
            drop(tx);
        }
        let report = timeout(WATCHDOG, source.run_limited(&root, addr, stop, 0, BOUNDS))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(report.writer, WriterStatus::NotStarted);
        assert_eq!(report.outcome.epoch, None);
        assert_eq!(report.acquisition, Some(reason.clone()));
        assert_eq!(report.outcome.reason, reason);
        assert_eq!(report.usage, Usage::default());
    }
    assert!(!root.try_exists().unwrap());
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[tokio::test]
async fn expiry_interrupts_pending_upgrade() {
    let source = bound();
    let temp = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = Some(listener.local_addr().unwrap());
    let (_tx, stop) = oneshot::channel();
    let peer = async {
        let (socket, _) = listener.accept().await.unwrap();
        let mut byte = [0];
        assert_eq!(socket.peek(&mut byte).await.unwrap(), 1);
        assert_eq!(byte, [b'G']);
        expire().await;
        socket
    };
    let run = source.run_limited(temp.path(), addr, stop, 0, BOUNDS);
    let (_socket, result) = timeout(WATCHDOG, async { tokio::join!(peer, run) })
        .await
        .unwrap();
    let report = result.unwrap();
    assert!(report.started && !report.confirmed);
    assert_eq!(report.writer, WriterStatus::Finished);
    assert_eq!(report.usage, Usage::default());
    assert_eq!(report.outcome.epoch, Some(1));
    assert_eq!(report.outcome.reason, Retirement::Limit(Limit::Deadline));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Pending,
    Confirmed,
    Duplicates,
    StopTie,
}

#[tokio::test]
async fn deadline_interrupts_subscription_and_quiet_or_busy_reads() {
    use Phase::*;
    let source = bound();
    let temp = tempfile::tempdir().unwrap();
    // Repeat the exact trades under a new allowance in the next epoch.
    for (epoch, phase) in (1_u64..).zip([Pending, Confirmed, Duplicates, Duplicates, StopTie]) {
        let limits = AcquisitionLimits {
            messages: 16 + epoch as usize,
            ..BOUNDS
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let (tx, stop) = oneshot::channel();
        let run = async {
            if epoch == 1 {
                source.run_limited(temp.path(), addr, stop, 0, limits).await
            } else {
                source
                    .restart_limited(temp.path(), addr, stop, 0, limits)
                    .await
            }
        };
        let confirmed = phase != Pending;
        let mut script = Vec::new();
        if confirmed {
            script.push(ack());
        }
        if phase == Duplicates {
            script.extend(vec![frame(&trace()[0]); 3]);
        }
        script.push(Message::Ping(vec![7].into()));
        let peer = async {
            let mut socket = subscribed(&listener).await;
            for msg in &script {
                socket.send(msg.clone()).await.unwrap();
            }
            // The automatic reply follows all earlier input on the connection.
            assert_eq!(
                socket.next().await.unwrap().unwrap(),
                Message::Pong(vec![7].into())
            );
            socket
        };
        let report = timeout(WATCHDOG, async {
            tokio::pin!(run);
            let mut socket = tokio::select! {
                biased;
                socket = peer => socket,
                _ = &mut run => panic!("retired before the peer barrier"),
            };
            // Park the acquisition until both stop and expiry are ready.
            expire().await;
            if phase == StopTie {
                tx.send(()).unwrap();
            }
            let report = run.await.unwrap();
            assert!(matches!(
                socket.next().await,
                None | Some(Err(_)) | Some(Ok(Message::Close(_)))
            ));
            report
        })
        .await
        .unwrap();
        let reason = if phase == StopTie {
            Retirement::Stopped
        } else {
            Retirement::Limit(Limit::Deadline)
        };
        assert_eq!(report.limits, Some(limits));
        assert_eq!(
            report.usage,
            Usage {
                messages: script.len(),
                bytes: script.iter().map(Message::len).sum(),
                refused_bytes: None,
            }
        );
        assert!(report.started);
        assert_eq!(report.confirmed, confirmed);
        assert_eq!(report.acquisition, Some(reason.clone()));
        assert_eq!(report.writer, WriterStatus::Finished);
        assert_eq!(report.first_missing(), (phase == Duplicates).then_some(1));
        let out = report.outcome;
        assert_eq!(out.epoch, Some(epoch));
        assert_eq!(out.reason, reason);
        let n = usize::from(phase == Duplicates);
        assert_eq!(
            (out.accepted, out.suppressed, report.delivered),
            (n, 2 * n, 3 * n)
        );
        assert_eq!(out.receipts.len(), n);
        assert_eq!(out.committed, n as u64);
    }
}

#[tokio::test]
async fn deadline_during_drain_does_not_replace_the_acquisition_outcome() {
    for (reason, fail) in [
        (Retirement::Limit(Limit::Deadline), false),
        (Retirement::Limit(Limit::Deadline), true),
        (Retirement::Closed, false),
        (Retirement::Admission, false),
    ] {
        timeout(WATCHDOG, held_publication(reason, fail))
            .await
            .unwrap();
    }
}

async fn held_publication(reason: Retirement, fail: bool) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let source = bound();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = Some(listener.local_addr().unwrap());
    let (_tx, stop) = oneshot::channel();
    let h = handoff();
    h.state.lock().unwrap().manual = Some(0);
    let run = source.observe_limited(root, addr, stop, 512, (Start::Fresh, h.clone()), BOUNDS);
    let peer = async {
        let mut socket = subscribed(&listener).await;
        let mut row = trace().remove(0);
        socket.send(ack()).await.unwrap();
        socket.send(frame(&row)).await.unwrap();
        h.until(|s| s.outcome.accepted == 1 && s.charged == 0).await;
        // Publication requires this lease even after producer shutdown.
        let inventory = spool::inventory_lock(root).unwrap();
        match reason {
            Retirement::Closed => socket.send(Message::Close(None)).await.unwrap(),
            Retirement::Admission => {
                row.sell = !row.sell;
                socket.send(frame(&row)).await.unwrap();
            }
            _ => expire().await,
        }
        h.until(|s| s.closing).await;
        if fail {
            // The writer must refuse this invalid inventory on final seal.
            inventory.0.set_len(1).unwrap();
        }
        if reason == Retirement::Closed || reason == Retirement::Admission {
            expire().await;
        }
        (socket, inventory)
    };
    tokio::pin!(run);
    let (_socket, inventory) = tokio::select! {
        blocked = peer => blocked,
        _ = &mut run => panic!("writer returned before publication was released"),
    };
    assert!(futures_util::poll!(run.as_mut()).is_pending());
    assert!(!root.join("committed/1/1").exists());
    drop(inventory);
    let report = run.await.unwrap();
    assert_eq!(report.acquisition, Some(reason.clone()));
    let out = report.outcome;
    assert_eq!(
        (out.accepted, out.receipts.len(), report.delivered),
        (1, 1, 1)
    );
    assert_eq!(
        report.usage.messages,
        if reason == Retirement::Admission {
            3
        } else {
            2
        }
    );
    if fail {
        assert_eq!(report.writer, WriterStatus::Failed);
        assert!(matches!(out.reason, Retirement::Sink(_)));
        assert_eq!((out.committed, out.max_commit_lag), (0, None));
        assert!(!root.join("committed/1/1").exists());
    } else {
        assert_eq!(report.writer, WriterStatus::Finished);
        assert_eq!(out.reason, reason);
        assert_eq!(out.committed, 1);
        assert!(out.max_commit_lag.is_some());
        assert!(root.join("committed/1/1/manifest.json").is_file());
    }
    spool::existing_lock(&root.join("writer.lock"))
        .unwrap()
        .try_lock()
        .unwrap();
}

#[tokio::test]
async fn reply_cutoff_and_malformed_last_input_preserve_distinct_causes() {
    let source = bound();
    let reply = ack();
    for (message, bytes, charged, confirmed) in [
        (reply.clone(), reply.len() - 1, false, false),
        (reply.clone(), reply.len(), true, true),
        (Message::text("é"), 2, true, false),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let (_tx, stop) = oneshot::channel();
        let peer = async {
            let mut socket = subscribed(&listener).await;
            socket.send(message).await.unwrap();
            socket
        };
        let limits = AcquisitionLimits { bytes, ..BOUNDS };
        let run = source.run_limited(temp.path(), addr, stop, 0, limits);
        let (_socket, result) = timeout(WATCHDOG, async { tokio::join!(peer, run) })
            .await
            .unwrap();
        let report = result.unwrap();
        assert_eq!(report.confirmed, confirmed);
        assert_eq!(
            report.usage,
            Usage {
                messages: usize::from(charged),
                bytes: if charged { bytes } else { 0 },
                refused_bytes: (!charged).then_some(reply.len()),
            }
        );
        assert_eq!(
            (
                report.delivered,
                report.outcome.accepted,
                report.outcome.committed
            ),
            (0, 0, 0)
        );
        assert_eq!(report.acquisition.as_ref(), Some(&report.outcome.reason));
        if charged && !confirmed {
            assert!(matches!(report.outcome.reason, Retirement::Protocol(_)));
        } else {
            assert_eq!(report.outcome.reason, Retirement::Limit(Limit::Bytes));
        }
    }
}
