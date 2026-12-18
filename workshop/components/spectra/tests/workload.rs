use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

fn invoke(data: &[u8], success: bool) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_marketforge-spectra"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.success(), success, "{output:?}");
    let payload = if success {
        assert!(output.stderr.is_empty());
        output.stdout
    } else {
        assert!(output.stdout.is_empty());
        output.stderr
    };
    serde_json::from_slice(&payload).unwrap()
}

fn request() -> Value {
    json!({"version":1,"stream":"example:spot:BTCUSD","price_scale":2,"quantity_scale":3,
        "sampling":"ticks","threshold":2,"trades":[
            {"time_ns":1,"price":10,"quantity":3,"side":"buy"},
            {"time_ns":2,"price":11,"quantity":2,"side":"sell"},
            {"time_ns":3,"price":8,"quantity":1,"side":"sell"}]})
}

#[test]
fn executable_reports_only_completed_bars_and_preserves_partial() {
    let request = request();
    let report = invoke(&serde_json::to_vec(&request).unwrap(), true);
    assert_eq!(
        report,
        json!({"version":1,"stream":"example:spot:BTCUSD","price_scale":2,"quantity_scale":3,
        "sampling":"ticks","threshold":2,"bars":[{"first_ns":1,"last_ns":2,"available_ns":2,
        "open":10,"high":11,"low":10,"close":11,"ticks":2,"volume":5,"buy_volume":3,
        "sell_volume":2,"delta":1,"notional":52}],"partial":{"first_ns":3,"last_ns":3,
        "available_ns":null,"open":8,"high":8,"low":8,"close":8,"ticks":1,"volume":1,
        "buy_volume":0,"sell_volume":1,"delta":-1,"notional":8}})
    );
    let mut other = request;
    other["trades"][2]["price"] = json!(123);
    assert_eq!(
        invoke(&serde_json::to_vec(&other).unwrap(), true)["bars"],
        report["bars"]
    );
}

#[test]
fn reject_invalid_contract_or_tail_without_output() {
    for (field, invalid) in [
        ("threshold", json!(0)),
        ("version", json!(2)),
        ("sampling", json!("other")),
        ("quantity_scale", json!(19)),
        ("stream", json!("")),
        ("unknown", json!(false)),
    ] {
        let mut input = request();
        input[field] = invalid;
        assert!(invoke(&serde_json::to_vec(&input).unwrap(), false)["error"].is_string());
    }
    for (field, invalid) in [
        ("side", json!("maker")),
        ("price", json!(2.5)),
        ("time_ns", json!(1)),
        ("quantity", json!(0)),
    ] {
        let mut input = request();
        input["trades"][2][field] = invalid;
        assert!(invoke(&serde_json::to_vec(&input).unwrap(), false)["error"].is_string());
    }
}

#[test]
fn help_is_independent_of_stdin() {
    let output = Command::new(env!("CARGO_BIN_EXE_marketforge-spectra"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("marketforge-spectra")
    );
}

#[test]
fn named_objects_preserve_duplicate_detection_and_escaped_strings() {
    let valid = r#"{"version":1,"stream":"test","price_scale":0,"quantity_scale":0,"sampling":"ticks","threshold":1,"trades":[{"time_ns":1,"price":5,"quantity":3,"side":"b\u0075y"}]}"#;
    assert_eq!(invoke(valid.as_bytes(), true)["bars"][0]["buy_volume"], 3);
    for invalid in [
        valid.replace(r#""ticks""#, r#"{"ticks":null}"#),
        r#"[1,"test",0,0,"ticks",1,[]]"#.to_string(),
        valid.replace(
            r#"{"time_ns":1,"price":5,"quantity":3,"side":"b\u0075y"}"#,
            r#"[1,5,3,"buy"]"#,
        ),
        valid.replace(r#""version":1"#, r#""version":1,"version":1"#),
        valid.replace(r#""price":5"#, r#""price":2,"pr\u0069ce":5"#),
        valid.replace(r#""b\u0075y""#, r#"{"buy":null}"#),
    ] {
        assert!(invoke(invalid.as_bytes(), false)["error"].is_string());
    }
}
