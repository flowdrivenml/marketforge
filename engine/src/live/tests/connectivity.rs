//! Exercise static component composition on one runtime. Only paths come
//! from the catalog. Both destinations are ephemeral loopback listeners.
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use marketforge_exchanges::{Catalog, Encoding, Exchange, Market};
use marketforge_http::{Client, Request};
use marketforge_numerical::{Decimal, Domain, FixedPointDecoder, IntegerTickDecoder};
use marketforge_sdk::{http::HttpTransport, numerical::DecodeNumber, websocket::WebSocket};
use marketforge_websocket::{Connection, Message};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    sync::oneshot,
    time::timeout,
};

#[tokio::test]
async fn websocket_progresses_while_http_response_is_pending() {
    timeout(Duration::from_secs(5), exercise())
        .await
        .expect("loopback composition timed out");
}

async fn exercise() {
    let catalog = Catalog::load().unwrap();
    let (venue, market) = (Exchange::Bybit, Market::Spot);
    assert!(
        catalog
            .websocket(venue, market, "orderbook", Encoding::Json, Some(7), None)
            .is_err()
    );
    let profile = catalog.profile(venue, market).unwrap();
    let feed = catalog
        .websocket(venue, market, "publicTrade", Encoding::Json, None, None)
        .unwrap();
    let trades = catalog.rest(venue, market, "recent-trade").unwrap();
    let ws_path = feed
        .endpoint
        .url
        .strip_prefix("wss://stream.bybit.com")
        .unwrap();
    assert_eq!(ws_path, "/v5/public/spot");
    assert_eq!(trades.method, "GET");
    assert_eq!(trades.encoding, Encoding::Json);
    assert_eq!(trades.definition.required, "category,symbol");

    // Synthetic field metadata. Neither input represents a native exchange message.
    let price = IntegerTickDecoder::new(Some(Decimal::new(5, 2)), Domain::NonNegative).unwrap();
    let quantity = FixedPointDecoder::new(3, Domain::NonNegative).unwrap();
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ws = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!(
        "http://{}{}?category={}&symbol=TESTUSD",
        http.local_addr().unwrap(),
        trades.path,
        profile.native_market
    );
    let url = format!("ws://{}{ws_path}", ws.local_addr().unwrap());
    let (pending, request_received) = oneshot::channel();
    let (decoded, release_response) = oneshot::channel();

    let http_peer = async {
        let (socket, _) = http.accept().await.unwrap();
        let mut reader = BufReader::new(socket);
        let mut line = String::new();
        reader.read_line(&mut line).await.unwrap();
        assert_eq!(
            line,
            "GET /v5/market/recent-trade?category=spot&symbol=TESTUSD HTTP/1.1\r\n"
        );
        loop {
            line.clear();
            assert_ne!(reader.read_line(&mut line).await.unwrap(), 0);
            if line == "\r\n" {
                break;
            }
        }
        pending.send(()).unwrap();
        release_response.await.unwrap();
        reader
            .get_mut()
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\n1.025")
            .await
            .unwrap();
    };
    let ws_peer = async {
        let (socket, _) = ws.accept().await.unwrap();
        let mut peer = tokio_tungstenite::accept_async(socket).await.unwrap();
        request_received.await.unwrap();
        peer.send(Message::Text("12.35".into())).await.unwrap();
        assert!(peer.next().await.unwrap().unwrap().is_close());
        peer.flush().await.unwrap();
    };
    let http_client = async {
        let mut client = Client::new(Default::default()).unwrap();
        let response = client
            .execute(
                Request::builder()
                    .method(trades.method)
                    .uri(uri)
                    .body(Vec::new())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), 200);
        assert_eq!(quantity.decode_text(response.body()).unwrap().units(), 1025);
    };
    let ws_client = async {
        let mut connection = Connection::connect(&url, Default::default()).await.unwrap();
        let payload = connection.receive().await.unwrap().into_data();
        assert_eq!(price.decode_text(&payload).unwrap().ticks(), 247);
        decoded.send(()).unwrap();
        connection.close().await.unwrap();
    };
    tokio::join!(http_peer, ws_peer, http_client, ws_client);
}
