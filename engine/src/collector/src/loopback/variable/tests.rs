use super::*;
use futures_util::{SinkExt, StreamExt};
use marketforge_websocket::Message;
use std::fs;
use tokio::{net::TcpListener, time::timeout};

mod epochs;
mod limits;
mod observed;
mod sources;

pub(super) fn catalog(name: &str) -> InstrumentCatalog {
    InstrumentCatalog::load(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../live/tests/support")
            .join(name),
    )
    .unwrap()
}

pub(super) fn variable_reader() -> Reader {
    Reader::new(&catalog("collector-spot.json"), SYNTHETIC).unwrap()
}

pub(super) async fn subscribed(
    listener: &TcpListener,
) -> tokio_tungstenite::WebSocketStream<tokio::net::TcpStream> {
    let mut ws = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
        .await
        .unwrap();
    let subscribe = ws.next().await.unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&subscribe.into_data()).unwrap(),
        serde_json::json!({"method":"SUBSCRIBE","params":["btcusdt@trade"],"id":1})
    );
    ws
}

// Peer-owned inputs. No inspection of collector reports or payloads.
pub(super) fn trace() -> Vec<Expected> {
    [905, 22, 44, 31, 9, u64::MAX, 19, 88, 112, 3]
        .into_iter()
        .enumerate()
        .map(|(i, id)| Expected {
            id,
            sell: matches!(i, 1 | 2 | 5 | 6 | 8),
            event_ns: 1_700_000_000_000_000_000 + (i / 2) as i64 * 1_000_000,
            price: Decimal::new(9_000_011 + i as i64, 2),
            quantity: if i == 3 {
                Decimal::new(1, 28)
            } else {
                Decimal::new(105 + i as i64, 3)
            },
        })
        .collect()
}

pub(super) fn frame(e: &Expected) -> Message {
    let t = e.event_ns / 1_000_000;
    Message::text(
        serde_json::json!({"e":"trade","s":"BTCUSDT","E":t+9,"T":t,"t":e.id,
        "m":e.sell,"p":e.price.to_string(),"q":e.quantity.to_string()})
        .to_string(),
    )
}

#[tokio::test]
async fn reject_foreign_authority_before_any_effect() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("unopened");
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let peer = Some(listener.local_addr().unwrap());
    let good = catalog("collector-spot.json");
    let wrong = catalog("collector-wrong-units.json");
    let missing = catalog("collector-no-spot.json");
    let valid = Some(SYNTHETIC);
    for (addr, cat, decl) in [
        (None, Some(&good), valid),
        (Some("192.0.2.1:80".parse().unwrap()), Some(&good), valid),
        (peer, None, valid),
        (peer, Some(&wrong), valid),
        (peer, Some(&missing), valid),
        (peer, Some(&good), None),
        (
            peer,
            Some(&good),
            Some(Declaration {
                instrument_id: 1,
                ..SYNTHETIC
            }),
        ),
        (
            peer,
            Some(&good),
            Some(Declaration {
                revision: 7,
                ..SYNTHETIC
            }),
        ),
        (
            peer,
            Some(&good),
            Some(Declaration {
                stream_id: "wrong",
                ..SYNTHETIC
            }),
        ),
    ] {
        let (_tx, stop) = oneshot::channel();
        assert!(
            timeout(Duration::from_secs(2), run(&root, addr, cat, decl, stop))
                .await
                .unwrap()
                .is_err()
        );
        assert!(!root.try_exists().unwrap());
    }
    assert!(
        timeout(Duration::from_millis(30), listener.accept())
            .await
            .is_err()
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Case<'a> {
    Complete,
    Uninterrupted,
    Held,
    Events,
    Bytes,
    Conflict,
    Idle,
    SenderDropped,
    Failure,
    EndOfWindow,
    Interrupt(&'a Path),
}

async fn drive(root: &Path, case: Case<'_>, start: Start) -> Outcome {
    let source = resolve(Some(&catalog("collector-spot.json")), Some(SYNTHETIC)).unwrap();
    drive_source(root, case, start, source).await
}

async fn drive_source(root: &Path, case: Case<'_>, start: Start, source: Identity) -> Outcome {
    let peer_data = trace();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let held = matches!(case, Case::Held | Case::Events | Case::Bytes);
    let h = Arc::new(Handoff::new(
        if case == Case::Events { 2 } else { 8 },
        if case == Case::Bytes {
            2 * (size_of::<Pending>() + 64)
        } else {
            8192
        },
    ));
    {
        let mut s = h.state.lock().unwrap();
        s.hold = held;
        s.manual = Some(0);
    }
    let (tx, stop) = oneshot::channel();
    let peer = async {
        let mut ws = subscribed(&listener).await;
        let mut other = peer_data[0].clone();
        other.price = Decimal::new(1, 0);
        ws.send(frame(&other)).await.unwrap();
        ws.send(Message::text(r#"{"id":1,"result":null}"#))
            .await
            .unwrap();
        ws.send(frame(&peer_data[0])).await.unwrap();
        if held {
            h.until(|s| s.flight).await;
            ws.send(Message::Ping(b"progress".as_slice().into()))
                .await
                .unwrap();
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::Pong(b"progress".as_slice().into())
            );
            ws.send(frame(&peer_data[1])).await.unwrap();
            h.until(|s| s.flight && s.queue.len() == 1).await;
            if case == Case::Held {
                tx.send(()).unwrap();
            } else {
                ws.send(frame(&peer_data[2])).await.unwrap();
            }
        } else if case == Case::Conflict {
            ws.send(frame(&other)).await.unwrap();
        } else if matches!(case, Case::Idle | Case::SenderDropped) {
            h.until(|s| s.outcome.accepted == 1 && s.charged == 0).await;
            if case == Case::Idle {
                tx.send(()).unwrap();
            } else {
                drop(tx);
            }
        } else {
            for e in &peer_data[1..6] {
                ws.send(frame(e)).await.unwrap();
            }
            h.until(|s| s.outcome.accepted == 6 && s.charged == 0).await;
            assert_eq!(h.state.lock().unwrap().outcome.committed, 5);
            if let Case::Interrupt(evidence) = case {
                let receipts = h.state.lock().unwrap().outcome.receipts.clone();
                fs::write(evidence, serde_json::to_vec(&receipts).unwrap()).unwrap();
                std::process::exit(86);
            }
            if case == Case::EndOfWindow {
                let mut excluded = peer_data[6].clone();
                excluded.event_ns = 1_700_000_000_005_000_000;
                ws.send(frame(&excluded)).await.unwrap();
            } else if case == Case::Failure {
                let epoch = h.state.lock().unwrap().outcome.epoch.unwrap();
                fs::create_dir(root.join(format!("staging/{epoch}/2/manifest.json"))).unwrap();
            } else {
                if case == Case::Complete {
                    ws.send(frame(&peer_data[0])).await.unwrap();
                }
                for e in &peer_data[6..8] {
                    ws.send(frame(e)).await.unwrap();
                }
                h.until(|s| s.outcome.accepted == 8 && s.charged == 0).await;
                if case == Case::Complete {
                    h.state.lock().unwrap().manual = Some(AGE);
                    h.wake.notify_one();
                    h.until(|s| s.outcome.committed == 8).await;
                }
                for e in &peer_data[8..] {
                    ws.send(frame(e)).await.unwrap();
                }
                h.until(|s| s.outcome.accepted == 10).await;
            }
            if case != Case::EndOfWindow {
                tx.send(()).unwrap();
            }
        }
        assert!(matches!(
            ws.next().await,
            None | Some(Err(_)) | Some(Ok(Message::Close(_)))
        ));
    };
    let (_, result) = timeout(Duration::from_secs(8), async {
        tokio::join!(
            peer,
            capture(root, Some(addr), source, h.clone(), stop, start)
        )
    })
    .await
    .unwrap();
    let out = result.unwrap();
    // Joining must release the exact writer lease before returning.
    spool::existing_lock(&root.join("writer.lock"))
        .unwrap()
        .try_lock()
        .unwrap();
    assert_eq!(out.early_rows, 1);
    assert_eq!(out.suppressed, usize::from(case == Case::Complete));
    assert_eq!(out.accepted, out.receipts.len());
    assert!(out.max_commit_lag.is_some());
    let n = out.committed as usize;
    assert_eq!(
        (out.accepted, n),
        match case {
            Case::Complete | Case::Uninterrupted => (10, 10),
            Case::Failure => (6, 5),
            Case::EndOfWindow => (6, 6),
            Case::Idle | Case::SenderDropped | Case::Conflict => (1, 1),
            _ => (2, 2),
        }
    );
    if held {
        assert_eq!(out.peak_events, 2);
    }
    assert!(out.peak_bytes <= h.limits.bytes && out.peak_events <= h.limits.events);
    match case {
        Case::Events | Case::Bytes => assert_eq!(out.reason, Retirement::Capacity),
        Case::Conflict => assert_eq!(out.reason, Retirement::Admission),
        Case::EndOfWindow => assert_eq!(out.reason, Retirement::Binding),
        Case::SenderDropped => assert_eq!(out.reason, Retirement::StopSenderDropped),
        Case::Failure => {
            assert!(matches!(out.reason, Retirement::Sink(_)));
            assert!(
                !root
                    .join(format!("committed/{}/2", out.epoch.unwrap()))
                    .exists()
            );
        }
        _ => assert_eq!(out.reason, Retirement::Stopped),
    }
    out
}

pub(super) async fn exercise(root: &Path, case: Case<'_>) -> Outcome {
    let out = drive(root, case, Start::Fresh).await;
    assert_eq!(out.epoch, Some(1));
    let peer_data = trace();
    if case == Case::Failure {
        assert!(pin_prefix(root, &peer_data[..6], &out.receipts).is_err());
    }
    let n = out.committed as usize;
    let receipts = &out.receipts[..n];
    let layout: Option<&[usize]> = match case {
        Case::Complete => Some(&[5, 3, 2]),
        Case::Uninterrupted => Some(&[5, 5]),
        _ => None,
    };
    let count = oracle::verify(root, &peer_data[..n], receipts, layout);
    eprintln!("{case:?} {out:?} lab_rows={count}");
    assert!(discover(root).is_err());
    assert!(pin_trace(root, &receipts[..1]).is_err());
    out
}

#[tokio::test]
async fn variable_prefix() {
    let temp = tempfile::tempdir().unwrap();
    let out = exercise(temp.path(), Case::Complete).await;
    oracle::corrupt(temp.path(), &trace(), &out.receipts);
}
#[tokio::test]
async fn ten_rows_without_idle_seal() {
    exercise(tempfile::tempdir().unwrap().path(), Case::Uninterrupted).await;
}

#[tokio::test]
async fn cooperative_shutdown() {
    for case in [Case::Held, Case::Idle, Case::SenderDropped, Case::Failure] {
        exercise(tempfile::tempdir().unwrap().path(), case).await;
    }
}
#[tokio::test]
async fn variable_refusal() {
    for case in [Case::Conflict, Case::Events, Case::Bytes] {
        exercise(tempfile::tempdir().unwrap().path(), case).await;
    }
}

#[test]
fn interrupted_tail_is_invisible_to_a_fresh_reader() {
    epochs::child_if_requested();
    let temp = tempfile::tempdir().unwrap();
    let root = &temp.path().join("spool");
    let receipts = epochs::interrupted_run(temp.path());
    let expected = trace();
    assert!(pin_prefix(root, &expected[..6], &receipts).is_err());
    assert_eq!(
        oracle::verify(root, &expected[..5], &receipts[..5], None),
        5
    );
}

#[test]
fn stale_input_and_evidence_limit_precede_admission() {
    let source = identity();
    let settings = source.settings().unwrap();
    let mut gate = source.gate(settings).unwrap();
    let h = Handoff::new(MAX_ROWS + 1, 32768);
    let mut offer = |generation, id| {
        let wire = wire(id, true);
        let Packet::Data(0, batch) =
            text::<Binance, _, _, 1>(&[settings], wire.as_bytes(), RECEIPT).unwrap()
        else {
            panic!()
        };
        h.admit::<true>(&mut gate, &source, generation, 0, &batch)
    };
    assert_eq!(offer(GENERATION - 1, 1), Err(Retirement::Binding));
    assert_eq!(offer(GENERATION + 1, 1), Err(Retirement::Binding));
    for id in 1..=MAX_ROWS as u64 {
        offer(GENERATION, id).unwrap();
    }
    assert_eq!(offer(GENERATION, 99), Err(Retirement::Capacity));
    let s = h.state.lock().unwrap();
    assert_eq!(
        (
            s.outcome.accepted,
            s.outcome.receipts.len(),
            s.accepted_at.len(),
            s.queue.len()
        ),
        (MAX_ROWS, MAX_ROWS, MAX_ROWS, MAX_ROWS)
    );
    assert_eq!(s.outcome.suppressed, 0);
}

async fn replay_archive(trace: archive::Trace) {
    let source = resolve(Some(&catalog("collector-spot.json")), Some(SYNTHETIC)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let h = Arc::new(Handoff::new(8, 8192));
    h.state.lock().unwrap().manual = Some(0);
    let (tx, stop) = oneshot::channel();
    let peer = async {
        let mut ws = subscribed(&listener).await;
        for (i, text) in trace.frames.into_iter().enumerate() {
            ws.send(Message::text(text)).await.unwrap();
            // The one ACK follows all early rows. Pace on writer progress so
            // archive length cannot saturate the eight-event queue.
            if i > trace.early {
                h.until(|s| s.outcome.accepted == i - trace.early && s.charged == 0)
                    .await;
            }
        }
        tx.send(()).unwrap();
        assert!(matches!(
            ws.next().await,
            None | Some(Err(_)) | Some(Ok(Message::Close(_)))
        ));
    };
    let (_, result) = timeout(Duration::from_secs(8), async {
        tokio::join!(
            peer,
            capture(root, Some(addr), source, h.clone(), stop, Start::Fresh)
        )
    })
    .await
    .unwrap();
    let out = result.unwrap();
    assert_eq!(out.reason, Retirement::Stopped);
    assert_eq!((out.early_rows, out.suppressed), (trace.early, 0));
    assert_eq!(
        (out.accepted, out.committed),
        (trace.rows.len(), trace.rows.len() as u64)
    );
    assert!(out.peak_events <= h.limits.events && out.peak_bytes <= h.limits.bytes);
    assert!(out.max_commit_lag.is_some());
    let count = oracle::verify(root, &trace.rows, &out.receipts, None);
    assert_eq!(count, out.accepted);
    eprintln!("archive {out:?} lab_rows={count}");
}

#[tokio::test]
async fn portable_archive_round_trip() {
    let fixture = tempfile::tempdir().unwrap();
    let trace = archive::portable(fixture.path());
    drop(fixture);
    replay_archive(trace).await;
}

#[tokio::test]
#[ignore = "requires existing pinned B04 files under MARKETFORGE_B04_FIXTURES"]
async fn b04_spot_archive_round_trip() {
    let root = std::env::var_os("MARKETFORGE_B04_FIXTURES").expect("existing B04 root required");
    let trace = archive::load(Path::new(&root)).expect("pinned B04 spot archive");
    replay_archive(trace).await;
}

mod bootstrap;
