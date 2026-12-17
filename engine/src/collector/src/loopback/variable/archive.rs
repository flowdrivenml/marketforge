//! Test-only B04 reader. No venue client or fallback acquisition.
use super::{Decimal, Expected, MAX_ROWS};
use marketforge_fixtures::{Manifest, replay};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

const INDEX: &str = "6078157b665e3ca2671b417c865fb76016ec43f551bde3531b1482553af7ed6c";
const VARIANT: &str = "Binance-Spot-trade-ws-json-d0-ms0";

pub(super) struct Trace {
    pub frames: Vec<String>,
    pub early: usize,
    pub rows: Vec<Expected>,
}

fn invalid() -> io::Error {
    io::Error::other("invalid B04 Binance spot evidence")
}

fn string(v: &Value) -> io::Result<&str> {
    v.as_str().ok_or_else(invalid)
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn pinned(path: &Path, limit: u64, hash: &str) -> io::Result<Vec<u8>> {
    if !path.symlink_metadata()?.is_file() {
        return Err(io::Error::other(format!(
            "expected a regular file at {}",
            path.display()
        )));
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit || digest(&bytes) != hash {
        return Err(io::Error::other(format!(
            "size or digest mismatch for {}",
            path.display()
        )));
    }
    Ok(bytes)
}

pub(super) fn load(root: &Path) -> io::Result<Trace> {
    load_pinned(root, INDEX)
}

fn load_pinned(root: &Path, digest: &str) -> io::Result<Trace> {
    let index: Value =
        serde_json::from_slice(&pinned(&root.join("b04-trades.json"), 49_423, digest)?)?;
    let n = index["latest_attempt_index"][VARIANT]
        .as_u64()
        .ok_or_else(invalid)?;
    let x = &index["attempts"][usize::try_from(n).map_err(|_| invalid())?];
    let run = string(&x["run"])?;
    let id = string(&x["connection"])?;
    if !run.starts_with("b04-")
        || run.contains('/')
        || id.len() != 4
        || !id.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(invalid());
    }
    let base = root.join(run);
    let matrix: Value = serde_json::from_slice(&pinned(
        &base.join("matrix.json"),
        8 << 20,
        string(&index["matrix_sha256"][run])?,
    )?)?;
    let mut matches = matrix
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .filter(|r| r["variant"] == VARIANT);
    let row = matches.next().ok_or_else(invalid)?;
    if matches.next().is_some()
        || x["variant"] != VARIANT
        || row["request"] != x["request"]
        || row["connection"] != id
        || row["fixture_sha256"] != x["fixture_sha256"]
    {
        return Err(invalid());
    }
    let dir = base.join(id);
    let expected: Manifest = serde_json::from_slice(&pinned(
        &dir.join("manifest.json"),
        16 << 20,
        string(&x["fixture_sha256"])?,
    )?)?;
    let route = &expected.provenance["route"];
    if expected.status != Some(101)
        || expected.states != ["Accepted"]
        || !expected.connected
        || !matches!(
            expected.outcome.as_str(),
            "message_limit" | "duration" | "closed" | "byte_limit"
        )
        || expected.max_messages > 12
        || expected.max_bytes > 4 << 20
        || expected.provenance["connection"] != id
        || expected.provenance["environment"] != "public"
        || route["variant"] != VARIANT
        || route["exchange"] != "Binance"
        || route["market"] != "Spot"
        || route["name"] != "trade"
        || route["symbol"] != "BTCUSDT"
        || route["request"]["encoding"] != "Json"
        || expected.endpoint != format!("{}/ws", string(&route["request"]["ws"])?)
        || route["request"] != x["request"]
    {
        return Err(io::Error::other(
            "B04 capture outcome, bounds or route mismatch",
        ));
    }
    // Replay checks the local sidecar and every ordinal, size, offset and payload hash.
    // Bind that exact result to the independently pinned manifest, even on a reread.
    let (manifest, data) = replay(&dir).map_err(io::Error::other)?;
    if manifest != expected {
        return Err(invalid());
    }
    prepare(&manifest, data)
}

fn decimal(v: &Value) -> io::Result<Decimal> {
    let text = string(v)?;
    if !text.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err(invalid());
    }
    let d = Decimal::from_str_exact(text).map_err(|_| invalid())?;
    if d <= Decimal::ZERO {
        return Err(invalid());
    }
    Ok(d)
}

pub(super) fn trade(v: &Value) -> io::Result<Expected> {
    if v["e"] != "trade" || v["s"] != "BTCUSDT" || !v["E"].is_u64() {
        return Err(invalid());
    }
    Ok(Expected {
        id: v["t"].as_u64().ok_or_else(invalid)?,
        sell: v["m"].as_bool().ok_or_else(invalid)?,
        event_ns: v["T"]
            .as_u64()
            .and_then(|ms| ms.checked_mul(1_000_000))
            .and_then(|ns| i64::try_from(ns).ok())
            .ok_or_else(invalid)?,
        price: decimal(&v["p"])?,
        quantity: decimal(&v["q"])?,
    })
}

fn prepare(m: &Manifest, bytes: Vec<Vec<u8>>) -> io::Result<Trace> {
    let mut trace = Trace {
        frames: vec![],
        early: 0,
        rows: vec![],
    };
    let mut ack = false;
    if m.records.len() != bytes.len() || bytes.len() > 12 {
        return Err(invalid());
    }
    for (record, data) in m.records.iter().zip(bytes) {
        let a = &record.annotation;
        if record.ordinal == 0 {
            if record.direction != "out"
                || record.kind != "text"
                || a["transmission"] != "flushed"
                || serde_json::from_slice::<Value>(&data)?
                    != json!({"method":"SUBSCRIBE","params":["btcusdt@trade"],"id":1})
            {
                return Err(invalid());
            }
            continue;
        }
        if a["transport_control"] == true || a["heartbeat"] == true {
            if a.get("ack").is_some()
                || a.get("count").is_some()
                || a.get("hits").is_some()
                || (a["transport_control"] == true
                    && (record.direction != "in"
                        || !matches!(record.kind.as_str(), "ping" | "pong" | "close")))
            {
                return Err(invalid());
            }
            continue;
        }
        if record.direction != "in" || record.kind != "text" {
            return Err(invalid());
        }
        let text = String::from_utf8(data).map_err(|_| invalid())?;
        let v: Value = serde_json::from_str(&text)?;
        if a["ack"] == true {
            if ack || a.get("count").is_some() || v != json!({"id":1,"result":null}) {
                return Err(invalid());
            }
            ack = true;
        } else {
            if a["count"] != 1 || a["hits"] != json!([0]) || a["hits_truncated"] != false {
                return Err(invalid());
            }
            let e = trade(&v)?;
            if !ack {
                trace.early += 1;
            } else if trace.rows.len() == MAX_ROWS || trace.rows.iter().any(|r| r.id == e.id) {
                return Err(invalid());
            } else {
                trace.rows.push(e);
            }
        }
        // Keep the original text, including lexical precision and field order.
        trace.frames.push(text);
    }
    if trace.rows.is_empty() {
        return Err(io::Error::other(
            "no confirmed BTCUSDT trades in B04 attempt",
        ));
    }
    Ok(trace)
}

pub(super) fn portable(root: &Path) -> Trace {
    use std::fs;
    let base = root.join("b04-portable");
    let dir = base.join("0001");
    fs::create_dir_all(&dir).unwrap();
    let put = |path: std::path::PathBuf, value: Value| {
        let bytes = serde_json::to_vec(&value).unwrap();
        fs::write(path, &bytes).unwrap();
        digest(&bytes)
    };
    let request = json!({"ws":"offline","encoding":"Json"});
    let route = json!({"variant":VARIANT,"exchange":"Binance","market":"Spot","name":"trade","symbol":"BTCUSDT","request":request});
    let sub = r#"{"method":"SUBSCRIBE","params":["btcusdt@trade"],"id":1}"#;
    let early = r#"{"e":"trade","s":"BTCUSDT","E":42,"T":40,"t":7,"m":false,"p":"1","q":"1"}"#;
    let ack = r#"{"id":1,"result":null}"#;
    let original = r#"{ "e":"trade","s":"BTCUSDT","E":42,"T":41,"t":7,"m":true,"p":"12.3400","q":"0.00000001" }"#;
    let frames = [
        (sub, json!({"transmission":"flushed"})),
        (early, json!({"count":1,"hits":[0],"hits_truncated":false})),
        (ack, json!({"ack":true})),
        (
            original,
            json!({"count":1,"hits":[0],"hits_truncated":false}),
        ),
    ];
    let mut records = Vec::new();
    for (i, (text, a)) in frames.into_iter().enumerate() {
        fs::write(dir.join(format!("{i}.bin")), text).unwrap();
        let direction = if i == 0 { "out" } else { "in" };
        records.push(json!({
            "ordinal":i, "utc_ns":100+i, "elapsed_ns":i, "direction":direction,
            "kind":"text", "bytes":text.len(), "sha256":digest(text.as_bytes()), "annotation":a
        }));
    }
    let manifest = put(
        dir.join("manifest.json"),
        json!({
            "version":1,"catalog":"offline","endpoint":"offline/ws","provenance":{"connection":"0001","environment":"public","route":route},
            "started_utc_ns":100,"duration_ns":100,"max_messages":12,"max_bytes":4096,
            "connected":true,"status":101,"outcome":"duration","states":["Accepted"],"records":records
        }),
    );
    fs::write(dir.join("manifest.sha256"), &manifest).unwrap();
    let x = json!({"variant":VARIANT,"run":"b04-portable","connection":"0001","fixture_sha256":manifest,"request":request});
    let matrix = put(base.join("matrix.json"), json!([x]));
    let index = put(
        root.join("b04-trades.json"),
        json!({
            "matrix_sha256":{"b04-portable":matrix},"latest_attempt_index":{(VARIANT):0},"attempts":[x]
        }),
    );
    assert!(load(root).is_err());
    let trace = load_pinned(root, &index).unwrap();
    assert_eq!(trace.frames, [early, ack, original]);
    assert_eq!((trace.early, trace.rows.len()), (1, 1));
    let e = &trace.rows[0];
    assert_eq!((e.id, e.sell, e.event_ns), (7, true, 41_000_000));
    assert_eq!(
        (e.price, e.quantity),
        (Decimal::new(1234, 2), Decimal::new(1, 8))
    );
    // Exercise classification independently of record and manifest digests.
    let (mut m, mut data) = replay(&dir).unwrap();
    m.records[1].annotation["heartbeat"] = json!(true);
    assert!(prepare(&m, data.clone()).is_err());
    m.records[1].annotation["heartbeat"] = json!(false);
    m.records[3].annotation["hits"] = json!([1]);
    assert!(prepare(&m, data.clone()).is_err());
    m.records[3].annotation["hits"] = json!([0]);
    m.records[1].kind = "ping".into();
    m.records[1].annotation = json!({"transport_control":true});
    data[1] = vec![255];
    let filtered = prepare(&m, data.clone()).unwrap();
    assert_eq!(filtered.frames, [ack, original]);
    assert_eq!(filtered.early, 0);
    // Replace the ping with a second confirmed observation after the ACK.
    m.records.swap(1, 2);
    m.records[1].ordinal = 1;
    m.records[2].ordinal = 2;
    data.swap(1, 2);
    m.records[2].kind = "text".into();
    m.records[2].annotation = m.records[3].annotation.clone();
    data[2] = original.replace("\"t\":7", "\"t\":8").into_bytes();
    assert_eq!(prepare(&m, data.clone()).unwrap().rows.len(), 2);
    data[2] = data[3].clone();
    assert!(prepare(&m, data).is_err());
    fs::write(dir.join("pending.json"), b"{}").unwrap();
    assert!(load_pinned(root, &index).is_err());
    fs::remove_file(dir.join("pending.json")).unwrap();
    fs::write(dir.join("3.bin"), original.replace("12.34", "12.35")).unwrap();
    assert!(load_pinned(root, &index).is_err());
    fs::write(dir.join("3.bin"), original).unwrap();
    // A replacement may be internally consistent yet differ from the pinned archive.
    let path = dir.join("manifest.json");
    let mut changed: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    changed["duration_ns"] = json!(101);
    let replacement = put(path, changed);
    fs::write(dir.join("manifest.sha256"), replacement).unwrap();
    assert!(replay(&dir).is_ok());
    assert!(load_pinned(root, &index).is_err());
    trace
}

#[test]
fn rejects_invalid_wire_evidence() {
    let valid = json!({"e":"trade","s":"BTCUSDT","E":43,"T":42,"t":1,"m":false,"p":"1","q":"1"});
    for (field, bad) in [
        ("s", json!("ETHUSDT")),
        ("e", json!("aggTrade")),
        ("t", json!(-1)),
        ("T", json!(u64::MAX)),
        ("E", json!("43")),
        ("p", json!("1_2")),
        ("p", json!(1.1)),
        ("q", json!("0")),
        ("m", json!("false")),
    ] {
        let mut v = valid.clone();
        v[field] = bad;
        assert!(trade(&v).is_err(), "{field}");
    }
}
