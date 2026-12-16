//! E07. A separate loopback source feeds one current-thread C04 runtime.
#[path = "../tests/support/bitget.rs"]
mod bitget;
#[path = "../live_trades.rs"]
pub mod live_trades;
#[cfg(test)]
#[path = "../../../../workshop/benchmarking/tests/support/meter.rs"]
mod meter;

use bitget::{arg, confirm, setting, trade};
use futures_util::{SinkExt, StreamExt};
use marketforge_exchanges::Encoding;
use marketforge_subscription::Bitget;
use serde_json::{Value, json};
use std::{
    cell::Cell,
    rc::Rc,
    thread,
    time::{Duration, Instant},
};
use tokio::{net::TcpListener, runtime::Builder, time::timeout};

const SYMBOL: &str = "BTCUSDT";
const SBE: Encoding = Encoding::Sbe {
    schema_id: 1,
    version: 5,
};
const BURST: usize = 16;
const WARM: usize = 1024;
const LIMIT: Duration = Duration::from_secs(10);

async fn source(
    listener: std::net::TcpListener,
    encoding: Encoding,
    count: usize,
    rate: u64,
) -> Vec<(Instant, Instant)> {
    let (stream, _) = TcpListener::from_std(listener)
        .unwrap()
        .accept()
        .await
        .unwrap();
    stream.set_nodelay(true).unwrap();
    let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
    let req = ws.next().await.unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&req.into_data()).unwrap(),
        json!({"op":"subscribe","args":[arg(SYMBOL)]})
    );
    ws.send(confirm(SYMBOL)).await.unwrap();
    let frame = trade(SYMBOL, encoding);
    let mut starts = Vec::with_capacity(count);
    let origin = Instant::now();
    for i in 0..WARM + count {
        // Absolute slots survive delays including blocked writes.
        let slot = origin + Duration::from_nanos((i / BURST * BURST) as u64 * 1_000_000_000 / rate);
        if i % BURST == 0 {
            thread::sleep(slot.saturating_duration_since(Instant::now()));
        }
        if i >= WARM {
            starts.push((slot, Instant::now()));
        }
        ws.send(frame.clone()).await.unwrap();
    }
    assert!(ws.next().await.unwrap().unwrap().is_close());
    ws.flush().await.unwrap();
    starts
}

fn runtime<T>(f: impl Future<Output = T>) -> T {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async { timeout(LIMIT, f).await.unwrap() })
}

fn trial(encoding: Encoding, count: usize, rate: u64) -> Value {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let config = live_trades::Config {
        peer: Some(listener.local_addr().unwrap()),
        encoding,
        frame_limit: Some(count + WARM),
        ..Default::default()
    };
    let peer = thread::spawn(move || runtime(source(listener, encoding, count, rate)));
    let mut samples = Vec::with_capacity(count + WARM);
    // Deliberately local. Commit a complete two-row quote turnover at scale five.
    let turnover = Rc::new(Cell::new(0i128));
    let input = setting(SYMBOL, 2);
    let run = || {
        runtime(live_trades::run::<Bitget, _, _, 1>(
            config,
            [input],
            |generation, index, batch| {
                let began = Instant::now();
                assert_eq!((generation, index), (0, 0));
                assert_eq!(batch.settings().instrument(), input.instrument());
                assert_eq!(batch.sent_ns, Some(16_000_000));
                assert!(batch.received_ns.is_some());
                let rows = &batch.frame().trades;
                assert_eq!(rows.len(), 2);
                let value = rows
                    .iter()
                    .map(|t| i128::from(t.price.units()) * i128::from(t.quantity.units()))
                    .sum::<i128>();
                turnover.set(turnover.get() + value);
                samples.push((began, Instant::now()));
                true
            },
        ))
    };
    #[cfg(test)]
    let (result, memory) = meter::measured(run);
    #[cfg(test)]
    println!("{encoding:?} client traffic {memory:?}");
    #[cfg(not(test))]
    let result = run();
    let completed = samples.len().saturating_sub(WARM);
    assert_eq!(
        completed,
        count,
        "unfinished={} outcome={result:?}",
        count - completed
    );
    let report = result.unwrap();
    assert_eq!(
        (report.frames, report.rows, report.early_rows),
        (WARM + count, 2 * (WARM + count), 0)
    );
    assert_eq!(
        turnover.get(),
        (1234 * 123 + 1235 * 124) * (count + WARM) as i128
    );
    let starts = peer.join().unwrap();
    let elapsed = samples.last().unwrap().1 - starts[0].0;
    let mut late = Vec::new();
    let mut end = Vec::new();
    let mut work = Vec::new();
    for (&(slot, sent), &(begin, done)) in starts.iter().zip(&samples[WARM..]) {
        late.push((sent - slot).as_nanos());
        end.push((done - slot).as_nanos());
        work.push((done - begin).as_nanos());
    }
    json!({"encoding":format!("{encoding:?}"),"offered":rate,"attempts":count,"committed":completed,
        "unfinished":count-completed,"refused":0,"elapsed_ns":elapsed.as_nanos(),
        "frames_per_second":completed as f64/elapsed.as_secs_f64(),
        "source_late_ns":distribution(late),"completion_ns":distribution(end),"consumer_ns":distribution(work)})
}

fn distribution(mut ns: Vec<u128>) -> [u128; 4] {
    ns.sort_unstable();
    [500, 990, 999, 1000].map(|p| ns[(ns.len() * p).div_ceil(1000) - 1])
}

#[cfg(not(test))]
fn main() {
    for rate in [10_000, 50_000, 500_000] {
        for encoding in [Encoding::Json, SBE] {
            println!("{}", trial(encoding, 32768, rate));
        }
    }
}
#[test]
fn direct_turnover_and_memory() {
    for encoding in [Encoding::Json, SBE] {
        trial(encoding, 4096, 50_000);
    }
}
