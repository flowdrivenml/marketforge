//! A scripted transport interruption, with no attested REST/WS join.
#[path = "../live_trades.rs"]
pub mod live_trades;
#[path = "../trade_recovery.rs"]
pub mod trade_recovery;

use futures_util::{SinkExt, StreamExt, stream};
use marketforge_trade_recovery::{Discontinuity, Error, Limits, Outcome, Recovery};
use marketforge_trades::{
    Market,
    normalize::{Denomination, Exchange, Instrument},
};
use marketforge_websocket::Message;
use serde_json::json;
use std::time::Duration;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    sync::{mpsc, oneshot},
    time::timeout,
};

fn trade(id: u64) -> Message {
    Message::text(
        json!({
            "e":"trade","s":"BTCUSDT","E":41,"T":37,"m":false,"p":"1.2500","q":"2","t":id
        })
        .to_string(),
    )
}

#[tokio::test]
async fn matched_individual_history_cannot_resume_native_admission() {
    let instrument = Instrument {
        exchange: Exchange::Binance,
        symbol: "BTCUSDT",
        market: Market::Spot,
        revision: 7,
        native: Denomination::Base,
        contract: None,
    };
    let limits = Limits {
        pages: 1,
        page_size: 2,
        records: 2,
        response_bytes: 4096,
        events: 3,
        bytes: 1024,
        elapsed: Duration::from_secs(3),
    };
    let ws = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ws_addr = ws.local_addr().unwrap();
    let http_addr = http.local_addr().unwrap();
    let (requested, request) = oneshot::channel();
    let (retained, receipt) = oneshot::channel();
    let (done, completed) = oneshot::channel();
    let socket_peer = async {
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
        socket.send(trade(100)).await.unwrap();
        socket.send(trade(102)).await.unwrap();
        request.await.unwrap();
        socket.send(trade(103)).await.unwrap();
        completed.await.unwrap();
        socket.close(None).await.unwrap();
    };
    let history_peer = async {
        let (mut socket, _) = http.accept().await.unwrap();
        let mut lines = BufReader::new(&mut socket).lines();
        assert_eq!(
            lines.next_line().await.unwrap().unwrap(),
            "GET /api/v3/historicalTrades?symbol=BTCUSDT&fromId=101&limit=2 HTTP/1.1"
        );
        while !lines.next_line().await.unwrap().unwrap().is_empty() {}
        requested.send(()).unwrap();
        receipt.await.unwrap();
        let body = r#"[{"id":101,"time":37,"price":"1.25","qty":"2","isBuyerMaker":false},{"id":102,"time":37,"price":"1.25","qty":"2","isBuyerMaker":false}]"#;
        socket
            .write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nX-MarketForge-More: 0\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            )
            .await
            .unwrap();
    };
    let (handoff, pending) = oneshot::channel();
    let mut handoff = Some(handoff);
    let mut owner = Some(Recovery::new(instrument, 9, limits).unwrap());
    let mut tail = None;
    let live = trade_recovery::individual_trades(ws_addr, instrument, 9, |input| {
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
