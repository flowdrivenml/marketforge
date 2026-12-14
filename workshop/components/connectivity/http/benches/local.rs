//! Single-client, closed-loop workload. Report client-observed times, including
//! peer scheduling, independently of connection reuse, client and fixture setup.
use std::time::{Duration, Instant};

use marketforge_http::{Client, Config, Request, Response};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    time::timeout,
};

#[derive(Default)]
struct Marks {
    ready: Option<Instant>,
    data: Option<Instant>,
}

async fn workload<E: std::fmt::Debug>(
    size: usize,
    count: usize,
    reuse: bool,
    mut execute: impl AsyncFnMut(Request<Vec<u8>>, &mut Marks) -> Result<Response<Vec<u8>>, E>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}/snapshot", listener.local_addr().unwrap());
    let payload = vec![b'x'; size];
    let mut reply = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\n\r\n").into_bytes();
    reply.extend_from_slice(&payload);
    let serve = async {
        let sockets = if reuse { 1 } else { count + 1 };
        let requests = if reuse { count + 1 } else { 1 };
        for _ in 0..sockets {
            let (socket, _) = listener.accept().await.unwrap();
            let mut reader = BufReader::new(socket);
            let mut line = Vec::new();
            for _ in 0..requests {
                loop {
                    line.clear();
                    assert!(reader.read_until(b'\n', &mut line).await.unwrap() > 0);
                    if line == b"\r\n" {
                        break;
                    }
                }
                reader.get_mut().write_all(&reply).await.unwrap();
            }
        }
    };
    let measure = async {
        let mut setup = Duration::ZERO;
        let mut first = Duration::ZERO;
        let mut total = Duration::ZERO;
        for i in 0..=count {
            let request = Request::get(&uri).body(Vec::new()).unwrap();
            let mut marks = Marks::default();
            let start = Instant::now();
            let result = execute(request, &mut marks).await;
            let end = Instant::now();
            let response = result.unwrap_or_else(|err| panic!("sample {i} failed: {err:?}"));
            assert_eq!(response.status(), 200);
            assert_eq!(response.body(), &payload);
            if i != 0 {
                let ready = marks.ready.unwrap();
                setup += ready - start;
                first += marks.data.unwrap() - ready;
                total += end - ready;
            }
        }
        let samples = count as f64;
        let mean_us = |duration: Duration| duration.as_secs_f64() * 1e6 / samples;
        println!(
            "bytes={size} reuse={reuse} samples={count} failures=0 setup_us={:.2} first_body_us={:.2} complete_us={:.2} requests_per_s={:.1} body_bytes_per_s={:.1}",
            mean_us(setup),
            mean_us(first),
            mean_us(total),
            samples / (setup + total).as_secs_f64(),
            samples * size as f64 / (setup + total).as_secs_f64()
        );
    };
    tokio::join!(serve, measure);
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    for reuse in [false, true] {
        for (size, count) in [(128, 100), (256 * 1024, 20)] {
            let mut client = Client::new(Config {
                reuse_for: reuse.then_some(Duration::from_secs(30)),
                ..Config::default()
            })
            .unwrap();
            let run = workload(size, count, reuse, async |request, marks| {
                client
                    .execute_observed(
                        request,
                        || marks.ready = Some(Instant::now()),
                        || marks.data = Some(Instant::now()),
                    )
                    .await
            });
            timeout(Duration::from_secs(10), run)
                .await
                .expect("workload deadline");
        }
    }
}
