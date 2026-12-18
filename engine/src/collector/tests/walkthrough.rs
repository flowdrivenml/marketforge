//! Exercise the real collector command and a fresh Live fixture runtime.
#![cfg(feature = "loopback")]
use marketforge_collector::loopback::walkthrough::bootstrap_fixture;
use serde_json::{Value, json};
use std::{fs, process::Command};

#[test]
fn persisted_fixture_is_repeatable_and_refuses_partial_or_retired_state() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("run");
    let record = || {
        Command::new(env!("CARGO_BIN_EXE_marketforge-collector"))
            .arg("record-fixture")
            .arg(&root)
            .output()
            .unwrap()
    };
    let result = record();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let observation: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(observation["committed"], 5);
    assert_eq!(observation["native_coverage"], "unknown");
    assert_eq!(observation["durable"], false);
    assert!(!record().status.success());
    let replay = || {
        let mut report = bootstrap_fixture(&root).unwrap();
        let timing = report.as_object_mut().unwrap().remove("timing").unwrap();
        let startup = timing["startup_ns"].as_u64().unwrap();
        assert!(timing["drain_ns"].as_u64().unwrap() <= startup);
        report
    };
    let a = replay();
    assert_eq!(a["recorder_first_id"], 7);
    assert_eq!(a["recorder_epochs"], 1);
    assert_eq!(a["catch_up_events"], 1);
    assert_eq!(a["applied"], json!([11, 7, 100, 23, 60, 13, 71, 91]));
    assert_eq!(a["cut"], 13);
    assert_eq!(a["boundary"], 3);
    assert_eq!(a["buffer_events"], 3);
    assert_eq!(a["duplicates"], 2);
    assert_eq!(a["price_scale"], 2);
    assert_eq!(a["base_scale"], 3);
    assert_eq!(a["bars"][0]["notional"], 40060);
    assert_eq!(a["bars"][1]["notional"], 40220);
    assert_eq!(a["bars"][1]["buy_volume"], 2);
    assert_eq!(a["bars"][1]["sell_volume"], 2);
    assert_eq!(a["bars"][1]["available_ns"], 1_700_000_000_007_000_000_u64);
    assert_eq!(a["depth_sequence"], 4);
    assert_eq!(a["generation"], 19);
    assert_eq!(a["high"], "100.7");
    assert_eq!(a["connected"], false);
    assert_eq!(a["activated"], true);
    assert_eq!(replay(), a);
    for spool in ["depth", "trades"] {
        let file = fs::File::open(root.join(spool).join("inventory.lock")).unwrap();
        file.try_lock().unwrap();
        assert_eq!(
            bootstrap_fixture(&root).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        file.unlock().unwrap();
    }
    for relative in [
        "complete-v1",
        "history.parquet",
        "depth/committed/1/1/events.parquet",
        "trades/committed/1/1/manifest.json",
    ] {
        let file = root.join(relative);
        let clean = fs::read(&file).unwrap();
        fs::write(&file, b"broken").unwrap();
        assert!(bootstrap_fixture(&root).is_err(), "accepted {relative}");
        fs::write(&file, clean).unwrap();
    }
    assert_eq!(replay(), a);
    assert!(marketforge_collector::depth::retire(&root.join("depth"), (1, 1)).unwrap());
    assert!(bootstrap_fixture(&root).is_err());
}
