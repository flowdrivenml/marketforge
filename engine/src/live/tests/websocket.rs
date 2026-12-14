//! Two independent transport instances on a single caller-owned runtime.
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use marketforge_sdk::websocket::WebSocket;
use marketforge_websocket::{Config, Connection, Message};
use tokio::{net::TcpListener, time::timeout};
use tokio_tungstenite::accept_async;

async fn exchange(label: &str) {
    let peer = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("ws://{}/{label}", peer.local_addr().unwrap());
    let server = async {
        let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
        for i in 0..3 {
            let frame = ws.next().await.unwrap().unwrap();
            assert_eq!(frame, Message::text(format!("{label}-{i}")));
            ws.send(Message::Binary(frame.into_data())).await.unwrap();
        }
        assert!(ws.next().await.unwrap().unwrap().is_close());
        ws.flush().await.unwrap();
    };
    let client = async {
        let mut ws = Connection::connect(&endpoint, Config::default())
            .await
            .unwrap();
        for i in 0..3 {
            ws.send(Message::text(format!("{label}-{i}")))
                .await
                .unwrap();
        }
        for i in 0..3 {
            assert_eq!(
                ws.receive().await.unwrap(),
                Message::binary(format!("{label}-{i}").into_bytes())
            );
        }
        ws.close().await.unwrap();
    };
    tokio::join!(server, client);
}

#[tokio::test(flavor = "current_thread")]
async fn multiplex_runtime_without_mixing_connections() {
    timeout(Duration::from_secs(5), async {
        tokio::join!(exchange("left"), exchange("right"));
    })
    .await
    .unwrap();
}
