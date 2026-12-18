//! Exercise OKX request-local string IDs and per-argument confirmations.
use super::*;
use marketforge_subscription::Okx;

const SYMBOLS: [&str; 2] = ["BTC-USDT", "ETH-USDT"];
#[derive(Clone, Copy, Debug, PartialEq)]
enum Script {
    Accepted,
    Exhausted,
    Expired,
    GroupedRow,
    WrongId,
    Sibling,
    Rejected,
    Tail,
}

#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Shared,
    Dedicated,
    Mixed,
    MixedReversed,
}

impl Layout {
    fn scripts(self) -> &'static [Script] {
        use Script::*;
        match self {
            Self::Shared => &[Accepted, Exhausted],
            Self::Dedicated => &[Accepted, WrongId, Sibling, Rejected, Tail],
            Self::Mixed => &[Accepted, Sibling, Rejected, Expired, GroupedRow],
            Self::MixedReversed => &[Accepted, Sibling, Rejected, Expired, Tail],
        }
    }

    fn individual(self, i: usize) -> bool {
        matches!((self, i), (Self::Mixed, 1) | (Self::MixedReversed, 0))
    }
    fn argument(self, i: usize) -> Value {
        let channel = if self.individual(i) {
            "trades-all"
        } else {
            "trades"
        };
        json!({"channel":channel,"instId":SYMBOLS[i]})
    }
    fn reply(self, i: usize, id: &str, event: &str) -> Message {
        Message::text(json!({"event":event,"id":id,"arg":self.argument(i)}).to_string())
    }
    fn frame(self, i: usize, tail: bool) -> Message {
        let mut row = json!({"instId":SYMBOLS[i],"tradeId":"3","px":"10","ts":"19","sz":"1.0","side":"buy","source":"0"});
        if !self.individual(i) {
            row["count"] = json!("7");
        }
        let mut rows = vec![row];
        if tail {
            rows.push(json!({}));
        }
        Message::text(json!({"arg":self.argument(i),"data":rows}).to_string())
    }
}

struct Upgrade<'a>(&'a mut String);
impl Callback for Upgrade<'_> {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
        self.0.push_str(request.uri().path());
        Ok(response)
    }
}

async fn okx_socket(listener: &TcpListener, layout: Layout) -> (usize, Socket) {
    // Identify each owner by its native request, independently of connection order.
    let mut path = String::new();
    let mut ws =
        tokio_tungstenite::accept_hdr_async(listener.accept().await.unwrap().0, Upgrade(&mut path))
            .await
            .unwrap();
    let message = ws.next().await.unwrap().unwrap();
    assert!(message.is_text());
    let request: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
    let index = (0..2)
        .find(|&i| request == json!({"op":"subscribe","args":[layout.argument(i)],"id":"1"}))
        .unwrap_or_else(|| panic!("unexpected subscription {request}"));
    let expected = if layout.individual(index) {
        "/ws/v5/business"
    } else {
        "/ws/v5/public"
    };
    assert_eq!(path, expected);
    (index, ws)
}

async fn serve(listener: TcpListener, layout: Layout, script: Script) {
    if layout != Layout::Shared {
        let (a, b) = tokio::join!(okx_socket(&listener, layout), okx_socket(&listener, layout));
        assert_ne!(a.0, b.0);
        let (mut l, mut r) = if a.0 == 0 { (a.1, b.1) } else { (b.1, a.1) };
        match script {
            Script::Accepted => {
                l.send(layout.frame(0, false)).await.unwrap();
                ping(&mut l, 3).await;
                r.send(layout.reply(1, "1", "subscribe")).await.unwrap();
                r.send(layout.frame(1, false)).await.unwrap();
                finish(&mut r).await;
                l.send(layout.reply(0, "1", "subscribe")).await.unwrap();
                l.send(layout.frame(0, false)).await.unwrap();
                finish(&mut l).await;
                return;
            }
            Script::WrongId => r.send(layout.reply(1, "2", "subscribe")).await.unwrap(),
            Script::Sibling => r.send(layout.reply(0, "1", "subscribe")).await.unwrap(),
            Script::Rejected => r.send(layout.reply(1, "1", "error")).await.unwrap(),
            Script::Tail => {
                r.send(layout.reply(1, "1", "subscribe")).await.unwrap();
                r.send(layout.frame(1, true)).await.unwrap();
            }
            Script::Expired => {
                l.send(layout.reply(0, "1", "subscribe")).await.unwrap();
                ping(&mut l, 4).await;
                // The right owner must expire even after receiving an early trade.
                r.send(layout.frame(1, false)).await.unwrap();
            }
            Script::GroupedRow => {
                r.send(layout.reply(1, "1", "subscribe")).await.unwrap();
                let mut value: Value =
                    serde_json::from_slice(&layout.frame(1, false).into_data()).unwrap();
                value["data"][0]["count"] = json!("7");
                r.send(Message::text(value.to_string())).await.unwrap();
            }
            Script::Exhausted => unreachable!(),
        }
        assert!(!matches!(l.next().await, Some(Ok(m)) if !m.is_close()));
    } else {
        let request =
            json!({"op":"subscribe","args":[layout.argument(0), layout.argument(1)],"id":"1"});
        let (_, mut ws) = socket(&listener, &[request]).await;
        ws.send(layout.frame(0, false)).await.unwrap();
        ping(&mut ws, 1).await;
        ws.send(layout.reply(1, "1", "subscribe")).await.unwrap();
        ws.send(layout.frame(1, false)).await.unwrap();
        if script == Script::Accepted {
            ws.send(layout.reply(0, "1", "subscribe")).await.unwrap();
            ws.send(layout.frame(0, false)).await.unwrap();
            finish(&mut ws).await;
        }
    }
}

async fn compare_okx(exe: &Path, layout: Layout, script: Script) -> (u64, usize) {
    let dedicated = layout != Layout::Shared;
    let ack_ms = if script == Script::Expired {
        500
    } else {
        10000
    };
    let cap = if !dedicated && script == Script::Accepted {
        2
    } else {
        1
    };
    let (peer, mut config) = listener(Encoding::Json).await;
    config.frame_limit = Some(cap);
    config.ack_timeout = Duration::from_millis(ack_ms);
    let settings = [0, 1].map(|i| {
        let symbol = SYMBOLS[i];
        let scale = [1, 2][i];
        let field = FixedPointDecoder::new(scale, Domain::NonNegative).unwrap();
        Settings::new(
            Route {
                feed: if layout.individual(i) {
                    Feed::OkxAll
                } else {
                    Feed::OkxTrades
                },
                symbol,
                market: Market::Spot,
            },
            Instrument {
                symbol,
                revision: 7,
                market: Market::Spot,
                exchange: Exchange::Okx,
                native: Base,
                contract: None,
            },
            field,
            Native(field),
        )
        .unwrap()
    });
    let start = clock();
    let trace = std::cell::RefCell::new(Vec::new());
    type Batch<'a> = Output<'a, FixedPointDecoder, Native<FixedPointDecoder>, Details<'a>>;
    let callback = |owner: usize| {
        let trace = &trace;
        move |generation, local: usize, batch: &Batch<'_>| {
            let i = owner + local;
            assert_eq!((generation, i), (0, 1 - trace.borrow().len()));
            let unit = [10, 100][i];
            let [row] = batch.frame().trades.as_slice() else {
                panic!("expected exactly one complete row");
            };
            assert_eq!((row.price.units(), row.quantity.units()), (10 * unit, unit));
            assert_eq!(batch.settings().instrument(), settings[i].instrument());
            assert_eq!(batch.settings().route().feed, settings[i].route().feed);
            assert_eq!(row.metadata.id, Id::Text("3"));
            assert_eq!(row.event_ns, 19_000_000);
            assert_eq!(row.side, Side::Buy);
            let expected = if layout.individual(i) {
                marketforge_trades::Group::Individual
            } else {
                marketforge_trades::Group::Okx {
                    count: 7,
                    source: Some("0"),
                }
            };
            assert_eq!(row.group, expected);
            trace
                .borrow_mut()
                .push(check_receipt(&format!("{generation} {i} {batch:?}"), start));
            true
        }
    };
    let client = async {
        if dedicated {
            let (a, b) = tokio::try_join!(
                run::<Okx, _, _, 1>(
                    Config {
                        peer: config.peer,
                        frame_limit: Some(cap),
                        ack_timeout: config.ack_timeout,
                        ..Default::default()
                    },
                    [settings[0]],
                    callback(0)
                ),
                run::<Okx, _, _, 1>(config, [settings[1]], callback(1))
            )?;
            Ok::<_, Error>(vec![a, b])
        } else {
            Ok(vec![
                run::<Okx, _, _, 2>(config, settings, callback(0)).await?,
            ])
        }
    };
    let ((), reference) = tokio::join!(serve(peer, layout, script), client);
    let (peer, config) = listener(Encoding::Json).await;
    let addr = config.peer.unwrap();
    let limit = cap.to_string();
    let ((), (ok, stdout, stderr)) = tokio::join!(
        serve(peer, layout, script),
        launch(exe, addr, ack_ms, &limit, Pipe::Read)
    );
    let mut lines = stdout.lines();
    let frames = trace.into_inner();
    for frame in &frames {
        assert_eq!(check_receipt(lines.next().unwrap(), start), *frame);
    }
    if script == Script::Accepted {
        assert!(ok, "{stderr}");
        assert_eq!(frames.len(), 2);
        for (i, r) in reference.unwrap().iter().enumerate() {
            let expected_rows = if dedicated { 1 } else { 2 };
            assert_eq!(
                (r.frames, r.rows, r.early_rows),
                (expected_rows, expected_rows, usize::from(i == 0))
            );
            let label = if dedicated {
                format!("subscription={i} ")
            } else {
                String::new()
            };
            let expected = format!(
                "{label}frames={} rows={} early={} ns=",
                r.frames, r.rows, r.early_rows
            );
            lines
                .next()
                .unwrap()
                .strip_prefix(&expected)
                .unwrap()
                .parse::<u128>()
                .unwrap();
        }
    } else {
        let error = reference.unwrap_err();
        let wanted = if dedicated {
            format!("Error: {:?}", format!("subscription 1: {error:?}"))
        } else {
            format!("Error: {error:?}")
        };
        assert!(!ok);
        assert_eq!(stderr.trim(), wanted);
        if script == Script::Exhausted {
            assert!(matches!(error, Error::Incomplete));
            assert_eq!(frames.len(), 1);
        } else {
            assert!(frames.is_empty());
        }
        assert!(
            matches!(
                (script, &error),
                (Script::Rejected, Error::Rejected(0))
                    | (Script::Exhausted, Error::Incomplete)
                    | (
                        Script::WrongId | Script::Sibling,
                        Error::Protocol(marketforge_subscription::Error::Correlation)
                    )
                    | (Script::Tail | Script::GroupedRow, Error::Decode(_))
                    | (Script::Expired, Error::Expired(0))
            ),
            "{script:?}: {error:?}"
        );
    }
    assert!(lines.next().is_none());
    (ack_ms, cap)
}

async fn check(exe: &Path, layout: Layout, selected: Option<&str>) {
    let mut matched = false;
    for &script in layout.scripts() {
        if selected.is_some_and(|name| name != format!("{script:?}")) {
            continue;
        }
        let (ack_ms, cap) = timeout(3 * LIMIT, compare_okx(exe, layout, script))
            .await
            .unwrap_or_else(|_| panic!("stalled OKX case {script:?}"));
        if selected.is_some() {
            assert!(!matched, "duplicate OKX case");
            println!("verified {script:?} {ack_ms} {cap}");
        }
        matched = true;
    }
    assert!(matched, "unknown OKX case");
}

#[tokio::test]
#[ignore = "requires generated OKX pair and shared binaries"]
async fn allocations() {
    for layout in [Layout::Dedicated, Layout::Shared] {
        let dedicated = layout == Layout::Dedicated;
        let exe = env::var(if dedicated {
            "MARKETFORGE_GENERATED_TRADES"
        } else {
            "C06_SHARED_TRADES"
        })
        .unwrap();
        check(Path::new(&exe), layout, None).await;
    }
}

#[tokio::test]
#[ignore = "requires an exact OKX allocation scenario and binary"]
async fn allocation_case() {
    let exe = env::var("MARKETFORGE_GENERATED_TRADES").unwrap();
    let scenario = env::var("C06_SCENARIO").unwrap();
    assert_eq!(env::var("C06_ENCODING").unwrap(), "json");
    let layout = match env::var("C06_BINDING").unwrap().as_str() {
        "okx_shared" => Layout::Shared,
        "okx_dedicated" => Layout::Dedicated,
        "okx_mixed" => Layout::Mixed,
        "okx_mixed_reversed" => Layout::MixedReversed,
        name => panic!("unknown OKX binding {name}"),
    };
    check(Path::new(&exe), layout, Some(&scenario)).await;
}
