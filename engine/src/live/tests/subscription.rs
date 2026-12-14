//! Real B01 sockets, synthetic Bybit frames, no exchange traffic.
use futures_util::{SinkExt, StreamExt};
use marketforge_exchanges::{Catalog, Market};
use marketforge_sdk::{
    subscription::{Acknowledgments, Classify, Requests},
    websocket::WebSocket,
};
use marketforge_subscription::{Bybit, Frame, Plan, Selection, State};
use marketforge_websocket::{Connection, Message};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::{net::TcpListener, time::timeout};

async fn exercise<const N: usize>(symbols: [&str; N]) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("ws://{}/v5/public/spot", listener.local_addr().unwrap());
    let mut plan = Plan::<Bybit, N>::new(
        &Catalog::load().unwrap(),
        Market::Spot,
        symbols.map(|s| Selection::new("publicTrade", s)),
        Default::default(),
    )
    .unwrap();
    let server = async {
        let mut ws = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        let subscribe = ws.next().await.unwrap().unwrap();
        let args = symbols.map(|s| format!("publicTrade.{s}"));
        let args = args.as_slice();
        assert_eq!(
            serde_json::from_slice::<Value>(&subscribe.into_data()).unwrap(),
            json!({"op":"subscribe","args":args,"req_id":"1"})
        );
        ws.send(Message::text(
            r#"{"op":"subscribe","success":true,"req_id":"1","ret_msg":""}"#,
        ))
        .await
        .unwrap();
        for symbol in symbols.into_iter().rev() {
            let message = json!({"topic":format!("publicTrade.{symbol}"),"type":"snapshot","data":[{"s":symbol},{"s":symbol}]});
            ws.send(Message::text(message.to_string())).await.unwrap();
        }
        assert!(ws.next().await.unwrap().unwrap().is_close());
        ws.flush().await.unwrap();
    };
    let client = async {
        let mut ws = Connection::connect(&endpoint, Default::default())
            .await
            .unwrap();
        let start = std::time::Instant::now();
        let wire = plan.begin(0, start.elapsed(), 0).unwrap().to_owned();
        ws.send(Message::text(wire)).await.unwrap();
        let ack = ws.receive().await.unwrap().into_data();
        plan.ack(0, start.elapsed(), &serde_json::from_slice(&ack).unwrap())
            .unwrap();
        for expected in (0..N).rev() {
            assert_eq!(plan.state(expected), Some(State::Accepted));
            let msg = ws.receive().await.unwrap().into_data();
            let doc = serde_json::from_slice(&msg).unwrap();
            let mut observed = 0;
            plan.classify(Frame::Json(&doc), |hit| {
                assert_eq!((hit.index, hit.ordinal), (expected, observed));
                observed += 1;
            })
            .unwrap();
            assert_eq!(observed, 2);
        }
        ws.close().await.unwrap();
    };
    tokio::join!(server, client);
}

#[tokio::test]
async fn dedicated_and_multiplexed() {
    timeout(Duration::from_secs(5), async {
        exercise(["BTCUSDT"]).await;
        exercise(["BTCUSDT", "ETHUSDT"]).await;
    })
    .await
    .unwrap();
}
