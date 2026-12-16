//! Dedicated public depth sessions on deterministic loopback peers only.
#[path = "../live_depth.rs"]
pub mod live_depth;
use futures_util::{SinkExt, StreamExt};
use live_depth::{Config, Error, Event, run};
use marketforge_books::{BTreeBook, DenseBook, SortedVecBook};
use marketforge_depth::{Context, Coverage, Denomination::Native};
use marketforge_depth_decoding::{Encoding, Exchange, Fixed, Instrument, Market, Route};
use marketforge_http::Response;
use marketforge_integrity::{Binding, Error as Integrity};
use marketforge_recovery::{self as recovery, Budget, Cost, Endpoint, Limits, Recovery};
use marketforge_sdk::depth::{Ordered, Side};
use marketforge_subscription::{Binance, Bybit, Okx};
use marketforge_websocket::Message;
use std::time::Duration;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::{oneshot, watch},
    time::timeout,
};
use tokio_tungstenite::{WebSocketStream, accept_async};

const LIMIT: Duration = Duration::from_secs(8);
const ACK: &str = r#"{"id":1,"result":null}"#;
const IMAGE: &str = r#"{"lastUpdateId":10,"bids":[["10","2"]],"asks":[["12","4"]]}"#;
const FIRST: &str = r#"{"s":"X","e":"depthUpdate","E":8,"U":9,"u":11,"b":[["10","3"]],"a":[]}"#;
const NEXT: &str = r#"{"s":"X","e":"depthUpdate","E":9,"U":12,"u":12,"b":[["10","5"]],"a":[]}"#;
const BYBIT: &str = r#"{"success":true,"ret_msg":"subscribe","op":"subscribe","req_id":"1"}"#;
type C = Binding<'static, Fixed, Fixed>;
fn spot() -> C {
    Context {
        instrument: Instrument {
            route: Route {
                exchange: Exchange::Binance,
                market: Market::Spot,
                name: "depth",
                symbol: "X",
                product: None,
                depth: None,
                interval_ms: Some(100),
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
    }
}
fn tree(c: C) -> BTreeBook<C, i64, i64, (), true> {
    BTreeBook::bounded(c, 20)
}

struct Units(u16);
impl Budget for Units {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        let Some(left) = self.0.checked_sub(cost.weight) else {
            return false;
        };
        self.0 = left;
        true
    }
    fn status(&mut self, _: Cost<'_>, status: u16) {
        assert_eq!(status, 200)
    }
    fn response(&mut self, _: Cost<'_>, response: &Response<Vec<u8>>) {
        assert_eq!(response.status(), 200)
    }
}
async fn listener(n: usize) -> (TcpListener, Config) {
    let peer = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = Config {
        peer: Some(peer.local_addr().unwrap()),
        publication_limit: Some(n),
        ..Default::default()
    };
    (peer, config)
}
async fn snapshot(depth: u16) -> (TcpListener, Recovery) {
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let recovery = owner(&http, depth, 128, 65536);
    (http, recovery)
}
fn owner(http: &TcpListener, depth: u16, frames: usize, bytes: usize) -> Recovery {
    Recovery::new(
        Endpoint::Loopback(http.local_addr().unwrap()),
        marketforge_http::Config {
            request_timeout: Duration::from_secs(40),
            ..Default::default()
        },
        Limits {
            depth,
            frames,
            bytes,
            attempts: 1,
            backoff: Duration::ZERO,
            total: Duration::from_secs(45),
        },
    )
    .unwrap()
}
async fn request(http: &TcpListener, path: &str) -> TcpStream {
    let mut socket = http.accept().await.unwrap().0;
    let mut lines = BufReader::new(&mut socket).lines();
    assert_eq!(
        lines.next_line().await.unwrap().unwrap(),
        format!("GET {path} HTTP/1.1")
    );
    let mut decimal = false;
    while let Some(line) = lines.next_line().await.unwrap() {
        if line.is_empty() {
            break;
        }
        decimal |= line.eq_ignore_ascii_case("X-Gate-Size-Decimal: 1");
    }
    assert_eq!(decimal, path.contains("futures"));
    socket
}
async fn reply(mut socket: TcpStream, body: &str) {
    socket
        .write_all(
            format!(
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .as_bytes(),
        )
        .await
        .unwrap();
}
async fn accept(peer: &TcpListener, ack: &str) -> WebSocketStream<TcpStream> {
    let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
    let req = ws.next().await.unwrap().unwrap();
    if ack == ACK {
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&req.into_data()).unwrap(),
            serde_json::json!({"method":"SUBSCRIBE","params":["x@depth@100ms"],"id":1})
        );
    }
    ws.send(Message::text(ack.to_owned())).await.unwrap();
    ws
}
const PATH: &str = "/api/v3/depth?symbol=X&limit=50";
async fn drained(ws: &mut WebSocketStream<TcpStream>) {
    ws.send(Message::Ping(vec![42].into())).await.unwrap();
    assert_eq!(
        ws.next().await.unwrap().unwrap(),
        Message::Pong(vec![42].into())
    );
}
async fn bridge(peer: TcpListener, http: TcpListener, rx: oneshot::Receiver<()>) {
    let mut ws = accept(&peer, ACK).await;
    let socket = request(&http, PATH).await;
    ws.send(Message::text(FIRST)).await.unwrap();
    drained(&mut ws).await;
    reply(socket, IMAGE).await;
    rx.await.unwrap();
    ws.send(Message::text(NEXT)).await.unwrap();
    ws.next().await;
}

#[tokio::test]
async fn five_stores_publish_only_final_recovery_and_next_changes() {
    timeout(LIMIT, async {
        macro_rules! check {
            ($book:expr) => {{
                let (peer, config) = listener(2).await;
                let (http, mut recovery) = snapshot(50).await;
                let mut budget = Units(5);
                let (tx, rx) = oneshot::channel();
                let mut tx = Some(tx);
                let mut events = Vec::new();
                let client = run::<Binance, _, _, _, true>(
                    config,
                    $book,
                    Some(&mut recovery),
                    &mut budget,
                    |event| {
                        match event {
                            Event::Recovering(id) => {
                                assert_eq!(id.generation, 1);
                                events.push(0)
                            }
                            Event::Published {
                                id,
                                book,
                                recovered,
                                changes,
                            } => {
                                assert_eq!(id.generation, 1);
                                let h = book.header().unwrap();
                                assert_eq!(h.context, spot());
                                assert_eq!(
                                    h.coverage,
                                    Coverage::Bounded {
                                        bid_floor: Some(1000),
                                        ask_ceiling: Some(1200)
                                    }
                                );
                                assert_eq!(h.sequence.last, Some(if recovered { 11 } else { 12 }));
                                for (side, want) in [
                                    (Side::Bid, (1000, if recovered { 300 } else { 500 })),
                                    (Side::Ask, (1200, 400)),
                                ] {
                                    let window = book.ordered(side);
                                    assert!(!window.complete);
                                    assert_eq!(
                                        window
                                            .levels
                                            .map(|l| (l.price, l.quantity))
                                            .collect::<Vec<_>>(),
                                        [want]
                                    );
                                }
                                if recovered {
                                    assert!(changes.is_none());
                                    tx.take().unwrap().send(()).unwrap();
                                    events.push(1);
                                } else {
                                    let diff = changes.unwrap();
                                    assert_eq!(diff.len(), 1);
                                    assert_eq!(diff[0].before.unwrap().quantity, 300);
                                    assert_eq!(diff[0].after.unwrap().quantity, 500);
                                    events.push(2);
                                }
                            }
                            Event::Invalidated(id) => {
                                assert_eq!(id.generation, 1);
                                events.push(3)
                            }
                            _ => panic!(),
                        }
                        true
                    },
                );
                let (result, _) = tokio::join!(client, bridge(peer, http, rx));
                assert_eq!(result.unwrap(), 2);
                assert_eq!(events, [0, 1, 2, 3]);
                assert_eq!(budget.0, 0);
            }};
        }
        check!(tree(spot()));
        check!(DenseBook::<_, i64, i64, (), true, true>::new(spot(), 1000, 1200, 100).unwrap());
        check!(DenseBook::<_, i64, i64, (), false, true>::new(spot(), 1000, 1200, 100).unwrap());
        check!(SortedVecBook::<_, i64, i64, (), true, true>::new(spot(), 2).unwrap());
        check!(SortedVecBook::<_, i64, i64, (), false, true>::new(spot(), 2).unwrap());
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn no_partial_recovery_on_bad_tail_overflow_close_or_retirement() {
    timeout(LIMIT, async {
        for action in [
            "bad", "identity", "capacity", "close", "retire", "storm", "bytes",
        ] {
            let (peer, mut config) = listener(1).await;
            let (tx, rx) = watch::channel(config.id.generation);
            config.active = Some(rx);
            let (http, _) = snapshot(50).await;
            let mut recovery = owner(
                &http,
                50,
                if action == "capacity" { 1 } else { 128 },
                if action == "bytes" {
                    FIRST.len()
                } else {
                    65536
                },
            );
            let mut budget = Units(5);
            let mut revoked = false;
            let client = run::<Binance, _, _, _, true>(
                config,
                tree(spot()),
                Some(&mut recovery),
                &mut budget,
                |e| {
                    match e {
                        Event::Recovering(_) => (),
                        Event::Invalidated(_) => revoked = true,
                        _ => panic!("leaked {action}"),
                    }
                    true
                },
            );
            let server = async {
                let mut ws = accept(&peer, ACK).await;
                let socket = request(&http, PATH).await;
                ws.send(Message::text(FIRST)).await.unwrap();
                match action {
                    "bad" | "identity" => {
                        let bad = if action == "identity" {
                            format!(r#"{{"stream":"x@depth@100ms","symbol":"ETH","data":{NEXT}}}"#)
                        } else {
                            "{".to_owned()
                        };
                        ws.send(Message::text(bad)).await.unwrap();
                        drained(&mut ws).await;
                        reply(socket, IMAGE).await;
                    }
                    "capacity" => ws.send(Message::text(NEXT)).await.unwrap(),
                    "close" => ws.close(None).await.unwrap(),
                    "retire" => {
                        drained(&mut ws).await;
                        tx.send(2).unwrap();
                        reply(socket, IMAGE).await;
                    }
                    "storm" => {
                        for _ in 0..65 {
                            if ws.send(Message::Pong(vec![].into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    _ => (),
                }
                ws.next().await;
            };
            let (result, _) = tokio::join!(client, server);
            assert!(revoked);
            match (action, result.unwrap_err()) {
                ("retire", Error::Retired)
                | ("close", Error::Transport(marketforge_websocket::Error::Closed))
                | ("storm", Error::Transport(marketforge_websocket::Error::Backpressure))
                | (
                    "capacity" | "bytes",
                    Error::Recovery(recovery::Failure {
                        error: recovery::Error::Overflow,
                        ..
                    }),
                )
                | (
                    "bad" | "identity",
                    Error::Recovery(recovery::Failure {
                        error: recovery::Error::Decode(_),
                        ..
                    }),
                ) => (),
                other => panic!("{other:?}"),
            }
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn active_heartbeat_progress_while_http_waits() {
    timeout(Duration::from_secs(50),async{
        let (peer,config)=listener(1).await;
        let (http,mut recovery)=snapshot(10000).await;
        let mut budget=Units(1);
        let mut c=spot();
        c.instrument.route=Route{exchange:Exchange::Bybit,name:"orderbook.full",interval_ms:Some(200),..c.instrument.route};
        let server=async{
            let mut ws=accept(&peer,BYBIT).await;
            let socket=request(&http,"/v5/market/full_orderbook?category=spot&symbol=X").await;
            tokio::time::pause();
            tokio::time::advance(Duration::from_secs(20)).await;
            tokio::time::resume();
            assert_eq!(ws.next().await.unwrap().unwrap(),Message::text(r#"{"op":"ping"}"#));
            ws.send(Message::text(r#"{"op":"ping","success":true,"ret_msg":"pong"}"#)).await.unwrap();
            ws.send(Message::text(r#"{"topic":"orderbook.full.X","type":"delta","ts":8,"data":{"s":"X","u":10,"seq":20,"b":[],"a":[]}}"#)).await.unwrap();
            drained(&mut ws).await;
            reply(socket,r#"{"retCode":0,"result":{"s":"X","ts":7,"u":10,"seq":20,"b":[["10","2"]],"a":[["12","4"]]}}"#).await;
            ws.next().await;
        };
        let client=run::<Bybit,_,_,_,true>(config,tree(c),Some(&mut recovery),&mut budget,|event|{
            if let Event::Published{book,recovered,..}=event {
                assert!(recovered);
                assert_eq!(book.header().unwrap().sequence.last,Some(10));
            }
            true
        });
        let (result,_)=tokio::join!(client,server);
        assert_eq!(result.unwrap(),1)
    }).await.unwrap()
}

fn bybit(level: u16) -> C {
    let mut c = spot();
    c.instrument.route = Route {
        exchange: Exchange::Bybit,
        name: "orderbook",
        depth: Some(level),
        interval_ms: Some(if level == 1 { 10 } else { 20 }),
        ..c.instrument.route
    };
    c
}
const ONE: &str = r#"{"topic":"orderbook.1.X","type":"snapshot","ts":10,"data":{"s":"X","u":7,"seq":10,"b":[["10","2"]],"a":[]}}"#;
const FULL: &str = r#"{"topic":"orderbook.50.X","type":"snapshot","ts":10,"data":{"s":"X","u":7,"seq":10,"b":[["10","2"]],"a":[["12","4"]]}}"#;

#[tokio::test]
async fn distinguish_bounded_observations_and_unverified_deltas_on_restart() {
    timeout(LIMIT,async{
        for depth in [1,50]{
            let (peer,config)=listener(if depth==1{1}else{2}).await;
            let mut events=Vec::new();
            let server=async{
                let mut ws=accept(&peer,BYBIT).await;
                if depth==1 {ws.send(Message::text(ONE)).await.unwrap();}
                else{
                    for frame in [
                        FULL,
                        r#"{"topic":"orderbook.50.X","type":"delta","ts":11,"data":{"s":"X","u":8,"seq":11,"b":[["10","7"]],"a":[]}}"#,
                        r#"{"topic":"orderbook.50.X","type":"snapshot","ts":9,"data":{"s":"X","u":1,"seq":9,"b":[],"a":[]}}"#,
                        r#"{"topic":"orderbook.50.X","type":"snapshot","ts":12,"data":{"s":"X","u":1,"seq":12,"b":[["9","6"]],"a":[]}}"#
                    ] {ws.send(Message::text(frame)).await.unwrap();}
                }
                ws.next().await;
            };
            let mut budget=Units(0);
            let client=run::<Bybit,_,_,_,true>(config,tree(bybit(depth)),None,&mut budget,|event|{
                match event{
                    Event::Observation{id,baseline,rows,received_ns}=>{
                        assert_eq!(id.generation,1);
                        assert_eq!(baseline.last,7);
                        assert_eq!(rows[0].1.quantity,200);
                        assert!(received_ns>0);
                        events.push(20)
                    }
                    Event::Invalidated(_)=>events.push(0),
                    Event::Unverified(id)=>{assert_eq!(id.generation,1);events.push(-1)}
                    Event::Published{book,changes,..}=>{
                        assert!(changes.is_none());
                        events.push(book.header().unwrap().sequence.last.unwrap());
                    }
                    _=>panic!()
                }
                true
            });
            let (result,_)=tokio::join!(client,server);
            result.unwrap();
            if depth==1 {assert_eq!(events,[20,0]);}else{assert_eq!(events,[7,0,-1,1,0]);}
        }
    }).await.unwrap()
}

fn okx(rpi: bool) -> C {
    let mut c = spot();
    c.instrument.route = Route {
        exchange: Exchange::Okx,
        name: if rpi { "books-rpi" } else { "books" },
        depth: Some(400),
        ..c.instrument.route
    };
    c
}
const OK_ACK: &str = r#"{"id":"1","event":"subscribe","arg":{"channel":"books","instId":"X"}}"#;
const OK_IMG: &str = r#"{"arg":{"channel":"books","instId":"X"},"action":"snapshot","data":[{"asks":[["12","1","0","2"]],"bids":[["10","2","0","3"]],"ts":"10","seqId":10,"prevSeqId":-1}]}"#;
const OK_GAP: &str = r#"{"arg":{"channel":"books","instId":"X"},"action":"update","data":[{"asks":[],"bids":[],"ts":"11","seqId":12,"prevSeqId":11}]}"#;
#[tokio::test]
async fn independent_rpi_authority_and_ordinary_resubscription() {
    timeout(LIMIT, async {
        let run_pair = |rpi: bool| async move {
            let (peer, mut config) = listener(if rpi { 1 } else { 2 }).await;
            config.id.subscription = u64::from(rpi);
            config.reconnects = 1;
            config.backoff = Duration::from_millis(1);
            let server = async {
                if rpi {
                    let mut ws = accept(&peer, &OK_ACK.replace("books", "books-rpi")).await;
                    ws.send(Message::text(
                        OK_IMG
                            .replace("books", "books-rpi")
                            .replace("\"0\"", "\"1\""),
                    ))
                    .await
                    .unwrap();
                    ws.next().await;
                } else {
                    let mut ws = accept(&peer, OK_ACK).await;
                    ws.send(Message::text(OK_IMG)).await.unwrap();
                    ws.send(Message::text(OK_GAP)).await.unwrap();
                    ws.next().await;
                    let mut ws = accept(&peer, OK_ACK).await;
                    ws.send(Message::text(OK_IMG.replace("\"seqId\":10", "\"seqId\":4")))
                        .await
                        .unwrap();
                    ws.next().await;
                }
            };
            let mut budget = Units(0);
            let mut events = Vec::new();
            let client =
                run::<Okx, _, _, _, true>(config, tree(okx(rpi)), None, &mut budget, |event| {
                    match event {
                        Event::Invalidated(id) => events.push((id.generation, 0)),
                        Event::Recovering(id) => events.push((id.generation, -1)),
                        Event::Published {
                            id,
                            book,
                            recovered,
                            changes,
                        } => {
                            assert_eq!(id.subscription, u64::from(rpi));
                            assert_eq!(recovered, id.generation == 2);
                            assert!(changes.is_none());
                            assert_eq!(book.context(), &okx(rpi));
                            events.push((
                                id.generation,
                                book.header().unwrap().sequence.last.unwrap(),
                            ));
                        }
                        _ => panic!(),
                    }
                    true
                });
            let (result, _) = tokio::join!(client, server);
            result.unwrap();
            events
        };
        let (ordinary, rpi) = tokio::join!(run_pair(false), run_pair(true));
        assert_eq!(ordinary, [(1, 10), (1, 0), (2, -1), (2, 4), (2, 0)]);
        assert_eq!(rpi, [(1, 10), (1, 0)]);
    })
    .await
    .unwrap()
}
#[tokio::test]
async fn invalid_images_capacity_checksum_and_backpressure_fail_closed() {
    timeout(LIMIT, async {
        macro_rules! fail {
            ($book:expr,$message:expr,$error:pat) => {{
                let (peer, config) = listener(1).await;
                let server = async {
                    let mut ws = accept(&peer, OK_ACK).await;
                    ws.send(Message::text($message)).await.unwrap();
                    ws.next().await;
                };
                let mut budget = Units(0);
                let mut revoked = false;
                let mut delivered = false;
                let client = run::<Okx, _, _, _, true>(config, $book, None, &mut budget, |event| {
                    match event {
                        Event::Invalidated(_) => revoked = true,
                        Event::Published { .. } => {
                            delivered = true;
                            return false;
                        }
                        _ => panic!(),
                    }
                    true
                });
                let (result, _) = tokio::join!(client, server);
                let err = result.unwrap_err();
                assert_eq!(delivered, matches!(err, Error::Backpressure));
                assert!(revoked && matches!(err, $error), "{err:?}");
            }};
        }
        let c = okx(false);
        fail!(
            tree(c),
            OK_IMG.replace("\"ts\"", "\"checksum\":17,\"ts\""),
            Error::Integrity(Integrity::Checksum)
        );
        fail!(
            tree(c),
            OK_IMG.replace("books", "books-rpi"),
            Error::Integrity(Integrity::Decode)
        );
        fail!(tree(c), OK_IMG, Error::Backpressure);
        fail!(
            DenseBook::<_, i64, i64, (), true, true>::new(c, 1000, 1100, 100).unwrap(),
            OK_IMG,
            Error::Integrity(Integrity::Mutation(_))
        );
        let extra = OK_IMG.replace("\"bids\":[", "\"bids\":[[\"9\",\"3\",\"0\",\"1\"],");
        fail!(
            SortedVecBook::<_, i64, i64, (), false, true>::new(c, 1).unwrap(),
            extra.clone(),
            Error::Integrity(Integrity::Mutation(marketforge_books::Error::Capacity))
        );
        fail!(
            BTreeBook::<_, i64, i64, (), true>::bounded(c, 1),
            extra,
            Error::Integrity(Integrity::Mutation(marketforge_books::Error::Capacity))
        );
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn incompatible_binding_rejected_before_io() {
    let (_peer, config) = listener(1).await;
    let (http, mut owner) = snapshot(50).await;
    let mut budget = Units(5);
    for c in [okx(false), bybit(1)] {
        let result = run::<Binance, _, _, _, true>(
            Config {
                peer: config.peer,
                ..Default::default()
            },
            tree(c),
            Some(&mut owner),
            &mut budget,
            |_| panic!(),
        )
        .await;
        assert!(matches!(result, Err(Error::Configuration)));
    }
    let result = run::<Okx, _, _, _, true>(
        config,
        tree(okx(false)),
        Some(&mut owner),
        &mut budget,
        |_| panic!(),
    )
    .await;
    assert!(matches!(result, Err(Error::Pair(recovery::Error::Route))));
    assert_eq!(budget.0, 5);
    drop(http);
}

use tokio_tungstenite::tungstenite::handshake::server;
struct DecimalFlag(bool);
impl server::Callback for DecimalFlag {
    fn on_request(
        self,
        request: &server::Request,
        response: server::Response,
    ) -> Result<server::Response, server::ErrorResponse> {
        assert_eq!(
            request
                .headers()
                .get("X-Gate-Size-Decimal")
                .map(|v| v.as_bytes()),
            self.0.then_some(b"1".as_slice())
        );
        Ok(response)
    }
}

async fn executable(
    args: &str,
    frames: Vec<Message>,
    snapshot: Option<(&str, &str, &str)>,
) -> String {
    use std::process::{Command, Stdio};
    let (peer, _) = listener(1).await;
    let (http, _) = listener(1).await;
    let mut command = Command::new(env!("CARGO_BIN_EXE_marketforge-live"));
    command
        .arg("depth")
        .arg(peer.local_addr().unwrap().to_string())
        .args(args.split_whitespace());
    if let Some((settings, _, _)) = snapshot {
        command
            .arg(http.local_addr().unwrap().to_string())
            .args(settings.split_whitespace());
    }
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let server = async {
        let mut ws = tokio_tungstenite::accept_hdr_async(
            peer.accept().await.unwrap().0,
            DecimalFlag(args.starts_with("gate linear ") && args.contains(" json ")),
        )
        .await
        .unwrap();
        assert!(ws.next().await.unwrap().unwrap().is_text());
        for message in frames {
            ws.send(message).await.unwrap();
        }
        if let Some((_, path, body)) = snapshot {
            reply(request(&http, path).await, body).await;
        }
        ws.next().await;
    };
    if timeout(LIMIT, server).await.is_err() {
        let _ = child.kill();
        let log = child.wait_with_output().unwrap();
        panic!("stalled {args}: {}", String::from_utf8_lossy(&log.stderr))
    }
    let log = child.wait_with_output().unwrap();
    assert!(
        log.status.success(),
        "{args}: {}",
        String::from_utf8_lossy(&log.stderr)
    );
    String::from_utf8(log.stdout).unwrap()
}

#[tokio::test]
async fn executable_loopback_across_venues_and_gate_fractional_negotiation() {
    let gate_ack = r#"{"id":1,"channel":"futures.order_book_update","event":"subscribe","error":null,"result":{"status":"success"}}"#;
    let gate_delta = r#"{"channel":"futures.order_book_update","event":"update","result":{"s":"X","l":20,"t":8,"U":11,"u":11,"b":[{"p":"10","s":"1.23"}],"a":[]}}"#;
    let gate_image = r#"{"id":10,"current_us":7,"update_us":6,"bids":[{"p":"10","s":"2.75"}],"asks":[{"p":"12","s":"4"}]}"#;
    let bitget_ack =
        r#"{"event":"subscribe","arg":{"instType":"spot","topic":"books50","symbol":"X"}}"#;
    let bitget_image = r#"{"arg":{"instType":"spot","topic":"books50","symbol":"X"},"action":"snapshot","data":[{"a":[],"b":[["10","2"]],"ts":"8","pseq":0,"seq":12}]}"#;
    for (args, ack, frame, snapshot, expected) in [
        (
            "binance spot depth - 100 json X@1 2 2 50 1",
            ACK,
            FIRST,
            Some(("50 5", PATH, IMAGE)),
            300,
        ),
        (
            "gate linear order_book_update 20 20 json X@1 2 2 50 1",
            gate_ack,
            gate_delta,
            Some((
                "20 1",
                "/api/v4/futures/usdt/order_book?contract=X&limit=20&with_id=true&interval=0",
                gate_image,
            )),
            123,
        ),
        (
            "okx spot books 400 100 json X@1 2 2 400 1",
            OK_ACK,
            OK_IMG,
            None,
            200,
        ),
        (
            "bybit spot orderbook 50 20 json X@1 2 2 50 1",
            BYBIT,
            FULL,
            None,
            200,
        ),
        (
            "bitget spot books50 50 20 json X@1 2 2 50 1",
            bitget_ack,
            bitget_image,
            None,
            200,
        ),
    ] {
        let output = executable(
            args,
            vec![Message::text(ack), Message::text(frame)],
            snapshot,
        )
        .await;
        assert!(
            output.contains(&format!(
                "bid=Present(Level {{ price: 1000, quantity: {expected},"
            )),
            "{output}"
        );
    }
}

#[tokio::test]
async fn executable_b06_original_order_and_application_boundaries() {
    let Some(root) = std::env::var_os("MARKETFORGE_B04_DEPTH_RUN") else {
        eprintln!("Optional B06 directory absent, no authentic replay");
        return;
    };
    // Oracle values use the D02 pinned inventory. Gate OBU images precede ACK.
    let mut count = 0;
    for (connection, args, expected, quantity) in [
        (
            "0051",
            "bitget spot books50 50 20 sbe BTCUSDT@1 8 8 100 1",
            "last: Some(1138268939061)",
            "quantity: 90706700",
        ),
        (
            "0052",
            "bitget spot books1 1 - sbe BTCUSDT@1 8 8 1 1",
            "observation=1138269013778",
            "quantity: 25963700",
        ),
        (
            "0072",
            "gate linear obu 50 20 sbe BTC_USDT@1 8 8 100 1",
            "last: Some(140752750928)",
            "quantity: 1324200000000",
        ),
        (
            "0073",
            "gate linear rpi_obu 50 20 sbe BTC_USDT@1 8 8 100 1",
            "last: Some(140752754122)",
            "quantity: 7447400000000",
        ),
        (
            "0152",
            "binance spot partialDepth 5 100 json BTCUSDT@1 8 8 5 1",
            "observation=105328975725",
            "quantity: 2423000",
        ),
        (
            "0163",
            "bybit spot orderbook 50 20 json BTCUSDT@1 8 8 50 1",
            "last: Some(36063985)",
            "quantity: 30009700",
        ),
        (
            "0177",
            "okx spot books 400 100 json BTC-USDT@1 8 8 400 1",
            "last: Some(87175311006)",
            "quantity: 57000982",
        ),
        (
            "0178",
            "okx spot books-rpi 400 100 json BTC-USDT@1 8 8 400 1",
            "last: Some(87175313299)",
            "quantity: 49486170",
        ),
    ] {
        let frames = (1..=2)
            .map(|i| {
                let bytes = std::fs::read(
                    std::path::Path::new(&root)
                        .join(connection)
                        .join(format!("{i}.bin")),
                )
                .unwrap();
                if args.contains(" sbe ") && (i == 1) == args.starts_with("gate ") {
                    Message::binary(bytes)
                } else {
                    Message::text(String::from_utf8(bytes).unwrap())
                }
            })
            .collect();
        let output = executable(args, frames, None).await;
        assert!(
            output.contains(expected) && output.contains(quantity),
            "{connection}: {output}"
        );
        count += 1;
    }
    eprintln!("B06 executable replay: {count} original confirmation/image pairs");
}

#[tokio::test]
async fn same_socket_gap_reacquires_with_shared_budget_and_monotone_floor() {
    timeout(LIMIT, async {
        for action in ["fresh", "stale", "behind_gap", "refused"] {
            let (peer, config) = listener(2).await;
            let (http, mut recovery) = snapshot(50).await;
            let mut budget = Units(if action == "refused" { 5 } else { 10 });
            let (tx, rx) = oneshot::channel();
            let mut tx = Some(tx);
            let mut history = Vec::new();
            let server = async {
                let mut ws = accept(&peer, ACK).await;
                let socket = request(&http, PATH).await;
                ws.send(Message::text(FIRST)).await.unwrap();
                reply(socket, IMAGE).await;
                rx.await.unwrap();
                ws.send(Message::text(
                    r#"{"s":"X","e":"depthUpdate","E":10,"U":15,"u":15,"b":[],"a":[]}"#,
                ))
                .await
                .unwrap();
                if action != "refused" {
                    let socket = request(&http, PATH).await;
                    let image = if action == "fresh" {
                        IMAGE.replace(":10,", ":16,")
                    } else if action == "behind_gap" {
                        IMAGE.replace(":10,", ":12,")
                    } else {
                        IMAGE.replace(":10,", ":7,")
                    };
                    let frame = if action == "fresh" {
                        FIRST.replace(":9,", ":16,").replace(":11,", ":17,")
                    } else if action == "behind_gap" {
                        FIRST.replace(":9,", ":12,").replace(":11,", ":13,")
                    } else {
                        FIRST.replace(":9,", ":7,").replace(":11,", ":8,")
                    };
                    ws.send(Message::text(frame)).await.unwrap();
                    reply(socket, &image).await;
                }
                ws.next().await;
            };
            let client = run::<Binance, _, _, _, true>(
                config,
                tree(spot()),
                Some(&mut recovery),
                &mut budget,
                |event| {
                    match event {
                        Event::Recovering(_) => history.push(-1),
                        Event::Invalidated(_) => history.push(0),
                        Event::Published {
                            id,
                            book,
                            recovered,
                            changes,
                        } => {
                            assert_eq!(id.generation, 1);
                            assert!(recovered && changes.is_none());
                            history.push(book.header().unwrap().sequence.last.unwrap());
                            if let Some(tx) = tx.take() {
                                tx.send(()).unwrap();
                            }
                        }
                        _ => panic!(),
                    }
                    true
                },
            );
            let (result, _) = tokio::join!(client, server);
            assert_eq!(budget.0, 0);
            match action {
                "fresh" => {
                    assert_eq!(result.unwrap(), 2);
                    assert_eq!(history, [-1, 11, 0, -1, 17, 0]);
                }
                _ => {
                    assert_eq!(history, [-1, 11, 0, -1, 0]);
                    match (action, result.unwrap_err()) {
                        (
                            "refused",
                            Error::Recovery(recovery::Failure {
                                error: recovery::Error::Budget,
                                ..
                            }),
                        )
                        | (
                            "stale" | "behind_gap",
                            Error::Recovery(recovery::Failure {
                                error: recovery::Error::Integrity(Integrity::Unmatched),
                                ..
                            }),
                        ) => (),
                        other => panic!("{other:?}"),
                    }
                }
            }
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn dropped_session_revokes_and_cancels_snapshot() {
    timeout(LIMIT, async {
        let (peer, config) = listener(1).await;
        let (http, mut recovery) = snapshot(50).await;
        let mut budget = Units(5);
        let mut revoked = false;
        {
            let client = run::<Binance, _, _, _, true>(
                config,
                tree(spot()),
                Some(&mut recovery),
                &mut budget,
                |event| {
                    match event {
                        Event::Recovering(_) => (),
                        Event::Invalidated(_) => revoked = true,
                        _ => panic!(),
                    }
                    true
                },
            );
            let peer = async {
                let mut ws = accept(&peer, ACK).await;
                let socket = request(&http, PATH).await;
                ws.send(Message::text(FIRST)).await.unwrap();
                drained(&mut ws).await;
                (socket, ws)
            };
            tokio::select! {
                result=client=>panic!("completed early {result:?}"),
                _=peer=>()
            }
        }
        assert!(revoked);
        assert_eq!(budget.0, 0);
        assert_eq!(
            recovery.failed_transmission(),
            Some(marketforge_sdk::Transmission::Uncertain)
        );
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn sustained_socket_input_progresses_with_http_and_only_releases_final_baseline() {
    timeout(LIMIT, async {
        let (peer, config) = listener(1).await;
        let (http, mut recovery) = snapshot(50).await;
        let mut budget = Units(5);
        let server = async {
            let mut ws = accept(&peer, ACK).await;
            // Keep the socket ready across multiple D09 bursts. The HTTP
            // request and a transport reply must both progress before the body.
            let (socket, ()) = tokio::join!(request(&http, PATH), async {
                for _ in 0..64 {
                    ws.feed(Message::text(FIRST)).await.unwrap();
                }
                ws.send(Message::text(NEXT)).await.unwrap();
                drained(&mut ws).await;
            });
            reply(socket, IMAGE).await;
            ws.next().await;
        };
        let client = run::<Binance, _, _, _, true>(
            config,
            tree(spot()),
            Some(&mut recovery),
            &mut budget,
            |event| {
                if let Event::Published {
                    book,
                    recovered,
                    changes,
                    ..
                } = event
                {
                    assert!(recovered && changes.is_none());
                    assert_eq!(book.header().unwrap().sequence.last, Some(12));
                }
                true
            },
        );
        let (result, _) = tokio::join!(client, server);
        assert_eq!(result.unwrap(), 1);
    })
    .await
    .unwrap()
}

#[cfg(all(feature = "ordering", feature = "diagnostics"))]
#[path = "combined/depth.rs"]
mod combined;

#[path = "combined/analytics.rs"]
mod analytics;

#[tokio::test]
async fn gate_null_delta_revokes_without_publication() {
    for (name, prefix) in [("obu", "ob"), ("rpi_obu", "rpi_ob")] {
        for sides in [
            r#""a":null,"b":[["10","3"]]"#,
            r#""b":null,"a":[["12","4"]]"#,
        ] {
            let (peer, config) = listener(2).await;
            let mut context = spot();
            let r = &mut context.instrument.route;
            r.exchange = Exchange::GateIo;
            r.name = name;
            r.depth = Some(50);
            r.interval_ms = Some(20);
            let mut events = vec![];
            let mut budget = Units(0);
            let client = run::<marketforge_subscription::GateIo, _, _, _, true>(
                config,
                tree(context),
                None,
                &mut budget,
                |event| {
                    match event {
                        Event::Published { book, .. } => {
                            events.push(book.header().unwrap().sequence.last.unwrap())
                        }
                        Event::Invalidated(_) => events.push(0),
                        _ => panic!(),
                    }
                    true
                },
            );
            let server = async {
                let ack = format!(
                    r#"{{"id":1,"channel":"spot.{name}","event":"subscribe","error":null,"result":{{"status":"success"}}}}"#
                );
                let mut ws = accept(&peer, &ack).await;
                for data in [
                    r#""full":true,"u":7,"a":[["12","1"]],"b":[["10","2"]]"#.to_owned(),
                    format!(r#""U":8,"u":8,{sides}"#),
                ] {
                    ws.send(Message::text(format!(r#"{{"channel":"spot.{name}","event":"update","result":{{"t":72,"s":"{prefix}.X.50",{data}}}}}"#))).await.unwrap();
                }
                ws.next().await;
            };
            let (result, _) = timeout(LIMIT, async { tokio::join!(client, server) })
                .await
                .unwrap();
            assert_eq!(events, [7, 0], "{result:?}");
            assert!(result.is_err());
        }
    }
}

#[tokio::test]
async fn positional_depth_argument_revokes_without_publication() {
    timeout(LIMIT, async {
        let (peer,config)=listener(2).await;
        let mut budget=Units(0);
        let mut events=vec![];
        let client=run::<Okx,_,_,_,true>(config,tree(okx(false)),None,&mut budget,|event|{
            match event{
                Event::Published{book,changes,..}=>{
                    assert!(changes.is_none());
                    events.push(book.header().unwrap().sequence.last.unwrap());
                }
                Event::Invalidated(_)=>events.push(0),
                _=>panic!(),
            }
            true
        });
        let server=async{
            let mut socket=accept(&peer,OK_ACK).await;
            socket.send(Message::text(OK_IMG)).await.unwrap();
            socket.send(Message::text(r#"{"arg":[null,null,null,"books","X"],"action":"update","data":[{"asks":[],"bids":[["10","5","0","3"]],"ts":"11","seqId":11,"prevSeqId":10}]}"#)).await.unwrap();
            socket.next().await;
        };
        let (result,_)=tokio::join!(client,server);
        assert_eq!(events,[10,0]);
        assert!(matches!(result,Err(Error::Integrity(Integrity::Decode))));
    }).await.unwrap()
}

#[tokio::test]
async fn conflicting_wrapper_revokes_recovered_book_before_reconnect() {
    timeout(LIMIT, async {
        for generation in [1, 2] {
            let (peer, mut config) = listener(2).await;
            config.id.generation = generation;
            let (http, mut recovery) = snapshot(50).await;
            let mut budget = Units(5);
            let mut history = Vec::new();
            let (tx, rx) = oneshot::channel();
            let mut signal = Some(tx);
            let client = run::<Binance, _, _, _, true>(
                config,
                tree(spot()),
                Some(&mut recovery),
                &mut budget,
                |event| {
                    match event {
                        Event::Recovering(_) => history.push(None),
                        Event::Published { book, .. } => {
                            history.push(book.header().unwrap().sequence.last);
                            if let Some(tx) = signal.take() {
                                tx.send(()).unwrap();
                            }
                        }
                        Event::Invalidated(id) => {
                            assert_eq!(id.generation, generation);
                            history.push(None);
                        }
                        _ => panic!(),
                    }
                    true
                },
            );
            let server = async {
                let mut ws = accept(&peer, ACK).await;
                let socket = request(&http, PATH).await;
                ws.send(Message::text(FIRST)).await.unwrap();
                drained(&mut ws).await;
                reply(socket, IMAGE).await;
                rx.await.unwrap();
                let symbol = if generation == 1 { "ETH" } else { "X" };
                ws.send(Message::text(format!(
                    r#"{{"stream":"x@depth@100ms","s":"{symbol}","data":{NEXT}}}"#
                )))
                .await
                .unwrap();
                ws.next().await;
            };
            let (result, ()) = tokio::join!(client, server);
            if generation == 1 {
                assert!(
                    matches!(result, Err(Error::Integrity(Integrity::Decode))),
                    "{result:?}"
                );
                assert_eq!(history, [None, Some(11), None]);
            } else {
                assert_eq!(result.unwrap(), 2);
                assert_eq!(history, [None, Some(11), Some(12), None]);
            }
        }
    })
    .await
    .unwrap()
}
