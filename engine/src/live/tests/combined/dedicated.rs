//! Two independent C04 sessions versus one generated diagnostic pair.
use super::*;
use std::{io::Read, process::Child};

type Socket = WebSocketStream<TcpStream>;
pub(super) type Trace = [Vec<String>; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Early,
    Burst,
    Short,
    PendingClose,
    ForeignReply,
    ForeignTrade,
    Rejection,
    Expiry,
    BadTail,
}

impl Case {
    fn limit(self) -> usize {
        if self == Self::Early { 1 } else { 2 }
    }

    fn ack_ms(self) -> u64 {
        if self == Self::Expiry { 500 } else { 10000 }
    }

    fn counts(self) -> [usize; 2] {
        match self {
            Self::Early => [1, 1],
            Self::Burst => [2, 2],
            Self::Short | Self::BadTail => [0, 1],
            _ => [0, 0],
        }
    }
}

pub(super) async fn socket(listener: &TcpListener, requests: &[Value]) -> (usize, Socket) {
    let mut ws = accept_async(listener.accept().await.unwrap().0)
        .await
        .unwrap();
    let request = ws.next().await.unwrap().unwrap();
    assert!(request.is_text());
    let request = serde_json::from_slice::<Value>(&request.into_data()).unwrap();
    let index = requests
        .iter()
        .position(|v| v == &request)
        .unwrap_or_else(|| panic!("unexpected subscription {request}"));
    (index, ws)
}

pub(super) async fn sockets(listener: TcpListener, groups: [&[&str]; 2]) -> [Socket; 2] {
    let requests = groups.map(|symbols| {
        let args: Vec<_> = symbols.iter().map(|s| arg(s)).collect();
        json!({"op":"subscribe","args":args})
    });
    let (a, b) = tokio::join!(socket(&listener, &requests), socket(&listener, &requests));
    assert_ne!(a.0, b.0);
    if a.0 == 0 { [a.1, b.1] } else { [b.1, a.1] }
}

pub(super) async fn ping(ws: &mut Socket, byte: u8) {
    ws.send(Message::Ping(vec![byte].into())).await.unwrap();
    assert_eq!(
        ws.next().await.unwrap().unwrap(),
        Message::Pong(vec![byte].into())
    );
}

pub(super) async fn finish(ws: &mut Socket) {
    assert!(ws.next().await.unwrap().unwrap().is_close());
    ws.flush().await.unwrap();
}

pub(super) fn timed_trade(symbol: &str, encoding: Encoding, sent_ms: u64) -> Message {
    let msg = trade(symbol, encoding);
    if encoding == SBE {
        let mut bytes = msg.into_data().to_vec();
        bytes[10..18].copy_from_slice(&(sent_ms * 1000).to_le_bytes());
        Message::binary(bytes)
    } else {
        let mut body: Value = serde_json::from_slice(&msg.into_data()).unwrap();
        body["ts"] = json!(sent_ms);
        Message::text(body.to_string())
    }
}

pub(super) async fn burst(ws: &mut Socket, symbol: &str, encoding: Encoding) {
    // Distinguish frame order using the native send time, 16 then 17 ms.
    ws.send(trade(symbol, encoding)).await.unwrap();
    ws.send(timed_trade(symbol, encoding, 17)).await.unwrap();
}

async fn serve_pair(listener: TcpListener, symbols: [&str; 2], encoding: Encoding, case: Case) {
    let [mut left, mut right] = sockets(listener, [&symbols[..1], &symbols[1..]]).await;
    let [a, b] = symbols;
    match case {
        Case::Early => {
            left.send(trade(a, encoding)).await.unwrap();
            right.send(trade(b, encoding)).await.unwrap();
            tokio::join!(ping(&mut left, 1), ping(&mut right, 2));
            right.send(confirm(b)).await.unwrap();
            right.send(trade(b, encoding)).await.unwrap();
            finish(&mut right).await;
            left.send(confirm(a)).await.unwrap();
            left.send(trade(a, encoding)).await.unwrap();
            finish(&mut left).await;
            return;
        }
        Case::Burst => {
            left.send(confirm(a)).await.unwrap();
            right.send(confirm(b)).await.unwrap();
            ping(&mut right, 3).await;
            burst(&mut left, a, encoding).await;
            finish(&mut left).await;
            burst(&mut right, b, encoding).await;
            finish(&mut right).await;
            return;
        }
        Case::Short => {
            left.send(confirm(a)).await.unwrap();
            left.send(Message::Close(None)).await.unwrap();
            finish(&mut left).await;
            right.send(confirm(b)).await.unwrap();
            right.send(trade(b, encoding)).await.unwrap();
            right.send(Message::Close(None)).await.unwrap();
            finish(&mut right).await;
            return;
        }
        Case::PendingClose => right.send(Message::Close(None)).await.unwrap(),
        Case::ForeignReply => right.send(confirm(a)).await.unwrap(),
        Case::ForeignTrade => {
            right.send(confirm(b)).await.unwrap();
            right.send(trade(a, encoding)).await.unwrap();
        }
        Case::Rejection => {
            left.send(Message::text(
                json!({"event":"error","arg":arg(a)}).to_string(),
            ))
            .await
            .unwrap();
        }
        Case::Expiry => {
            left.send(confirm(a)).await.unwrap();
            ping(&mut left, 4).await;
        }
        Case::BadTail => {
            right.send(confirm(b)).await.unwrap();
            right.send(trade(b, encoding)).await.unwrap();
            right.send(malformed(b, encoding)).await.unwrap();
        }
    }
    // Leave the sibling idle. Its own deadline exceeds the watchdog except in
    // the expiry case, where it has already confirmed.
    let mut sibling = if case == Case::Rejection { right } else { left };
    assert!(!matches!(sibling.next().await, Some(Ok(m)) if !m.is_close()));
}

pub(super) async fn reference<D: Field + Debug>(
    index: usize,
    config: Config,
    settings: Settings<'static, D, Native<D>>,
    frames: &mut Vec<String>,
) -> Result<Report, (usize, Error)>
where
    D::Output: Debug,
{
    let start = clock();
    let encoding = config.encoding;
    run::<Bitget, _, _, 1>(config, [settings], |generation, i, batch| {
        assert_eq!((generation, i), (0, 0));
        assert_eq!(batch.sent_ns, Some((16 + frames.len() as i128) * 1_000_000));
        assert_eq!(batch.settings().instrument(), settings.instrument());
        check_rows(batch, encoding, &settings);
        frames.push(check_receipt(
            &format!("{generation} {index} {batch:?}"),
            start,
        ));
        true
    })
    .await
    .map_err(|e| (index, e))
}

// Own the child through assertions, timeouts and cancellation.
struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn drain(stream: impl Read + Send + 'static) -> tokio::task::JoinHandle<String> {
    tokio::task::spawn_blocking(move || std::io::read_to_string(stream).unwrap())
}

#[derive(Clone, Copy)]
pub(super) enum Pipe {
    Read,
    Closed,
    Stalled,
}

pub(super) async fn launch(
    exe: &Path,
    peer: std::net::SocketAddr,
    ack: u64,
    limit: &str,
    pipe: Pipe,
) -> (bool, String, String) {
    let mut child = Process(
        Command::new(exe)
            .env_clear()
            .current_dir("/")
            .arg(peer.to_string())
            .arg(ack.to_string())
            .arg(limit)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stderr = drain(child.0.stderr.take().unwrap());
    let stdout = match pipe {
        Pipe::Read => Some(drain(child.0.stdout.take().unwrap())),
        Pipe::Closed => {
            drop(child.0.stdout.take());
            None
        }
        Pipe::Stalled => None,
    };
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break status;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    };
    let text = match stdout {
        Some(s) => s.await.unwrap(),
        None => String::new(),
    };
    (status.success(), text, stderr.await.unwrap())
}

async fn expected<D: Field + Debug>(
    case: Case,
    encoding: Encoding,
    settings: [Settings<'static, D, Native<D>>; 2],
) -> (Trace, Option<String>)
where
    D::Output: Debug,
{
    let symbols = settings.map(|s| s.instrument().symbol);
    let (listener, config) = listener(encoding).await;
    let addr = config.peer.unwrap();
    let session = || Config {
        peer: Some(addr),
        encoding,
        frame_limit: Some(case.limit()),
        ack_timeout: Duration::from_millis(case.ack_ms()),
        ..Default::default()
    };
    let mut trace = Trace::default();
    let [a, b] = &mut trace;
    let clients = async {
        tokio::try_join!(
            reference(0, session(), settings[0], a),
            reference(1, session(), settings[1], b)
        )
    };
    let ((), result) = tokio::join!(serve_pair(listener, symbols, encoding, case), clients);
    let error = match result {
        Ok((a, b)) => {
            assert!(matches!(case, Case::Early | Case::Burst | Case::Short));
            for (report, n) in [a, b].into_iter().zip(case.counts()) {
                assert_eq!(
                    (report.frames, report.rows, report.early_rows),
                    (n, 2 * n, if case == Case::Early { 2 } else { 0 })
                );
            }
            None
        }
        Err((index, e)) => {
            assert_eq!(index, if case == Case::Rejection { 0 } else { 1 });
            assert!(
                matches!(
                    (case, &e),
                    (Case::Rejection, Error::Rejected(0))
                        | (Case::PendingClose, Error::Incomplete)
                        | (Case::Expiry, Error::Expired(0))
                        | (
                            Case::ForeignReply,
                            Error::Protocol(marketforge_subscription::Error::Correlation)
                        )
                        | (Case::ForeignTrade | Case::BadTail, Error::Decode(_))
                ),
                "{case:?}: {e:?}"
            );
            Some(format!("subscription {index}: {e:?}"))
        }
    };
    assert_eq!(trace.each_ref().map(Vec::len), case.counts());
    (trace, error)
}

pub(super) fn check_output<const N: usize>(
    stdout: &str,
    start: u128,
    expected: &[Vec<String>; N],
    summaries: &[String],
    owner: impl Fn(usize) -> usize,
) {
    let mut lines = stdout.lines();
    let mut actual: [Vec<String>; N] = std::array::from_fn(|_| Vec::new());
    for _ in 0..expected.iter().map(Vec::len).sum::<usize>() {
        let line = lines.next().expect("missing frame");
        let index: usize = line.split_whitespace().nth(1).unwrap().parse().unwrap();
        actual[owner(index)].push(check_receipt(line, start));
    }
    assert_eq!(&actual, expected);
    for prefix in summaries {
        let line = lines.next().expect("missing summary");
        let ns = line
            .strip_prefix(prefix)
            .unwrap_or_else(|| panic!("{line} does not start with {prefix}"));
        assert!(ns.parse::<u128>().unwrap() < LIMIT.as_nanos());
    }
    assert!(lines.next().is_none());
}

async fn shared(exe: &Path, encoding: Encoding, expected: &Trace, cap: usize) {
    let (peer, config) = listener(encoding).await;
    let server = async {
        let mut ws = accept(peer, &[A, B]).await;
        ws.send(confirm(A)).await.unwrap();
        ws.send(confirm(B)).await.unwrap();
        burst(&mut ws, A, encoding).await;
        if cap == 4 {
            burst(&mut ws, B, encoding).await;
        }
        finish(&mut ws).await;
    };
    let start = clock();
    let limit = cap.to_string();
    let ((), (ok, stdout, stderr)) = tokio::join!(
        server,
        launch(exe, config.peer.unwrap(), 10000, &limit, Pipe::Read)
    );
    assert!(ok, "{stderr}");
    let mut trace = expected.clone();
    if cap == 2 {
        trace[1].clear();
    } else if encoding == SBE {
        // The native SBE header identifies the socket-local binding. ETH is
        // binding zero on its dedicated socket and binding one on the shared socket.
        for line in &mut trace[1] {
            let from = format!(r#"header: Sbe {{ symbol: "{B}", index: 0,"#);
            let to = format!(r#"header: Sbe {{ symbol: "{B}", index: 1,"#);
            assert!(line.contains(&from));
            *line = line.replacen(&from, &to, 1);
        }
    }
    check_output(
        &stdout,
        start,
        &trace,
        &[format!("frames={cap} rows={} early=0 ns=", 2 * cap)],
        |i| i,
    );
}

async fn compare_pair<D: Field + Debug>(
    exe: &Path,
    shared_exe: &Path,
    encoding: Encoding,
    settings: [Settings<'static, D, Native<D>>; 2],
) where
    D::Output: Debug,
{
    let symbols = settings.map(|s| s.instrument().symbol);
    for case in [
        Case::Early,
        Case::Burst,
        Case::Short,
        Case::PendingClose,
        Case::ForeignReply,
        Case::ForeignTrade,
        Case::Rejection,
        Case::Expiry,
        Case::BadTail,
    ] {
        timeout(LIMIT, async {
            let (trace, error) = expected(case, encoding, settings).await;
            let (peer, config) = listener(encoding).await;
            let start = clock();
            let cap = case.limit().to_string();
            let ((), (ok, stdout, stderr)) = tokio::join!(
                serve_pair(peer, symbols, encoding, case),
                launch(exe, config.peer.unwrap(), case.ack_ms(), &cap, Pipe::Read)
            );
            assert_eq!(ok, error.is_none(), "{case:?} {stderr}");
            if let Some(reason) = error {
                assert_eq!(stderr.trim(), format!("Error: {reason:?}"));
                check_output(&stdout, start, &trace, &[], |i| i);
            } else {
                let early = if case == Case::Early { 2 } else { 0 };
                let summaries = std::array::from_fn::<_, 2, _>(|i| {
                    let n = trace[i].len();
                    format!(
                        "subscription={i} frames={n} rows={} early={early} ns=",
                        2 * n
                    )
                });
                check_output(&stdout, start, &trace, &summaries, |i| i);
            }
            if case == Case::Burst && symbols == [A, B] {
                shared(shared_exe, encoding, &trace, 4).await;
                shared(shared_exe, encoding, &trace, 2).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("stalled {case:?}"));
    }
}

pub(super) async fn failed_writer(
    exe: &Path,
    pipe: Pipe,
    idle: &str,
    busy: &[&str],
    refusal: &str,
) {
    let (peer, config) = listener(Encoding::Json).await;
    let server = async {
        let [mut left, mut right] = sockets(peer, [&[idle], busy]).await;
        left.send(confirm(idle)).await.unwrap();
        for symbol in busy {
            right.send(confirm(symbol)).await.unwrap();
        }
        ping(&mut left, 3).await;
        let count = if matches!(pipe, Pipe::Closed) {
            1
        } else {
            1024
        };
        for _ in 0..count {
            if right.send(trade(busy[0], Encoding::Json)).await.is_err() {
                break;
            }
        }
        assert!(!matches!(left.next().await, Some(Ok(m)) if !m.is_close()));
    };
    let ((), (ok, _, stderr)) = tokio::join!(
        server,
        launch(exe, config.peer.unwrap(), 10000, "none", pipe)
    );
    assert!(!ok);
    let reason = if matches!(pipe, Pipe::Closed) {
        "BrokenPipe"
    } else {
        refusal
    };
    assert!(stderr.contains(reason), "{stderr}");
}

pub(super) async fn compare_allocations() {
    let exe = std::path::PathBuf::from(env::var_os("MARKETFORGE_GENERATED_TRADES").unwrap());
    let shared = std::path::PathBuf::from(env::var_os("C06_SHARED_TRADES").unwrap());
    let encoding = match env::var("C06_ENCODING").unwrap().as_str() {
        "json" => Encoding::Json,
        "sbe" => SBE,
        _ => panic!(),
    };
    let mut symbols = [A, B];
    if env::var("C06_REVERSED").unwrap() == "1" {
        symbols.reverse()
    }
    match env::var("C06_BINDING").unwrap().as_str() {
        "decimal2" => {
            compare_pair(&exe, &shared, encoding, symbols.map(decimal)).await;
            if encoding == Encoding::Json {
                for pipe in [Pipe::Closed, Pipe::Stalled] {
                    timeout(
                        LIMIT,
                        failed_writer(&exe, pipe, A, &[B], "subscription 1: Backpressure"),
                    )
                    .await
                    .unwrap();
                }
            }
        }
        "fixed2" => {
            compare_pair(
                &exe,
                &shared,
                encoding,
                symbols.map(|s| setting(s, if s == A { 2 } else { 4 })),
            )
            .await
        }
        _ => panic!(),
    }
}

#[path = "okx_pair.rs"]
mod okx_pair;
