//! One deterministic connection clock. Only the test watchdog uses wall time.
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use marketforge_exchanges::{Catalog, Encoding, Exchange, Market};
use marketforge_heartbeat::{Active, Bitget as Probe, Input};
use marketforge_sdk::{
    heartbeat::Heartbeat,
    subscription::{Acknowledgments, Classify, Requests},
    websocket::WebSocket,
};
use marketforge_subscription::{Bitget, Config, Frame, Plan, Selection, State};
use marketforge_websocket::{Connection, Message};
use serde_json::{Value, json};
use tokio::{net::TcpListener, time::timeout};

const SBE: Encoding = Encoding::Sbe {
    schema_id: 1,
    version: 5,
};

fn trades(encoding: Encoding) -> Message {
    if encoding == Encoding::Json {
        return Message::text(
            r#"{"arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"action":"update","data":[{"symbol":"BTCUSDT"},{"symbol":"BTCUSDT"}]}"#,
        );
    }
    // Bitget 1:5 template 1003. Synthetic spot root and two 40-byte trade entries.
    let mut bytes = vec![16, 0, 235, 3, 1, 0, 5, 0];
    bytes.extend([0; 16]);
    bytes.extend([40, 0, 2, 0]);
    bytes.extend([0; 80]);
    bytes.extend(b"\x07BTCUSDT");
    Message::binary(bytes)
}

async fn session<const N: usize>(encoding: Encoding, symbols: [&str; N]) {
    let at = Duration::from_secs;
    let catalog = Catalog::load().unwrap();
    let endpoint = catalog
        .websocket(
            Exchange::Bitget,
            Market::Spot,
            "publicTrade",
            encoding,
            None,
            None,
        )
        .unwrap()
        .endpoint;
    let mut heart =
        Active::<Probe>::new(endpoint.protocol.heartbeat, at(0), at(30), at(5)).unwrap();
    let mut plan = Plan::<Bitget, N>::new(
        &catalog,
        Market::Spot,
        symbols.map(|s| Selection {
            encoding,
            ..Selection::new("publicTrade", s)
        }),
        Config {
            ack_timeout: at(6),
            ..Config::default()
        },
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let path = plan.endpoint().strip_prefix("wss://ws.bitget.com").unwrap();
    let url = format!("ws://{}{path}", listener.local_addr().unwrap());
    let peer = async {
        let mut ws = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        let subscribe = ws.next().await.unwrap().unwrap();
        let args = symbols.map(|s| json!({"instType":"spot","topic":"publicTrade","symbol":s}));
        assert_eq!(
            serde_json::from_slice::<Value>(&subscribe.into_data()).unwrap(),
            json!({"op":"subscribe","args":args.as_slice()})
        );
        // No incoming data until the idle read yields to the heartbeat.
        assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("ping"));
        ws.send(Message::Ping(vec![9].into())).await.unwrap();
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::Pong(vec![9].into())
        );
        ws.send(Message::text(
            json!({"event":"subscribe","arg":args[0]}).to_string(),
        ))
        .await
        .unwrap();
        ws.send(trades(encoding)).await.unwrap();
        ws.send(Message::text("pong")).await.unwrap();
        assert!(ws.next().await.unwrap().unwrap().is_close());
        ws.flush().await.unwrap();
    };
    let client = async {
        let mut ws = Connection::connect(&url, Default::default()).await.unwrap();
        let wire = plan.begin(0, at(28), 0).unwrap().to_owned();
        ws.send(Message::text(wire)).await.unwrap();
        assert_eq!(plan.deadline(), Some(at(34)));
        {
            let mut read = Box::pin(ws.receive());
            assert!(futures_util::poll!(read.as_mut()).is_pending());
        }
        let ping = heart.poll(at(30), 0).unwrap().unwrap();
        let sent = ws
            .send(Message::text(ping.into_owned()))
            .await
            .map_err(|e| e.outcome);
        heart.sent(at(31), sent).unwrap();
        assert!(ws.receive().await.unwrap().is_ping());
        assert_eq!(heart.deadline(), Some(at(35)));
        assert_eq!(plan.deadline(), Some(at(34)));

        let mut hits = Vec::new();
        for now in [at(32), at(33)] {
            let message = ws.receive().await.unwrap();
            let document;
            let frame = match &message {
                Message::Text(text) => {
                    document = serde_json::from_str::<Value>(text).unwrap();
                    if heart.observe(now, Input::Json(&document)).unwrap() {
                        continue;
                    }
                    if document.get("event").is_some() {
                        plan.ack(0, now, &document).unwrap();
                        heart.observe(now, Input::Activity).unwrap();
                        continue;
                    }
                    Frame::Json(&document)
                }
                Message::Binary(bytes) => Frame::Binary(bytes),
                _ => panic!("unexpected peer control"),
            };
            plan.classify(frame, |hit| {
                assert_eq!(plan.state(hit.index), Some(State::Accepted));
                hits.push((hit.index, hit.ordinal));
            })
            .unwrap();
            heart.observe(now, Input::Activity).unwrap();
        }
        assert_eq!(hits, [(0, 0), (0, 1)]);
        // The second subscription times out even though the socket is active.
        plan.expire(at(34));
        if N > 1 {
            assert_eq!(plan.state(1), Some(State::TimedOut));
        }
        assert_eq!(plan.state(0), Some(State::Accepted));
        assert_eq!(heart.deadline(), Some(at(35)));
        let reply = ws.receive().await.unwrap();
        assert!(
            heart
                .observe(at(34), Input::Text(reply.to_text().unwrap()))
                .unwrap()
        );
        assert_eq!(heart.deadline(), Some(at(60)));
        ws.close().await.unwrap();
    };
    tokio::join!(peer, client);
}

#[tokio::test]
async fn independent_deadlines_and_shared_frames() {
    timeout(Duration::from_secs(5), async {
        tokio::join!(
            session(Encoding::Json, ["BTCUSDT"]),
            session(SBE, ["BTCUSDT", "ETHUSDT"])
        );
    })
    .await
    .unwrap();
}

#[test]
fn acknowledgment_expiry_during_heartbeat_backpressure() {
    use marketforge_heartbeat::Error;
    use marketforge_sdk::Transmission;

    let at = Duration::from_secs;
    let catalog = Catalog::load().unwrap();
    let mut plan = Plan::<Bitget, 1>::new(
        &catalog,
        Market::Spot,
        [Selection::new("publicTrade", "BTCUSDT")],
        Config {
            ack_timeout: at(4),
            ..Config::default()
        },
    )
    .unwrap();
    let rule = catalog
        .websocket(
            Exchange::Bitget,
            Market::Spot,
            "publicTrade",
            Encoding::Json,
            None,
            None,
        )
        .unwrap()
        .endpoint
        .protocol
        .heartbeat;
    let mut heart = Active::<Probe>::new(rule, at(0), at(30), at(5)).unwrap();
    plan.begin(0, at(28), 0).unwrap();
    assert!(heart.poll(at(30), 0).unwrap().is_some());
    // The transport remains pending. Waking to expire one timer cannot reset the other.
    let wake = plan.deadline().unwrap().min(heart.deadline().unwrap());
    assert_eq!(wake, at(32));
    plan.expire(wake);
    assert_eq!(plan.state(0), Some(State::TimedOut));
    assert_eq!(heart.poll(wake, 0), Ok(None));
    assert_eq!(heart.deadline(), Some(at(35)));
    assert_eq!(
        heart.poll(at(35), 0),
        Err(Error::Send(Transmission::Uncertain))
    );
    assert_eq!(plan.state(0), Some(State::TimedOut));
}
