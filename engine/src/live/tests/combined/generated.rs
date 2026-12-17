//! C06 runs this harness once per generated artifact from the Builder tests.
use super::*;
use marketforge_numerical::{Decimal, DecimalDecoder};
use marketforge_trades::normalize::{Details, Field, Output};
use std::{
    env,
    fmt::Debug,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug)]
enum Scenario {
    Accepted,
    Rejected,
    Malformed,
    CrossSymbol,
    Exhausted,
    Short,
}

async fn serve(peer: TcpListener, symbols: &[&str], encoding: Encoding, case: Scenario) {
    let mut ws = accept(peer, symbols).await;
    ws.send(trade(A, encoding)).await.unwrap();
    match case {
        Scenario::Accepted => {
            for s in symbols.iter().rev() {
                ws.send(confirm(s)).await.unwrap();
                ws.send(trade(s, encoding)).await.unwrap();
            }
            assert!(ws.next().await.unwrap().unwrap().is_close());
            ws.flush().await.unwrap();
        }
        Scenario::Short => {
            for s in symbols.iter().rev() {
                ws.send(confirm(s)).await.unwrap();
            }
            ws.send(trade(symbols[2], encoding)).await.unwrap();
            ws.close(None).await.unwrap();
        }
        Scenario::Exhausted => {
            ws.send(confirm(symbols[2])).await.unwrap();
            for _ in symbols {
                ws.send(trade(symbols[2], encoding)).await.unwrap();
            }
        }
        Scenario::CrossSymbol => {
            for s in symbols {
                ws.send(confirm(s)).await.unwrap();
            }
            let bad = if encoding == SBE {
                // One symbol covers the entire group on this wire.
                trade("FOREIGN", encoding)
            } else {
                let mut value: Value =
                    serde_json::from_slice(&trade(A, encoding).into_data()).unwrap();
                value["data"][1]["symbol"] = json!(B);
                Message::text(value.to_string())
            };
            ws.send(bad).await.unwrap();
        }
        Scenario::Rejected => {
            ws.send(Message::text(
                json!({"event":"error","arg":arg(A)}).to_string(),
            ))
            .await
            .unwrap();
        }
        Scenario::Malformed => {
            ws.send(confirm(A)).await.unwrap();
            let bad = malformed(A, encoding);
            ws.send(bad).await.unwrap();
        }
    }
}

fn decimal(symbol: &'static str) -> Settings<'static, DecimalDecoder, Native<DecimalDecoder>> {
    let original = setting(symbol, 2);
    Settings::new(
        original.route(),
        Instrument {
            revision: 7,
            ..original.instrument()
        },
        DecimalDecoder::new(Domain::NonNegative),
        Native(DecimalDecoder::new(Domain::Signed)),
    )
    .unwrap()
}

fn clock() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

fn check_receipt(line: &str, start: u128) -> String {
    let (a, stamp) = line.split_once("received_ns: Some(").unwrap();
    let (ns, b) = stamp.split_once(')').unwrap();
    assert!((start..=clock()).contains(&ns.parse().unwrap()));
    format!("{a}{b}")
}

async fn compare<D: Field + Debug, const N: usize>(
    executable: &Path,
    encoding: Encoding,
    settings: [Settings<'static, D, Native<D>>; N],
    case: Scenario,
) where
    D::Output: Debug,
{
    let symbols = settings.map(|s| s.instrument().symbol);
    let start = clock();
    let (peer, mut config) = listener(encoding).await;
    config.frame_limit = Some(N);
    let mut expected = Vec::new();
    let client = run::<Bitget, _, _, N>(config, settings, |generation, i, batch| {
        let index = if matches!(case, Scenario::Exhausted) {
            2
        } else {
            N - 1 - expected.len()
        };
        assert_eq!((generation, i), (0, index));
        assert_eq!(batch.sent_ns, Some(16_000_000));
        assert_eq!(batch.settings().instrument(), settings[i].instrument());
        check_rows(batch, encoding, &settings[i]);
        expected.push(check_receipt(&format!("{generation} {i} {batch:?}"), start));
        true
    });
    let ((), result) = tokio::join!(serve(peer, &symbols, encoding, case), client);
    let (peer, config) = listener(encoding).await;
    let mut child = Command::new(executable)
        .env_clear()
        .current_dir("/")
        .args([
            config.peer.unwrap().to_string(),
            "10000".into(),
            N.to_string(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if timeout(LIMIT, async {
        serve(peer, &symbols, encoding, case).await;
        while child.try_wait().unwrap().is_none() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .is_err()
    {
        let _ = child.kill();
        let _ = child.wait();
        panic!("generated connection stalled")
    }
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    match case {
        Scenario::Accepted | Scenario::Short => {
            let count = if matches!(case, Scenario::Short) {
                1
            } else {
                N
            };
            let report = result.unwrap();
            assert_eq!(
                (report.frames, report.rows, report.early_rows),
                (count, 2 * count, 2)
            );
            assert!(output.status.success(), "{stderr}");
            let mut lines = stdout.lines();
            for frame in expected {
                assert_eq!(check_receipt(lines.next().unwrap(), start), frame);
            }
            let stats = lines
                .next()
                .unwrap()
                .strip_prefix(&format!("frames={count} rows={} early=2 ns=", 2 * count))
                .unwrap();
            assert!(stats.parse::<u128>().unwrap() < LIMIT.as_nanos());
            assert!(lines.next().is_none());
        }
        Scenario::Exhausted => {
            assert!(matches!(result, Err(Error::Incomplete)));
            assert!(!output.status.success());
            assert_eq!(stderr.trim(), "Error: Incomplete");
            assert_eq!(expected.len(), N);
            assert_eq!(
                stdout
                    .lines()
                    .map(|line| check_receipt(line, start))
                    .collect::<Vec<_>>(),
                expected
            );
        }
        Scenario::Rejected | Scenario::Malformed | Scenario::CrossSymbol => {
            let err = result.unwrap_err();
            assert!(
                matches!(
                    (case, &err),
                    (Scenario::Rejected, Error::Rejected(0))
                        | (
                            Scenario::Malformed | Scenario::CrossSymbol,
                            Error::Decode(_)
                        )
                ),
                "{err:?}"
            );
            assert!(expected.is_empty() && stdout.is_empty());
            assert!(!output.status.success());
            assert_eq!(stderr.trim(), format!("Error: {err:?}"));
        }
    }
}

async fn output_failure(executable: &Path, closed: bool) {
    let (peer, config) = listener(Encoding::Json).await;
    let mut child = Command::new(executable)
        .env_clear()
        .current_dir("/")
        .args([
            config.peer.unwrap().to_string(),
            "10000".into(),
            "none".into(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if closed {
        drop(child.stdout.take());
    }
    // A closed pipe must interrupt even an idle socket. An unread pipe must
    // saturate the bounded queue without blocking the connection owner.
    if timeout(LIMIT, async {
        let mut ws = accept(peer, &[A]).await;
        ws.send(confirm(A)).await.unwrap();
        for _ in 0..if closed { 1 } else { 1024 } {
            if ws.send(trade(A, Encoding::Json)).await.is_err() {
                break;
            }
        }
        while child.try_wait().unwrap().is_none() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .is_err()
    {
        let _ = child.kill();
        let _ = child.wait();
        panic!("diagnostic output stalled shutdown")
    }
    let output = child.wait_with_output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    if closed {
        assert!(stderr.contains("BrokenPipe"), "{stderr}");
    } else {
        assert!(stderr.contains("Backpressure"), "{stderr}");
    }
}

#[tokio::test]
#[ignore = "requires a C06 artifact, exercised by workshop/builder/test_artifact.py"]
async fn differential() {
    compare_selected(None).await;
}

#[tokio::test]
#[ignore = "requires an exact C06 shared trio scenario and binary"]
async fn shared_trio_case() {
    let name = env::var("C06_SCENARIO").unwrap();
    compare_selected(Some(&name)).await;
    println!("verified {name} 10000 3");
}

async fn compare_selected(selected: Option<&str>) {
    let binary = env::var("MARKETFORGE_GENERATED_TRADES").unwrap();
    let exe = Path::new(&binary);
    let encoding = match env::var("C06_ENCODING").unwrap().as_str() {
        "json" => Encoding::Json,
        "sbe" => SBE,
        _ => panic!(),
    };
    let binding = env::var("C06_BINDING").unwrap();
    if selected.is_some() {
        assert!(matches!(binding.as_str(), "fixed3" | "decimal3"));
    }
    if encoding == Encoding::Json && binding == "decimal1" {
        output_failure(exe, true).await;
        output_failure(exe, false).await;
    }
    let mut cases = vec![Scenario::Accepted, Scenario::Rejected, Scenario::Malformed];
    if matches!(binding.as_str(), "fixed3" | "decimal3") {
        cases.extend([Scenario::Short, Scenario::Exhausted, Scenario::CrossSymbol]);
    }
    if let Some(name) = selected {
        cases.retain(|case| format!("{case:?}") == name);
        assert_eq!(cases.len(), 1, "unknown shared trio scenario");
    }
    for case in cases {
        timeout(3 * LIMIT, async {
            match binding.as_str() {
                "decimal3" => {
                    compare(
                        exe,
                        encoding,
                        [decimal(A), decimal(B), decimal("SOLUSDT")],
                        case,
                    )
                    .await
                }
                "fixed3" => {
                    compare(
                        exe,
                        encoding,
                        [setting(A, 2), setting(B, 4), setting("SOLUSDT", 6)],
                        case,
                    )
                    .await
                }
                "decimal1" => compare(exe, encoding, [decimal(A)], case).await,
                "decimal2" => compare(exe, encoding, [decimal(A), decimal(B)], case).await,
                "fixed1" => compare(exe, encoding, [setting(A, 2)], case).await,
                "fixed2" => compare(exe, encoding, [setting(A, 2), setting(B, 4)], case).await,
                _ => panic!(),
            }
        })
        .await
        .unwrap();
    }
}

fn malformed(symbol: &str, encoding: Encoding) -> Message {
    if encoding == SBE {
        let mut frame = trade(symbol, SBE).into_data().to_vec();
        frame[28 + 40 + 32] = 9;
        Message::binary(frame)
    } else {
        Message::text(
            trade(symbol, encoding)
                .to_text()
                .unwrap()
                .replace("12.35", "not-price"),
        )
    }
}

fn check_rows<D: Field>(
    batch: &Output<'_, D, Native<D>, Details<'_>>,
    encoding: Encoding,
    selected: &Settings<'_, D, Native<D>>,
) {
    assert_eq!(batch.frame().trades.len(), 2);
    let (p, Native(q)) = selected.fields();
    for (k, row) in batch.frame().trades.iter().enumerate() {
        assert_eq!(
            p.decimal(row.price).unwrap(),
            Decimal::new(1234 + k as i64, 2)
        );
        assert_eq!(
            q.decimal(row.quantity).unwrap(),
            Decimal::new(123 + k as i64, 3)
        );
        assert_eq!(row.event_ns, (14 + k as i128) * 1_000_000);
        assert_eq!(row.side, [Side::Sell, Side::Buy][k]);
        assert_eq!(
            row.metadata.id,
            if encoding == SBE {
                Id::Number(1 + k as u64)
            } else {
                Id::Text(["1", "2"][k])
            }
        );
    }
}

#[path = "dedicated.rs"]
mod pair;

#[tokio::test]
#[ignore = "requires two C06 allocations, exercised by workshop/builder/test_artifact.py"]
async fn dedicated() {
    pair::compare_allocations().await;
}

#[path = "hybrid.rs"]
mod mixed;

#[tokio::test]
#[ignore = "requires a C06 hybrid allocation, exercised by workshop/builder/test_artifact.py"]
async fn hybrid() {
    mixed::compare_allocations(None).await;
}

#[tokio::test]
#[ignore = "requires an exact C06 hybrid scenario and binary"]
async fn hybrid_case() {
    let name = env::var("C06_SCENARIO").unwrap();
    mixed::compare_allocations(Some(&name)).await;
}

#[path = "trio.rs"]
mod trio;

#[tokio::test]
#[ignore = "requires a C06 dedicated trio, exercised by workshop/builder/test_trade_choice.py"]
async fn dedicated_trio() {
    trio::compare_allocations(None).await;
}

#[tokio::test]
#[ignore = "requires an exact C06 dedicated trio scenario and binary"]
async fn trio_case() {
    let name = env::var("C06_SCENARIO").unwrap();
    trio::compare_allocations(Some(&name)).await;
}
