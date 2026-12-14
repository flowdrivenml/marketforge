use futures_util::stream::{self, StreamExt};
use marketforge_books::BTreeBook;
use marketforge_conformance::http::{head, peer};
use marketforge_depth::{
    Context, Coverage,
    Denomination::{self, Native},
};
use marketforge_depth_decoding::{
    Catalog, Decoder, Encoding,
    Exchange::{self, *},
    Fixed, Instrument,
    Market::{self, *},
    Route, Selection,
};
use marketforge_http::{Config, Response};
use marketforge_integrity::{Binding, Decision, Error as Integrity, Status, Stream};
use marketforge_recovery::*;
use marketforge_sdk::{
    Transmission,
    depth::{Exact, Liquidity, Side::*},
};
use std::time::{Duration, Instant};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::mpsc,
    time::timeout,
};

const ID: StreamId = StreamId {
    subscription: 11,
    generation: 7,
};
const DEADLINE: Duration = Duration::from_secs(3);
const IMAGE: &str = r#"{"lastUpdateId":10,"bids":[["10","2"]],"asks":[["12","4"]]}"#;
const FIRST: &[u8] = br#"{"s":"X","e":"depthUpdate","E":8,"U":9,"u":11,"b":[["10","3"]],"a":[]}"#;
const BAD: &[u8] = br#"{"s":"X","e":"depthUpdate","E":8,"U":13,"u":14,"b":[["10","9"]],"a":[]}"#;
type C = Binding<'static, Fixed, Fixed>;
type TestStream = Stream<'static, BTreeBook<C>, Fixed, Fixed>;
fn stream(route: Route<'static>, native: Denomination) -> TestStream {
    let context = Context {
        instrument: Instrument {
            route,
            revision: 9,
            native,
            contract: None,
        },
        price: Fixed::new(1).unwrap(),
        quantity: Fixed::new(2).unwrap(),
        denomination: native,
    };
    TestStream::new(BTreeBook::new(context), context, ID.generation).unwrap()
}
fn route(exchange: Exchange, market: Market) -> Route<'static> {
    let (name, depth, ms) = match exchange {
        Binance => ("depth", None, 100),
        Bybit => ("orderbook.full", None, 200),
        GateIo => ("order_book_update", Some(20), 20),
        _ => unreachable!(),
    };
    Route {
        exchange,
        market,
        name,
        symbol: "X",
        product: None,
        depth,
        interval_ms: Some(ms),
        rest: false,
        encoding: Encoding::Json,
    }
}
fn spot() -> TestStream {
    stream(route(Binance, Spot), Native)
}
fn limits() -> Limits {
    Limits {
        depth: 20,
        frames: 10,
        bytes: 16384,
        attempts: 1,
        backoff: Duration::from_millis(1),
        total: Duration::from_secs(2),
    }
}
fn client(listener: &TcpListener, l: Limits) -> Recovery {
    Recovery::new(
        Endpoint::Loopback(listener.local_addr().unwrap()),
        Config {
            max_response_bytes: 2048,
            ..Default::default()
        },
        l,
    )
    .unwrap()
}
fn input(bytes: impl Into<Vec<u8>>) -> Input {
    Input::Frame {
        stream: ID,
        bytes: bytes.into(),
        received_ns: 700,
    }
}
fn ok(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
async fn serve(listener: &TcpListener, response: &str) -> String {
    let (mut tcp, _) = listener.accept().await.unwrap();
    let request = head(&mut tcp).await;
    tcp.write_all(response.as_bytes()).await.unwrap();
    request
}
#[derive(Default)]
struct Ledger {
    costs: Vec<(Attempt, u16)>,
    statuses: Vec<u16>,
    complete: usize,
    deny: bool,
    after: Option<mpsc::Sender<Input>>,
    tail: Option<Input>,
}
impl Budget for Ledger {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        self.costs.push((cost.attempt, cost.weight));
        !self.deny
    }
    fn status(&mut self, _: Cost<'_>, status: u16) {
        self.statuses.push(status)
    }
    fn response(&mut self, _: Cost<'_>, _: &Response<Vec<u8>>) {
        self.complete += 1;
        if let Some(tx) = &self.after {
            tx.try_send(input(FIRST)).unwrap();
            if let Some(tail) = self.tail.take() {
                tx.try_send(tail).unwrap();
            }
        }
    }
}
async fn exchange(
    s: &mut TestStream,
    l: Limits,
    frames: Vec<Input>,
    response: String,
) -> (Result<Attempt, Failure>, Ledger, String) {
    let (listener, _) = peer().await;
    let mut c = client(&listener, l);
    let mut budget = Ledger::default();
    let mut inputs = stream::iter(frames).chain(stream::pending());
    let (result, req) = timeout(DEADLINE, async {
        tokio::join!(
            c.run(s, ID, &mut inputs, &mut budget),
            serve(&listener, &response)
        )
    })
    .await
    .unwrap();
    (result, budget, req)
}
fn gate_sbe(id: i64, q: i64) -> Vec<u8> {
    let mut v = vec![36, 0, 5, 0, 1, 0, 1, 0];
    v.extend(42i64.to_le_bytes());
    v.push(2);
    v.extend(40i64.to_le_bytes());
    v.extend(id.to_le_bytes());
    v.extend(id.to_le_bytes());
    v.extend([0, 0, 20]);
    v.extend([16, 0, 0, 0, 16, 0, 1, 0]);
    v.extend(10i64.to_le_bytes());
    v.extend(q.to_le_bytes());
    for x in ["futures.order_book_update", "X"] {
        v.push(x.len() as u8);
        v.extend(x.as_bytes());
    }
    v
}

fn assert_levels(s: &TestStream, id: i128, bid: i64) {
    let b = s.authoritative().unwrap();
    assert_eq!(s.baseline().unwrap().last, id);
    assert_eq!(
        b.header().unwrap().coverage,
        Coverage::Bounded {
            bid_floor: Some(100),
            ask_ceiling: Some(120)
        }
    );
    assert!(matches!(b.exact(Bid,&100),Liquidity::Present(l) if l.quantity==bid));
    assert!(matches!(b.exact(Ask,&120),Liquidity::Present(l) if l.quantity==400));
    assert!(matches!(b.exact(Bid, &90), Liquidity::Unknown));
}
#[tokio::test]
async fn each_bridge_exact_request_and_subsequent_update() {
    let mut rpi = route(Binance, Linear);
    rpi.name = "rpiDepth";
    rpi.interval_ms = Some(500);
    let mut binary = route(GateIo, Linear);
    binary.encoding = Encoding::Sbe {
        schema_id: 1,
        version: 1,
    };
    for (r, depth, weight, target) in [
        (
            route(Binance, Spot),
            20,
            5,
            "/api/v3/depth?symbol=X&limit=20",
        ),
        (
            route(Binance, Linear),
            20,
            2,
            "/fapi/v1/depth?symbol=X&limit=20",
        ),
        (
            route(Binance, Inverse),
            20,
            2,
            "/dapi/v1/depth?symbol=X&limit=20",
        ),
        (rpi, 1000, 20, "/fapi/v1/rpiDepth?symbol=X&limit=1000"),
        (
            route(GateIo, Spot),
            20,
            1,
            "/api/v4/spot/order_book?currency_pair=X&limit=20&with_id=true&interval=0",
        ),
        (
            route(GateIo, Linear),
            20,
            1,
            "/api/v4/futures/usdt/order_book?contract=X&limit=20&with_id=true&interval=0",
        ),
        (
            binary,
            20,
            1,
            "/api/v4/futures/usdt/order_book?contract=X&limit=20&with_id=true&interval=0",
        ),
        (
            route(GateIo, Inverse),
            20,
            1,
            "/api/v4/futures/btc/order_book?contract=X&limit=20&with_id=true&interval=0",
        ),
        (
            route(Bybit, Spot),
            10000,
            1,
            "/v5/market/full_orderbook?category=spot&symbol=X",
        ),
        (
            route(Bybit, Linear),
            10000,
            1,
            "/v5/market/full_orderbook?category=linear&symbol=X",
        ),
        (
            route(Bybit, Inverse),
            10000,
            1,
            "/v5/market/full_orderbook?category=inverse&symbol=X",
        ),
    ] {
        let body = match (r.exchange, r.market) {
            (Binance, Spot) => IMAGE,
            (Binance, _) => {
                r#"{"lastUpdateId":10,"E":7,"T":6,"bids":[["10","2"]],"asks":[["12","4"]]}"#
            }
            (GateIo, Spot) => {
                r#"{"id":10,"current":7,"update":6,"bids":[["10","2"]],"asks":[["12","4"]]}"#
            }
            (GateIo, _) => {
                r#"{"id":10,"current_us":7,"update_us":6,"bids":[{"p":"10","s":"2.75"}],"asks":[{"p":"12","s":"4"}]}"#
            }
            (Bybit, _) => {
                r#"{"retCode":0,"result":{"s":"X","ts":7,"u":10,"seq":20,"b":[["10","2"]],"a":[["12","4"]]}}"#
            }
            _ => unreachable!(),
        };
        let delta = |id: i64, q: i64| {
            match r.exchange{
            Binance=>format!(r#"{{"s":"X","e":"depthUpdate","E":8,"T":7,"U":{},"u":{id},"pu":{},"b":[["10","{q}"]],"a":[]}}"#,if id==11{9}else{id},if id==11{8}else{11}).into_bytes(),
            Bybit=>format!(r#"{{"topic":"orderbook.full.X","type":"delta","ts":8,"data":{{"s":"X","u":{id},"seq":{},"b":[["10","{q}"]],"a":[]}}}}"#,id*2).into_bytes(),
            GateIo if r.encoding!=Encoding::Json=>gate_sbe(id,q),
            GateIo=> {
                let (prefix,edit)=if r.market==Spot{("spot",format!(r#"["10","{q}"]"#))}else{("futures",format!(r#"{{"p":"10","s":"{q}"}}"#))};
                format!(r#"{{"channel":"{prefix}.order_book_update","event":"update","result":{{"s":"X","l":20,"t":8,"U":{id},"u":{id},"b":[{edit}],"a":[]}}}}"#).into_bytes()
            }
            _=>unreachable!(),
        }
        };
        let mut s = stream(r, Native);
        let mut frames = vec![];
        if r.exchange == Bybit {
            frames.push(input(delta(10, 9)));
        }
        frames.push(input(delta(11, 3)));
        let (attempt, budget, request) =
            exchange(&mut s, Limits { depth, ..limits() }, frames, ok(body)).await;
        assert!(
            request.starts_with(&format!("GET {target} HTTP/1.1\r\n")),
            "{request}"
        );
        assert_eq!(
            request.contains("x-gate-size-decimal: 1"),
            r.exchange == GateIo && r.market != Spot
        );
        assert_eq!(budget.costs, [(attempt.unwrap(), weight)]);
        assert_eq!(budget.statuses, [200]);
        assert_eq!(budget.complete, 1);
        assert_levels(&s, 11, 300);
        assert_eq!(
            s.authoritative().unwrap().header().unwrap().received_ns,
            Some(700)
        );
        let decoder = Decoder::websocket(
            &Catalog::load().unwrap(),
            r.exchange,
            r.market,
            Selection {
                name: r.name,
                symbol: r.symbol,
                depth: r.depth,
                interval_ms: r.interval_ms,
                encoding: r.encoding,
                product: r.product,
            },
        )
        .unwrap();
        assert_eq!(
            s.receive(ID.generation, decoder.decode(&delta(12, 5)), 800),
            Ok(Decision::Update)
        );
        assert_levels(&s, 12, 500);
    }
}

fn unavailable(s: &TestStream) {
    assert!(matches!(s.status(), Status::Invalid(_)));
    assert!(s.baseline().is_none() && s.authoritative().is_none() && s.unverified().is_none());
}

#[tokio::test]
async fn bad_tail_and_resets_never_publish() {
    let mut other = spot();
    exchange(&mut other, limits(), vec![input(FIRST)], ok(IMAGE))
        .await
        .0
        .unwrap();
    let mut s = spot();
    for bad in [
        BAD,
        b"garbage",
        br#"{"s":"X","e":"depthUpdate","E":8,"U":12,"u":12,"b":[["9","9"]],"a":[]}"#,
    ] {
        let f = exchange(&mut s, limits(), vec![input(FIRST), input(bad)], ok(IMAGE))
            .await
            .0
            .unwrap_err();
        assert!(matches!(
            f.error,
            Error::Integrity(Integrity::Gap | Integrity::Mutation(_)) | Error::Decode(_)
        ));
        unavailable(&s);
    }
    let mut s = stream(route(Bybit, Spot), Native);
    let valid = r#"{"retCode":0,"result":{"s":"X","ts":7,"u":10,"seq":20,"b":[["10","2"]],"a":[["12","4"]]}}"#;
    let matched=br#"{"topic":"orderbook.full.X","type":"delta","ts":8,"data":{"s":"X","u":10,"seq":20,"b":[],"a":[]}}"#;
    let reset=br#"{"topic":"orderbook.full.X","type":"delta","ts":9,"data":{"s":"X","u":1,"seq":21,"b":[],"a":[]}}"#;
    for frames in [vec![input(reset)], vec![input(matched), input(reset)]] {
        let f = exchange(
            &mut s,
            Limits {
                depth: 10000,
                ..limits()
            },
            frames,
            ok(valid),
        )
        .await
        .0
        .unwrap_err();
        assert!(matches!(f.error, Error::Integrity(Integrity::Reset)));
        unavailable(&s);
    }
    for body in [
        valid.replace(r#""s":"X""#, r#""s":"Y""#),
        valid.replace(r#""retCode":0"#, r#""retCode":10006"#),
        valid
            .replace(r#"["10","2"]"#, "")
            .replace(r#"["12","4"]"#, ""),
    ] {
        let f = exchange(
            &mut s,
            Limits {
                depth: 10000,
                ..limits()
            },
            vec![input(matched)],
            ok(&body),
        )
        .await
        .0
        .unwrap_err();
        assert!(matches!(
            f.error,
            Error::Decode(_) | Error::Integrity(Integrity::Binding)
        ));
        unavailable(&s);
    }
    assert_levels(&other, 11, 300);
}

#[tokio::test]
async fn gate_full_replaces_candidate_during_acquisition() {
    let mut s = stream(route(GateIo, Spot), Native);
    let image = r#"{"id":10,"current":7,"update":6,"bids":[["10","2"]],"asks":[["12","1"]]}"#;
    let full=br#"{"channel":"spot.order_book_update","event":"update","result":{"s":"X","l":20,"t":8,"full":true,"u":22,"b":[["10","8"]],"a":[["12","4"]]}}"#;
    exchange(&mut s, limits(), vec![input(full)], ok(image))
        .await
        .0
        .unwrap();
    assert_levels(&s, 22, 800);
    for field in [r#""currency_pair":"Y""#, r#""label":"TOO_BUSY""#] {
        let body = image.replace("{", &format!("{{{field},"));
        let e = exchange(&mut s, limits(), vec![input(full)], ok(&body))
            .await
            .0
            .unwrap_err();
        assert!(matches!(e.error, Error::Decode(_)));
        unavailable(&s);
    }
}

#[tokio::test]
async fn reject_corrupt_incomplete_and_refused_successes() {
    let mut s = spot();
    let l = Limits {
        attempts: 2,
        ..limits()
    };
    let not_json = ok("{bad");
    let wrong_symbol = ok(&IMAGE.replace("{", r#"{"symbol":"Y","#));
    let api_error = ok(&IMAGE.replace("{", r#"{"code":-1,"msg":"slow down","#));
    for raw in [not_json, wrong_symbol, api_error] {
        let (r, b, _) = exchange(&mut s, l, vec![input(FIRST)], raw).await;
        assert!(matches!(r.unwrap_err().error, Error::Decode(_)));
        assert_eq!(b.costs.len(), 1);
        unavailable(&s);
    }
    for raw in [
        format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{IMAGE}"),
        ok(IMAGE).replace("Connection:", "Content-Range: bytes 0-5/80\r\nConnection:"),
        ok(IMAGE).replace("Connection:", "Content-Encoding: gzip\r\nConnection:"),
    ] {
        let f = exchange(&mut s, l, vec![], raw).await.0.unwrap_err();
        assert!(matches!(f.error, Error::Framing));
        unavailable(&s);
    }
    for code in [206, 301, 403, 418, 429, 503] {
        let (r, b, _) = exchange(
            &mut s,
            l,
            vec![input(FIRST)],
            ok(IMAGE).replace("200 OK", &format!("{code} Denied\r\nRetry-After: 120")),
        )
        .await;
        assert!(matches!(r.unwrap_err().error,Error::Status(n) if n==code));
        assert_eq!(b.statuses, [code]);
        assert_eq!(b.costs.len(), 1);
        unavailable(&s);
    }
    for length in [100, 2049] {
        let (r, b, _) = exchange(
            &mut s,
            l,
            vec![input(FIRST)],
            format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n{IMAGE}"),
        )
        .await;
        let f = r.unwrap_err();
        assert_eq!(f.transmission, Some(Transmission::Uncertain));
        assert!(matches!(f.error, Error::Transport(_)));
        assert_eq!(b.statuses, [200]);
        assert_eq!(b.complete, 0);
        assert_eq!(b.costs.len(), 1);
        unavailable(&s);
    }
    let f = exchange(
        &mut s,
        Limits { depth: 1, ..l },
        vec![],
        ok(&IMAGE.replace(r#"["10","2"]"#, r#"["10","2"],["9","2"]"#)),
    )
    .await
    .0
    .unwrap_err();
    assert!(matches!(f.error, Error::Integrity(Integrity::Binding)));
    unavailable(&s);
}

#[tokio::test]
async fn ownership_bounds_count_and_actual_backing_storage() {
    let (listener, _) = peer().await;
    let mut big = Vec::with_capacity(4096);
    big.extend(FIRST);
    for (bytes, frames, inputs) in [
        (2048, 2, vec![input(big)]),
        (FIRST.len(), 2, vec![input(FIRST)]),
        (4096, 1, vec![input(FIRST), input(BAD)]),
    ] {
        let mut s = spot();
        let mut c = client(
            &listener,
            Limits {
                bytes,
                frames,
                ..limits()
            },
        );
        let mut u = stream::iter(inputs).chain(stream::pending());
        let f = c
            .run(&mut s, ID, &mut u, &mut Ledger::default())
            .await
            .unwrap_err();
        assert!(matches!(f.error, Error::Overflow));
        unavailable(&s);
    }
}

#[tokio::test]
async fn invalid_routes_units_limits_and_budget_refusal_send_nothing() {
    let (listener, _) = peer().await;
    let mut ws = route(GateIo, Spot);
    ws.name = "obu";
    ws.depth = Some(50);
    let mut rpi = route(Binance, Linear);
    rpi.name = "rpiDepth";
    rpi.interval_ms = Some(500);
    for (r, depth, native) in [
        (ws, 50, Native),
        (route(GateIo, Spot), 50, Native),
        (rpi, 500, Native),
        (route(Bybit, Inverse), 100, Native),
        (route(Binance, Linear), 51, Native),
        (route(GateIo, Linear), 20, Denomination::Base),
    ] {
        let mut s = stream(r, native);
        let mut c = client(&listener, Limits { depth, ..limits() });
        let mut b = Ledger::default();
        let f = c
            .run(&mut s, ID, &mut stream::pending(), &mut b)
            .await
            .unwrap_err();
        assert!(matches!(f.error, Error::Route | Error::Units));
        assert!(b.costs.is_empty());
        unavailable(&s);
    }
    let mut s = spot();
    let mut c = client(
        &listener,
        Limits {
            attempts: 3,
            ..limits()
        },
    );
    let mut b = Ledger {
        deny: true,
        ..Default::default()
    };
    let f = c
        .run(&mut s, ID, &mut stream::pending(), &mut b)
        .await
        .unwrap_err();
    assert!(matches!(f.error, Error::Budget));
    assert_eq!(b.costs.len(), 1);
    assert_eq!(f.transmission, Some(Transmission::NotSent));
    assert!(
        listener
            .poll_accept(&mut std::task::Context::from_waker(std::task::Waker::noop()))
            .is_pending()
    );
    unavailable(&s);
}

#[tokio::test]
async fn post_response_link_and_current_generation_only() {
    let (listener, _) = peer().await;
    let mut s = spot();
    let mut c = client(&listener, limits());
    let (tx, mut rx) = mpsc::channel(8);
    let old = StreamId {
        generation: 6,
        ..ID
    };
    tx.try_send(Input::Interrupt(old)).unwrap();
    tx.try_send(Input::Frame {
        stream: old,
        bytes: b"stale".to_vec(),
        received_ns: 4,
    })
    .unwrap();
    let mut b = Ledger {
        after: Some(tx),
        ..Default::default()
    };
    let mut u = stream::poll_fn(|cx| rx.poll_recv(cx));
    let image = ok(IMAGE);
    let (result, _) = timeout(DEADLINE, async {
        tokio::join!(c.run(&mut s, ID, &mut u, &mut b), serve(&listener, &image))
    })
    .await
    .unwrap();
    result.unwrap();
    assert_levels(&s, 11, 300);
    let f = c.run(&mut s, old, &mut u, &mut b).await.unwrap_err();
    assert!(matches!(f.error, Error::Integrity(Integrity::Generation)));
    assert_eq!(b.costs.len(), 1);
    assert_levels(&s, 11, 300);
    // Disabled recovery chooses D08 invalidation alone, with no HTTP work.
    s.interrupt(ID.generation).unwrap();
    assert!(s.authoritative().is_none());
}

#[tokio::test]
async fn failed_link_cannot_retry_past_an_unexamined_buffered_tail() {
    let mut s = spot();
    let (result, budget, _) = exchange(
        &mut s,
        Limits {
            attempts: 2,
            ..limits()
        },
        vec![input(BAD), input(b"malformed tail")],
        ok(IMAGE),
    )
    .await;
    assert!(matches!(
        result.unwrap_err().error,
        Error::Integrity(Integrity::Unmatched)
    ));
    assert_eq!(budget.costs.len(), 1);
    unavailable(&s);
}

#[tokio::test]
async fn fresh_buffer_and_request_on_retry_or_exhaustion() {
    for (valid, catch_up) in [(true, true), (true, false), (false, false)] {
        let (listener, _) = peer().await;
        let mut s = spot();
        let mut c = client(
            &listener,
            Limits {
                attempts: 2,
                ..limits()
            },
        );
        let (tx, mut rx) = mpsc::channel(4);
        tx.try_send(input(BAD)).unwrap();
        let mut b = Ledger {
            after: Some(tx),
            // BAD exposed update 14. Even a fresh link through 11 alone
            // cannot cover that position on this subscription.
            tail: catch_up.then(|| {
                input(br#"{"s":"X","e":"depthUpdate","E":9,"U":12,"u":14,"b":[["10","9"]],"a":[]}"#)
            }),
            ..Default::default()
        };
        let mut u = stream::poll_fn(|cx| rx.poll_recv(cx));
        let peer = async {
            serve(&listener, &ok(IMAGE)).await;
            serve(
                &listener,
                &ok(&IMAGE.replace(":10,", if valid { ":10," } else { ":7," })),
            )
            .await;
        };
        let (result, _) = timeout(DEADLINE, async {
            tokio::join!(c.run(&mut s, ID, &mut u, &mut b), peer)
        })
        .await
        .unwrap();
        assert_eq!(b.costs.len(), 2);
        assert_ne!(b.costs[0].0.request, b.costs[1].0.request);
        assert_eq!(b.costs[1].0.number, 2);
        if catch_up {
            assert_eq!(result.unwrap(), b.costs[1].0);
            assert_levels(&s, 14, 900);
        } else {
            assert!(matches!(
                result.unwrap_err().error,
                Error::Integrity(Integrity::Unmatched)
            ));
            unavailable(&s);
        }
    }
}

#[tokio::test]
async fn interrupted_io_and_expiry_do_not_retry_uncertain_transmissions() {
    for interrupt in [true, false] {
        let (listener, _) = peer().await;
        let mut c = client(
            &listener,
            Limits {
                attempts: 2,
                total: Duration::from_millis(250),
                ..limits()
            },
        );
        let mut s = spot();
        let mut b = Ledger::default();
        let (tx, mut rx) = mpsc::channel(4);
        let mut u = stream::poll_fn(|cx| rx.poll_recv(cx));
        let stall = async {
            let (mut tcp, _) = listener.accept().await.unwrap();
            head(&mut tcp).await;
            tcp.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{")
                .await
                .unwrap();
            tx.send(input(FIRST)).await.unwrap();
            if interrupt {
                tx.send(Input::Interrupt(ID)).await.unwrap();
            }
            let _ = tcp.read_u8().await.unwrap_err();
        };
        let (result, _) = timeout(DEADLINE, async {
            tokio::join!(c.run(&mut s, ID, &mut u, &mut b), stall)
        })
        .await
        .unwrap();
        let f = result.unwrap_err();
        if interrupt {
            assert!(matches!(f.error, Error::Interrupted));
        } else {
            assert!(matches!(f.error, Error::Expired));
        }
        assert_eq!(b.costs.len(), 1);
        assert_eq!(f.transmission, Some(Transmission::Uncertain));
        unavailable(&s);
    }
}

#[tokio::test]
async fn dropped_request_cannot_install_late_body_in_successor() {
    let (listener, _) = peer().await;
    let mut c = client(&listener, limits());
    let mut s = spot();
    let mut b = Ledger::default();
    let mut source = stream::pending();
    let mut old=timeout(DEADLINE,async {
        tokio::select!{
            _ = c.run(&mut s,ID,&mut source,&mut b)=>panic!("no response yet"),
            tcp = async {let(mut tcp,_)=listener.accept().await.unwrap();head(&mut tcp).await;tcp}=>tcp
        }
    }).await.unwrap();
    assert_eq!(c.failed_transmission(), Some(Transmission::Uncertain));
    unavailable(&s);
    s.restart(8).unwrap();
    let new = StreamId {
        generation: 8,
        ..ID
    };
    let mut u = stream::iter([Input::Frame {
        stream: new,
        bytes: FIRST.to_vec(),
        received_ns: 33,
    }])
    .chain(stream::pending());
    let second = async {
        let (mut tcp, _) = listener.accept().await.unwrap();
        head(&mut tcp).await;
        let _ = old
            .write_all(ok(&IMAGE.replace(":10,", ":100,")).as_bytes())
            .await;
        tcp.write_all(ok(IMAGE).as_bytes()).await.unwrap();
    };
    let (r, _) = timeout(DEADLINE, async {
        tokio::join!(c.run(&mut s, new, &mut u, &mut b), second)
    })
    .await
    .unwrap();
    assert_eq!(r.unwrap().request, b.costs[0].0.request + 1);
    assert_levels(&s, 11, 300);
}

#[tokio::test]
async fn bounded_loopback_workload() {
    let mut s = spot();
    let (listener, _) = peer().await;
    let mut c = client(&listener, limits());
    let mut ledger = Ledger::default();
    let response = ok(IMAGE);
    let start = Instant::now();
    for i in 0..32 {
        let mut u = stream::iter([input(FIRST)]).chain(stream::pending());
        let (result, _) = timeout(DEADLINE, async {
            tokio::join!(
                c.run(&mut s, ID, &mut u, &mut ledger),
                serve(&listener, &response)
            )
        })
        .await
        .unwrap();
        assert_eq!(result.unwrap().request, i);
        assert_levels(&s, 11, 300);
    }
    assert_eq!(ledger.complete, 32);
    eprintln!(
        "32 loopback requests + D02/D08 BTreeBook commits and checks in {:?}",
        start.elapsed()
    );
}

#[tokio::test]
async fn gate_futures_declines_truncating_integer_mode() {
    let mut s = stream(route(GateIo, Linear), Denomination::Contracts);
    let image = r#"{"id":10,"current_us":7,"update_us":6,"bids":[{"p":"10","s":"2.75"}],"asks":[{"p":"12","s":"4"}]}"#;
    let delta = r#"{"channel":"futures.order_book_update","event":"update","result":{"s":"X","l":20,"t":8,"U":11,"u":11,"b":[{"p":"10","s":"1.23"}],"a":[]}}"#;
    exchange(&mut s, limits(), vec![input(delta)], ok(image))
        .await
        .0
        .unwrap();
    assert_levels(&s, 11, 123);
    for (body, edit) in [
        (image.replace(r#""2.75""#, "2"), delta.to_string()),
        (image.to_string(), delta.replace(r#""1.23""#, "1")),
    ] {
        let f = exchange(&mut s, limits(), vec![input(edit)], ok(&body))
            .await
            .0
            .unwrap_err();
        assert!(matches!(f.error, Error::Decode(_)));
        unavailable(&s);
    }
}

#[tokio::test]
async fn expiry_while_waiting_for_newer_link_discards_private_baseline() {
    let mut s = spot();
    let (result, budget, _) = exchange(
        &mut s,
        Limits {
            total: Duration::from_millis(250),
            ..limits()
        },
        vec![input(FIRST)],
        ok(&IMAGE.replace(":10,", ":20,")),
    )
    .await;
    assert_eq!(budget.complete, 1);
    let failure = result.unwrap_err();
    assert!(matches!(failure.error, Error::Expired));
    assert_eq!(failure.transmission, None);
    unavailable(&s);
}

#[tokio::test]
async fn newer_generation_preempts_current_snapshot() {
    let (listener, _) = peer().await;
    let mut c = client(&listener, limits());
    let mut instructions = stream::iter([Input::Interrupt(StreamId {
        generation: 8,
        ..ID
    })])
    .chain(stream::pending());
    let mut s = spot();
    let f = c
        .run(&mut s, ID, &mut instructions, &mut Ledger::default())
        .await
        .unwrap_err();
    assert!(matches!(f.error, Error::Interrupted));
    unavailable(&s);
}

#[tokio::test]
async fn response_race_drains_ready_updates_and_interrupts_before_publication() {
    let second = br#"{"s":"X","e":"depthUpdate","E":9,"U":12,"u":12,"b":[["10","5"]],"a":[]}"#;
    for buffered in [false, true] {
        for tail in [
            Input::Interrupt(ID),
            Input::Interrupt(StreamId {
                generation: ID.generation + 1,
                ..ID
            }),
            input(b"invalid"),
            input(BAD),
            input(second),
        ] {
            let succeeds = matches!(&tail,Input::Frame { bytes, .. } if bytes == second);
            let (listener, _) = peer().await;
            let mut s = spot();
            let mut c = client(&listener, limits());
            let (tx, mut rx) = mpsc::channel(4);
            if buffered {
                tx.try_send(input(FIRST)).unwrap();
            }
            let mut ledger = Ledger {
                after: Some(tx),
                tail: Some(tail),
                ..Default::default()
            };
            let mut updates = stream::poll_fn(|cx| rx.poll_recv(cx));
            let image = ok(IMAGE);
            let (result, _) = timeout(DEADLINE, async {
                tokio::join!(
                    c.run(&mut s, ID, &mut updates, &mut ledger),
                    serve(&listener, &image)
                )
            })
            .await
            .unwrap();
            if succeeds {
                result.unwrap();
                assert_levels(&s, 12, 500);
            } else {
                result.unwrap_err();
                unavailable(&s);
            }
        }
    }
}

#[tokio::test]
async fn old_image_must_catch_up_to_the_last_publication() {
    let mut s = spot();
    exchange(&mut s, limits(), vec![input(FIRST)], ok(IMAGE))
        .await
        .0
        .unwrap();
    assert_levels(&s, 11, 300);
    s.interrupt(ID.generation).unwrap();
    let older = IMAGE.replace(":10,", ":8,");
    let old = br#"{"s":"X","e":"depthUpdate","E":6,"U":8,"u":9,"b":[["10","7"]],"a":[]}"#;
    for _ in 0..2 {
        let failure = exchange(&mut s, limits(), vec![input(old)], ok(&older))
            .await
            .0
            .unwrap_err();
        assert!(matches!(
            failure.error,
            Error::Integrity(Integrity::Unmatched)
        ));
        unavailable(&s);
    }
    exchange(&mut s, limits(), vec![input(old), input(FIRST)], ok(&older))
        .await
        .0
        .unwrap();
    assert_levels(&s, 11, 300);
    let next = StreamId {
        generation: ID.generation + 1,
        ..ID
    };
    s.restart(next.generation).unwrap();
    let (listener, _) = peer().await;
    let mut c = client(&listener, limits());
    let mut ledger = Ledger::default();
    let mut u = stream::iter([Input::Frame {
        stream: next,
        bytes: old.to_vec(),
        received_ns: 700,
    }])
    .chain(stream::pending());
    let body = ok(&older);
    let (result, _) = timeout(DEADLINE, async {
        tokio::join!(
            c.run(&mut s, next, &mut u, &mut ledger),
            serve(&listener, &body)
        )
    })
    .await
    .unwrap();
    result.unwrap();
    assert_levels(&s, 9, 700);
}

#[tokio::test]
async fn bybit_full_recovery_compares_engine_sequence_across_resets() {
    let mut s = stream(route(Bybit, Spot), Native);
    for (id, seq, ok_expected) in [
        (12, 30, true),
        (13, 29, false),
        (2, 30, false),
        (2, 32, true),
        (20, 33, false),
        (2, 34, true),
    ] {
        let image = format!(
            r#"{{"retCode":0,"result":{{"s":"X","ts":70,"u":{id},"seq":{seq},"b":[["10","2"]],"a":[["12","4"]]}}}}"#
        );
        let matching = format!(
            r#"{{"topic":"orderbook.full.X","type":"delta","ts":71,"data":{{"s":"X","u":{id},"seq":{seq},"b":[],"a":[]}}}}"#
        );
        let result = exchange(
            &mut s,
            Limits {
                depth: 10000,
                ..limits()
            },
            vec![input(matching.into_bytes())],
            ok(&image),
        )
        .await
        .0;
        if ok_expected {
            result.unwrap();
            assert_levels(&s, id, 200);
            if seq == 32 {
                // A reset may decrease u, but the next bridge cannot predate seq 34.
                let r = route(Bybit, Spot);
                let decoder = Decoder::websocket(
                    &Catalog::load().unwrap(),
                    Bybit,
                    Spot,
                    Selection {
                        interval_ms: r.interval_ms,
                        ..Selection::new(r.name, r.symbol)
                    },
                )
                .unwrap();
                let reset = br#"{"topic":"orderbook.full.X","type":"delta","ts":72,"data":{"s":"X","u":1,"seq":34,"b":[],"a":[]}}"#;
                assert_eq!(
                    s.receive(ID.generation, decoder.decode(reset), 900),
                    Err(Integrity::Reset)
                );
                assert!(s.authoritative().is_none());
            }
        } else {
            assert!(matches!(
                result.unwrap_err().error,
                Error::Integrity(Integrity::Unmatched)
            ));
            unavailable(&s);
        }
    }
}

#[tokio::test]
async fn continuously_ready_updates_allow_http_to_complete_before_replay() {
    // The response callback sends FIRST to the channel. Until then, every
    // poll returns another valid copy without yielding to the runtime.
    let (listener, _) = peer().await;
    let mut s = spot();
    let mut c = client(
        &listener,
        Limits {
            frames: 4096,
            bytes: 1 << 20,
            ..limits()
        },
    );
    let (tx, mut rx) = mpsc::channel(2);
    let mut ledger = Ledger {
        after: Some(tx),
        tail: Some(input(
            br#"{"s":"X","e":"depthUpdate","E":9,"U":12,"u":12,"b":[["10","5"]],"a":[]}"#,
        )),
        ..Default::default()
    };
    let mut produced = 0;
    let mut draining = false;
    let mut updates = stream::poll_fn(|cx| {
        draining |= !rx.is_empty();
        if draining {
            rx.poll_recv(cx)
        } else {
            produced += 1;
            std::task::Poll::Ready(Some(input(FIRST)))
        }
    });
    let image = ok(IMAGE);
    let mut served = false;
    let server = async {
        let request = serve(&listener, &image).await;
        assert!(request.starts_with("GET /api/v3/depth?symbol=X&limit=20 "));
        served = true;
        std::future::pending::<()>().await
    };
    let result = timeout(DEADLINE, async {
        tokio::select! {
            result = c.run(&mut s, ID, &mut updates, &mut ledger) => result,
            () = server => unreachable!(),
        }
    })
    .await
    .unwrap();
    result.unwrap();
    assert!(served && produced > 1);
    assert_eq!(ledger.complete, 1);
    assert_levels(&s, 12, 500);
}

#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Interrupt,
    Cancel,
    Expire,
}

async fn retired_flood(linked: bool, stop: Stop) {
    use std::{cell::Cell, task::Poll};
    let (listener, _) = peer().await;
    let mut s = spot();
    let mut l = limits();
    if stop == Stop::Expire {
        l.total = Duration::from_millis(250);
    }
    let mut c = client(&listener, l);
    let (tx, rx) = mpsc::channel(2);
    let mut ledger = Ledger {
        after: Some(tx),
        ..Default::default()
    };
    let polls = Cell::new(0);
    let progressed = Cell::new(false);
    let mut updates = stream::poll_fn(|_| {
        if rx.is_empty() {
            return Poll::Pending;
        }
        let n = polls.get();
        polls.set(n + 1);
        assert!(progressed.get() || n < 512, "unbounded ready burst");
        Poll::Ready(Some(if linked && n == 0 {
            input(FIRST)
        } else if progressed.get() && stop == Stop::Interrupt {
            Input::Interrupt(ID)
        } else {
            Input::Interrupt(StreamId {
                generation: ID.generation - 1,
                ..ID
            })
        }))
    });
    let image = ok(IMAGE);
    let peer = async {
        serve(&listener, &image).await;
        while polls.get() == 0 {
            tokio::task::yield_now().await
        }
        progressed.set(true);
        if stop != Stop::Cancel {
            std::future::pending::<()>().await
        }
    };
    timeout(DEADLINE, async {
        tokio::select! {
            result = c.run(&mut s, ID, &mut updates, &mut ledger) => {
                match (stop, result.unwrap_err().error) {
                    (Stop::Interrupt, Error::Interrupted) | (Stop::Expire, Error::Expired) => (),
                    (_, e) => panic!("unexpected recovery failure {e:?}"),
                }
            },
            () = peer => assert!(stop == Stop::Cancel),
        }
    })
    .await
    .unwrap();
    assert!(progressed.get());
    unavailable(&s);
}

#[tokio::test]
async fn retired_while_linking() {
    for stop in [Stop::Interrupt, Stop::Cancel, Stop::Expire] {
        retired_flood(false, stop).await
    }
}
#[tokio::test]
async fn retired_after_link() {
    for stop in [Stop::Interrupt, Stop::Cancel, Stop::Expire] {
        retired_flood(true, stop).await
    }
}
