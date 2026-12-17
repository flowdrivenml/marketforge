//! Scripted and native loopback history with a real typed WebSocket subscription.
#[path = "../live_trades.rs"]
pub mod live_trades;
#[path = "../trade_recovery.rs"]
pub mod trade_recovery;

use futures_util::{SinkExt, StreamExt, stream};
use marketforge_sdk::Transmission;
use marketforge_trade_recovery::{
    Budget, Cost, Coverage, Discontinuity, Error, Limits, Outcome, Pagination, Recovery,
};
use marketforge_trades::{
    Feed, Market,
    normalize::{Denomination, Exchange, Instrument},
};
use marketforge_websocket::Message;
use serde_json::json;
use std::time::Duration;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::{mpsc, oneshot},
    time::timeout,
};

fn trade(id: u64) -> Message {
    at_price(id, "1.2500")
}

fn at_price(id: u64, price: &str) -> Message {
    Message::text(
        json!({
            "e":"trade","s":"BTCUSDT","E":41,"T":37,"m":false,"p":price,"q":"2","t":id
        })
        .to_string(),
    )
}

const SPOT: Instrument<'static> = Instrument {
    exchange: Exchange::Binance,
    symbol: "BTCUSDT",
    market: Market::Spot,
    revision: 7,
    native: Denomination::Base,
    contract: None,
};
const LIMITS: Limits = Limits {
    pages: 1,
    page_size: 2,
    records: 2,
    response_bytes: 4096,
    events: 3,
    bytes: 1024,
    elapsed: Duration::from_secs(3),
};

async fn subscribed(ws: &TcpListener) -> tokio_tungstenite::WebSocketStream<TcpStream> {
    let mut socket = tokio_tungstenite::accept_async(ws.accept().await.unwrap().0)
        .await
        .unwrap();
    let subscribe = socket.next().await.unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&subscribe.into_data()).unwrap(),
        json!({"method":"SUBSCRIBE","params":["btcusdt@trade"],"id":1})
    );
    socket
        .send(Message::text(r#"{"id":1,"result":null}"#))
        .await
        .unwrap();
    socket
}

async fn requested_page(http: &TcpListener, cursor: u64) -> TcpStream {
    let (mut socket, _) = http.accept().await.unwrap();
    let mut lines = BufReader::new(&mut socket).lines();
    assert_eq!(
        lines.next_line().await.unwrap().unwrap(),
        format!("GET /api/v3/historicalTrades?symbol=BTCUSDT&fromId={cursor}&limit=2 HTTP/1.1")
    );
    while !lines.next_line().await.unwrap().unwrap().is_empty() {}
    socket
}

async fn send_page(socket: &mut TcpStream, marker: &str, first: u64) {
    let body = format!(
        r#"[{{"id":{first},"time":37,"price":"1.25","qty":"2","isBuyerMaker":false}},{{"id":102,"time":37,"price":"1.25","qty":"2","isBuyerMaker":false}}]"#
    );
    socket
        .write_all(
            format!(
                "HTTP/1.1 200 OK\r\n{marker}Content-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .as_bytes(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn matched_individual_history_cannot_resume_native_admission() {
    let ws = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ws_addr = ws.local_addr().unwrap();
    let http_addr = http.local_addr().unwrap();
    let (requested, request) = oneshot::channel();
    let (retained, receipt) = oneshot::channel();
    let (done, completed) = oneshot::channel();
    let socket_peer = async {
        let mut socket = subscribed(&ws).await;
        socket.send(trade(100)).await.unwrap();
        socket.send(trade(102)).await.unwrap();
        request.await.unwrap();
        socket.send(trade(103)).await.unwrap();
        completed.await.unwrap();
        socket.close(None).await.unwrap();
    };
    let history_peer = async {
        let mut socket = requested_page(&http, 101).await;
        requested.send(()).unwrap();
        receipt.await.unwrap();
        send_page(&mut socket, "X-MarketForge-More: 0\r\n", 101).await;
    };
    let (handoff, pending) = oneshot::channel();
    let mut handoff = Some(handoff);
    let mut owner = Some(Recovery::new(SPOT, 9, LIMITS).unwrap());
    let mut tail = None;
    let live = trade_recovery::individual_trades(ws_addr, SPOT, 9, |input| {
        if let Some(state) = owner.as_mut() {
            if state.baseline().is_none() {
                let Outcome::Accepted(row) = state.observe(input.unwrap()).unwrap() else {
                    panic!()
                };
                assert_eq!(row.id, 100);
                assert!(row.received_ns > row.fill.event_ns);
            } else {
                // Script an independently reported loss before this row.
                state.interrupt(input.unwrap()).unwrap();
                let (tx, rx) = mpsc::channel(1);
                tail = Some(tx);
                assert!(
                    handoff
                        .take()
                        .unwrap()
                        .send((owner.take().unwrap(), rx))
                        .is_ok()
                );
            }
            true
        } else {
            tail.as_ref().unwrap().try_send(input).is_ok()
        }
    });
    let inspect = async {
        let (mut state, mut rx) = pending.await.unwrap();
        let mut retained = Some(retained);
        let mut source = stream::poll_fn(|cx| {
            let item = rx.poll_recv(cx);
            if item.is_ready() {
                retained.take().unwrap().send(()).unwrap();
            }
            item
        });
        let evidence = state.suspension().unwrap();
        assert_eq!(evidence.cause, Discontinuity::Interrupted);
        assert_eq!(evidence.trigger.id, 102);
        assert!(evidence.trigger.received_ns > evidence.trigger.fill.event_ns);
        let result = state
            .run(http_addr, 101, &mut source, |_| panic!("unproven delivery"))
            .await;
        assert!(matches!(result, Err(Error::Unproven)), "{result:?}");
        assert_eq!(state.baseline().unwrap().id, 100);
        assert_eq!(state.suspension(), Some(evidence));
        assert_eq!(state.buffered(), 2);
        done.send(()).unwrap();
    };
    let (_, _, report, _) = timeout(Duration::from_secs(5), async {
        tokio::join!(socket_peer, history_peer, live, inspect)
    })
    .await
    .unwrap();
    assert_eq!(report.unwrap().rows, 3);
}

#[derive(Default)]
struct Charges {
    requests: usize,
    statuses: Vec<u16>,
}

impl Budget for Charges {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        assert_eq!(cost.instrument, SPOT);
        assert_eq!(cost.route.feed, Feed::BinanceHistorical);
        assert_eq!(cost.attempt.generation, 9);
        assert_eq!((cost.from_id, cost.limit), (1, 2));
        self.requests += 1;
        true
    }

    fn status(&mut self, _: Cost<'_>, status: u16) {
        self.statuses.push(status);
    }
}

#[derive(Clone, Copy)]
enum Reply {
    Page { marker: &'static str, first: u64 },
    Cancel,
    LostTail,
}

async fn native(reply: Reply) {
    let ws = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ws_addr = ws.local_addr().unwrap();
    let http_addr = http.local_addr().unwrap();
    let (retained, receipt) = oneshot::channel();
    let (cancel, cancelled) = oneshot::channel();
    let (done, completed) = oneshot::channel();
    let peers = async {
        let mut socket = subscribed(&ws).await;
        socket.send(trade(100)).await.unwrap();
        socket.send(trade(102)).await.unwrap();

        let mut history = requested_page(&http, 1).await;
        socket.send(trade(103)).await.unwrap();
        socket.send(Message::Ping(vec![7, 9].into())).await.unwrap();
        assert_eq!(
            socket.next().await.unwrap().unwrap(),
            Message::Pong(vec![7, 9].into())
        );
        receipt.await.unwrap();
        match reply {
            Reply::Page { marker, first } => send_page(&mut history, marker, first).await,
            Reply::Cancel => cancel.send(()).unwrap(),
            Reply::LostTail => {
                socket.close(None).await.unwrap();
                completed.await.unwrap();
                return;
            }
        }
        completed.await.unwrap();
        socket.close(None).await.unwrap();
    };

    // This bounded bridge belongs to the test. Closing the typed session
    // drops the sender and reports tail loss even with HTTP still pending.
    let (tx, mut rx) = mpsc::channel(2);
    let live = trade_recovery::individual_trades(ws_addr, SPOT, 9, move |input| {
        tx.try_send(input).is_ok()
    });
    let inspect = async {
        // Leave room for another GET so the injected marker tests the
        // native policy independently of page and record exhaustion.
        let limits = Limits {
            pages: 2,
            records: 4,
            ..LIMITS
        };
        let mut state = Recovery::new(SPOT, 9, limits).unwrap();
        let Outcome::Accepted(baseline) = state.observe(rx.recv().await.unwrap().unwrap()).unwrap()
        else {
            panic!()
        };
        assert_eq!(baseline.id, 100);
        let trigger = rx.recv().await.unwrap().unwrap();
        state.interrupt(trigger).unwrap();
        let evidence = state.suspension().unwrap();
        assert_eq!(evidence.generation, 9);
        assert_eq!(evidence.cause, Discontinuity::Interrupted);
        assert_eq!(evidence.trigger.id, 102);
        assert_eq!(evidence.trigger.feed, Feed::BinanceTrade);
        assert!(evidence.trigger.received_ns > evidence.trigger.fill.event_ns);
        let mut retained = Some(retained);
        let mut source = stream::poll_fn(|cx| {
            let item = rx.poll_recv(cx);
            if let std::task::Poll::Ready(Some(_)) = item {
                retained.take().unwrap().send(()).unwrap();
            }
            item
        });
        let mut budget = Charges::default();
        let result = tokio::select! {
            result = state.read_native(http_addr, 1, &mut source, &mut budget) => Some(result),
            Ok(()) = cancelled => None,
        };
        match reply {
            Reply::Page { first, .. } => {
                let page = result.unwrap().unwrap();
                assert_eq!(page.pagination, Pagination::Unproven);
                assert_eq!(page.coverage, Coverage::Unknown);
                assert_eq!(page.suspension, evidence);
                assert_eq!(page.request.attempt.generation, 9);
                assert_eq!(page.request.from_id, 1);
                let [a, b] = page.rows.as_slice() else {
                    panic!()
                };
                assert_eq!([a.id, b.id], [first, 102]);
                assert_eq!(b.fill, evidence.trigger.fill);
                assert_eq!(b.fill.event_ns, 37_000_000);
                assert_eq!(b.feed, Feed::BinanceHistorical);
                assert_eq!(a.received_ns, b.received_ns);
                assert!(b.received_ns > b.fill.event_ns);
                assert_eq!(budget.statuses, [200]);
                assert_eq!(state.suspension(), Some(evidence));
            }
            Reply::Cancel => {
                assert!(result.is_none());
                assert_eq!(state.failed_transmission(), Some(Transmission::Uncertain));
                assert_eq!(state.suspension(), Some(evidence));
                assert!(budget.statuses.is_empty());
            }
            Reply::LostTail => {
                assert!(matches!(result, Some(Err(Error::Interrupted))));
                let mut lost = evidence;
                lost.interrupted = true;
                assert_eq!(state.suspension(), Some(lost));
                assert!(matches!(
                    state
                        .read_native(http_addr, 1, &mut source, &mut budget)
                        .await,
                    Err(Error::Interrupted)
                ));
            }
        }
        assert_eq!(budget.requests, 1);
        assert_eq!(state.buffered(), 2);
        assert_eq!(state.baseline(), Some(baseline));
        assert!(matches!(state.observe(trigger), Err(Error::Admission(_))));
        done.send(()).unwrap();
        (state, trigger)
    };
    let (_, report, (mut state, old)) = tokio::join!(peers, live, inspect);
    assert_eq!(report.unwrap().rows, 3);

    let baseline = state.baseline();
    let mut evidence = state.suspension().unwrap();
    state.reconnect(10).unwrap();
    assert!(matches!(state.observe(old), Err(Error::Stale)));
    let peer = async {
        let mut socket = subscribed(&ws).await;
        socket.send(trade(104)).await.unwrap();
        socket.close(None).await.unwrap();
    };
    let next = trade_recovery::individual_trades(ws_addr, SPOT, 10, |input| {
        assert!(matches!(
            state.observe(input.unwrap()),
            Err(Error::Admission(_))
        ));
        true
    });
    let (_, report) = tokio::join!(peer, next);
    assert_eq!(report.unwrap().rows, 1);
    evidence.interrupted = true;
    assert_eq!(state.suspension(), Some(evidence));
    assert_eq!(state.baseline(), baseline);
    assert_eq!(state.buffered(), 2);
}

#[tokio::test]
async fn native_matching_overlap_and_sparse_marker_cannot_resume_admission() {
    for (marker, first) in [("", 101), ("X-MarketForge-More: 1\r\n", 4)] {
        timeout(
            Duration::from_secs(5),
            native(Reply::Page { marker, first }),
        )
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn cancelled_native_read_preserves_uncertainty() {
    timeout(Duration::from_secs(5), native(Reply::Cancel))
        .await
        .unwrap();
}

#[tokio::test]
async fn retired_subscription_blocks_retry_during_native_read() {
    timeout(Duration::from_secs(5), native(Reply::LostTail))
        .await
        .unwrap();
}

#[tokio::test]
async fn conflicting_live_price_refuses_native_acquisition_before_reservation() {
    let ws = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = ws.local_addr().unwrap();
    let mut state = Recovery::new(SPOT, 9, LIMITS).unwrap();
    let peer = async {
        let mut socket = subscribed(&ws).await;
        socket.send(trade(100)).await.unwrap();
        socket.send(at_price(100, "1.26")).await.unwrap();
        socket.close(None).await.unwrap();
    };
    timeout(Duration::from_secs(5), async {
        let live = trade_recovery::individual_trades(addr, SPOT, 9, |input| {
            let outcome = state.observe(input.unwrap()).unwrap();
            assert!(matches!(outcome, Outcome::Accepted(_) | Outcome::Suspended));
            true
        });

        let (_, report) = tokio::join!(peer, live);
        assert_eq!(report.unwrap().rows, 2);
        let baseline = state.baseline().unwrap();
        let evidence = state.suspension().unwrap();
        assert!(matches!(evidence.cause, Discontinuity::Admission(_)));
        assert_eq!(baseline.id, evidence.trigger.id);
        assert_ne!(baseline.fill.price, evidence.trigger.fill.price);
        let mut budget = Charges::default();
        assert!(matches!(
            state
                .read_native(addr, 1, &mut stream::pending(), &mut budget)
                .await,
            Err(Error::State)
        ));
        assert_eq!(budget.requests, 0);
        assert_eq!(state.baseline(), Some(baseline));
        assert_eq!(state.suspension(), Some(evidence));
    })
    .await
    .unwrap();
}
