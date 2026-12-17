//! One shared pair and one singleton, identified by native requests on a single listener.
use super::*;
use pair::{
    Pipe, Trace, burst, check_output, failed_writer, finish, launch, ping, sockets, timed_trade,
};

const C: &str = "SOLUSDT";
const SYMBOLS: [&str; 3] = [A, B, C];

#[derive(Clone, Copy)]
struct Layout {
    shared: [usize; 2],
    isolated: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Partial,
    Burst,
    Short,
    PendingCap,
    PendingClose,
    RejectShared,
    RejectIsolated,
    ExpireShared,
    ForeignReply,
    ForeignTrade,
    BadTail,
}

impl Case {
    fn limit(self) -> usize {
        if self == Self::PendingCap { 1 } else { 2 }
    }

    fn ack_ms(self) -> u64 {
        if self == Self::ExpireShared {
            500
        } else {
            10000
        }
    }

    // Local binding and native send time in milliseconds, in per-socket order.
    fn frames(self) -> [&'static [(usize, i128)]; 2] {
        match self {
            Self::Partial => [&[(1, 16), (0, 16)], &[(0, 16), (0, 17)]],
            Self::Burst => [&[(0, 16), (0, 17)], &[(0, 16), (0, 17)]],
            Self::Short => [&[], &[(0, 16)]],
            Self::PendingCap | Self::BadTail => [&[(0, 16)], &[]],
            _ => [&[], &[]],
        }
    }

    fn early(self) -> [usize; 2] {
        if self == Self::Partial {
            [4, 2]
        } else {
            [0, 0]
        }
    }
}

fn reject(symbol: &str) -> Message {
    Message::text(json!({"event":"error","arg":arg(symbol)}).to_string())
}

async fn serve(listener: TcpListener, layout: Layout, encoding: Encoding, case: Case) {
    let both = layout.shared.map(|i| SYMBOLS[i]);
    let [first, second] = both;
    let single = SYMBOLS[layout.isolated];
    let [mut shared, mut isolated] = sockets(listener, [&both, &[single]]).await;
    match case {
        Case::Partial => {
            for symbol in both {
                shared
                    .send(timed_trade(symbol, encoding, 15))
                    .await
                    .unwrap();
            }
            isolated
                .send(timed_trade(single, encoding, 15))
                .await
                .unwrap();
            tokio::join!(ping(&mut shared, 1), ping(&mut isolated, 2));
            shared.send(confirm(second)).await.unwrap();
            shared.send(trade(second, encoding)).await.unwrap();
            ping(&mut shared, 3).await;
            isolated.send(confirm(single)).await.unwrap();
            burst(&mut isolated, single, encoding).await;
            finish(&mut isolated).await;
            shared.send(confirm(first)).await.unwrap();
            shared.send(trade(first, encoding)).await.unwrap();
            finish(&mut shared).await;
            return;
        }
        Case::Burst | Case::Short => {
            shared.send(confirm(first)).await.unwrap();
            shared.send(confirm(second)).await.unwrap();
            isolated.send(confirm(single)).await.unwrap();
            ping(&mut isolated, 4).await;
            if case == Case::Burst {
                burst(&mut shared, first, encoding).await;
            } else {
                shared.send(Message::Close(None)).await.unwrap();
            }
            finish(&mut shared).await;
            if case == Case::Burst {
                burst(&mut isolated, single, encoding).await;
            } else {
                isolated.send(trade(single, encoding)).await.unwrap();
                isolated.send(Message::Close(None)).await.unwrap();
            }
            finish(&mut isolated).await;
            return;
        }
        Case::PendingCap => {
            shared.send(confirm(first)).await.unwrap();
            shared.send(trade(first, encoding)).await.unwrap();
        }
        Case::PendingClose => shared.send(Message::Close(None)).await.unwrap(),
        Case::RejectShared | Case::ExpireShared => {
            shared.send(confirm(first)).await.unwrap();
            isolated.send(confirm(single)).await.unwrap();
            tokio::join!(ping(&mut shared, 5), ping(&mut isolated, 6));
            if case == Case::RejectShared {
                shared.send(reject(second)).await.unwrap();
            }
        }
        Case::RejectIsolated => isolated.send(reject(single)).await.unwrap(),
        Case::ForeignReply => shared.send(confirm(single)).await.unwrap(),
        Case::ForeignTrade => {
            isolated.send(confirm(single)).await.unwrap();
            isolated.send(trade(second, encoding)).await.unwrap();
        }
        Case::BadTail => {
            shared.send(confirm(first)).await.unwrap();
            shared.send(confirm(second)).await.unwrap();
            shared.send(trade(first, encoding)).await.unwrap();
            shared.send(malformed(second, encoding)).await.unwrap();
        }
    }
    // A pending sibling has a longer deadline than the test watchdog.
    let mut sibling = match case {
        Case::RejectIsolated | Case::ForeignTrade => shared,
        _ => isolated,
    };
    assert!(!matches!(sibling.next().await, Some(Ok(m)) if !m.is_close()));
}

async fn reference<D: Field + Debug, const N: usize>(
    config: Config,
    logical: [usize; N],
    settings: [Settings<'static, D, Native<D>>; 3],
    expected: &[(usize, i128)],
    trace: &mut Vec<String>,
) -> Result<Report, Error>
where
    D::Output: Debug,
{
    let start = clock();
    let encoding = config.encoding;
    let selected = logical.map(|i| settings[i]);
    run::<Bitget, _, _, N>(config, selected, |generation, local, batch| {
        let (binding, sent_ms) = expected[trace.len()];
        assert_eq!((generation, local), (0, binding));
        let index = logical[local];
        assert_eq!(batch.sent_ns, Some(sent_ms * 1_000_000));
        assert_eq!(batch.settings().instrument(), settings[index].instrument());
        if encoding == SBE {
            let marketforge_trades::Header::Sbe {
                index: header,
                symbol,
                ..
            } = batch.frame().header
            else {
                panic!("missing SBE header")
            };
            assert_eq!((header, symbol), (local, SYMBOLS[index]));
        }
        check_rows(batch, encoding, &settings[index]);
        trace.push(check_receipt(
            &format!("{generation} {index} {batch:?}"),
            start,
        ));
        true
    })
    .await
}

async fn compare<D: Field + Debug>(
    exe: &Path,
    layout: Layout,
    encoding: Encoding,
    settings: [Settings<'static, D, Native<D>>; 3],
    case: Case,
) where
    D::Output: Debug,
{
    let (peer, endpoint) = listener(encoding).await;
    let config = || Config {
        peer: endpoint.peer,
        encoding,
        ack_timeout: Duration::from_millis(case.ack_ms()),
        frame_limit: Some(case.limit()),
        ..Default::default()
    };
    let mut trace = Trace::default();
    let [left, right] = &mut trace;
    let [shared, isolated] = case.frames();
    let clients = async {
        tokio::try_join!(
            async {
                reference(config(), layout.shared, settings, shared, left)
                    .await
                    .map_err(|e| (0, e))
            },
            async {
                reference(config(), [layout.isolated], settings, isolated, right)
                    .await
                    .map_err(|e| (1, e))
            }
        )
    };
    let ((), result) = tokio::join!(serve(peer, layout, encoding, case), clients);
    assert_eq!(
        trace.each_ref().map(Vec::len),
        [shared.len(), isolated.len()]
    );
    let members: [&[usize]; 2] = [&layout.shared, &[layout.isolated]];
    let mut summaries = vec![];
    let error = match result {
        Ok((a, b)) => {
            assert!(matches!(case, Case::Partial | Case::Burst | Case::Short));
            for (owner, report) in [a, b].into_iter().enumerate() {
                let n = trace[owner].len();
                let early = case.early()[owner];
                assert_eq!(
                    (report.frames, report.rows, report.early_rows),
                    (n, 2 * n, early)
                );
                summaries.push(format!(
                    "connection={owner} subscriptions={:?} frames={n} rows={} early={early} ns=",
                    members[owner],
                    2 * n
                ));
            }
            None
        }
        Err((owner, e)) => {
            let label = match (case, owner, &e) {
                (Case::PendingCap | Case::PendingClose, 0, Error::Incomplete)
                | (
                    Case::ForeignReply,
                    0,
                    Error::Protocol(marketforge_subscription::Error::Correlation),
                )
                | (Case::ForeignTrade, 1, Error::Decode(_))
                | (Case::BadTail, 0, Error::Decode(_)) => String::new(),
                (Case::RejectShared, 0, Error::Rejected(1))
                | (Case::ExpireShared, 0, Error::Expired(1)) => {
                    format!("subscription {}: ", layout.shared[1])
                }
                (Case::RejectIsolated, 1, Error::Rejected(0)) => {
                    format!("subscription {}: ", layout.isolated)
                }
                _ => panic!("{case:?}: owner {owner} {e:?}"),
            };
            Some(format!(
                "connection {owner} subscriptions {:?}: {label}{e:?}",
                members[owner]
            ))
        }
    };
    let (peer, config) = listener(encoding).await;
    let start = clock();
    let cap = case.limit().to_string();
    let ((), (ok, stdout, stderr)) = tokio::join!(
        serve(peer, layout, encoding, case),
        launch(exe, config.peer.unwrap(), case.ack_ms(), &cap, Pipe::Read)
    );
    assert_eq!(ok, error.is_none(), "{case:?} {stderr}");
    if let Some(reason) = error {
        assert_eq!(stderr.trim(), format!("Error: {reason:?}"));
    }
    check_output(&stdout, start, &trace, &summaries, |index| {
        usize::from(index == layout.isolated)
    });
}

pub(super) async fn compare_allocations(selected: Option<&str>) {
    let exe = std::path::PathBuf::from(env::var_os("MARKETFORGE_GENERATED_TRADES").unwrap());
    let encoding = match env::var("C06_ENCODING").unwrap().as_str() {
        "json" => Encoding::Json,
        "sbe" => SBE,
        _ => panic!(),
    };
    let layout = match env::var("C06_ISOLATED").unwrap().as_str() {
        "2" => Layout {
            shared: [0, 1],
            isolated: 2,
        },
        "1" => Layout {
            shared: [0, 2],
            isolated: 1,
        },
        "0" => Layout {
            shared: [1, 2],
            isolated: 0,
        },
        _ => panic!(),
    };
    let binding = env::var("C06_BINDING").unwrap();
    for case in [
        Case::Partial,
        Case::Burst,
        Case::Short,
        Case::PendingCap,
        Case::PendingClose,
        Case::RejectShared,
        Case::RejectIsolated,
        Case::ExpireShared,
        Case::ForeignReply,
        Case::ForeignTrade,
        Case::BadTail,
    ] {
        let name = format!("{case:?}");
        if selected.is_some_and(|s| s != name) {
            continue;
        }
        timeout(LIMIT, async {
            match binding.as_str() {
                "decimal3" => compare(&exe, layout, encoding, SYMBOLS.map(decimal), case).await,
                "fixed3" => {
                    compare(
                        &exe,
                        layout,
                        encoding,
                        [setting(A, 2), setting(B, 4), setting(C, 6)],
                        case,
                    )
                    .await
                }
                _ => panic!(),
            }
        })
        .await
        .unwrap_or_else(|_| panic!("stalled {case:?}"));
        println!("verified {name} {} {}", case.ack_ms(), case.limit());
        if selected.is_some() {
            return;
        }
    }
    if encoding == Encoding::Json && binding == "decimal3" && layout.isolated == 1 {
        for (name, pipe) in [("Closed", Pipe::Closed), ("Stalled", Pipe::Stalled)] {
            if selected.is_some_and(|s| s != name) {
                continue;
            }
            timeout(
                LIMIT,
                failed_writer(
                    &exe,
                    pipe,
                    B,
                    &[A, C],
                    "connection 0 subscriptions [0, 2]: Backpressure",
                ),
            )
            .await
            .unwrap();
            println!("verified {name} 10000 none");
            if selected.is_some() {
                return;
            }
        }
    }
    assert!(
        selected.is_none(),
        "unsupported hybrid scenario {selected:?}"
    );
}
