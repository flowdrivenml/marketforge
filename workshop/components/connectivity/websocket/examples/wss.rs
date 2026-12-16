//! Closed-loop WSS comparison. Run with cargo run --locked --release
//! -p marketforge-websocket --example wss. Synthetic peers only.
use marketforge_measurement::Latencies;
use marketforge_sdk::websocket::WebSocket;
use marketforge_websocket::{Config, Connection};
use rustls::{ServerConfig, pki_types::PrivatePkcs8KeyDer};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{io::AsyncWriteExt, net::TcpListener, time::timeout};
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::accept_async;

// Count only the current-thread runtime's client receive interval.
// GlobalAlloc's default realloc and alloc_zeroed would change System's
// behavior, so forward both explicitly. No serialization dependency.
thread_local! {
    static TRAFFIC: Cell<Option<(usize,usize)>> = const {Cell::new(None)};
}
fn count(ptr: *mut u8, size: usize) -> *mut u8 {
    if !ptr.is_null() {
        let _ = TRAFFIC.try_with(|cell| {
            if let Some((n, b)) = cell.get() {
                cell.set(Some((n.saturating_add(1), b.saturating_add(size))))
            }
        });
    }
    ptr
}
#[global_allocator]
static COUNTER: Counter = Counter;
struct Counter;
// SAFETY: All allocation arguments pass unchanged to System. The thread-local
// counter neither allocates nor inspects memory, and never unwinds.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count(unsafe { System.alloc(l) }, l.size())
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        count(unsafe { System.alloc_zeroed(l) }, l.size())
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count(unsafe { System.realloc(p, l, n) }, n)
    }
}

const BURST: usize = 16;
const ROUNDS: usize = 4096;
async fn sample(frames_per_record: usize, run: usize) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("wss://{}/", listener.local_addr().unwrap());
    let identity = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let cert = identity.cert.der().clone();
    let key = PrivatePkcs8KeyDer::from(identity.signing_key.serialize_der());
    let mut cfg = Config::default();
    cfg.roots.add(cert.clone()).unwrap();
    let server = ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![cert], key.into())
    .unwrap();
    let (client, mut peer) = tokio::join!(Connection::connect(&uri, cfg), async {
        let stream = listener.accept().await.unwrap().0;
        stream.set_nodelay(true).unwrap();
        let tls = TlsAcceptor::from(Arc::new(server))
            .accept(stream)
            .await
            .unwrap();
        accept_async(tls).await.unwrap()
    });
    let mut client = client.unwrap();
    let mut burst = Vec::new();
    for i in 0..BURST {
        burst.extend([0x82, 96]);
        burst.extend([i as u8; 96]);
    }
    let mut latencies = Latencies::new(Duration::from_secs(30)).unwrap();
    let mut elapsed = Duration::ZERO;
    let mut calls = 0;
    let mut bytes = 0;
    let mut offsets = [Duration::ZERO; BURST];
    for round in 0..ROUNDS + 64 {
        let start = Instant::now();
        // Equal-size bursts. Each flushed write fits one ordinary TLS record.
        for record in burst.chunks_exact(98 * frames_per_record) {
            let tls = peer.get_mut();
            assert_eq!(tls.write(record).await.unwrap(), record.len());
            tls.flush().await.unwrap();
        }
        TRAFFIC.set(Some((0, 0)));
        for (i, offset) in offsets.iter_mut().enumerate() {
            let frame = client.receive().await.unwrap();
            *offset = start.elapsed();
            assert!(frame.is_binary());
            assert_eq!(frame.into_data().as_ref(), &[i as u8; 96]);
        }
        let (alloc, allocated) = TRAFFIC.take().unwrap();
        let duration = start.elapsed();
        if round >= 64 {
            elapsed += duration;
            calls += alloc;
            bytes += allocated;
            for value in offsets {
                latencies.record(value).unwrap();
            }
        }
    }
    let result = latencies.summary().unwrap();
    assert_eq!(result.count as usize, ROUNDS * BURST);
    println!(
        "run={run} frames_per_record={frames_per_record} frames={} fps={:.0} p50_ns={} p99_ns={} allocations={calls} requested_bytes={bytes}",
        result.count,
        result.count as f64 / elapsed.as_secs_f64(),
        result.p50.as_nanos(),
        result.p99.as_nanos()
    );
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    timeout(Duration::from_secs(60), async {
        for run in 1..=5 {
            for n in if run % 2 == 1 { [1, BURST] } else { [BURST, 1] } {
                sample(n, run).await;
            }
        }
    })
    .await
    .unwrap()
}
