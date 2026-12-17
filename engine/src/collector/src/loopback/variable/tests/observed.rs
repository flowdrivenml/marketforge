use super::*;
use crate::evidence::tests::{bound, controls};
use oracle::ComparisonError;

const LIMIT: Duration = Duration::from_secs(8);

fn ack() -> Message {
    Message::text(r#"{"id":1,"result":null}"#)
}

fn compare(report: &Capture) -> Result<usize, ComparisonError> {
    let source = bound();
    assert_eq!(report.source(), &source);
    assert_eq!(report.generation(), GENERATION);
    oracle::verify_run(report.root(), &source, &report.outcome, report.messages())
}

#[tokio::test]
async fn no_reservation_on_pre_stop_or_incompatible_restart() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = Some(listener.local_addr().unwrap());
    let source = bound();
    for (peer, limit) in [
        (None, 0),
        (Some("127.0.0.1:0".parse().unwrap()), 0),
        (Some("192.0.2.1:80".parse().unwrap()), 0),
        (addr, usize::MAX),
    ] {
        let (_tx, stop) = oneshot::channel();
        assert!(
            timeout(LIMIT, source.run_observed(&root, peer, stop, limit))
                .await
                .unwrap()
                .is_err()
        );
    }
    for dropped in [false, true] {
        let (tx, stop) = oneshot::channel();
        let reason = if dropped {
            drop(tx);
            Retirement::StopSenderDropped
        } else {
            tx.send(()).unwrap();
            Retirement::Stopped
        };
        let report = timeout(LIMIT, source.run_observed(&root, addr, stop, 0))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(report.writer, WriterStatus::NotStarted);
        assert!(!report.started && !report.confirmed);
        assert_eq!(report.outcome.reason, reason);
        assert_eq!(report.acquisition, Some(reason));
        assert_eq!(compare(&report), Err(ComparisonError::NoReservation));
        assert!(!root.try_exists().unwrap());
    }
    spool::Spool::open(&root, Start::Fresh, &source.0.binding().unwrap()).unwrap();
    for other in controls() {
        let (_tx, stop) = oneshot::channel();
        let report = timeout(LIMIT, other.restart_observed(&root, addr, stop, 32))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(report.source(), &other);
        assert!(!report.started && !report.confirmed);
        assert_eq!(report.writer, WriterStatus::Failed);
        assert_eq!(report.acquisition, None);
        assert_eq!(report.outcome.epoch, None);
        assert!(matches!(report.outcome.reason, Retirement::Sink(_)));
        assert_eq!(spool::last_epoch(&root).unwrap(), 1);
    }
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[tokio::test]
async fn quiet_confirmation_is_connection_local_and_survives_stop_and_close() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let source = bound();
    for (epoch, confirmed, close) in [
        (1, false, false),
        (2, true, false),
        (3, false, true),
        (4, true, true),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let (tx, stop) = oneshot::channel();
        let peer = async {
            let mut ws = subscribed(&listener).await;
            if confirmed {
                ws.send(ack()).await.unwrap();
            }
            // Ping is ordered after any reply and proves the reader made progress.
            ws.send(Message::Ping(vec![7].into())).await.unwrap();
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::Pong(vec![7].into())
            );
            if close {
                ws.send(Message::Close(None)).await.unwrap();
            } else {
                tx.send(()).unwrap();
            }
            let _ = ws.next().await;
        };
        let run = async {
            if epoch == 1 {
                source.run_observed(root, addr, stop, 0).await
            } else {
                source.restart_observed(root, addr, stop, 0).await
            }
        };
        let (_, result) = timeout(LIMIT, async { tokio::join!(peer, run) })
            .await
            .unwrap();
        let report = result.unwrap();
        let out = &report.outcome;
        assert!(report.started);
        assert_eq!(report.confirmed, confirmed);
        assert_eq!(out.epoch, Some(epoch));
        assert_eq!(report.writer, WriterStatus::Finished);
        assert_eq!(report.acquisition.as_ref(), Some(&out.reason));
        match (close, confirmed) {
            (false, _) => assert_eq!(out.reason, Retirement::Stopped),
            (true, true) => assert_eq!(out.reason, Retirement::Closed),
            (true, false) => assert!(matches!(out.reason, Retirement::Protocol(_))),
        }
        assert_eq!(
            (
                out.early_rows,
                report.delivered,
                out.accepted,
                out.committed
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(
            (out.peak_events, out.peak_bytes, out.max_commit_lag),
            (0, 0, None)
        );
        assert!(out.receipts.is_empty());
        assert_eq!((report.messages().len(), report.first_missing()), (0, None));
        assert_eq!(compare(&report), Ok(0));
    }
}

#[tokio::test]
async fn refusal_after_duplicate_keeps_only_the_accepted_input() {
    for reason in [Retirement::Admission, Retirement::Capacity] {
        let temp = tempfile::tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let (_tx, stop) = oneshot::channel();
        let source = bound();
        let rows = trace();
        let h = Arc::new(Handoff::new(2, 8192));
        h.state.lock().unwrap().hold = true;
        let peer = async {
            let mut ws = subscribed(&listener).await;
            ws.send(ack()).await.unwrap();
            ws.send(frame(&rows[0])).await.unwrap();
            h.until(|s| s.flight).await;
            ws.send(frame(&rows[0])).await.unwrap();
            if reason == Retirement::Capacity {
                ws.send(frame(&rows[1])).await.unwrap();
                h.until(|s| s.flight && s.queue.len() == 1).await;
                ws.send(frame(&rows[2])).await.unwrap();
            } else {
                let mut other = rows[0].clone();
                other.sell = !other.sell;
                ws.send(frame(&other)).await.unwrap();
            }
            let _ = ws.next().await;
        };
        let run = source.observe(temp.path(), addr, stop, 1024, Start::Fresh, h.clone());
        let (_, result) = timeout(LIMIT, async { tokio::join!(peer, run) })
            .await
            .unwrap();
        let report = result.unwrap();
        let n = if reason == Retirement::Capacity { 2 } else { 1 };
        assert!(report.started && report.confirmed);
        assert_eq!(report.writer, WriterStatus::Finished);
        assert_eq!(report.outcome.reason, reason);
        assert_eq!(report.acquisition, Some(reason));
        assert_eq!((report.delivered, report.outcome.suppressed), (n + 1, 1));
        assert_eq!(
            (
                report.outcome.accepted,
                report.outcome.receipts.len(),
                report.messages().len()
            ),
            (n, n, n)
        );
        assert_eq!(report.first_missing(), None);
        assert_eq!(report.outcome.peak_events, n);
        assert_eq!(compare(&report), Ok(n));
    }
}

#[tokio::test]
async fn idle_writer_failure_has_no_independent_source_reason() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = Some(listener.local_addr().unwrap());
    let (_tx, stop) = oneshot::channel();
    let source = bound();
    let h = handoff();
    h.state.lock().unwrap().manual = Some(0);
    let peer = async {
        let mut ws = subscribed(&listener).await;
        ws.send(ack()).await.unwrap();
        ws.send(frame(&trace()[0])).await.unwrap();
        h.until(|s| s.outcome.accepted == 1 && s.charged == 0).await;
        fs::create_dir(root.join("staging/1/1/manifest.json")).unwrap();
        h.state.lock().unwrap().manual = Some(AGE);
        h.wake.notify_one();
        let _ = ws.next().await;
    };
    let run = source.observe(root, addr, stop, 0, Start::Fresh, h.clone());
    let (_, result) = timeout(LIMIT, async { tokio::join!(peer, run) })
        .await
        .unwrap();
    let report = result.unwrap();
    assert!(report.started && report.confirmed);
    assert_eq!(report.writer, WriterStatus::Failed);
    assert_eq!(report.acquisition, None);
    assert!(matches!(report.outcome.reason, Retirement::Sink(_)));
    assert_eq!(
        (
            report.delivered,
            report.outcome.accepted,
            report.outcome.committed
        ),
        (1, 1, 0)
    );
    assert_eq!(report.first_missing(), Some(1));
    assert_eq!(report.outcome.max_commit_lag, None);
    assert_eq!(compare(&report), Ok(0));
}
