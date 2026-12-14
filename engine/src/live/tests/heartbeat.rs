//! Exercise the real transport with logical monotonic time. The server waits
//! for an application ping before responding to an otherwise idle connection.
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use marketforge_exchanges::{Catalog, Encoding, Exchange, Market};
use marketforge_heartbeat::{Active, Bitget, Error, Input};
use marketforge_sdk::{heartbeat::Heartbeat, websocket::WebSocket};
use marketforge_websocket::{Connection, Message};
use tokio::{net::TcpListener, time::timeout};
use tokio_tungstenite::accept_async;

const TRADE: &str =
    r#"{"arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"data":[]}"#;
const TICKER: &str = r#"{"arg":{"instType":"spot","topic":"ticker","symbol":"BTCUSDT"},"data":[]}"#;

async fn exchange(reply: bool) {
    let catalog = Catalog::load().unwrap();
    let endpoint = |name, period| {
        catalog
            .websocket(
                Exchange::Bitget,
                Market::Spot,
                name,
                Encoding::Json,
                None,
                period,
            )
            .unwrap()
            .endpoint
    };
    let trades = endpoint("publicTrade", None);
    assert_eq!(trades.id, endpoint("ticker", Some(200)).id);
    let at = Duration::from_secs;
    let mut heartbeat =
        Active::<Bitget>::new(trades.protocol.heartbeat, Duration::ZERO, at(30), at(5)).unwrap();
    let peer = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("ws://{}/", peer.local_addr().unwrap());
    let server = async {
        let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
        assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("ping"));
        ws.send(Message::Ping(vec![7].into())).await.unwrap();
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::Pong(vec![7].into())
        );
        ws.send(Message::Pong(vec![8].into())).await.unwrap();
        for _ in 0..8 {
            ws.send(Message::text(TRADE)).await.unwrap();
            ws.send(Message::text(TICKER)).await.unwrap();
        }
        if reply {
            ws.send(Message::text("pong")).await.unwrap();
        }
        assert!(ws.next().await.unwrap().unwrap().is_close());
        ws.flush().await.unwrap();
    };
    let client = async {
        let mut ws = Connection::connect(&endpoint, Default::default())
            .await
            .unwrap();
        let mut read = Box::pin(ws.receive());
        assert!(futures_util::poll!(read.as_mut()).is_pending());
        drop(read);
        let request = heartbeat.poll(at(30), 0).unwrap().unwrap();
        let outcome = ws
            .send(Message::text(request.into_owned()))
            .await
            .map_err(|e| e.outcome);
        heartbeat.sent(at(31), outcome).unwrap();
        assert_eq!(ws.receive().await.unwrap(), Message::Ping(vec![7].into()));
        assert_eq!(ws.receive().await.unwrap(), Message::Pong(vec![8].into()));
        // The peer supplies two fixed, alternating synthetic stream identities.
        for expected in [TRADE, TICKER].into_iter().cycle().take(16) {
            assert_eq!(ws.receive().await.unwrap(), Message::text(expected));
            assert!(!heartbeat.observe(at(32), Input::Activity).unwrap());
            assert_eq!(heartbeat.poll(at(32), 0), Ok(None));
        }
        assert_eq!(heartbeat.deadline(), Some(at(35)));
        if reply {
            let frame = ws.receive().await.unwrap();
            assert!(
                heartbeat
                    .observe(at(34), Input::Text(frame.to_text().unwrap()))
                    .unwrap()
            );
            assert_eq!(heartbeat.deadline(), Some(at(60)));
        } else {
            assert_eq!(heartbeat.poll(at(35), 0), Err(Error::Timeout));
        }
        ws.close().await.unwrap();
    };
    tokio::join!(server, client);
}

#[tokio::test]
async fn per_connection_liveness_under_multiplexed_bursts() {
    timeout(Duration::from_secs(5), async {
        tokio::join!(exchange(true), exchange(false));
    })
    .await
    .unwrap();
}
