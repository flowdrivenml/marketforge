#![cfg(any(feature = "live-trades", feature = "live-depth-ws"))]
//! Public controls in upgrade leftovers and between independent requests.
use marketforge_sdk::websocket::WebSocket;
use marketforge_subscription::{Bybit, Error::Correlation};
use marketforge_websocket::Connection;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::{Duration, timeout},
};
use tokio_tungstenite::tungstenite::handshake::derive_accept_key;

#[cfg(feature = "live-depth-ws")]
#[path = "../live_depth.rs"]
pub mod live_depth;
#[cfg(feature = "live-trades")]
#[path = "../live_trades.rs"]
pub mod live_trades;

const ACK: &str = r#"{"success":true,"ret_msg":"subscribe","op":"subscribe","req_id":"1"}"#;
const SECOND: &str = r#"{"success":true,"ret_msg":"subscribe","op":"subscribe","req_id":"2"}"#;

fn append(packet: &mut Vec<u8>, frame: &str) {
    assert!(frame.len() < 126);
    packet.extend([0x81, frame.len() as u8]);
    packet.extend(frame.as_bytes());
}

async fn upgrade(listener: TcpListener, frames: &[&str]) {
    let (mut stream, _) = listener.accept().await.unwrap();
    let mut req = vec![];
    while !req.ends_with(b"\r\n\r\n") {
        req.push(stream.read_u8().await.unwrap());
    }
    let key = std::str::from_utf8(&req)
        .unwrap()
        .lines()
        .find_map(|s| s.strip_prefix("Sec-WebSocket-Key: "))
        .unwrap();
    let accept = derive_accept_key(key.as_bytes());
    let mut packet = format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n").into_bytes();
    for frame in frames {
        append(&mut packet, frame);
    }
    packet.extend([0x88, 0]);
    stream.write_all(&packet).await.unwrap();
    let mut bytes = [0; 512];
    while let Ok(1..) = stream.read(&mut bytes).await {}
}

async fn buffered(frames: &[&str]) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // Confirm the read boundary independently. Actual Live runs below
    // do not rely on any diagnostic marking.
    let diagnostic = async {
        let mut socket = Connection::connect(&format!("ws://{addr}"), Default::default())
            .await
            .unwrap();
        socket.mark_input();
        assert_eq!(
            socket.receive().await.unwrap().to_text().unwrap(),
            frames[0]
        );
        assert!(socket.received_before_send());
    };
    tokio::join!(upgrade(listener, frames), diagnostic);
}

#[cfg(feature = "live-trades")]
#[tokio::test]
async fn stale_later_trade_ack() {
    use marketforge_exchanges::Market;
    use marketforge_numerical::{Domain, FixedPointDecoder};
    use marketforge_trades::{
        Feed, Route,
        normalize::{Denomination::Base, Exchange, Instrument, Native, Settings},
    };
    timeout(Duration::from_secs(5), async {
        let frames = [SECOND, ACK];
        buffered(&frames).await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let config = live_trades::Config {
            peer: Some(listener.local_addr().unwrap()),
            ..Default::default()
        };
        let settings = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K"].map(|symbol| {
            let field = FixedPointDecoder::new(1, Domain::NonNegative).unwrap();
            let market = Market::Spot;
            Settings::new(
                Route {
                    feed: Feed::BybitTrade,
                    symbol,
                    market,
                },
                Instrument {
                    exchange: Exchange::Bybit,
                    market,
                    symbol,
                    revision: 7,
                    native: Base,
                    contract: None,
                },
                field,
                Native(field),
            )
            .unwrap()
        });
        let mut off = ();
        let client = live_trades::run_observed::<Bybit, _, _, 11>(
            config,
            settings,
            &mut off,
            |index| panic!("stale confirmation for {index}"),
            |_, _, _| panic!(),
        );
        let (_, result) = tokio::join!(upgrade(listener, &frames), client);
        assert!(
            matches!(result, Err(live_trades::Error::Protocol(Correlation))),
            "trade outcome: {result:?}"
        );
    })
    .await
    .unwrap()
}

#[cfg(feature = "live-depth-ws")]
#[tokio::test]
async fn stale_depth_ack() {
    use marketforge_depth::{Context, Denomination::Native};
    use marketforge_depth_decoding::{Encoding, Exchange, Fixed, Instrument, Market, Route};
    let image = r#"{"topic":"orderbook.1.X","type":"snapshot","ts":10,"data":{"s":"X","u":7,"seq":10,"b":[["10","2"]],"a":[]}}"#;
    timeout(Duration::from_secs(5), async {
        let frames = [ACK, image];
        buffered(&frames).await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let config = live_depth::Config {
            peer: Some(listener.local_addr().unwrap()),
            publication_limit: Some(1),
            ..Default::default()
        };
        let binding = Context {
            instrument: Instrument {
                route: Route {
                    exchange: Exchange::Bybit,
                    market: Market::Spot,
                    name: "orderbook",
                    symbol: "X",
                    product: None,
                    depth: Some(1),
                    interval_ms: Some(10),
                    rest: false,
                    encoding: Encoding::Json,
                },
                revision: 7,
                native: Native,
                contract: None,
            },
            price: Fixed::new(2).unwrap(),
            quantity: Fixed::new(2).unwrap(),
            denomination: Native,
        };
        let mut observed = false;
        let client = live_depth::observe::<Bybit, _, _>(config, binding, |e| {
            observed |= matches!(e, live_depth::Event::Observation { .. });
            true
        });
        let (_, result) = tokio::join!(upgrade(listener, &frames), client);
        assert!(
            matches!(result, Err(live_depth::Error::Protocol(Correlation))) && !observed,
            "depth outcome: {result:?}, observed={observed}"
        );
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn one_receipt_is_fresh_for_the_first_request_only() {
    use futures_util::StreamExt;
    use marketforge_exchanges::{Catalog, Market};
    use marketforge_sdk::subscription::Requests;
    use marketforge_subscription::{Config, Plan, Selection, State};
    use marketforge_websocket::Message;

    timeout(Duration::from_secs(5), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = async {
            let mut peer = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
                .await
                .unwrap();
            assert!(peer.next().await.unwrap().unwrap().is_text());
            let mut packet = Vec::new();
            for text in ["marker", ACK, SECOND] {
                append(&mut packet, text);
            }
            peer.get_mut().write_all(&packet).await.unwrap();
            assert!(peer.next().await.unwrap().unwrap().is_text());
        };
        let client = async {
            let mut plan = Plan::<Bybit, 2>::new(
                &Catalog::load().unwrap(),
                Market::Spot,
                ["BTCUSDT", "ETHUSDT"].map(|s| Selection::new("publicTrade", s)),
                Config {
                    max_batch: 1,
                    ..Default::default()
                },
            )
            .unwrap();
            let mut socket = Connection::connect(&format!("ws://{addr}"), Default::default())
                .await
                .unwrap();
            let mut dispatch = [socket.input_boundary(); 2];
            for (i, boundary) in dispatch.iter_mut().enumerate() {
                let wire = plan.begin(i, Duration::ZERO, 0).unwrap().to_owned();
                *boundary = socket.input_boundary();
                socket.send(Message::text(wire)).await.unwrap();
                if i == 0 {
                    assert_eq!(socket.receive().await.unwrap(), Message::text("marker"));
                }
            }
            for expected in [Ok(()), Err(Correlation)] {
                let bytes = socket.receive().await.unwrap().into_data();
                assert!(!socket.received_before(dispatch[0]));
                assert!(socket.received_before(dispatch[1]), "split across reads");
                let doc = serde_json::from_slice(&bytes).unwrap();
                assert_eq!(
                    plan.ack_if(0, Duration::ZERO, &doc, |i| !socket
                        .received_before(dispatch[i])),
                    expected
                );
            }
            assert_eq!(plan.state(0), Some(State::Accepted));
            assert!(matches!(plan.state(1), Some(State::Pending(_))));
        };
        tokio::join!(server, client);
    })
    .await
    .unwrap()
}
