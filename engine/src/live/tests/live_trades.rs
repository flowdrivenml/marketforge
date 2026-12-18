//! Deterministic C04 peer checks. No exchange connections.
#[path = "../live_trades.rs"]
mod live_trades;

use futures_util::{SinkExt, StreamExt};
use live_trades::{Config, Error, Report, run, run_observed};
use marketforge_exchanges::{Encoding, Exchange, Market};
use marketforge_numerical::{Domain, FixedPointDecoder};
use marketforge_subscription::{Bitget, GateIo};
use marketforge_trades::{
    Feed, Id, Route,
    normalize::{Denomination::*, Instrument, Native, Settings, Side},
};
use marketforge_websocket::Message;
use serde_json::{Value, json};
use std::{
    process::{Command, Stdio},
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::watch,
    time::timeout,
};
use tokio_tungstenite::{WebSocketStream, accept_async};

const SBE: Encoding = Encoding::Sbe {
    schema_id: 1,
    version: 5,
};
const A: &str = "BTCUSDT";
const B: &str = "ETHUSDT";
const LIMIT: Duration = Duration::from_secs(8);

#[path = "support/bitget.rs"]
mod bitget;
#[path = "support/input.rs"]
mod input;
use bitget::{arg, confirm, setting, trade};

async fn listener(encoding: Encoding) -> (TcpListener, Config) {
    let peer = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = Config {
        peer: Some(peer.local_addr().unwrap()),
        encoding,
        ..Default::default()
    };
    (peer, config)
}

async fn accept(peer: TcpListener, symbols: &[&str]) -> WebSocketStream<TcpStream> {
    let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
    let req = ws.next().await.unwrap().unwrap();
    let args: Vec<_> = symbols.iter().map(|s| arg(s)).collect();
    assert_eq!(
        serde_json::from_slice::<Value>(&req.into_data()).unwrap(),
        json!({"op":"subscribe","args":args})
    );
    ws
}

#[tokio::test]
async fn quiet_confirmation_survives_cancellation_only_for_this_connection() {
    timeout(LIMIT, async {
        for reply in [true, false] {
            let (peer, mut config) = listener(Encoding::Json).await;
            config.generation = 7;
            let server = async {
                let mut ws = accept(peer, &[A]).await;
                if reply {
                    ws.send(confirm(A)).await.unwrap();
                }
                // A Pong proves the loop passed any preceding reply. Hold
                // the socket open while cancelling the client's pending read.
                ws.send(Message::Ping(vec![7].into())).await.unwrap();
                assert_eq!(
                    ws.next().await.unwrap().unwrap(),
                    Message::Pong(vec![7].into())
                );
                ws
            };
            let mut confirmed = vec![];
            let mut report = Report::default();
            let _socket = tokio::select! {
                socket = server => socket,
                result = run_observed::<Bitget, _, _, 1>(
                    config, [setting(A, 2)], &mut report,
                    |index| confirmed.push(index), |_, _, _| panic!()
                ) => panic!("unexpected completion: {result:?}"),
            };
            assert_eq!(confirmed, if reply { vec![0] } else { vec![] });
            assert_eq!((report.early_rows, report.frames, report.rows), (0, 0, 0));
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn per_subscription_fields_order_early_data_and_control_frames() {
    timeout(LIMIT, async {
        for encoding in [Encoding::Json, SBE] {
            let (peer, config) = listener(encoding).await;
            let server = async {
                let mut ws = accept(peer, &[A, B]).await;
                ws.send(Message::Ping(vec![9].into())).await.unwrap();
                assert_eq!(
                    ws.next().await.unwrap().unwrap(),
                    Message::Pong(vec![9].into())
                );
                for frame in [
                    confirm(B),
                    trade(A, encoding),
                    trade(B, encoding),
                    confirm(A),
                    trade(A, encoding),
                    Message::Close(None),
                ] {
                    ws.send(frame).await.unwrap();
                }
                assert!(ws.next().await.unwrap().unwrap().is_close());
            };
            let mut seen = vec![];
            let mut report = Report::default();
            let mut confirmed = vec![];
            let client = run_observed::<Bitget, _, _, 2>(
                config,
                [setting(A, 2), setting(B, 4)],
                &mut report,
                |index| confirmed.push(index),
                |generation, index, batch| {
                    let scale = if index == 0 { 1 } else { 100 };
                    assert_eq!(generation, 0);
                    assert_eq!(
                        batch.settings().instrument().revision,
                        if index == 0 { 2 } else { 4 }
                    );
                    assert_eq!(batch.settings().instrument().native, Base);
                    assert_eq!(batch.sent_ns, Some(16_000_000));
                    assert!(batch.received_ns.is_some());
                    let trades = &batch.frame().trades;
                    assert_eq!(trades.len(), 2);
                    for (i, t) in trades.iter().enumerate() {
                        assert_eq!(t.price.units(), (1234 + i as i64) * scale);
                        assert_eq!(t.quantity.units(), (123 + i as i64) * scale);
                        assert_eq!(t.side, if i == 0 { Side::Sell } else { Side::Buy });
                        assert_eq!(
                            t.metadata.id,
                            if encoding == SBE {
                                Id::Number(i as u64 + 1)
                            } else {
                                Id::Text(["1", "2"][i])
                            }
                        );
                        assert_eq!(t.event_ns, (14 + i as i128) * 1_000_000);
                    }
                    seen.push(index);
                    true
                },
            );
            let ((), result) = tokio::join!(server, client);
            result.unwrap();
            assert_eq!(confirmed, [1, 0]);
            assert!(report.processing < LIMIT);
            assert_eq!(seen, [1, 0]);
            assert_eq!((report.early_rows, report.rows, report.frames), (2, 4, 2));
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn executable_dedicated_and_multiplexed() {
    if let Some(root) = std::env::var_os("MARKETFORGE_B04_FIXTURES") {
        captured(root.into()).await;
    }
    for encoding in [Encoding::Json, SBE] {
        for symbols in [&[A][..], &[A, B][..]] {
            let (peer, config) = listener(encoding).await;
            let mut child = Command::new(env!("CARGO_BIN_EXE_marketforge-live"))
                .args([
                    "trades",
                    &config.peer.unwrap().to_string(),
                    "bitget",
                    "spot",
                    if encoding == SBE { "sbe" } else { "json" },
                    &symbols.len().to_string(),
                ])
                .args(symbols.iter().map(|s| format!("{s}@7")))
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let server = async {
                let mut ws = accept(peer, symbols).await;
                for s in symbols {
                    ws.send(confirm(s)).await.unwrap()
                }
                for s in symbols {
                    ws.send(trade(s, encoding)).await.unwrap()
                }
                assert!(ws.next().await.unwrap().unwrap().is_close());
                ws.flush().await.unwrap();
            };
            if timeout(LIMIT, server).await.is_err() {
                let _ = child.kill();
                let _ = child.wait();
                panic!("CLI stalled")
            }
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success());
            let stdout = String::from_utf8(output.stdout).unwrap();
            for s in symbols {
                assert!(stdout.contains(&format!("{s}@7 Base rows=2")));
            }
            assert!(stdout.contains("price: 12.34, quantity: 0.123"));
            assert!(stdout.contains("side: Sell, event_ns: 14000000"));
        }
    }
}

async fn failed(
    encoding: Encoding,
    frames: Vec<Message>,
    limit: Option<usize>,
    capacity: bool,
    expected: &[usize],
) -> (Error, usize) {
    timeout(LIMIT, async {
        let (peer, mut config) = listener(encoding).await;
        config.frame_limit = limit;
        let server = async {
            let mut ws = accept(peer, &[A, B]).await;
            for frame in frames {
                ws.send(frame).await.unwrap();
            }
            let _ = ws.next().await;
        };
        let mut published = 0;
        let mut confirmed = vec![];
        let mut off = ();
        let client = run_observed::<Bitget, _, _, 2>(
            config,
            [setting(A, 2), setting(B, 4)],
            &mut off,
            |index| confirmed.push(index),
            |_, _, _| {
                if capacity {
                    published += 1
                }
                capacity
            },
        );
        let ((), result) = tokio::join!(server, client);
        assert_eq!(confirmed, expected);
        (result.unwrap_err(), published)
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn pending_binding_requires_its_own_timely_acceptance() {
    let reject = Message::text(json!({"event":"error", "arg":arg(A)}).to_string());
    let failure = |frames| failed(Encoding::Json, frames, None, true, &[]);
    let (error, _) = failure(vec![reject]).await;
    assert!(matches!(error, Error::Rejected(0)), "{error:?}");
    let (error, _) = failure(vec![confirm("LTCUSDT")]).await;
    assert!(
        matches!(
            error,
            Error::Protocol(marketforge_subscription::Error::Correlation)
        ),
        "{error:?}"
    );
    let (error, rows) = failure(vec![
        Message::Pong(vec![9].into()),
        trade(A, Encoding::Json),
        Message::Close(None),
    ])
    .await;
    assert!(matches!(error, Error::Incomplete), "{error:?}");
    assert_eq!(rows, 0);
    live_trades::DECODE_DELAY.set(Duration::from_secs(11));
    let (error, _) = failure(vec![confirm(A)]).await;
    assert!(matches!(error, Error::Expired(0)), "{error:?}");
}

#[tokio::test]
async fn malformed_tails_rejections_and_mixed_controls_publish_nothing() {
    let t = trade(A, Encoding::Json);
    let mut corrupt = trade(A, SBE).into_data().to_vec();
    corrupt[28 + 40 + 32] = 9;
    for (encoding, msg) in [
        (SBE, Message::binary(corrupt)),
        (SBE, t.clone()),
        (Encoding::Json, trade(B, SBE)),
        (Encoding::Json, trade("LTCUSDT", Encoding::Json)),
        (
            Encoding::Json,
            Message::text(t.to_text().unwrap().replace("12.35", "12.355")),
        ),
        (
            Encoding::Json,
            Message::text(
                t.to_text()
                    .unwrap()
                    .replacen('{', r#"{"event":"subscribe","#, 1),
            ),
        ),
        (
            Encoding::Json,
            Message::text(
                r#"{"event":"error","arg":{"instType":"spot","topic":"publicTrade","symbol":"ETHUSDT"}}"#,
            ),
        ),
    ] {
        let (err, n) = failed(encoding, vec![confirm(A), msg], None, true, &[0]).await;
        assert!(
            matches!(
                err,
                Error::Rejected(1) | Error::Decode(_) | Error::Protocol(_)
            ),
            "{err:?}"
        );
        assert_eq!(n, 0)
    }
    let (err, n) = failed(
        Encoding::Json,
        vec![confirm(A), t.clone()],
        None,
        false,
        &[0],
    )
    .await;
    assert!(matches!(err, Error::Backpressure));
    assert_eq!(n, 0);
    let (err, n) = failed(Encoding::Json, vec![confirm(A), t], Some(1), true, &[0]).await;
    assert!(matches!(err, Error::Incomplete));
    assert_eq!(n, 1);
}

#[tokio::test]
async fn positional_arrays_cannot_confirm_or_publish_trades() {
    let trade = trade(A, Encoding::Json);
    let mut malformed: Value = serde_json::from_slice(&trade.clone().into_data()).unwrap();
    let mut positional = malformed.clone();
    positional["arg"] = json!(["spot", "publicTrade", A]);
    malformed["data"][1] = json!([null, A, null, "2", "12.35", "0.124", "15", "buy"]);
    let bad_arg = json!({"event":"subscribe","arg":["publicTrade",A,"spot",null,null]});
    let bad_envelope = json!([
        null,
        null,
        null,
        arg(A),
        null,
        null,
        null,
        "subscribe",
        null,
        null,
        null,
        null,
        null,
        null
    ]);
    for messages in [
        vec![Message::text(bad_arg.to_string()), trade.clone()],
        vec![Message::text(bad_envelope.to_string()), trade],
        vec![confirm(A), Message::text(positional.to_string())],
        vec![confirm(A), Message::text(malformed.to_string())],
    ] {
        let expected = if messages[0] == confirm(A) {
            &[0][..]
        } else {
            &[]
        };
        let (error, published) = failed(Encoding::Json, messages, None, true, expected).await;
        assert!(matches!(error, Error::Decode(_)), "{error:?}");
        assert_eq!(published, 0);
    }
}

#[tokio::test]
async fn gate_rows_must_agree_on_contract() {
    let setting = |symbol| {
        let market = Market::Linear;
        let field = FixedPointDecoder::new(1, Domain::Signed).unwrap();
        Settings::new(
            Route {
                feed: Feed::GateTrades,
                symbol,
                market,
            },
            Instrument {
                exchange: Exchange::GateIo,
                market,
                symbol,
                revision: 1,
                native: Contracts,
                contract: None,
            },
            field,
            Native(field),
        )
        .unwrap()
    };
    let input=br#"{"channel":"futures.trades","event":"update","time_ms":42,"result":[{"id":1,"create_time":1,"create_time_ms":1000,"contract":"BTC_USDT","size":"1","price":"42"},{"id":2,"create_time":1,"create_time_ms":1000,"contract":"ETH_USDT","size":"2","price":"6"}]}"#;
    let bindings = [setting("BTC_USDT"), setting("ETH_USDT")];
    let packet = marketforge_trades::normalize::text::<GateIo, _, _, 2>(&bindings, input, 0);
    assert!(matches!(packet, Err(marketforge_trades::Error::Identity)));
}

#[tokio::test]
async fn stale_generation_interrupted_read_close_and_ack_expiry() {
    timeout(LIMIT, async {
        for during_close in [false, true] {
            let (peer, mut config) = listener(Encoding::Json).await;
            let (tx, rx) = watch::channel(7);
            config.active = Some(rx);
            config.generation = 7;
            config.frame_limit = Some(1);
            let server = async {
                let mut ws = accept(peer, &[A]).await;
                if during_close {
                    ws.send(confirm(A)).await.unwrap();
                    ws.send(trade(A, Encoding::Json)).await.unwrap();
                    assert!(ws.next().await.unwrap().unwrap().is_close());
                }
                tx.send(8).unwrap();
                let _ = ws.next().await;
            };
            let mut called = false;
            let client = run::<Bitget, _, _, 1>(config, [setting(A, 2)], |generation, _, _| {
                assert_eq!(generation, 7);
                called = true;
                true
            });
            let ((), result) = tokio::join!(server, client);
            assert!(matches!(result, Err(Error::Retired)));
            assert_eq!(called, during_close);
        }
        let (peer, mut config) = listener(Encoding::Json).await;
        config.ack_timeout = Duration::from_millis(100);
        let server = async {
            let mut ws = accept(peer, &[A]).await;
            let _ = ws.next().await;
        };
        let client = run::<Bitget, _, _, 1>(config, [setting(A, 2)], |_, _, _| panic!());
        let ((), result) = tokio::join!(server, client);
        assert!(matches!(result, Err(Error::Expired(0))));
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn invalid_bindings_fail_before_dial() {
    let result = run::<Bitget, _, _, 2>(
        listener(Encoding::Json).await.1,
        [setting(A, 2), setting(A, 4)],
        |_, _, _| panic!(),
    )
    .await;
    assert!(matches!(
        result,
        Err(Error::Protocol(marketforge_subscription::Error::Ambiguous))
    ));
}

// Pair with the pinned trade replay for digest and independent financial
// checks. Preserve ACK/data order, excluding unrelated heartbeat exchanges.
async fn captured(root: std::path::PathBuf) {
    use std::fs;
    let read = |path| serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap();
    let index = read(root.join("b04-trades.json"));
    let mut total = [0u64; 4];
    let mut ns = 0u128;
    let mut rejected = 0;
    for n in index["latest_attempt_index"].as_object().unwrap().values() {
        let x = &index["attempts"][n.as_u64().unwrap() as usize];
        if !x["request"]["ws"].is_string() {
            continue;
        }
        let path = root
            .join(x["run"].as_str().unwrap())
            .join(x["connection"].as_str().unwrap());
        let manifest = read(path.join("manifest.json"));
        let mut frames = vec![];
        let mut accepted = false;
        let mut early = 0;
        let mut rows = 0;
        let mut delivered = 0;
        for r in manifest["records"].as_array().unwrap() {
            if r["annotation"]["ack"] == true {
                accepted = true
            } else if let Some(n) = r["annotation"]["count"].as_u64() {
                if accepted {
                    rows += n;
                    delivered += 1
                } else {
                    early += n
                }
            } else {
                continue;
            }
            let b = fs::read(path.join(format!("{}.bin", r["ordinal"]))).unwrap();
            frames.push(if r["kind"] == "binary" {
                Message::binary(b)
            } else {
                Message::text(String::from_utf8(b).unwrap())
            });
        }
        let feed = match (x["exchange"].as_str().unwrap(), x["name"].as_str().unwrap()) {
            ("Binance", "trade") => "binance-trade",
            ("Binance", "aggTrade") => "binance-aggregate",
            ("Bybit", _) => "bybit",
            ("Bitget", _) => "bitget",
            ("GateIo", _) => "gate",
            ("Okx", "trades") => "okx",
            ("Okx", "trades-all") => "okx-all",
            _ => panic!(),
        };
        let peer = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let symbol = x["symbol"].as_str().unwrap();
        let integer_sizes =
            feed == "gate" && x["market"] != "Spot" && !x["request"]["template"].is_number();
        if integer_sizes {
            frames.truncate(2)
        }
        let mut child = Command::new(env!("CARGO_BIN_EXE_marketforge-live"))
            .args([
                "trades",
                &peer.local_addr().unwrap().to_string(),
                feed,
                &x["market"].as_str().unwrap().to_ascii_lowercase(),
                if x["request"]["template"].is_number() {
                    "sbe"
                } else {
                    "json"
                },
                &delivered.to_string(),
                &format!("{symbol}@7"),
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let server = async {
            let mut ws = tokio_tungstenite::accept_hdr_async(
                peer.accept().await.unwrap().0,
                GateFlag(integer_sizes),
            )
            .await
            .unwrap();
            let req = ws.next().await.unwrap().unwrap();
            let mut request: Value = serde_json::from_slice(&req.into_data()).unwrap();
            let mut expected = read(path.join("0.bin"));
            if feed == "gate" {
                request.as_object_mut().unwrap().remove("time");
                expected.as_object_mut().unwrap().remove("time");
            }
            assert_eq!(request, expected);
            for frame in frames {
                ws.send(frame).await.unwrap()
            }
            if integer_sizes {
                let _ = ws.next().await;
            } else {
                assert!(ws.next().await.unwrap().unwrap().is_close());
                ws.flush().await.unwrap();
            }
        };
        if timeout(LIMIT, server).await.is_err() {
            let _ = child.kill();
            let _ = child.wait();
            panic!("capture replay stalled")
        }
        let output = child.wait_with_output().unwrap();
        if integer_sizes {
            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
            assert!(String::from_utf8_lossy(&output.stderr).contains("Gate decimal size string"));
            rejected += 1;
            continue;
        }
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains(&format!(
            "frames={delivered} rows={rows} early_rows={early} "
        )));
        ns += stdout
            .trim()
            .split_once("processing_ns=")
            .unwrap()
            .1
            .parse::<u128>()
            .unwrap();
        total[0] += 1;
        total[1] += delivered;
        total[2] += rows;
        total[3] += early;
    }
    assert_eq!(rejected, 2);
    assert_eq!(total, [21, 159, 224, 4]);
    eprintln!("CLI B06 sessions/frames/rows/early {total:?}, decode + consume ns={ns}");
}

#[tokio::test]
async fn stalled_websocket_write_loses_to_each_deadline_or_retirement() {
    use live_trades::Deadlines;
    use marketforge_sdk::Transmission;
    use tokio::{
        io::{AsyncReadExt, duplex},
        time::Instant,
    };
    use tokio_tungstenite::tungstenite::protocol::Role;

    for (ack, heartbeat) in [(true, false), (false, true), (true, true), (false, false)] {
        let (client, mut peer) = duplex(1);
        let mut ws = WebSocketStream::from_raw_socket(client, Role::Client, None).await;
        let (tx, rx) = watch::channel(0);
        let duration = Duration::from_millis(50);
        let deadlines = Deadlines {
            origin: Instant::now(),
            ack: ack.then_some(duration),
            heartbeat: heartbeat.then_some(duration),
        };
        let mut active = Some(rx);
        let mut sending = Box::pin(deadlines.send(&mut active, async {
            ws.send(Message::text("ping")).await.unwrap();
            panic!("one byte cannot hold a masked message")
        }));
        assert!(futures_util::poll!(sending.as_mut()).is_pending());
        if !ack && !heartbeat {
            tx.send(1).unwrap();
        }
        let error = timeout(LIMIT, sending).await.unwrap().unwrap_err();
        assert!(matches!(error,Error::Interrupted{
            outcome:Transmission::Uncertain,ack:a,heartbeat:h,retired
        } if (a,h,retired)==(ack,heartbeat,!ack && !heartbeat)));
        assert_eq!(
            error.signal(),
            (ack || heartbeat).then_some(marketforge_sdk::observability::Signal::Stalled)
        );
        assert_eq!(timeout(LIMIT, peer.read_u8()).await.unwrap().unwrap(), 0x81);
    }
}

use tokio_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request, Response,
};
struct GateFlag(bool);
impl Callback for GateFlag {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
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

#[tokio::test]
async fn gate_upgrade_requests_signed_fractional_contracts() {
    let case = async {
        let (peer, config) = listener(Encoding::Json).await;
        let server = async {
            let mut ws =
                tokio_tungstenite::accept_hdr_async(peer.accept().await.unwrap().0, GateFlag(true))
                    .await
                    .unwrap();
            let req = ws.next().await.unwrap().unwrap();
            let req: Value = serde_json::from_slice(&req.into_data()).unwrap();
            assert_eq!(req["channel"], "futures.trades");
            assert_eq!(req["payload"], json!(["BTC_USDT"]));
            ws.send(Message::text(r#"{"channel":"futures.trades","event":"subscribe","id":1,"result":{"status":"success"}}"#)).await.unwrap();
            ws.send(Message::text(r#"{"channel":"futures.trades","event":"update","time_ms":42,"result":[{"id":1,"create_time":1,"create_time_ms":1000,"contract":"BTC_USDT","size":"-1.23","price":"42"}]}"#)).await.unwrap();
            ws.send(Message::Close(None)).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_close());
        };
        let market = Market::Linear;
        let symbol = "BTC_USDT";
        let field = FixedPointDecoder::new(2, Domain::Signed).unwrap();
        let settings = Settings::new(
            Route {
                feed: Feed::GateTrades,
                symbol,
                market,
            },
            Instrument {
                exchange: Exchange::GateIo,
                market,
                symbol,
                revision: 1,
                native: Contracts,
                contract: None,
            },
            field,
            Native(field),
        )
        .unwrap();
        let client = run::<GateIo, _, _, 1>(config, [settings], |_, _, batch| {
            let row = &batch.frame().trades[0];
            assert_eq!((row.side, row.quantity.units()), (Side::Sell, 123));
            true
        });
        let ((), result) = tokio::join!(server, client);
        assert_eq!(result.unwrap().rows, 1);
    };
    timeout(LIMIT, case).await.unwrap()
}

// A shorter valid OKX idle interval keeps the peer deterministic without
// reducing the production budget or waiting for the production cadence.
struct LocalOkx;
impl marketforge_subscription::Venue for LocalOkx {
    const EXCHANGE: Exchange = Exchange::Okx;
}
impl live_trades::Profile for LocalOkx {
    type Heart = marketforge_heartbeat::Active<marketforge_heartbeat::Okx>;
    fn heartbeat(rule: marketforge_exchanges::HeartbeatRule) -> Result<Self::Heart, Error> {
        let interval = Duration::from_secs(1);
        Ok(Self::Heart::new(rule, Duration::ZERO, interval, interval)?)
    }
}

#[tokio::test]
async fn idle_read_interrupted_for_exchange_probe_keeps_ack_pending() {
    let case = async {
        let (peer, config) = listener(Encoding::Json).await;
        let server = async {
            let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
            let req = ws.next().await.unwrap().unwrap();
            let request: Value = serde_json::from_slice(&req.into_data()).unwrap();
            assert_eq!(request["id"], "1");
            assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("ping"));
            ws.send(Message::Ping(vec![5].into())).await.unwrap();
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::Pong(vec![5].into())
            );
            ws.send(Message::text("pong")).await.unwrap();
            let ack = json!({"id":"1","arg":request["args"][0],"event":"subscribe"});
            ws.send(Message::text(ack.to_string())).await.unwrap();
            let frame = json!({"arg":request["args"][0],"data":[{"tradeId":"3","px":"10","ts":"19","sz":"1.0","instId":"BTC-USDT","side":"buy","count":"7","source":"0"}]});
            ws.send(Message::text(frame.to_string())).await.unwrap();
            ws.send(Message::Close(None)).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_close());
        };
        let market = Market::Spot;
        let symbol = "BTC-USDT";
        let field = FixedPointDecoder::new(1, Domain::NonNegative).unwrap();
        let settings = Settings::new(
            Route {
                feed: Feed::OkxTrades,
                symbol,
                market,
            },
            Instrument {
                exchange: Exchange::Okx,
                market,
                symbol,
                revision: 7,
                native: Base,
                contract: None,
            },
            field,
            Native(field),
        )
        .unwrap();
        let client = run::<LocalOkx, _, _, 1>(config, [settings], |_, _, batch| {
            assert_eq!(
                batch.frame().trades[0].group,
                marketforge_trades::Group::Okx {
                    count: 7,
                    source: Some("0")
                }
            );
            true
        });
        let ((), result) = tokio::join!(server, client);
        assert_eq!(result.unwrap().rows, 1);
    };
    timeout(LIMIT, case).await.unwrap()
}

#[cfg(feature = "observability")]
#[tokio::test]
async fn metrics_overflow_and_report_failure_leave_delivery_unchanged() {
    use marketforge_observability::{Counter, Distribution, Gauge, Health, Metrics, Reporter};
    timeout(LIMIT, async {
        let mut metrics = Metrics {
            frames: Counter::default(),
            rows: Counter::default(),
            batch: Gauge::default(),
            health: Health::default(),
            early_rows: Counter::default(),
            decode: Distribution::new(LIMIT, 1.try_into().unwrap()).unwrap(),
            consume: (),
            total: Distribution::new(LIMIT, 1.try_into().unwrap()).unwrap(),
        };
        metrics.rows.value = u64::MAX;
        let mut reporter = Reporter::new(Duration::from_secs(1)).unwrap();
        for accepted in [false, true] {
            let (peer, config) = listener(Encoding::Json).await;
            let server = async {
                let mut ws = accept(peer, &[A]).await;
                for frame in [
                    trade(A, Encoding::Json),
                    confirm(A),
                    trade(A, Encoding::Json),
                ] {
                    ws.send(frame).await.unwrap();
                }
                if accepted {
                    ws.close(None).await.unwrap();
                }
            };
            let mut rows = Vec::new();
            let client = live_trades::run_with::<Bitget, _, _, 1>(
                config,
                [setting(A, 2)],
                &mut metrics,
                |_, _, batch| {
                    if accepted {
                        rows.extend(batch.frame().trades.iter().map(|t| t.price.units()));
                    }
                    accepted
                },
            );
            let ((), result) = tokio::join!(server, client);
            assert!(!metrics.health.connected);
            if accepted {
                result.unwrap();
                assert_eq!(rows, [1234, 1235]);
                assert!(metrics.rows.overflow);
                assert_eq!(metrics.frames.value, 1);
                assert_eq!(metrics.early_rows.value, 4);
                assert_eq!(metrics.batch.value, 2);
                assert_eq!(metrics.health.progress, 1);
                assert!(!metrics.health.degraded);
                assert_eq!(metrics.decode.snapshot().summary.unwrap().count, 1);
                assert_eq!(metrics.total.snapshot().summary.unwrap().count, 1);
            } else {
                assert!(matches!(result, Err(Error::Backpressure)));
                assert!(rows.is_empty());
                assert!(metrics.health.degraded);
                assert_eq!(metrics.frames.value, 0);
                assert!(metrics.decode.snapshot().summary.is_none());
                assert_eq!(
                    reporter.poll(
                        Duration::ZERO,
                        || metrics.decode.snapshot(),
                        |_| Err("full")
                    ),
                    Err("full")
                );
            }
        }
    })
    .await
    .unwrap()
}

#[cfg(all(feature = "ordering", feature = "diagnostics"))]
#[path = "combined/trades.rs"]
mod combined;

#[cfg(feature = "diagnostics")]
#[tokio::test]
async fn transport_timeout_signals_stall_before_disconnect() {
    use marketforge_observability::Metrics;
    use marketforge_sdk::observability::{Observe, Signal};

    #[derive(Default)]
    struct Trace(Vec<Signal>);
    impl Observe<Signal> for Trace {
        fn observe(&mut self, signal: Signal) {
            self.0.push(signal);
        }
    }

    timeout(LIMIT, async {
        let (peer, mut config) = listener(Encoding::Json).await;
        config.transport.read_timeout = Duration::from_millis(50);
        let server = async {
            let mut socket = accept(peer, &[A]).await;
            let _ = socket.next().await;
        };
        let mut metrics = Metrics::<(), (), (), Trace>::default();
        let client = live_trades::run_with::<Bitget, _, _, 1>(
            config,
            [setting(A, 2)],
            &mut metrics,
            |_, _, _| panic!("unexpected batch"),
        );
        let ((), result) = tokio::join!(server, client);
        assert!(matches!(
            result,
            Err(Error::Transport(marketforge_websocket::Error::Timeout(
                "read"
            )))
        ));
        assert_eq!(
            metrics.health.0,
            [Signal::Connected, Signal::Stalled, Signal::Disconnected]
        );
    })
    .await
    .unwrap()
}

#[path = "combined/generated.rs"]
mod generated;

#[test]
fn gate_spot_live_execution_assets() {
    let field = FixedPointDecoder::new(1, Domain::NonNegative).unwrap();
    let market = Market::Spot;
    let symbol = "BTC_USDT";
    let settings = [Settings::new(
        Route {
            feed: Feed::GateTrades,
            symbol,
            market,
        },
        Instrument {
            exchange: Exchange::GateIo,
            market,
            symbol,
            revision: 1,
            native: Base,
            contract: None,
        },
        field,
        Native(field),
    )
    .unwrap()];
    let wire = r#"{"time_ms":10,"channel":"spot.trades","event":"update","result":{"id":12,"create_time":0,"create_time_ms":"10","side":"buy","currency_pair":"BTC_USDT","amount":"1","price":"4","stock":"BTC","money":"USDT","trade_mode":0}}"#;
    for (frame, valid) in [
        (wire.to_owned(), true),
        (r#"{"time_ms":10,"channel":"spot.trades","event":"update","result":["BTC","USDT",0,null,12,"4",0,"10","BTC_USDT",null,"buy","1",null,null,null]}"#.to_owned(), false),
        (wire.replace("mode\":0", "mode\":1"), false),
        (wire.replace("\"BTC\"", "\"ETH\""), false),
        (wire.replace("\"USDT\"", "\"USD\""), false),
    ] {
        assert_eq!(
            marketforge_trades::normalize::text::<GateIo, _, _, 1>(&settings, frame.as_bytes(), 0)
                .is_ok(),
            valid
        );
    }
}

#[tokio::test]
async fn pong_before_dispatch_cannot_extend_liveness() {
    timeout(LIMIT, async {
        let (peer, config) = listener(Encoding::Json).await;
        let server = async {
            let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
            ws.next().await.unwrap().unwrap();
            live_trades::RECEIPT_DELAY.set(Duration::from_secs(1));
            ws.send(Message::text("pong")).await.unwrap();
            assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("ping"));
            assert!(
                !matches!(ws.next().await, Some(Ok(Message::Text(_)))),
                "second probe after stale pong"
            );
        };
        let settings = local_okx_settings();
        let client = run::<LocalOkx, _, _, 1>(config, [settings], |_, _, _| panic!());
        let ((), result) = tokio::join!(server, client);
        assert!(
            matches!(
                result,
                Err(Error::Heartbeat(marketforge_heartbeat::Error::Timeout))
            ),
            "{result:?}"
        );
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn json_pong_before_dispatch_during_normalization_cannot_extend_liveness() {
    timeout(LIMIT, async {
        let (peer, mut config) = listener(Encoding::Json).await;
        config.ack_timeout = Duration::from_secs(40);
        let server = async {
            let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
            ws.next().await.unwrap().unwrap();
            live_trades::DECODE_DELAY.set(Duration::from_secs(20));
            ws.send(Message::text(
                r#"{"op":"ping","success":true,"ret_msg":"pong"}"#,
            ))
            .await
            .unwrap();
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::text(r#"{"op":"ping"}"#)
            );
            assert!(
                !matches!(ws.next().await, Some(Ok(Message::Text(_)))),
                "second probe after stale pong"
            );
        };
        let market = Market::Spot;
        let symbol = "BTCUSDT";
        let field = FixedPointDecoder::new(1, Domain::NonNegative).unwrap();
        let settings = Settings::new(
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
        .unwrap();

        let client =
            run::<marketforge_subscription::Bybit, _, _, 1>(config, [settings], |_, _, _| panic!());
        let ((), result) = tokio::join!(server, client);
        assert!(
            matches!(
                result,
                Err(Error::Heartbeat(marketforge_heartbeat::Error::Timeout))
            ),
            "{result:?}"
        );
    })
    .await
    .unwrap()
}

#[test]
fn queued_pongs_cannot_complete_a_new_probe() {
    use marketforge_heartbeat::Input;
    use marketforge_sdk::heartbeat::Heartbeat;
    let prepared =
        live_trades::prepare::<Bitget, _, _, 1>(&Config::default(), &[setting(A, 2)]).unwrap();
    let mut protocol = live_trades::Protocol::<Bitget, 1> {
        plan: prepared.plan,
        heart: prepared.heart,
        origin: tokio::time::Instant::now(),
    };
    let now = Duration::from_secs(30);
    assert_eq!(
        protocol.heart.poll(now, 0).unwrap().as_deref(),
        Some("ping")
    );
    protocol.heart.sent(now, Ok(())).unwrap();
    for (earlier, deadline) in [(true, 35), (true, 35), (false, 60)] {
        assert!(protocol.control(now, Input::Text("pong"), earlier).unwrap());
        assert_eq!(
            protocol.heart.deadline(),
            Some(Duration::from_secs(deadline))
        );
    }
}

fn local_okx_settings() -> Settings<'static, FixedPointDecoder, Native<FixedPointDecoder>> {
    let market = Market::Spot;
    let symbol = "BTC-USDT";
    let field = FixedPointDecoder::new(1, Domain::NonNegative).unwrap();
    Settings::new(
        Route {
            feed: Feed::OkxTrades,
            symbol,
            market,
        },
        Instrument {
            exchange: Exchange::Okx,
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
}

#[tokio::test]
async fn revision_coalesced_pongs() {
    use tokio::io::AsyncWriteExt;
    for count in [1, 2] {
        let case = async {
            let (peer, config) = listener(Encoding::Json).await;
            let server = async {
                let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
                let req = ws.next().await.unwrap().unwrap();
                let request: Value = serde_json::from_slice(&req.into_data()).unwrap();
                let ack = json!({"id":"1","arg":request["args"][0],"event":"subscribe"});
                ws.send(Message::text(ack.to_string())).await.unwrap();
                let trade=json!({"arg":request["args"][0],"data":[{"tradeId":"3","px":"10","ts":"19","sz":"1.0","instId":"BTC-USDT","side":"buy","count":"7","source":"0"}]}).to_string();
                let mut bytes = vec![0x81, 126];
                bytes.extend_from_slice(&(trade.len() as u16).to_be_bytes());
                bytes.extend_from_slice(trade.as_bytes());
                for _ in 0..count {
                    bytes.extend_from_slice(b"\x81\x04pong");
                }
                assert_eq!(ws.get_mut().write(&bytes).await.unwrap(), bytes.len());
                assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("ping"));
                assert!(
                    !matches!(ws.next().await, Some(Ok(Message::Text(_)))),
                    "second probe after {count} coalesced pongs"
                );
            };
            let mut calls = 0;
            let client = run::<LocalOkx, _, _, 1>(config, [local_okx_settings()], |_, _, _| {
                calls += 1;
                std::thread::sleep(Duration::from_millis(1050));
                true
            });
            let ((), result) = tokio::join!(server, client);
            assert_eq!(calls, 1);
            assert!(
                matches!(
                    result,
                    Err(Error::Heartbeat(marketforge_heartbeat::Error::Timeout))
                ),
                "{result:?}"
            );
        };
        timeout(LIMIT, case).await.unwrap();
    }
}

#[tokio::test]
async fn revision_close_before_probe() {
    for acknowledged in [true, false] {
        live_trades::ATTEMPTS.set(0);
        timeout(LIMIT, async {
            let (peer, config) = listener(Encoding::Json).await;
            let server = async {
                let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
                let req = ws.next().await.unwrap().unwrap();
                if acknowledged {
                    let request: Value = serde_json::from_slice(&req.into_data()).unwrap();
                    let ack = json!({"id":"1","arg":request["args"][0],"event":"subscribe"});
                    ws.send(Message::text(ack.to_string())).await.unwrap();
                    ws.send(Message::Ping(vec![1].into())).await.unwrap();
                    assert!(ws.next().await.unwrap().unwrap().is_pong());
                }
                live_trades::RECEIPT_DELAY.set(Duration::from_millis(1050));
                ws.send(Message::Close(None)).await.unwrap();
                assert!(ws.next().await.unwrap().unwrap().is_close());
            };
            let client =
                run::<LocalOkx, _, _, 1>(config, [local_okx_settings()], |_, _, _| panic!());
            let ((), result) = tokio::join!(server, client);
            assert_eq!(live_trades::ATTEMPTS.get(), 0);
            if acknowledged {
                result.unwrap();
            } else {
                assert!(matches!(result, Err(Error::Incomplete)));
            }
        })
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn revision_blocked_close_deadline() {
    use std::{future::poll_fn, task::Poll};
    timeout(LIMIT, async {
        let (peer, config) = listener(Encoding::Json).await;
        let server = async {
            let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
            ws.next().await.unwrap().unwrap();
            ws.send(Message::Close(None)).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_close());
        };
        let client = async {
            live_trades::CLOSE_DUE.set(false);
            live_trades::BLOCK_CLOSE.set(true);
            live_trades::ATTEMPTS.set(0);
            let mut run = std::pin::pin!(run::<LocalOkx, _, _, 1>(
                config,
                [local_okx_settings()],
                |_, _, _| panic!()
            ));
            poll_fn(|cx| {
                assert!(run.as_mut().poll(cx).is_pending());
                if live_trades::CLOSE_SEEN.take() {
                    Poll::Ready(())
                } else {
                    Poll::Pending
                }
            })
            .await;
            tokio::time::pause();
            tokio::time::advance(Duration::from_millis(1050)).await;
            assert!(matches!(run.await, Err(Error::Incomplete)));
            assert!(live_trades::CLOSE_DUE.get());
            tokio::time::resume();
            assert_eq!(live_trades::ATTEMPTS.get(), 0);
        };
        tokio::join!(server, client);
    })
    .await
    .unwrap()
}

#[test]
fn close_preserves_ack_and_response_expiry_at_equality() {
    use marketforge_sdk::{heartbeat::Heartbeat, subscription::Requests};
    for pending in [true, false] {
        let config = Config {
            ack_timeout: Duration::from_secs(2),
            ..Config::default()
        };
        let prepared =
            live_trades::prepare::<LocalOkx, _, _, 1>(&config, &[local_okx_settings()]).unwrap();
        let mut protocol = live_trades::Protocol::<LocalOkx, 1> {
            plan: prepared.plan,
            heart: prepared.heart,
            origin: tokio::time::Instant::now(),
        };
        if pending {
            protocol.plan.begin(0, Duration::ZERO, 0).unwrap();
        }
        let due = Duration::from_secs(1);
        assert!(protocol.heart.poll(due, 0).unwrap().is_some());
        protocol.heart.sent(due, Ok(())).unwrap();
        let result = protocol.check_close(Duration::from_secs(2), live_trades::CLOSING);
        if pending {
            assert!(matches!(result, Err(Error::Expired(0))), "{result:?}");
        } else {
            assert!(
                matches!(
                    result,
                    Err(Error::Heartbeat(marketforge_heartbeat::Error::Timeout))
                ),
                "{result:?}"
            );
        }
    }
}

#[test]
fn send_consumer_retains_send_future() {
    fn check(_: impl Send) {}
    check(run::<LocalOkx, _, _, 1>(
        Config::default(),
        [local_okx_settings()],
        |_, _, _| true,
    ));
}

#[tokio::test]
async fn audit_delayed_close() {
    use std::{future::poll_fn, task::Poll};
    timeout(LIMIT, async {
        let (peer, config) = listener(Encoding::Json).await;
        let server = async {
            let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
            let req = ws.next().await.unwrap().unwrap();
            let request: Value = serde_json::from_slice(&req.into_data()).unwrap();
            let ack = json!({"id":"1","arg":request["args"][0],"event":"subscribe"});
            ws.send(Message::text(ack.to_string())).await.unwrap();
            ws.send(Message::Ping(vec![1].into())).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_pong());
            ws.send(Message::Close(None)).await.unwrap();
            ws.next().await
        };
        let client = async {
            live_trades::CLOSE_DUE.set(false);
            live_trades::BLOCK_CLOSE.set(true);
            live_trades::ATTEMPTS.set(0);
            let mut run = std::pin::pin!(run::<LocalOkx, _, _, 1>(
                config,
                [local_okx_settings()],
                |_, _, _| panic!()
            ));
            poll_fn(|cx| {
                assert!(run.as_mut().poll(cx).is_pending());
                if live_trades::CLOSE_SEEN.take() {
                    Poll::Ready(())
                } else {
                    Poll::Pending
                }
            })
            .await;
            tokio::time::pause();
            tokio::time::advance(Duration::from_millis(2050)).await;
            let outcome = run.await;

            tokio::time::resume();
            assert_eq!(live_trades::ATTEMPTS.get(), 0);
            outcome
        };
        let (reply, outcome) = tokio::join!(server, client);
        assert!(
            outcome.is_ok(),
            "confirmed Close: {outcome:?}, peer: {reply:?}"
        );
        assert!(matches!(reply, Some(Ok(Message::Close(_)))));
    })
    .await
    .unwrap()
}

#[test]
fn close_suppresses_only_unexpired_scheduled_probes() {
    use marketforge_heartbeat::{CloseDeadline, Error as HeartError};
    use marketforge_sdk::heartbeat::Heartbeat;
    let ns = Duration::from_nanos(1);
    let due = Duration::from_secs(1);
    let end = due * 2;
    for observed in [due - ns, due, due + ns, end - ns, end, end + ns] {
        let prepared =
            live_trades::prepare::<LocalOkx, _, _, 1>(&Config::default(), &[local_okx_settings()])
                .unwrap();
        let mut protocol = live_trades::Protocol::<LocalOkx, 1> {
            plan: prepared.plan,
            heart: prepared.heart,
            origin: tokio::time::Instant::now(),
        };
        let state = live_trades::close_state(protocol.heart.scheduled_expiry(), observed);
        let result = protocol.check_close(end + ns, state);
        if observed < end {
            result.unwrap();
            assert_eq!(protocol.heart.deadline(), Some(due));
        } else {
            assert!(matches!(result, Err(Error::Heartbeat(HeartError::Missed))));
        }
    }
}

#[tokio::test]
async fn blocked_close_can_be_cancelled_or_retired() {
    use std::{future::poll_fn, task::Poll};
    for retire in [false, true] {
        timeout(LIMIT, async {
            let (peer, mut config) = listener(Encoding::Json).await;
            let (tx, rx) = watch::channel(config.generation);
            config.active = Some(rx);
            let server = async {
                let mut ws = accept_async(peer.accept().await.unwrap().0).await.unwrap();
                ws.next().await.unwrap().unwrap();
                ws.send(Message::Close(None)).await.unwrap();
                assert!(!matches!(ws.next().await, Some(Ok(_))));
            };
            let client = async {
                live_trades::BLOCK_CLOSE.set(true);
                live_trades::ATTEMPTS.set(0);
                let mut run = std::pin::pin!(run::<LocalOkx, _, _, 1>(
                    config,
                    [local_okx_settings()],
                    |_, _, _| panic!()
                ));
                poll_fn(|cx| {
                    assert!(run.as_mut().poll(cx).is_pending());
                    if live_trades::CLOSE_SEEN.take() {
                        Poll::Ready(())
                    } else {
                        Poll::Pending
                    }
                })
                .await;
                if retire {
                    tx.send(1).unwrap();
                    assert!(matches!(run.await, Err(Error::Retired)));
                }
                assert_eq!(live_trades::ATTEMPTS.get(), 0);
            };
            tokio::join!(server, client);
        })
        .await
        .unwrap();
    }
}

#[cfg(feature = "observability")]
#[tokio::test]
async fn operational_reports_are_independent_of_trade_delivery() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("mf-ops-{}", std::process::id()));
    let (peer, config) = listener(Encoding::Json).await;
    let mut child = Command::new(env!("CARGO_BIN_EXE_marketforge-live"))
        .args(["trades", "--reports"])
        .arg(&root)
        .args([
            &config.peer.unwrap().to_string(),
            "bitget",
            "spot",
            "json",
            "2",
            "BTCUSDT@7",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let status = || -> Option<Value> {
        fs::read(root.join("health.json"))
            .ok()
            .map(|bytes| serde_json::from_slice(&bytes).unwrap())
    };
    let server = async {
        let mut ws = accept(peer, &[A]).await;
        ws.send(trade(A, Encoding::Json)).await.unwrap();
        ws.send(confirm(A)).await.unwrap();
        ws.send(trade(A, Encoding::Json)).await.unwrap();
        loop {
            if let Some(state) = status()
                && state["ready"] == true
            {
                assert_eq!(state["valid"], true);
                assert_eq!(state["connected"], true);
                assert_eq!(state["frames"], 1);
                assert_eq!(state["rows"], 2);
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        ws.send(trade(A, Encoding::Json)).await.unwrap();
        // An idle client may have sent a protocol ping.
        while let Some(frame) = ws.next().await {
            if frame.unwrap().is_close() {
                break;
            }
        }
        ws.flush().await.unwrap();
    };
    if timeout(LIMIT, server).await.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("reporting session stalled");
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("frames=2 rows=4 early_rows=2")
    );
    let health = status().unwrap();
    assert_eq!(health["running"], false);
    assert_eq!(health["connected"], false);
    assert_eq!(health["valid"], false);
    let summary: Value =
        serde_json::from_slice(&fs::read(root.join("shutdown.json")).unwrap()).unwrap();
    assert_eq!(summary["rows"], 4);
    assert_eq!(summary["reporting_error"], false);
    let read = |file: &str| {
        fs::read_to_string(root.join(file))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .collect::<Vec<_>>()
    };
    let metrics = read("metrics.jsonl");
    assert_eq!(metrics.last(), Some(&health));
    assert!(metrics.iter().any(|m| m["ready"] == true));
    let events = read("events.jsonl");
    assert_eq!(events[0]["event"], "Connected");
    assert_eq!(events.last().unwrap()["event"], "Disconnected");
    assert!(events.iter().all(|e| e["severity"] == "info"));
    assert!(
        !Command::new(env!("CARGO_BIN_EXE_marketforge-live"))
            .args(["trades", "--reports"])
            .arg(&root)
            .args(["127.0.0.1:1", "bitget", "spot", "json", "2", "BTCUSDT@7"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(status().as_ref(), Some(&health));
    fs::remove_dir_all(root).unwrap();
}

#[cfg(feature = "observability")]
#[tokio::test]
async fn simultaneous_session_and_writer_failures_are_reported() {
    let root = std::env::temp_dir().join(format!("mf-two-errors-{}", std::process::id()));
    let (peer, config) = listener(Encoding::Json).await;
    let mut child = Command::new(env!("CARGO_BIN_EXE_marketforge-live"))
        .args(["trades", "--reports"])
        .arg(&root)
        .args([
            &config.peer.unwrap().to_string(),
            "bitget",
            "spot",
            "json",
            "1",
            "BTCUSDT@7",
        ])
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let server = async {
        let mut ws = accept(peer, &[A]).await;
        std::fs::create_dir(root.join("shutdown.json")).unwrap();
        ws.send(confirm(A)).await.unwrap();
        ws.send(Message::text("{")).await.unwrap();
        let _ = ws.next().await;
    };
    if timeout(LIMIT, server).await.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("session failed to shut down");
    }
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    let (session, writer) = stderr.split_once(". Report drain failed: ").expect(&stderr);
    assert!(
        !session
            .trim_start_matches("Live trade session failed: ")
            .is_empty()
    );
    assert!(!writer.trim().is_empty());
    std::fs::remove_dir_all(root).unwrap();
}
