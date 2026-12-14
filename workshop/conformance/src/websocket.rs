use futures_util::{SinkExt, StreamExt};
use marketforge_sdk::websocket::WebSocket;
use tokio::{
    io::AsyncWriteExt,
    net::{TcpListener, TcpStream},
    time::{Duration, timeout},
};
use tokio_tungstenite::{accept_async, tungstenite::Message};
const LIMIT: Duration = Duration::from_secs(5);

pub async fn peer() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("ws://{}/market", listener.local_addr().unwrap());
    (listener, endpoint)
}

pub async fn accept(listener: &TcpListener) -> TcpStream {
    listener.accept().await.unwrap().0
}

// Shared behavioral case. Backends can adapt their configuration and message
// representation without changing the scripted peer or expected payloads.
pub async fn ordered<C>(config: C::Config)
where
    C: WebSocket,
    C::Error: std::fmt::Debug,
    for<'a> C::Outbound<'a>: From<Message>,
    for<'a> C::Inbound<'a>: Into<Message>,
{
    let (listener, url) = peer().await;
    let server = async {
        let mut ws = accept_async(accept(&listener).await).await.unwrap();
        assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("hello"));
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::binary([1u8, 2, 3].as_slice())
        );
        // FIN=0 text, Ping, continuation and binary data. Force partial writes.
        for byte in b"\x01\x02ab\x89\x01?\x80\x02cd\x82\x02\x00\xff" {
            ws.get_mut().write_all(&[*byte]).await.unwrap();
        }
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::Pong(b"?".as_slice().into())
        );
        ws.close(None).await.unwrap();
        assert!(ws.next().await.unwrap().unwrap().is_close());
    };
    let client = async {
        let mut ws = C::connect(&url, config).await.unwrap();
        ws.send(Message::text("hello").into()).await.unwrap();
        ws.send(Message::binary([1u8, 2, 3].as_slice()).into())
            .await
            .unwrap();
        let mut next = async || -> Message { ws.receive().await.unwrap().into() };
        assert_eq!(next().await, Message::Ping(b"?".as_slice().into()));
        assert_eq!(next().await, Message::text("abcd"));
        assert_eq!(next().await, Message::binary(b"\x00\xff".as_slice()));
        assert!(next().await.is_close());
        assert!(ws.receive().await.is_err());
    };
    tokio::join!(server, client);
}

pub async fn interrupt<C>(config: C::Config)
where
    C: WebSocket,
    C::Error: std::fmt::Debug,
    for<'a> C::Outbound<'a>: From<Message>,
    for<'a> C::Inbound<'a>: Into<Message>,
{
    timeout(LIMIT, async {
        let (listener, url) = peer().await;
        let server = async {
            let mut ws = accept_async(accept(&listener).await).await.unwrap();
            assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("request"));
            ws.send(Message::text("first")).await.unwrap();
            ws.send(Message::text("second")).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_close());
            ws.flush().await.unwrap();
        };
        let client = async {
            let mut ws = C::connect(&url, config).await.unwrap();
            let mut read = Box::pin(ws.receive());
            assert!(futures_util::poll!(read.as_mut()).is_pending());
            drop(read);
            ws.send(Message::text("request").into()).await.unwrap();
            assert_eq!(
                Into::<Message>::into(ws.receive().await.unwrap()),
                Message::text("first")
            );
            assert_eq!(
                Into::<Message>::into(ws.receive().await.unwrap()),
                Message::text("second")
            );
            ws.close().await.unwrap();
        };
        tokio::join!(server, client);
    })
    .await
    .unwrap();
}
