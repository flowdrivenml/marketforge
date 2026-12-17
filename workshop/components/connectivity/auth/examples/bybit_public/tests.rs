use super::*;
use serde_json::{Value, json};

#[path = "loopback.rs"]
pub(super) mod loopback;

// Synthetic V5 samples only.
fn clock() -> Value {
    json!({"retCode":0,"retMsg":"OK","retExtInfo":{},"time":1700000000123_u64,
           "result":{"timeSecond":"1700000000","timeNano":"1700000000123456789"}})
}

fn spot() -> Value {
    json!({"retCode":0,"retMsg":"OK","retExtInfo":{},"time":1700000000123_u64,
    "result":{"category":"spot","list":[{
        "symbol":"BTCUSDT","status":"Trading","baseCoin":"BTC","quoteCoin":"USDT",
        "priceFilter":{"tickSize":"0.0100"},
        "lotSizeFilter":{"basePrecision":"0.000001","quotePrecision":"0.01",
            "minOrderAmt":"5.00","maxLimitOrderQty":"100.0","maxMarketOrderQty":"10"}
    }]}})
}

#[test]
fn only_unsigned_public_testnet_gets() {
    for (probe, url) in [
        (Probe::Time, "https://api-testnet.bybit.com/v5/market/time"),
        (
            Probe::Spot,
            "https://api-testnet.bybit.com/v5/market/instruments-info?category=spot&symbol=BTCUSDT",
        ),
    ] {
        let request = probe.request().unwrap();
        assert_eq!(request.uri(), url);
        assert_eq!(request.method(), "GET");
        assert!(request.body().is_empty());
        for key in request.headers().keys() {
            assert!(matches!(
                key.as_str(),
                "host" | "accept" | "user-agent" | "accept-encoding" | "connection"
            ));
        }
    }
}

#[test]
fn require_consistent_native_clocks() {
    let mut body = clock();
    inspect(Probe::Time, 200, body.to_string().as_bytes()).unwrap();
    body["result"]["timeMicro"] = json!("1700000000123456");
    inspect(Probe::Time, 200, body.to_string().as_bytes()).unwrap();
    for (k, v) in [
        ("timeMicro", json!("1700000000123457")),
        ("timeSecond", json!("1699999999")),
        ("timeNano", json!(null)),
        ("timeSecond", json!(1700000000)),
    ] {
        let mut bad = body.clone();
        bad["result"][k] = v;
        assert!(
            inspect(Probe::Time, 200, bad.to_string().as_bytes()).is_err(),
            "{k}"
        );
    }
}

#[test]
fn require_successful_unambiguous_envelope() {
    for (probe, body) in [(Probe::Time, clock()), (Probe::Spot, spot())] {
        let raw = body.to_string();
        for status in [302, 403, 429] {
            assert!(inspect(probe, status, raw.as_bytes()).is_err());
        }
        for (k, v) in [
            ("retCode", json!(10001)),
            ("retCode", json!("0")),
            ("code", json!("0")),
            ("data", json!([])),
            ("result", json!(null)),
        ] {
            let mut bad = body.clone();
            bad[k] = v;
            assert!(
                inspect(probe, 200, bad.to_string().as_bytes()).is_err(),
                "{k}"
            );
        }
        let duplicate = raw.replacen('{', r#"{"retCode":1,"#, 1);
        assert!(inspect(probe, 200, duplicate.as_bytes()).is_err());
        assert!(inspect(probe, 200, format!("{raw}[]").as_bytes()).is_err());
    }
}

#[test]
fn one_exact_spot_listing() {
    let body = spot();
    let raw = body.to_string();
    let value = inspect(Probe::Spot, 200, raw.as_bytes()).unwrap();
    assert_eq!(value["priceFilter"]["tickSize"], "0.0100");
    assert_eq!(value["lotSizeFilter"]["minOrderAmt"], "5.00");
    let duplicate = raw.replace(r#""minOrderAmt":"#, r#""minOrderAmt":"3","minOrderAmt":"#);
    assert!(inspect(Probe::Spot, 200, duplicate.as_bytes()).is_err());
    let row = &body["result"]["list"][0];
    for (k, v) in [
        ("category", json!("linear")),
        ("nextPageCursor", json!("more")),
        ("list", json!([])),
        ("list", json!([row, row])),
    ] {
        let mut bad = body.clone();
        bad["result"][k] = v;
        assert!(
            inspect(Probe::Spot, 200, bad.to_string().as_bytes()).is_err(),
            "{k}"
        );
    }
    for (field, v) in [
        ("/symbol", json!("ETHUSDT")),
        ("/baseCoin", json!("ETH")),
        ("/quoteCoin", json!("USDC")),
        ("/status", json!("Settling")),
        ("/priceFilter/tickSize", json!("0.00")),
        ("/lotSizeFilter/basePrecision", json!("1e-6")),
        ("/lotSizeFilter/quotePrecision", json!(1)),
        ("/lotSizeFilter/minOrderAmt", json!("-1")),
        ("/lotSizeFilter/maxLimitOrderQty", json!(null)),
        ("/lotSizeFilter/maxMarketOrderQty", json!("NaN")),
    ] {
        let mut bad = body.clone();
        *bad["result"]["list"][0].pointer_mut(field).unwrap() = v;
        assert!(
            inspect(Probe::Spot, 200, bad.to_string().as_bytes()).is_err(),
            "{field}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn clock_disagreement_and_excess_rtt_prevent_qualification() {
    let start = Instant::now();
    let t = clock();
    let fields = &t["result"];
    let ms = t["time"].as_u64().unwrap();
    tokio::time::advance(Duration::from_millis(12)).await;
    let check = |m| {
        time_check(Instant::now() - start, m, fields)
            .unwrap()
            .qualified
    };
    assert!(check(ms));
    assert!(check(ms + 12));
    assert!(!check(ms + 13));
    assert!(!check(1));
    tokio::time::advance(Duration::from_millis(489)).await;
    assert!(!check(ms));
}

#[test]
fn setup_and_complete_response_have_separate_clock_checks() {
    let t = clock();
    let ms = t["time"].as_u64().unwrap();
    let start = Instant::now();
    let ready = start + Duration::from_millis(600);
    let headers = ready + Duration::from_millis(100);
    let finish = ready + Duration::from_millis(200);
    let phases = Timing::measure(start, Some(ready), Some(headers), finish).unwrap();
    assert!(phases.consistent(800_000_000));
    assert_eq!(phases.setup_ns, 600_000_000);
    assert_eq!(phases.headers_ns, 100_000_000);
    assert_eq!(phases.body_ns, 100_000_000);
    let check = |duration, stamp| time_check(duration, stamp, &t["result"]).unwrap();
    assert!(!check(finish - start, ms).qualified);
    let request = Duration::from_nanos(phases.request_ns);
    assert_eq!(check(request, ms).uncertainty_ms, Some(101));
    assert!(!check(request, ms + 201).qualified);

    // Timely headers cannot rescue a late body. Do not truncate to milliseconds.
    for (ns, expected) in [(500_000_000, true), (500_000_001, false)] {
        let finish = ready + Duration::from_nanos(ns);
        let phases = Timing::measure(start, Some(ready), Some(headers), finish).unwrap();
        let request = Duration::from_nanos(phases.request_ns);
        assert_eq!(check(request, ms).qualified, expected);
    }
}

#[test]
fn reject_missing_or_unordered_transport_marks_and_overflow() {
    let a = Instant::now();
    let b = a + Duration::from_nanos(1);
    assert!(Timing::measure(a, None, Some(b), b).is_err());
    assert!(Timing::measure(a, Some(a), None, b).is_err());
    assert!(Timing::measure(b, Some(a), Some(b), b).is_err());
    assert!(Timing::measure(a, Some(b), Some(a), b).is_err());
    assert!(Timing::measure(a, Some(a), Some(b), a).is_err());
    let mut phases = Timing::measure(a, Some(a), Some(a), b).unwrap();
    phases.headers_ns = u64::MAX;
    assert!(!phases.consistent(1));
    phases.headers_ns = 0;
    phases.setup_ns = u64::MAX;
    assert!(!phases.consistent(0));
}

#[test]
fn replay_requires_matching_bytes_even_when_terms_are_unchanged() {
    fn record(p: Probe, v: Value) -> Value {
        let raw = v.to_string();
        let mut row = json!({"sent_unix_ms":1,"elapsed_ns":1000001,"elapsed_us":1000,
            "timing":{"setup_ns":500001,"headers_ns":400000,"body_ns":100000,"request_ns":500000},
            "finished_offset_ns":1000001,"get":p.request().unwrap().uri().to_string(),"http_status":200,
            "outcome":"observed","file":p.file(),"bytes":raw.len(),"sha256":sha256(raw.as_bytes()),
            "fields":inspect(p,200,raw.as_bytes()).unwrap(),"retCode":0,"server_time_ms":v["time"]});
        match p {
            Probe::Time => {
                row["g01_clock"] = json!({"qualified":true,"uncertainty_ms":1,"delta_ms":0});
                row["request_clock"] = row["g01_clock"].clone();
            }
            Probe::Spot => row["finished_offset_ns"] = json!(1002000002),
        }
        row
    }
    let fixture = json!({
        "schema":SCHEMA,"executable_sha256":"synthetic","environment":"BybitTestnet",
        "scope":"spot/BTCUSDT","docs_revision":DOCS,"observations_complete":true,
        "clock":record(Probe::Time,clock()),"instrument":record(Probe::Spot,spot())
    });
    let ambiguous = fixture.to_string().replace(
        r#""qualified":true"#,
        r#""qualified":false,"qualified":true"#,
    );
    assert!(serde_json::from_str::<Report>(&ambiguous).is_err());
    let mut report: Report = serde_json::from_value(fixture).unwrap();
    let time = clock().to_string();
    let expected = inspect(Probe::Time, 200, time.as_bytes()).unwrap();
    let check_time = |r: &Report| verify(r, Probe::Time, time.as_bytes(), &expected);
    check_time(&report).unwrap();
    report.clock.g01_clock.as_mut().unwrap().qualified = false;
    assert!(check_time(&report).is_err());
    report.clock.g01_clock.as_mut().unwrap().qualified = true;
    report.clock.request_clock.as_mut().unwrap().uncertainty_ms = Some(2);
    assert!(check_time(&report).is_err());
    report.clock.request_clock.as_mut().unwrap().uncertainty_ms = Some(1);
    report.clock.timing.headers_ns += 1;
    assert!(check_time(&report).is_err());
    report.clock.timing.headers_ns -= 1;
    report.clock.elapsed_ns += 1;
    assert!(check_time(&report).is_err());
    report.clock.elapsed_ns -= 1;
    let raw = spot().to_string();
    let fields = inspect(Probe::Spot, 200, raw.as_bytes()).unwrap();
    let check = |r: &Report, s: &str| verify(r, Probe::Spot, s.as_bytes(), &fields);
    check(&report, &raw).unwrap();
    assert!(check(&report, &raw.replace("OK", "Ok")).is_err());
    report.instrument.timing.setup_ns -= 1;
    assert!(check(&report, &raw).is_err());
    report.instrument.timing.setup_ns += 1;
    report.instrument.request_clock = report.clock.request_clock.clone();
    assert!(check(&report, &raw).is_err());
    report.instrument.request_clock = None;
    report.instrument.http_status = 403;
    assert!(check(&report, &raw).is_err());
    report.instrument.http_status = 200;
    report.instrument.get = report.clock.get.clone();
    assert!(check(&report, &raw).is_err());
}

#[test]
fn reject_too_large_and_malformed_payloads() {
    let mut raw = spot().to_string().into_bytes();
    raw.resize(MAX_BODY, b' ');
    assert!(inspect(Probe::Spot, 200, &raw).is_ok());
    raw.push(b' ');
    assert!(inspect(Probe::Spot, 200, &raw).is_err());
    let mut t = clock();
    t["result"]["timeMicro"] = Value::Null;
    assert!(inspect(Probe::Time, 200, t.to_string().as_bytes()).is_err());
}

#[test]
fn named_objects_only_and_no_crossed_controls() {
    let mut time = clock();
    time["result"] = json!(["1700000000", "1700000000123456789"]);
    assert!(inspect(Probe::Time, 200, time.to_string().as_bytes()).is_err());
    let lot = json!(["0.000001", "0.01", "5.00", "100.0", "10"]);
    let price = json!(["0.0100"]);
    let row = json!(["BTCUSDT", "BTC", "USDT", "Trading", lot, price]);
    for (path, value) in [
        ("/result", json!(["spot", "", [row]])),
        ("/result/list/0", row),
        ("/result/list/0/lotSizeFilter", lot),
        ("/result/list/0/priceFilter", price),
    ] {
        let mut sample = spot();
        *sample.pointer_mut(path).unwrap() = value;
        assert!(
            inspect(Probe::Spot, 200, sample.to_string().as_bytes()).is_err(),
            "{path}"
        );
    }
    for key in [
        "success", "header", "event", "arg", "req_id", "channel", "id",
    ] {
        let mut crossed = clock();
        crossed[key] = json!(false);
        assert!(inspect(Probe::Time, 200, crossed.to_string().as_bytes()).is_err());
    }
}
