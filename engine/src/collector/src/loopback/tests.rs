use super::*;
use futures_util::{SinkExt, StreamExt};
use marketforge_websocket::Message;
use tokio::{net::TcpListener, time::timeout};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Trace,
    Events,
    Bytes,
    Conflict,
    Fail,
}

impl Handoff {
    pub(super) async fn until(&self, ready: impl Fn(&State) -> bool) {
        while !ready(&self.state.lock().unwrap()) {
            self.changed.notified().await;
        }
    }
}

async fn exercise(case: Case) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let held = matches!(case, Case::Events | Case::Bytes);
    let h = Arc::new(Handoff::new(
        if case == Case::Events { 2 } else { 7 },
        if case == Case::Bytes {
            2 * (size_of::<Pending>() + 64)
        } else {
            8192
        },
    ));
    {
        let mut s = h.state.lock().unwrap();
        s.manual = Some(0);
        s.hold = held;
    }
    let peer = async {
        let mut ws = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        let subscribe = ws.next().await.unwrap().unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&subscribe.into_data()).unwrap(),
            serde_json::json!({"method":"SUBSCRIBE","params":["btcusdt@trade"],"id":1})
        );
        ws.send(Message::text(wire(TRACE[0], false))).await.unwrap();
        ws.send(Message::text(r#"{"id":1,"result":null}"#))
            .await
            .unwrap();
        ws.send(Message::text(wire(TRACE[0], true))).await.unwrap();
        if held {
            h.until(|s| s.flight).await;
            ws.send(Message::Ping(b"alive".as_slice().into()))
                .await
                .unwrap();
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::Pong(b"alive".as_slice().into())
            );
            ws.send(Message::text(wire(TRACE[1], false))).await.unwrap();
            h.until(|s| s.flight && s.queue.len() == 1).await;
            ws.send(Message::text(wire(TRACE[2], true))).await.unwrap();
        } else if case == Case::Conflict {
            ws.send(Message::text(wire(TRACE[0], false))).await.unwrap();
        } else {
            ws.send(Message::text(wire(TRACE[0], true))).await.unwrap();
            for (i, &id) in TRACE.iter().enumerate().take(6).skip(1) {
                ws.send(Message::text(wire(id, i.is_multiple_of(2))))
                    .await
                    .unwrap();
            }
            h.until(|s| s.outcome.accepted == 6 && s.charged == 0).await;
            assert_eq!(h.state.lock().unwrap().outcome.committed, 5);
            if case == Case::Fail {
                std::fs::create_dir(root.join("staging/1/2/manifest.json")).unwrap();
            }
            h.state.lock().unwrap().manual = Some(AGE);
            h.wake.notify_one();
            if case == Case::Trace {
                h.until(|s| s.outcome.committed == 6).await;
                ws.send(Message::text(wire(TRACE[6], true))).await.unwrap();
                ws.close(None).await.unwrap();
                return;
            }
        }
        // A refusal or idle sink failure must retire the actual socket.
        assert!(matches!(
            ws.next().await,
            None | Some(Err(_)) | Some(Ok(Message::Close(_)))
        ));
    };
    let (_, result) = timeout(Duration::from_secs(8), async {
        tokio::join!(peer, run_with(root, Some(addr), h.clone()))
    })
    .await
    .unwrap();
    let out = result.unwrap();
    assert_eq!(out.early_rows, 1);
    assert_eq!(out.receipts.len(), out.accepted);
    assert!(out.max_commit_lag.is_some());
    assert!(out.peak_events <= h.limits.events && out.peak_bytes <= h.limits.bytes);
    assert!(discover(root).is_err());
    let prefix = &out.receipts[..out.committed as usize];
    let rows = oracle::verify(root, prefix);
    eprintln!("{case:?} {out:?} lab_rows={rows}");
    match case {
        Case::Events | Case::Bytes => {
            assert_eq!(out.reason, Retirement::Capacity);
            assert_eq!((out.accepted, out.committed, out.peak_events), (2, 2, 2));
        }
        Case::Conflict => {
            assert_eq!(out.reason, Retirement::Admission);
            assert_eq!((out.accepted, out.committed), (1, 1));
        }
        Case::Fail => {
            assert!(matches!(out.reason, Retirement::Sink(_)));
            assert_eq!((out.accepted, out.committed), (6, 5));
            assert!(!root.join("committed/1/2").exists());
            assert!(pin_trace(root, &out.receipts).is_err());
        }
        Case::Trace => {
            assert_eq!(out.reason, Retirement::Closed);
            assert_eq!((out.accepted, out.committed, out.suppressed), (7, 7, 1));
            let mut wrong = out.receipts.clone();
            wrong[0] += 1;
            assert!(pin_trace(root, &wrong).is_err());
            oracle::corrupt(root, prefix);
        }
    }
}

#[tokio::test]
async fn complete_trace() {
    exercise(Case::Trace).await;
}
#[tokio::test]
async fn saturation() {
    exercise(Case::Events).await;
    exercise(Case::Bytes).await;
}
#[tokio::test]
async fn conflict() {
    exercise(Case::Conflict).await;
}
#[tokio::test]
async fn failed_idle_seal() {
    exercise(Case::Fail).await;
}
#[tokio::test]
async fn reject_before_connect() {
    let root = tempfile::tempdir().unwrap();
    for peer in [
        None,
        Some("192.0.2.1:1234".parse().unwrap()),
        Some("[::]:1234".parse().unwrap()),
    ] {
        assert!(run(root.path(), peer).await.is_err());
    }
    assert!(std::fs::read_dir(root.path()).unwrap().next().is_none());
    fixture(root.path()).unwrap();
    assert!(pin_trace(root.path(), &[1; 5]).is_err());
}

#[test]
fn refusal_does_not_consume_proof() {
    let src = binding();
    let settings = src.settings().unwrap();
    let mut gate = src.gate(settings).unwrap();
    let h = Handoff::new(1, 8192);
    let mut offer = |generation, index, revision, id| {
        let mut terms = src.clone();
        terms.revision = revision;
        let raw = wire(id, id == TRACE[0]);
        let Packet::Data(0, batch) =
            text::<Binance, _, _, 1>(&[terms.settings().unwrap()], raw.as_bytes(), RECEIPT)
                .unwrap()
        else {
            panic!()
        };
        h.admit::<false>(&mut gate, &src, generation, index, &batch)
    };
    for (generation, index, revision) in [(6, 0, 7), (8, 0, 7), (7, 1, 7), (7, 0, 8)] {
        assert_eq!(
            offer(generation, index, revision, TRACE[0]),
            Err(Retirement::Binding)
        );
    }
    offer(7, 0, 7, TRACE[0]).unwrap();
    assert_eq!(offer(7, 0, 7, TRACE[1]), Err(Retirement::Capacity));
    {
        let mut s = h.state.lock().unwrap();
        assert_eq!((s.queue.len(), s.outcome.accepted), (1, 1));
        let done = s.queue.pop_front().unwrap();
        s.charged -= done.bytes;
    }
    offer(7, 0, 7, TRACE[1]).unwrap();
    assert_eq!(h.state.lock().unwrap().outcome.accepted, 2);
}

#[test]
fn unexpected_trace_never_becomes_an_unreplayable_commit() {
    let src = binding();
    let settings = src.settings().unwrap();
    let mut gate = src.gate(settings).unwrap();
    let h = Handoff::new(7, 8192);
    let valid = wire(TRACE[0], true);
    for raw in [
        wire(99, true),
        wire(TRACE[1], false),
        wire(TRACE[0], false),
        valid.replace("12345.6700", "12345.6800"),
        valid.replace("0123", "0124"),
        valid.replace("0001\"", "0002\""),
        valid.clone(),
    ] {
        let Packet::Data(0, batch) =
            text::<Binance, _, _, 1>(&[settings], raw.as_bytes(), RECEIPT).unwrap()
        else {
            panic!()
        };
        let result = h.admit::<false>(&mut gate, &src, 7, 0, &batch);
        if raw == valid {
            result.unwrap();
        } else {
            assert_eq!(result, Err(Retirement::Binding), "{raw}");
            assert_eq!(h.state.lock().unwrap().outcome.accepted, 0);
        }
    }
    assert_eq!(h.state.lock().unwrap().outcome.receipts, [RECEIPT as i64]);
}

// Keep the sole blocking worker occupied until run_with has been dropped.
// A detached queued initializer must not create even an empty reservation.
#[test]
fn abandoned_before_writer_start_leaves_no_spool() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    runtime.block_on(async {
        let delay = Duration::from_secs(8);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (held, started) = tokio::sync::oneshot::channel();
        let (release, wait) = std::sync::mpsc::channel();
        let blocker = tokio::task::spawn_blocking(move || {
            held.send(()).unwrap();
            wait.recv_timeout(delay).unwrap();
        });
        timeout(delay, started).await.unwrap().unwrap();
        let h = Arc::new(Handoff::new(7, 8192));
        // Poll once, then drop the pending acquisition while its worker is queued.
        tokio::select! {
            biased;
            result = run_with(&root, Some(addr), h.clone()) => panic!("unexpected start: {result:?}"),
            () = std::future::ready(()) => {}
        }
        assert!(h.state.lock().unwrap().closing);
        assert_eq!(Arc::strong_count(&h), 2, "worker was not queued");
        release.send(()).unwrap();
        timeout(delay, async {
            blocker.await.unwrap();
            tokio::task::spawn_blocking(|| ()).await.unwrap();
        }).await.unwrap();
        assert_eq!(Arc::strong_count(&h), 1);
        assert!(!root.try_exists().unwrap());
    });
}
