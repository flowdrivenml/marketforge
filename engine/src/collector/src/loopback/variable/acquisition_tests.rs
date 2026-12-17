use super::*;
use crate::evidence::tests::{T0, WINDOW, bound};
use futures_util::{SinkExt, StreamExt};
use marketforge_websocket::Message;
use tests::{frame, subscribed, trace};
use tokio::{net::TcpListener, time::timeout};

const LIMIT: Duration = Duration::from_secs(8);

#[test]
fn execution_bound_precedes_queue_and_id_history() {
    let source = bound().0;
    let settings = source.settings().unwrap();
    let mut gate = source.gate(settings).unwrap();
    let h = Handoff::new(8, 8192);
    // Keep E and receipt inside the interval while moving T independently.
    let mut offer = |generation, execution_ms, receipt| {
        let wire = wire(101, true)
            .replace("1700000000123", &format!("{execution_ms}"))
            .replace("1700000000127", "1700000000001");
        let Packet::Data(0, batch) =
            text::<Binance, _, _, 1>(&[settings], wire.as_bytes(), receipt).unwrap()
        else {
            panic!("expected trade");
        };
        h.admit::<true>(&mut gate, &source, generation, 0, &batch)
    };
    let start = T0 / 1_000_000;
    let end = WINDOW.end / 1_000_000;
    for (generation, event, receipt) in [
        (GENERATION - 1, start, T0),
        (GENERATION, start - 1, T0),
        (GENERATION, end, T0),
        (GENERATION, 9_223_372_036_855, T0),
        (GENERATION, start, i128::from(i64::MAX) + 1),
    ] {
        assert_eq!(offer(generation, event, receipt), Err(Retirement::Binding));
    }
    {
        let s = h.state.lock().unwrap();
        assert_eq!((s.outcome.accepted, s.charged), (0, 0));
        assert!(s.queue.is_empty() && s.outcome.receipts.is_empty() && s.accepted_at.is_empty());
    }
    offer(GENERATION, start, T0).unwrap();
    assert_eq!(offer(GENERATION, end, T0), Err(Retirement::Binding));
    offer(GENERATION, start, T0 + 1).unwrap();
    let s = h.state.lock().unwrap();
    assert_eq!((s.outcome.accepted, s.outcome.suppressed), (1, 1));
    assert_eq!(s.outcome.receipts, [T0 as i64]);
    assert_eq!(s.accepted_at.len(), 1);
    assert_eq!(s.queue.len(), 1);
    assert_eq!(s.queue[0].position, 1);
    assert_eq!(s.charged, s.queue[0].bytes);
}

#[tokio::test]
async fn source_requires_loopback_and_honors_early_stop() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let source = bound();
    for peer in [
        None,
        Some("127.0.0.1:0".parse().unwrap()),
        Some("192.0.2.1:80".parse().unwrap()),
    ] {
        let (_tx, stop) = oneshot::channel();
        assert!(
            timeout(LIMIT, source.run(&root, peer, stop))
                .await
                .unwrap()
                .is_err()
        );
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let (tx, stop) = oneshot::channel();
    tx.send(()).unwrap();
    let out = timeout(
        LIMIT,
        source.run(&root, Some(listener.local_addr().unwrap()), stop),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!((out.reason, out.epoch), (Retirement::Stopped, None));
    assert!(!root.try_exists().unwrap());
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[tokio::test]
async fn confirmed_rows_drain_on_binding_and_conflict_retirement() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let source = bound();
    for (epoch, reason) in [(1, Retirement::Binding), (2, Retirement::Admission)] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let (_tx, stop) = oneshot::channel();
        let peer = async {
            let mut ws = subscribed(&listener).await;
            let mut row = trace().remove(0);
            let mut early = row.clone();
            early.event_ns = WINDOW.end as i64;
            ws.send(frame(&early)).await.unwrap();
            ws.send(Message::text(r#"{"id":1,"result":null}"#))
                .await
                .unwrap();
            // The first valid T is the inclusive lower bound. E is 9 ms later.
            ws.send(frame(&row)).await.unwrap();
            ws.send(frame(&row)).await.unwrap();
            if epoch == 1 {
                row.event_ns = WINDOW.end as i64;
            } else {
                row.sell = !row.sell;
            }
            ws.send(frame(&row)).await.unwrap();
            assert!(matches!(
                ws.next().await,
                None | Some(Err(_)) | Some(Ok(Message::Close(_)))
            ));
        };
        let capture = async {
            if epoch == 1 {
                source.run(root, addr, stop).await
            } else {
                source.restart(root, addr, stop).await
            }
        };
        let (_, result) = timeout(LIMIT, async { tokio::join!(peer, capture) })
            .await
            .unwrap();
        let out = result.unwrap();
        assert_eq!((out.epoch, out.reason), (Some(epoch), reason));
        assert_eq!(
            (out.early_rows, out.accepted, out.suppressed, out.committed),
            (1, 1, 1, 1)
        );
        assert_eq!(out.receipts.len(), 1);
        let m = manifest::validate_for(
            &root.join(format!("committed/{epoch}/1")),
            epoch,
            1,
            &source.0,
        )
        .unwrap();
        assert_eq!((m.first, m.last), (1, 1));
        assert_eq!(m.first_id, "905");
    }
}

#[tokio::test]
async fn failed_final_seal_overrides_interval_retirement() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = Some(listener.local_addr().unwrap());
    let (_tx, stop) = oneshot::channel();
    let h = Arc::new(Handoff::new(8, 8192));
    h.state.lock().unwrap().manual = Some(0);
    let peer = async {
        let mut ws = subscribed(&listener).await;
        ws.send(Message::text(r#"{"id":1,"result":null}"#))
            .await
            .unwrap();
        let rows = trace();
        for row in &rows[..6] {
            ws.send(frame(row)).await.unwrap();
        }
        h.until(|s| s.outcome.accepted == 6 && s.charged == 0).await;
        std::fs::create_dir(root.join("staging/1/2/manifest.json")).unwrap();
        let mut refused = rows[6].clone();
        refused.event_ns = WINDOW.end as i64;
        ws.send(frame(&refused)).await.unwrap();
        assert!(matches!(
            ws.next().await,
            None | Some(Err(_)) | Some(Ok(Message::Close(_)))
        ));
    };
    let run = capture(root, addr, bound().0, h.clone(), stop, Start::Fresh);
    let (_, result) = timeout(LIMIT, async { tokio::join!(peer, run) })
        .await
        .unwrap();
    let out = result.unwrap();
    assert!(matches!(out.reason, Retirement::Sink(_)));
    assert_eq!((out.accepted, out.committed, out.receipts.len()), (6, 5, 6));
    assert!(!root.join("committed/1/2").try_exists().unwrap());
}
