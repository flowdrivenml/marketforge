//! Bounded loopback samples. No exchange traffic or production instrumentation.
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt, future::join_all};
use marketforge_sdk::websocket::WebSocket;
use marketforge_websocket::{Connection, Message};
use tokio::{io::AsyncWriteExt, net::TcpListener, time::timeout};
use tokio_tungstenite::accept_async;

// Pre-encode unmasked binary frames from the server with known payload size.
fn burst(bytes: usize, fragments: usize, messages: usize) -> Vec<u8> {
    let mut frames = vec![];
    for _ in 0..messages {
        for i in 0..fragments {
            let opcode = if i == 0 { 2 } else { 0 };
            frames.push(if i + 1 == fragments {
                0x80 | opcode
            } else {
                opcode
            });
            let n = bytes / fragments;
            if n < 126 {
                frames.push(n as u8);
            } else {
                frames.push(126);
                frames.extend_from_slice(&u16::try_from(n).unwrap().to_be_bytes());
            }
            frames.resize(frames.len() + n, 0x41);
        }
    }
    frames
}

async fn sample<C>(connections: usize, bytes: usize, fragments: usize, per_burst: usize)
where
    C: WebSocket,
    C::Config: Default,
    C::Error: std::fmt::Debug,
    for<'a> C::Inbound<'a>: Into<Message>,
{
    let wire = burst(bytes, fragments, per_burst);
    let mut pairs = Vec::new();
    let mut handshake = Duration::ZERO;
    for _ in 0..connections {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let uri = format!("ws://{}/", listener.local_addr().unwrap());
        let config = C::Config::default();
        let start = Instant::now();
        let (client, server) = tokio::join!(C::connect(&uri, config), async {
            accept_async(listener.accept().await.unwrap().0)
                .await
                .unwrap()
        });
        handshake += start.elapsed();
        pairs.push((client.unwrap(), server));
    }
    let rounds = if fragments == 1 { 64 } else { 16 };
    let mut times = Vec::with_capacity(rounds * per_burst * connections);
    let mut elapsed = Duration::ZERO;
    for _ in 0..rounds {
        let jobs = pairs.iter_mut().map(|(client, peer)| {
            let mut offsets = Vec::with_capacity(per_burst);
            let wire = &wire;
            async move {
                let sent = Instant::now();
                tokio::join!(
                    async { peer.get_mut().write_all(wire).await.unwrap() },
                    async {
                        for _ in 0..per_burst {
                            let frame: Message = client.receive().await.unwrap().into();
                            offsets.push(sent.elapsed().as_nanos());
                            assert!(frame.is_binary());
                            assert_eq!(frame.len(), bytes);
                            std::hint::black_box(frame);
                        }
                    }
                );
                offsets
            }
        });
        let jobs = join_all(jobs);
        let start = Instant::now();
        let results = jobs.await;
        elapsed += start.elapsed();
        times.extend(results.into_iter().flatten());
    }
    for (client, mut peer) in pairs {
        let (result, ()) = tokio::join!(client.close(), async {
            assert!(peer.next().await.unwrap().unwrap().is_close());
            peer.flush().await.unwrap();
        });
        result.unwrap();
    }
    times.sort_unstable();
    let count = times.len();
    let rate = count as f64 / elapsed.as_secs_f64();
    println!(
        "connections={connections} bytes={bytes} fragments={fragments} burst={per_burst} messages={count} total_handshake_us={} burst_to_payload_ns_p50={} p99={} messages/s={rate:.0} bytes/s={:.0}",
        handshake.as_micros(),
        times[count / 2],
        times[(count * 99 / 100).min(count - 1)],
        rate * bytes as f64
    );
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    timeout(Duration::from_secs(30), async {
        for connections in [1, 2] {
            sample::<Connection>(connections, 96, 1, 16).await;
            sample::<Connection>(connections, 256 * 1024, 8, 2).await;
        }
    })
    .await
    .unwrap();
}
