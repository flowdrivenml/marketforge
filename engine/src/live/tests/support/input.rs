//! Exercise C04 checks with an independent, caller-owned policy.
use super::*;
use live_trades::{InputPolicy, run_controlled};
use marketforge_sdk::observability::{FrameMetrics, Signal};
use std::{cell::Cell, rc::Rc};
use tokio::io::AsyncWriteExt;

struct Budget {
    messages: usize,
    bytes: usize,
    charged: Vec<usize>,
    now: Rc<Cell<u8>>,
}

impl Budget {
    fn new(messages: usize, bytes: usize) -> Self {
        Self {
            messages,
            bytes,
            charged: vec![],
            now: Rc::default(),
        }
    }
}

impl InputPolicy for Budget {
    fn before_receive(&mut self) -> bool {
        self.messages > 0 && self.bytes > 0 && self.active()
    }

    fn charge(&mut self, bytes: usize) -> bool {
        assert!(self.messages > 0 && self.bytes > 0);
        if !self.active() || bytes > self.bytes {
            return false;
        }
        self.messages -= 1;
        self.bytes -= bytes;
        self.charged.push(bytes);
        true
    }

    fn active(&mut self) -> bool {
        self.now.get() < 1
    }
}

#[tokio::test]
async fn fragmented_payload_and_controls_are_charged_once_before_close() {
    timeout(LIMIT, async {
        for encoding in [Encoding::Json, SBE] {
            let (peer, config) = listener(encoding).await;
            let early = trade(A, encoding);
            let ack = confirm(A);
            let payload = ack.to_text().unwrap().as_bytes();
            let server = async {
                let mut ws = accept(peer, &[A]).await;
                ws.send(early.clone()).await.unwrap();
                // Insert controls between fragments of the same Text message.
                let mut packet = vec![
                    0x01,
                    1,
                    payload[0],
                    0x89,
                    0,
                    0x8a,
                    2,
                    1,
                    2,
                    0x80,
                    (payload.len() - 1).try_into().unwrap(),
                ];
                packet.extend_from_slice(&payload[1..]);
                packet.extend([0x88, 0]);
                ws.get_mut().write_all(&packet).await.unwrap();
                assert_eq!(
                    ws.next().await.unwrap().unwrap(),
                    Message::Pong(Default::default())
                );
                assert!(ws.next().await.unwrap().unwrap().is_close());
            };
            let mut budget = Budget::new(5, 1024);
            let mut report = Report::default();
            let mut confirmed = vec![];
            let client = run_controlled::<Bitget, _, _, 1>(
                config,
                [setting(A, 2)],
                &mut report,
                |index| confirmed.push(index),
                &mut budget,
                |_, _, _| panic!(),
            );
            let ((), result) = tokio::join!(server, client);
            result.unwrap();
            assert_eq!(confirmed, [0]);
            assert_eq!(report.early_rows, 2);
            assert_eq!(
                budget.charged,
                [early.into_data().len(), 0, 2, payload.len()]
            );
        }
    })
    .await
    .unwrap()
}

async fn last(messages: Vec<Message>, mut budget: Budget) -> (Error, Budget, Vec<usize>, Report) {
    timeout(LIMIT, async {
        let (peer, config) = listener(Encoding::Json).await;
        let server = async {
            let mut ws = accept(peer, &[A]).await;
            for message in messages {
                ws.send(message).await.unwrap();
            }
            ws
        };
        let mut report = Report::default();
        let mut confirmed = vec![];
        let client = run_controlled::<Bitget, _, _, 1>(
            config,
            [setting(A, 2)],
            &mut report,
            |index| confirmed.push(index),
            &mut budget,
            |_, _, _| false,
        );
        let (_socket, result) = tokio::join!(server, client);
        (result.unwrap_err(), budget, confirmed, report)
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn last_input_can_confirm_or_fail_without_another_read() {
    let n = confirm(A).into_data().len();
    for (messages, bytes) in [(1, n + 1), (2, n), (1, n), (2, n - 1)] {
        let (error, budget, confirmed, _) =
            last(vec![confirm(A)], Budget::new(messages, bytes)).await;
        assert!(matches!(error, Error::Retired));
        if bytes < n {
            assert!(confirmed.is_empty() && budget.charged.is_empty());
        } else {
            assert_eq!(confirmed, [0]);
            assert_eq!(budget.charged, [n]);
        }
    }
    for message in [
        Message::Ping(Default::default()),
        Message::Pong(Default::default()),
        trade(A, Encoding::Json),
    ] {
        let bytes = message.len();
        let (error, budget, confirmed, report) = last(vec![message], Budget::new(1, 1024)).await;
        assert!(matches!(error, Error::Retired));
        assert!(confirmed.is_empty());
        assert_eq!(budget.charged, [bytes]);
        assert_eq!(report.early_rows, if bytes == 0 { 0 } else { 2 });
    }
    let (error, budget, _, _) = last(vec![Message::text("é")], Budget::new(1, 2)).await;
    assert!(matches!(error, Error::Decode(_)));
    assert_eq!(budget.charged, [2]);
    let rejected = Message::text(json!({"event": "error", "arg": arg(A)}).to_string());
    let bytes = rejected.len();
    let (error, budget, confirmed, _) = last(vec![rejected], Budget::new(1, bytes)).await;
    assert!(matches!(error, Error::Rejected(0)), "{error:?}");
    assert!(confirmed.is_empty());
    assert_eq!(budget.charged, [bytes]);

    live_trades::DECODE_DELAY.set(Duration::from_secs(10));
    let (error, budget, confirmed, _) = last(vec![confirm(A)], Budget::new(1, n)).await;
    assert!(matches!(error, Error::Expired(0)));
    assert!(confirmed.is_empty());
    assert_eq!(budget.charged, [n]);

    let data = trade(A, Encoding::Json);
    let len = data.len();
    let (error, budget, confirmed, report) =
        last(vec![confirm(A), data], Budget::new(2, n + len)).await;
    assert!(matches!(error, Error::Backpressure));
    assert_eq!(confirmed, [0]);
    assert_eq!(report.frames, 0);
    assert_eq!(budget.charged, [n, len]);
}

struct Clock<'a> {
    now: &'a Cell<u8>,
    expire_after_decode: bool,
    retire_at_call: Option<watch::Sender<u64>>,
}
impl FrameMetrics for Clock<'_> {
    type Receipt = ();
    type Start = ();
    type Decoded = ();
    type Call = ();
    fn signal(&mut self, _: Signal) {}
    fn received(&mut self) {}
    fn begin(&mut self) {}
    fn decoded(&self, _: ()) {
        if self.expire_after_decode {
            self.now.set(1);
        }
    }
    fn early(&mut self, _: usize) {
        panic!()
    }
    fn calling(&mut self) {
        if let Some(tx) = &self.retire_at_call {
            tx.send(1).unwrap();
        }
        self.now.set(1);
    }
    fn delivered(&mut self, _: (), _: (), _: (), _: usize) {
        panic!()
    }
}

#[tokio::test]
async fn expiry_at_decode_confirmation_or_dispatch_stops_buffered_input() {
    timeout(LIMIT, async {
        for (decode, confirmation, charges) in
            [(true, false, 1), (false, true, 1), (false, false, 2)]
        {
            let (peer, config) = listener(Encoding::Json).await;
            let server = async {
                let mut ws = accept(peer, &[A]).await;
                ws.feed(confirm(A)).await.unwrap();
                ws.send(trade(A, Encoding::Json)).await.unwrap();
                ws
            };
            let mut budget = Budget::new(2, 1024);
            let now = budget.now.clone();
            let mut metrics = Clock {
                now: &now,
                expire_after_decode: decode,
                retire_at_call: None,
            };
            let mut confirmed = vec![];
            let client = run_controlled::<Bitget, _, _, 1>(
                config,
                [setting(A, 2)],
                &mut metrics,
                |index| {
                    confirmed.push(index);
                    if confirmation {
                        now.set(1);
                    }
                },
                &mut budget,
                |_, _, _| panic!(),
            );
            let (_socket, result) = tokio::join!(server, client);
            assert!(matches!(result, Err(Error::Retired)));
            assert_eq!(confirmed, if decode { vec![] } else { vec![0] });
            assert_eq!(budget.charged.len(), charges);
            assert_eq!(now.get(), 1);
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn retirement_at_call_boundary_fences_delivery() {
    timeout(LIMIT, async {
        let (peer, mut config) = listener(Encoding::Json).await;
        let (tx, rx) = watch::channel(config.generation);
        config.active = Some(rx);
        let server = async {
            let mut ws = accept(peer, &[A]).await;
            ws.feed(confirm(A)).await.unwrap();
            ws.send(trade(A, Encoding::Json)).await.unwrap();
            ws
        };
        let now = Cell::new(0);
        let mut metrics = Clock {
            now: &now,
            expire_after_decode: false,
            retire_at_call: Some(tx),
        };
        let client = live_trades::run_with::<Bitget, _, _, 1>(
            config,
            [setting(A, 2)],
            &mut metrics,
            |_, _, _| panic!("retired generation reached the consumer"),
        );
        let (_socket, result) = tokio::join!(server, client);
        assert!(matches!(result, Err(Error::Retired)));
        assert_eq!(now.get(), 1);
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn cancelled_ping_flush_repeats_notification_but_charges_once() {
    use std::{future::poll_fn, task::Poll};
    timeout(LIMIT, async {
        let (peer, config) = listener(Encoding::Json).await;
        let server = async {
            let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
            ws.next().await.unwrap().unwrap();
            ws.send(Message::Ping(vec![7].into())).await.unwrap();
            ws
        };
        let client = async {
            live_trades::PINGS_SEEN.set(0);
            live_trades::BLOCK_PING.set(true);
            let mut budget = Budget::new(1, 1);
            {
                let mut metrics = ();
                let mut run = std::pin::pin!(run_controlled::<LocalOkx, _, _, 1>(
                    config,
                    [local_okx_settings()],
                    &mut metrics,
                    |_| panic!(),
                    &mut budget,
                    |_, _, _| panic!(),
                ));
                poll_fn(|cx| {
                    assert!(run.as_mut().poll(cx).is_pending());
                    if live_trades::PINGS_SEEN.get() == 1 {
                        Poll::Ready(())
                    } else {
                        Poll::Pending
                    }
                })
                .await;
                // The probe deadline cancels the pending automatic Pong flush.
                tokio::time::pause();
                tokio::time::advance(Duration::from_millis(1050)).await;
                assert!(matches!(run.await, Err(Error::Retired)));
                tokio::time::resume();
            }
            assert_eq!(live_trades::PINGS_SEEN.get(), 2);
            assert_eq!(budget.charged, [1]);
        };
        tokio::join!(server, client);
    })
    .await
    .unwrap()
}
