//! Handwritten HTTP-only Live composition against a loopback peer.
use std::time::Duration;

use marketforge_http::{Client, Config, Request};
use marketforge_sdk::http::HttpTransport;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::timeout,
};

#[tokio::test]
async fn fetch_offline_snapshot() {
    timeout(Duration::from_secs(5), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let uri = format!("http://{}/snapshot", listener.local_addr().unwrap());
        let peer = async {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                assert!(head.len() < 1024);
                head.push(stream.read_u8().await.unwrap());
            }
            assert!(head.starts_with(b"GET /snapshot HTTP/1.1\r\n"));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\n12.35")
                .await
                .unwrap();
        };
        let fetch = async {
            let mut client = Client::new(Config::default()).unwrap();
            let response = client
                .execute(Request::get(uri).body(Vec::new()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), 200);
            assert_eq!(response.body(), b"12.35");
        };
        tokio::join!(peer, fetch);
    })
    .await
    .unwrap();
}
