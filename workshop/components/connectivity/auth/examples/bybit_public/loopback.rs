//! Exercise capture and replay together without a venue or an endpoint option.
use super::*;
use std::path::PathBuf;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::{sleep, timeout},
};

tokio::task_local! {
    pub(crate) static PORT: u16;
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            assert!(std::thread::panicking(), "loopback cleanup failed: {error}");
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Case {
    SlowClock,
    TruncatedClock,
    TruncatedSpot,
}

async fn respond(listener: &TcpListener, probe: Probe, case: Case) {
    let (mut socket, _) = listener.accept().await.unwrap();
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        assert!(request.len() < 4096);
        request.push(socket.read_u8().await.unwrap());
    }
    let (route, body, truncate) = match probe {
        Probe::Time => ("/v5/market/time", clock(), case == Case::TruncatedClock),
        Probe::Spot => (
            "/v5/market/instruments-info?category=spot&symbol=BTCUSDT",
            spot(),
            case == Case::TruncatedSpot,
        ),
    };
    let request = std::str::from_utf8(&request).unwrap();
    assert!(request.starts_with(&format!("GET {route} HTTP/1.1\r\n")));
    let body = body.to_string();
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    socket.write_all(head.as_bytes()).await.unwrap();
    if matches!(probe, Probe::Time) && case == Case::SlowClock {
        // Withhold the body past the G01 limit, independent of setup cost.
        sleep(Duration::from_millis(501)).await;
    }
    let end = body.len() - usize::from(truncate);
    socket.write_all(&body.as_bytes()[..end]).await.unwrap();
    socket.shutdown().await.unwrap();
}

async fn exercise(case: Case) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let root = env::temp_dir().join(format!("marketforge-public-{}-{port}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    let dir = scratch.0.join("observation");
    let server = async {
        respond(&listener, Probe::Time, case).await;
        if case != Case::TruncatedClock {
            respond(&listener, Probe::Spot, case).await;
        }
    };
    let client = PORT.scope(port, async {
        let complete = capture(&dir).await.unwrap();
        assert_eq!(complete, case == Case::SlowClock);
        let report: Value =
            serde_json::from_slice(&fs::read(dir.join("report.json")).unwrap()).unwrap();
        assert_eq!(report["observations_complete"], complete);
        if complete {
            let time = &report["clock"];
            assert!(time["timing"]["request_ns"].as_u64().unwrap() > 500_000_000);
            for name in ["g01_clock", "request_clock"] {
                assert_eq!(time[name]["qualified"], false);
                assert!(time[name]["uncertainty_ms"].is_null());
            }
            assert!(replay(&dir, false).unwrap());
            assert!(capture(&dir).await.is_err());
            assert!(replay(&dir, false).unwrap());
        } else {
            let first = case == Case::TruncatedClock;
            let failed = if first {
                &report["clock"]
            } else {
                &report["instrument"]
            };
            assert_eq!(failed["http_status"], 200);
            assert_eq!(failed["outcome"], "unavailable");
            for key in ["file", "fields", "timing", "g01_clock", "request_clock"] {
                assert!(failed.get(key).is_none());
            }
            if first {
                assert_eq!(report["instrument"], json!({"outcome":"skipped"}));
            }
            assert!(replay(&dir, false).is_err());
        }
    });
    timeout(Duration::from_secs(8), async {
        tokio::join!(client, server);
    })
    .await
    .unwrap();
    assert_eq!(dir.join("time.json").exists(), case != Case::TruncatedClock);
    assert_eq!(dir.join("spot.json").exists(), case == Case::SlowClock);
    // Without the test-local port, a synthetic report must fail the fixed route check.
    assert!(replay(&dir, false).is_err());
    if case == Case::SlowClock {
        fs::write(dir.join("spot.json"), format!("{} ", spot())).unwrap();
        PORT.scope(port, async {
            assert!(replay(&dir, false).is_err());
        })
        .await;
    }
}

#[tokio::test]
async fn slow_clock_allows_listing_and_exact_replay() {
    exercise(Case::SlowClock).await;
}

#[tokio::test]
async fn truncated_clock_skips_listing() {
    exercise(Case::TruncatedClock).await;
}

#[tokio::test]
async fn truncated_listing_preserves_only_clock() {
    exercise(Case::TruncatedSpot).await;
}
