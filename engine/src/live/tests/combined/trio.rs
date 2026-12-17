//! Three singleton C04 sessions versus one generated diagnostic.
use super::*;
use pair::{Pipe, burst, check_output, finish, launch, ping, reference, socket};

const C: &str = "SOLUSDT";
const SYMBOLS: [&str; 3] = [A, B, C];

#[derive(Clone, Copy, Debug)]
enum Case {
    Burst,
    Short,
    Reject(usize),
    Expire(usize),
    ForeignReply,
    ForeignTrade,
    BadTail,
}

impl Case {
    fn ack_ms(self) -> u64 {
        if matches!(self, Self::Expire(_)) {
            500
        } else {
            10000
        }
    }

    fn counts(self) -> [usize; 3] {
        match self {
            Self::Burst => [2, 2, 2],
            Self::Short => [1, 0, 2],
            Self::BadTail => [0, 0, 1],
            _ => [0; 3],
        }
    }
}

type Socket = WebSocketStream<TcpStream>;

async fn sockets(listener: TcpListener) -> [Socket; 3] {
    let requests = SYMBOLS.map(|s| json!({"op":"subscribe","args":[arg(s)]}));
    let (a, b, c) = tokio::join!(
        socket(&listener, &requests),
        socket(&listener, &requests),
        socket(&listener, &requests)
    );
    let mut peers = [a, b, c];
    peers.sort_by_key(|p| p.0);
    assert_eq!(peers.each_ref().map(|p| p.0), [0, 1, 2]);
    peers.map(|p| p.1)
}

async fn cancelled(peers: [Socket; 3], failed: usize) {
    for (i, mut ws) in peers.into_iter().enumerate() {
        if i != failed {
            assert!(!matches!(ws.next().await, Some(Ok(m)) if !m.is_close()));
        }
    }
}

async fn serve(listener: TcpListener, encoding: Encoding, case: Case) {
    let mut peers = sockets(listener).await;
    let failed = match case {
        Case::Burst | Case::Short => {
            // Different early totals per owner. Complete one before the next confirms.
            for i in [1, 2, 0] {
                for _ in 0..i {
                    peers[i].send(trade(SYMBOLS[i], encoding)).await.unwrap();
                }
                ping(&mut peers[i], i as u8).await;
            }
            let order = if matches!(case, Case::Burst) {
                [2, 0, 1]
            } else {
                [1, 0, 2]
            };
            for i in order {
                let ws = &mut peers[i];
                let symbol = SYMBOLS[i];
                ws.send(confirm(symbol)).await.unwrap();
                let n = case.counts()[i];
                if n == 2 {
                    burst(ws, symbol, encoding).await;
                } else {
                    if n == 1 {
                        ws.send(trade(symbol, encoding)).await.unwrap();
                    }
                    ws.send(Message::Close(None)).await.unwrap();
                }
                finish(ws).await;
            }
            return;
        }
        Case::Reject(i) => {
            peers[i]
                .send(Message::text(
                    json!({"event":"error","arg":arg(SYMBOLS[i])}).to_string(),
                ))
                .await
                .unwrap();
            i
        }
        Case::Expire(i) => {
            for j in 0..3 {
                if j != i {
                    peers[j].send(confirm(SYMBOLS[j])).await.unwrap();
                    ping(&mut peers[j], j as u8).await;
                }
            }
            i
        }
        Case::ForeignReply => {
            peers[1].send(confirm(C)).await.unwrap();
            1
        }
        Case::ForeignTrade => {
            peers[0].send(confirm(A)).await.unwrap();
            peers[0].send(trade(B, encoding)).await.unwrap();
            0
        }
        Case::BadTail => {
            peers[2].send(confirm(C)).await.unwrap();
            peers[2].send(trade(C, encoding)).await.unwrap();
            peers[2].send(malformed(C, encoding)).await.unwrap();
            2
        }
    };
    cancelled(peers, failed).await;
}

async fn compare<D: Field + Debug>(
    exe: &Path,
    encoding: Encoding,
    settings: [Settings<'static, D, Native<D>>; 3],
    case: Case,
) where
    D::Output: Debug,
{
    let (peer, config) = listener(encoding).await;
    let session = || Config {
        peer: config.peer,
        encoding,
        frame_limit: Some(2),
        ack_timeout: Duration::from_millis(case.ack_ms()),
        ..Default::default()
    };
    let mut trace = [Vec::new(), Vec::new(), Vec::new()];
    let [a, b, c] = &mut trace;
    let clients = async {
        tokio::try_join!(
            reference(0, session(), settings[0], a),
            reference(1, session(), settings[1], b),
            reference(2, session(), settings[2], c)
        )
    };
    let ((), result) = tokio::join!(serve(peer, encoding, case), clients);
    assert_eq!(trace.each_ref().map(Vec::len), case.counts());
    let mut summaries = Vec::new();
    let error = match result {
        Ok((a, b, c)) => {
            assert!(matches!(case, Case::Burst | Case::Short));
            for (i, report) in [a, b, c].into_iter().enumerate() {
                let n = case.counts()[i];
                assert_eq!(
                    (report.frames, report.rows, report.early_rows),
                    (n, 2 * n, 2 * i)
                );
                summaries.push(format!(
                    "subscription={i} frames={n} rows={} early={} ns=",
                    2 * n,
                    2 * i
                ));
            }
            None
        }
        Err((i, e)) => {
            match (case, &e) {
                (Case::Reject(j), Error::Rejected(0)) | (Case::Expire(j), Error::Expired(0)) => {
                    assert_eq!(i, j)
                }
                (
                    Case::ForeignReply,
                    Error::Protocol(marketforge_subscription::Error::Correlation),
                ) => assert_eq!(i, 1),
                (Case::ForeignTrade, Error::Decode(_)) => assert_eq!(i, 0),
                (Case::BadTail, Error::Decode(_)) => assert_eq!(i, 2),
                _ => panic!("{case:?}: {i} {e:?}"),
            }
            Some(format!("subscription {i}: {e:?}"))
        }
    };
    let (peer, config) = listener(encoding).await;
    let start = clock();
    let ((), (ok, stdout, stderr)) = tokio::join!(
        serve(peer, encoding, case),
        launch(exe, config.peer.unwrap(), case.ack_ms(), "2", Pipe::Read)
    );
    assert_eq!(ok, error.is_none(), "{case:?} {stderr}");
    if let Some(reason) = error {
        assert_eq!(stderr.trim(), format!("Error: {reason:?}"));
    }
    check_output(&stdout, start, &trace, &summaries, |i| i);
}

async fn writer_failure(exe: &Path, pipe: Pipe) {
    let (peer, config) = listener(Encoding::Json).await;
    let closed = matches!(pipe, Pipe::Closed);
    let server = async {
        let mut peers = sockets(peer).await;
        peers[2].send(confirm(C)).await.unwrap();
        for _ in 0..if closed { 1 } else { 1024 } {
            if peers[2].send(trade(C, Encoding::Json)).await.is_err() {
                break;
            }
        }
        cancelled(peers, 2).await;
    };
    let ((), (ok, _, stderr)) = tokio::join!(
        server,
        launch(exe, config.peer.unwrap(), 10000, "none", pipe)
    );
    assert!(!ok);
    let cause = if closed {
        "BrokenPipe"
    } else {
        "subscription 2: Backpressure"
    };
    assert!(stderr.contains(cause), "{stderr}");
}

pub(super) async fn compare_allocations(selected: Option<&str>) {
    let binary = env::var("MARKETFORGE_GENERATED_TRADES").unwrap();
    let exe = Path::new(&binary);
    let encoding = match env::var("C06_ENCODING").unwrap().as_str() {
        "json" => Encoding::Json,
        "sbe" => SBE,
        _ => panic!(),
    };
    let binding = env::var("C06_BINDING").unwrap();
    for (name, case) in [
        ("Burst", Case::Burst),
        ("Short", Case::Short),
        ("Reject0", Case::Reject(0)),
        ("Reject2", Case::Reject(2)),
        ("Expire1", Case::Expire(1)),
        ("Expire2", Case::Expire(2)),
        ("ForeignReply", Case::ForeignReply),
        ("ForeignTrade", Case::ForeignTrade),
        ("BadTail", Case::BadTail),
    ] {
        if selected.is_some_and(|s| s != name) {
            continue;
        }
        timeout(LIMIT, async {
            match binding.as_str() {
                "decimal3" => compare(exe, encoding, SYMBOLS.map(decimal), case).await,
                "fixed3" => {
                    compare(
                        exe,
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
        if selected.is_some() {
            println!("verified {name} {} 2", case.ack_ms());
            return;
        }
    }
    if encoding == Encoding::Json && binding == "decimal3" {
        for (name, pipe) in [("Closed", Pipe::Closed), ("Stalled", Pipe::Stalled)] {
            if selected.is_some_and(|s| s != name) {
                continue;
            }
            timeout(LIMIT, writer_failure(exe, pipe)).await.unwrap();
            if selected.is_some() {
                println!("verified {name} 10000 none");
                return;
            }
        }
    }
    assert!(selected.is_none(), "unsupported trio case {selected:?}");
}
