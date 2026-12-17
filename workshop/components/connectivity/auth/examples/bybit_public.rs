//! One public-only G05 observation. No account, private connection or order path.
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use http::Request;
use marketforge_auth::{Clock, Environment::BybitTestnet, rest_origin};
use marketforge_http::{Client, Config};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_sdk::numerical::DecodeNumber;
use ring::digest::{self, SHA256};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use serde_json::{Value, json};
use tokio::time::Instant;

const SCHEMA: &str = "marketforge.bybit.public/2";
const MAX_BODY: usize = 64 * 1024;
const MAX_REPORT: usize = 2 * MAX_BODY + 8192;
const DOCS: &str = "97c75d6e812e21728a9f5819ed11b4719b965043";

#[derive(Clone, Copy)]
enum Probe {
    Time,
    Spot,
}

impl Probe {
    fn request(self) -> Result<Request<Vec<u8>>, &'static str> {
        let origin = rest_origin(BybitTestnet);
        if origin != "https://api-testnet.bybit.com" {
            return Err("unexpected Testnet origin");
        }
        let path = match self {
            Self::Time => "/v5/market/time",
            Self::Spot => "/v5/market/instruments-info?category=spot&symbol=BTCUSDT",
        };
        #[cfg(test)]
        let origin = tests::loopback::PORT
            .try_with(|port| format!("http://127.0.0.1:{port}"))
            .unwrap_or_else(|_| origin.to_owned());
        Request::get(format!("{origin}{path}"))
            .body(Vec::new())
            .map_err(|_| "invalid request")
    }

    fn file(self) -> &'static str {
        match self {
            Self::Time => "time.json",
            Self::Spot => "spot.json",
        }
    }
}

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "retCode")]
    code: i64,
    time: u64,
    #[serde(flatten)]
    other: BTreeMap<String, IgnoredAny>,
}

#[derive(Deserialize)]
struct Payload<T> {
    result: T,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerTime {
    time_second: String,
    time_nano: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    time_micro: Option<String>,
}

// An absent field and an explicit null are different observations.
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Listing {
    category: String,
    #[serde(default)]
    next_page_cursor: String,
    list: Vec<Spot>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Spot {
    symbol: String,
    base_coin: String,
    quote_coin: String,
    status: String,
    lot_size_filter: Lot,
    price_filter: Price,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Lot {
    base_precision: String,
    quote_precision: String,
    min_order_amt: String,
    max_limit_order_qty: String,
    max_market_order_qty: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Price {
    tick_size: String,
}

fn positive(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && DecimalDecoder::new(Domain::NonNegative)
            .decode_text(s.as_bytes())
            .is_ok_and(|v| v > Decimal::ZERO)
}

fn timestamp(s: &str) -> Result<u64, &'static str> {
    s.parse::<u64>()
        .ok()
        .filter(|v| *v != 0 && s.bytes().all(|b| b.is_ascii_digit()))
        .ok_or("invalid timestamp")
}

fn inspect(probe: Probe, status: u16, body: &[u8]) -> Result<Value, &'static str> {
    if status != 200 {
        return Err("http status");
    }
    if body.len() > MAX_BODY {
        return Err("body capacity");
    }
    // Derived structs also accept positional sequences. Require named objects
    // and still decode the original bytes below to detect duplicate fields.
    let shape: Value = serde_json::from_slice(body).map_err(|_| "invalid JSON")?;
    let result = &shape["result"];
    if !result.is_object()
        || match probe {
            Probe::Time => result.get("list").is_some() || result.get("category").is_some(),
            Probe::Spot => {
                let item = &result["list"][0];
                !result["list"].is_array()
                    || !item.is_object()
                    || !item["priceFilter"].is_object()
                    || !item["lotSizeFilter"].is_object()
                    || ["timeSecond", "timeNano", "timeMicro"]
                        .iter()
                        .any(|k| result.get(k).is_some())
            }
        }
    {
        return Err("invalid result shape");
    }
    let h: Header = serde_json::from_slice(body).map_err(|_| "invalid envelope")?;
    if h.code != 0 {
        return Err("venue refusal");
    }
    if h.time == 0
        || [
            "code", "data", "inTime", "outTime", "op", "topic", "reqId", "event", "success",
            "header", "arg", "req_id", "channel", "id",
        ]
        .iter()
        .any(|k| h.other.contains_key(*k))
    {
        return Err("foreign or invalid envelope");
    }
    match probe {
        Probe::Time => {
            let t = serde_json::from_slice::<Payload<ServerTime>>(body)
                .map_err(|_| "invalid time fields")?
                .result;
            let ns = timestamp(&t.time_nano)?;
            if timestamp(&t.time_second)? != ns / 1_000_000_000
                || t.time_micro
                    .as_deref()
                    .map(timestamp)
                    .transpose()?
                    .is_some_and(|us| us != ns / 1_000)
            {
                return Err("inconsistent server times");
            }
            Ok(json!(t))
        }
        Probe::Spot => {
            let r = serde_json::from_slice::<Payload<Listing>>(body)
                .map_err(|_| "invalid instrument fields")?
                .result;
            if r.category != "spot" || !r.next_page_cursor.is_empty() {
                return Err("unexpected category or continuation");
            }
            let [row] = r.list.as_slice() else {
                return Err("expected exactly one instrument");
            };
            if row.symbol != "BTCUSDT" || row.base_coin != "BTC" || row.quote_coin != "USDT" {
                return Err("instrument mismatch");
            }
            if row.status != "Trading" {
                return Err("instrument not trading");
            }
            let lot = &row.lot_size_filter;
            if ![
                &row.price_filter.tick_size,
                &lot.base_precision,
                &lot.quote_precision,
                &lot.min_order_amt,
                &lot.max_limit_order_qty,
                &lot.max_market_order_qty,
            ]
            .iter()
            .all(|s| positive(s))
            {
                return Err("invalid positive decimal");
            }
            Ok(json!(row))
        }
    }
}

fn sha256(bytes: &[u8]) -> String {
    hex(digest::digest(&SHA256, bytes))
}

fn hex(hash: digest::Digest) -> String {
    use std::fmt::Write;
    hash.as_ref()
        .iter()
        .fold(String::with_capacity(64), |mut s, b| {
            write!(s, "{b:02x}").expect("writing to a String");
            s
        })
}

fn build_id() -> io::Result<String> {
    let mut input = File::open(env::current_exe()?)?;
    let mut ctx = digest::Context::new(&SHA256);
    let mut buf = [0; 16384];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            return Ok(hex(ctx.finish()));
        }
        ctx.update(&buf[..n]);
    }
}

fn save(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    File::create_new(dir.join(name))?.write_all(bytes)
}

fn read_bounded(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::other("oversized input"));
    }
    Ok(bytes)
}

// B02 signals ready just before submission, then reports response headers.
// The end includes reading the entire bounded body. None of these marks
// measures a packet timestamp or the time spent inside the venue.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Timing {
    setup_ns: u64,
    headers_ns: u64,
    body_ns: u64,
    request_ns: u64,
}

impl Timing {
    fn measure(
        sent: Instant,
        ready: Option<Instant>,
        headers: Option<Instant>,
        received: Instant,
    ) -> io::Result<Self> {
        let ready = ready.ok_or_else(|| io::Error::other("missing request readiness"))?;
        let headers = headers.ok_or_else(|| io::Error::other("missing response headers"))?;
        let nanos = |start, end: Instant| {
            end.checked_duration_since(start)
                .and_then(|d| u64::try_from(d.as_nanos()).ok())
                .ok_or_else(|| io::Error::other("invalid observation timing"))
        };
        Ok(Self {
            setup_ns: nanos(sent, ready)?,
            headers_ns: nanos(ready, headers)?,
            body_ns: nanos(headers, received)?,
            request_ns: nanos(ready, received)?,
        })
    }

    fn consistent(&self, elapsed_ns: u64) -> bool {
        self.headers_ns.checked_add(self.body_ns) == Some(self.request_ns)
            && self.setup_ns.checked_add(self.request_ns) == Some(elapsed_ns)
    }
}

// Evidence identity only. A matching local digest cannot authenticate its own report.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    executable_sha256: String,
    schema: String,
    environment: String,
    scope: String,
    docs_revision: String,
    observations_complete: bool,
    clock: Record,
    instrument: Record,
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Assessment {
    qualified: bool,
    delta_ms: u64,
    // Required even when the clock is unqualified and uncertainty is null.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    uncertainty_ms: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    sent_unix_ms: u64,
    elapsed_us: u64,
    elapsed_ns: u64,
    finished_offset_ns: u64,
    timing: Timing,
    g01_clock: Option<Assessment>,
    request_clock: Option<Assessment>,
    get: String,
    http_status: u16,
    outcome: String,
    file: String,
    bytes: usize,
    sha256: String,
    fields: Value,
    server_time_ms: u64,
    #[serde(rename = "retCode")]
    code: i64,
}

fn verify(report: &Report, probe: Probe, bytes: &[u8], fields: &Value) -> io::Result<()> {
    let row = match probe {
        Probe::Time => &report.clock,
        Probe::Spot => &report.instrument,
    };
    let request = probe.request().map_err(io::Error::other)?;
    let header: Header = serde_json::from_slice(bytes)?;
    let check = |ns| time_check(Duration::from_nanos(ns), header.time, fields);
    let (cold, request_only) = match probe {
        Probe::Time => (
            Some(check(row.elapsed_ns)?),
            Some(check(row.timing.request_ns)?),
        ),
        Probe::Spot => (None, None),
    };
    if row.sent_unix_ms == 0
        || row.elapsed_us != row.elapsed_ns / 1000
        || row.finished_offset_ns < row.elapsed_ns
        || !row.timing.consistent(row.elapsed_ns)
        || row.g01_clock != cold
        || row.request_clock != request_only
        || report
            .instrument
            .finished_offset_ns
            .checked_sub(report.instrument.elapsed_ns)
            .and_then(|start| start.checked_sub(report.clock.finished_offset_ns))
            .is_none_or(|pause| pause < 1_000_000_000)
        || report.schema != SCHEMA
        || report.environment != "BybitTestnet"
        || report.scope != "spot/BTCUSDT"
        || report.docs_revision != DOCS
        || !report.observations_complete
        || request.uri().to_string() != row.get
        || row.http_status != 200
        || row.outcome != "observed"
        || row.file != probe.file()
        || row.bytes != bytes.len()
        || row.sha256 != sha256(bytes)
        || row.fields != *fields
        || row.server_time_ms != header.time
        || row.code != header.code
    {
        return Err(io::Error::other("capture does not match report"));
    }
    Ok(())
}

fn replay(dir: &Path, samples: bool) -> io::Result<bool> {
    let report: Option<Report> = if samples {
        None
    } else {
        let bytes = read_bounded(&dir.join("report.json"), MAX_REPORT)?;
        let shape: Value = serde_json::from_slice(&bytes)?;
        if !shape["clock"]["g01_clock"].is_object()
            || !shape["clock"]["request_clock"].is_object()
            || ["clock", "instrument"]
                .iter()
                .any(|key| !shape[*key]["timing"].is_object())
        {
            return Err(io::Error::other("invalid report shape"));
        }
        let report: Report = serde_json::from_slice(&bytes)?;
        if report.executable_sha256 != build_id()? {
            return Err(io::Error::other("different observation executable"));
        }
        Some(report)
    };

    let mut results = Vec::new();
    for probe in [Probe::Time, Probe::Spot] {
        let bytes = read_bounded(&dir.join(probe.file()), MAX_BODY)?;
        let fields = inspect(probe, 200, &bytes).map_err(io::Error::other)?;
        if let Some(report) = &report {
            verify(report, probe, &bytes, &fields)?;
        }
        results.push(json!({"file":probe.file(),"sha256":sha256(&bytes),"fields":fields}));
    }
    println!(
        "{}",
        json!({"origin":"offline_replay","report_matched":report.is_some(),"observations":results})
    );
    Ok(true)
}

// A conservative local check. Both timestamps should fit the same
// request interval, allowing for the millisecond representation.
fn time_check(elapsed: Duration, ms: u64, fields: &Value) -> io::Result<Assessment> {
    let ns = fields["timeNano"]
        .as_str()
        .ok_or_else(|| io::Error::other("missing timeNano"))?;
    let delta_ms = ms.abs_diff(timestamp(ns).map_err(io::Error::other)? / 1_000_000);
    // Reconstruct a completed interval for offline replay. G01 rejects
    // future instants, and the original monotonic origin is process-local.
    let end = Instant::now();
    let start = end
        .checked_sub(elapsed)
        .ok_or_else(|| io::Error::other("invalid duration"))?;
    let sample = Clock::from_sample(BybitTestnet, start, end, ms)
        .ok()
        .filter(|_| u128::from(delta_ms) <= elapsed.as_nanos().div_ceil(1_000_000));
    Ok(Assessment {
        delta_ms,
        qualified: sample.is_some(),
        uncertainty_ms: sample.map(|c| c.uncertainty_ms()),
    })
}

// One attempt per public route. Keep transport failure, HTTP refusal,
// malformed payload and clock suitability distinct in the record.
async fn observe(
    client: &mut Client,
    probe: Probe,
    dir: &Path,
    start: Instant,
) -> io::Result<Value> {
    let req = probe.request().map_err(io::Error::other)?;
    // Test builds must never send a request outside the scoped loopback peer.
    #[cfg(test)]
    assert_eq!(req.uri().host(), Some("127.0.0.1"));
    let mut row = json!({"get":req.uri().to_string(),"outcome":"unavailable"});
    let mut ready = None;
    let mut headers = None;
    let mut status = None;
    let utc = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let sent = Instant::now();
    let response = client
        .execute_observed_status(
            req,
            || ready = Some(Instant::now()),
            |s| {
                headers = Some(Instant::now());
                status = Some(s);
            },
            || {},
        )
        .await;
    let received = Instant::now();
    row["sent_unix_ms"] = json!(utc.as_millis());
    row["elapsed_ns"] = json!((received - sent).as_nanos());
    row["elapsed_us"] = json!((received - sent).as_micros());
    row["finished_offset_ns"] = json!((received - start).as_nanos());
    row["http_status"] = json!(status);
    let response = match response {
        Ok(response) => response,
        Err(failure) => {
            row["error"] = json!(failure.cause.to_string());
            row["transmission"] = json!(format!("{:?}", failure.transmission));
            if let marketforge_http::Cause::Tcp(e) | marketforge_http::Cause::Tls(e) =
                &failure.cause
            {
                row["io_kind"] = json!(format!("{:?}", e.kind()));
                row["os_error"] = json!(e.raw_os_error());
                row["detail"] = json!(e.to_string().chars().take(256).collect::<String>());
            }
            return Ok(row);
        }
    };
    let status = response.status().as_u16();
    let body = response.body();
    row["sha256"] = json!(sha256(body));
    row["bytes"] = json!(body.len());
    let header = serde_json::from_slice::<Header>(body).ok();
    row["retCode"] = json!(header.as_ref().map(|h| h.code));
    row["server_time_ms"] = json!(header.as_ref().map(|h| h.time));
    match inspect(probe, status, body) {
        Ok(fields) => {
            let timing = match Timing::measure(sent, ready, headers, received) {
                Ok(timing) => timing,
                Err(error) => {
                    row["outcome"] = json!("unverified");
                    row["error"] = json!(error.to_string());
                    return Ok(row);
                }
            };
            row["timing"] = json!(timing);
            if let (Probe::Time, Some(h)) = (probe, header) {
                row["g01_clock"] = json!(time_check(received - sent, h.time, &fields)?);
                row["request_clock"] = json!(time_check(
                    Duration::from_nanos(timing.request_ns),
                    h.time,
                    &fields
                )?);
            }
            save(dir, probe.file(), body)?;
            row["file"] = json!(probe.file());
            row["outcome"] = json!("observed");
            row["fields"] = fields;
        }
        Err(reason) => {
            row["outcome"] = json!("unverified");
            row["error"] = json!(reason);
        }
    }
    Ok(row)
}

async fn capture(dir: &Path) -> io::Result<bool> {
    let mut client = Client::new(Config {
        max_response_bytes: MAX_BODY,
        reuse_for: None,
        ..Config::default()
    })
    .map_err(io::Error::other)?;
    let executable = build_id()?;
    fs::create_dir(dir)?;
    let start = Instant::now();
    let clock = observe(&mut client, Probe::Time, dir, start).await?;
    let spot = if clock["outcome"] == "observed" {
        // Match the existing one-second G01 public REST spacing.
        tokio::time::sleep(Duration::from_secs(1)).await;
        observe(&mut client, Probe::Spot, dir, start).await?
    } else {
        json!({"outcome":"skipped"})
    };
    let complete = spot["outcome"] == "observed";
    let report = json!({
        "schema":SCHEMA,"environment":"BybitTestnet",
        "scope":"spot/BTCUSDT","docs_revision":DOCS,"executable_sha256":executable,
        "clock":clock,"instrument":spot,"observations_complete":complete
    });
    let text = report.to_string();
    if text.len() > MAX_REPORT {
        return Err(io::Error::other("oversized report"));
    }
    save(dir, "report.json", text.as_bytes())?;
    println!("{text}");
    Ok(complete)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<ExitCode> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let ok = match args.as_slice() {
        [flag, dir] if flag == "--public-testnet" => capture(Path::new(dir)).await?,
        [flag, dir] if flag == "--replay" => replay(Path::new(dir), false)?,
        [flag, dir] if flag == "--samples" => replay(Path::new(dir), true)?,
        _ => {
            return Err(io::Error::other(
                "expected --public-testnet NEW_DIR or --replay DIR or --samples DIR",
            ));
        }
    };
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
#[path = "bybit_public/tests.rs"]
mod tests;
