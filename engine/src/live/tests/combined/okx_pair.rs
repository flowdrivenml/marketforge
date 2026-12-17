//! Exercise OKX request-local string IDs and per-argument confirmations.
use super::*;
use marketforge_subscription::Okx;

const SYMBOLS: [&str; 2] = ["BTC-USDT", "ETH-USDT"];
#[derive(Clone, Copy, Debug, PartialEq)]
enum Script {
    Accepted,
    Exhausted,
    WrongId,
    Sibling,
    Rejected,
    Tail,
}

fn argument(i: usize) -> Value {
    json!({"channel":"trades","instId":SYMBOLS[i]})
}
fn reply(i: usize, id: &str, event: &str) -> Message {
    Message::text(json!({"event":event,"id":id,"arg":argument(i)}).to_string())
}
fn frame(i: usize, tail: bool) -> Message {
    let row = json!({"instId":SYMBOLS[i],"tradeId":"3","px":"10","ts":"19","sz":"1.0","side":"buy","count":"7","source":"0"});
    let mut rows = vec![row];
    if tail {
        rows.push(json!({}));
    }
    Message::text(json!({"arg":argument(i),"data":rows}).to_string())
}

async fn serve(listener: TcpListener, dedicated: bool, script: Script) {
    let request = |args: Vec<Value>| json!({"op":"subscribe","args":args,"id":"1"});
    if dedicated {
        let requests = [request(vec![argument(0)]), request(vec![argument(1)])];
        let (a, b) = tokio::join!(socket(&listener, &requests), socket(&listener, &requests));
        assert_ne!(a.0, b.0);
        let (mut l, mut r) = if a.0 == 0 { (a.1, b.1) } else { (b.1, a.1) };
        match script {
            Script::Accepted => {
                l.send(frame(0, false)).await.unwrap();
                ping(&mut l, 3).await;
                r.send(reply(1, "1", "subscribe")).await.unwrap();
                r.send(frame(1, false)).await.unwrap();
                finish(&mut r).await;
                l.send(reply(0, "1", "subscribe")).await.unwrap();
                l.send(frame(0, false)).await.unwrap();
                finish(&mut l).await;
                return;
            }
            Script::WrongId => r.send(reply(1, "2", "subscribe")).await.unwrap(),
            Script::Sibling => r.send(reply(0, "1", "subscribe")).await.unwrap(),
            Script::Rejected => r.send(reply(1, "1", "error")).await.unwrap(),
            Script::Tail => {
                r.send(reply(1, "1", "subscribe")).await.unwrap();
                r.send(frame(1, true)).await.unwrap();
            }
            Script::Exhausted => unreachable!(),
        }
        assert!(!matches!(l.next().await, Some(Ok(m)) if !m.is_close()));
    } else {
        let (_, mut ws) = socket(&listener, &[request(vec![argument(0), argument(1)])]).await;
        ws.send(frame(0, false)).await.unwrap();
        ping(&mut ws, 1).await;
        ws.send(reply(1, "1", "subscribe")).await.unwrap();
        ws.send(frame(1, false)).await.unwrap();
        if script == Script::Accepted {
            ws.send(reply(0, "1", "subscribe")).await.unwrap();
            ws.send(frame(0, false)).await.unwrap();
            finish(&mut ws).await;
        }
    }
}

async fn compare_okx(exe: &Path, dedicated: bool, script: Script) {
    let cap = if !dedicated && script == Script::Accepted {
        2
    } else {
        1
    };
    let (peer, mut config) = listener(Encoding::Json).await;
    config.frame_limit = Some(cap);
    let settings = SYMBOLS.map(|symbol| {
        let scale = if symbol == SYMBOLS[0] { 1 } else { 2 };
        let field = FixedPointDecoder::new(scale, Domain::NonNegative).unwrap();
        Settings::new(
            Route {
                feed: Feed::OkxTrades,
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
    let callback = |owner: usize| {
        let trace = &trace;
        move |generation,
              local: usize,
              batch: &Output<'_, FixedPointDecoder, Native<FixedPointDecoder>, Details>| {
            let i = owner + local;
            assert_eq!((generation, i), (0, 1 - trace.borrow().len()));
            let unit = [10, 100][i];
            let [row] = batch.frame().trades.as_slice() else {
                panic!("expected exactly one complete row");
            };
            assert_eq!((row.price.units(), row.quantity.units()), (10 * unit, unit));
            assert_eq!(batch.settings().instrument(), settings[i].instrument());
            assert_eq!(
                row.group,
                marketforge_trades::Group::Okx {
                    count: 7,
                    source: Some("0")
                }
            );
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
    let ((), reference) = tokio::join!(serve(peer, dedicated, script), client);
    let (peer, config) = listener(Encoding::Json).await;
    let addr = config.peer.unwrap();
    let cap = cap.to_string();
    let ((), (ok, stdout, stderr)) = tokio::join!(
        serve(peer, dedicated, script),
        launch(exe, addr, 10000, &cap, Pipe::Read)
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
                    | (Script::Tail, Error::Decode(_))
            ),
            "{script:?}: {error:?}"
        );
    }
    assert!(lines.next().is_none());
}

#[tokio::test]
#[ignore = "requires generated OKX pair and shared binaries"]
async fn allocations() {
    for dedicated in [true, false] {
        let exe = env::var(if dedicated {
            "MARKETFORGE_GENERATED_TRADES"
        } else {
            "C06_SHARED_TRADES"
        })
        .unwrap();
        let scripts: &[_] = if dedicated {
            &[
                Script::Accepted,
                Script::WrongId,
                Script::Sibling,
                Script::Rejected,
                Script::Tail,
            ]
        } else {
            &[Script::Accepted, Script::Exhausted]
        };
        for script in scripts {
            timeout(3 * LIMIT, compare_okx(Path::new(&exe), dedicated, *script))
                .await
                .unwrap();
        }
    }
}
