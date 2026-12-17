use super::*;
use crate::{LIMITS, RECEIPT, manifest, spool::Start, storage::Writer, wire};
use serde_json::{Value, json};
use std::{fs, os::unix::fs::MetadataExt, path::Path};

pub(crate) const T0: i128 = 1_700_000_000_000_000_000;
pub(crate) const WINDOW: Range<i128> = T0..T0 + 5_000_000;

pub(crate) fn definition() -> Definition<'static> {
    Definition {
        namespace: "fixture:spot:a",
        instrument_id: 57,
        instrument_key: "binance/spot/spot/BTCUSDT",
        stream_id: "binance.spot.spot.BTCUSDT.trades",
        feed: Feed::BinanceTrade,
        base: "BTC",
        quote: "USDT",
        quantity: Denomination::Base,
        revision: 31,
        terms: InstrumentSpec {
            instrument_kind: InstrumentKind::Spot,
            contract_kind: None,
            tick_size: Decimal::new(1, 2),
            contract_value: None,
            contract_value_asset: None,
        },
        kind: "fixture",
        provenance: "reviewed spot fixture",
        validity: T0 - 1_000_000..T0 + 10_000_000,
    }
}

fn catalog(name: &str) -> InstrumentCatalog {
    InstrumentCatalog::load(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../live/tests/support")
            .join(name),
    )
    .unwrap()
}

pub(crate) fn resolve(reference: &Definition<'_>, window: Range<i128>) -> Source {
    let request = reference.clone();
    Source::resolve(&catalog("collector-spot.json"), reference, &request, window).unwrap()
}

pub(crate) fn bound() -> Source {
    // Independent capture request. The reviewed fixture above is the
    // expectation even if a caller changes a field here.
    let request = Definition {
        namespace: "fixture:spot:a",
        instrument_id: 57,
        instrument_key: "binance/spot/spot/BTCUSDT",
        stream_id: "binance.spot.spot.BTCUSDT.trades",
        feed: Feed::BinanceTrade,
        base: "BTC",
        quote: "USDT",
        quantity: Denomination::Base,
        revision: 31,
        terms: InstrumentSpec {
            instrument_kind: InstrumentKind::Spot,
            contract_kind: None,
            tick_size: Decimal::new(10, 3),
            contract_value: None,
            contract_value_asset: None,
        },
        kind: "fixture",
        provenance: "reviewed spot fixture",
        validity: 1_699_999_999_999_000_000..1_700_000_000_010_000_000,
    };
    Source::resolve(
        &catalog("collector-spot.json"),
        &definition(),
        &request,
        WINDOW,
    )
    .unwrap()
}

pub(crate) fn controls() -> [Source; 3] {
    let mut other = definition();
    other.namespace = "fixture:spot:b";
    let mut changed = definition();
    changed.terms.tick_size = Decimal::new(1, 3);
    [
        resolve(&other, WINDOW),
        resolve(&changed, WINDOW),
        resolve(&definition(), T0 - 1..WINDOW.end),
    ]
}

#[test]
fn require_exact_independent_evidence_and_supported_terms() {
    let catalogued = catalog("collector-spot.json");
    let reference = definition();
    let resolve =
        |request: &Definition<'_>| Source::resolve(&catalogued, &reference, request, WINDOW);
    assert_eq!(resolve(&definition()).unwrap(), bound());
    for name in ["collector-no-spot.json", "collector-wrong-units.json"] {
        assert!(Source::resolve(&catalog(name), &reference, &definition(), WINDOW).is_err());
    }
    for change in [
        (|d: &mut Definition<'_>| d.namespace = "") as fn(&mut Definition<'_>),
        |d| d.provenance = " ",
        |d| d.instrument_key = "binance/spot/spot/ETHUSDT",
        |d| d.instrument_id = 0,
        |d| d.stream_id = "binance.spot.spot.BTCUSDT.depth",
        |d| d.feed = Feed::BinanceAggregate,
        |d| d.base = "ETH",
        |d| d.quote = "USD",
        |d| d.quantity = Denomination::Quote,
        |d| d.revision = 0,
        |d| d.terms.instrument_kind = InstrumentKind::Future,
        |d| d.terms.contract_value = Some(Decimal::ONE),
        |d| d.terms.contract_value_asset = Some("BTC".into()),
        |d| d.terms.tick_size = Decimal::ZERO,
        |d| d.kind = "catalogue_inferred",
        |d| d.kind = "current_observation",
        |d| d.kind = "historical_declaration",
    ] {
        let mut bad = definition();
        change(&mut bad);
        assert!(
            Source::resolve(&catalogued, &bad, &bad, WINDOW).is_err(),
            "{bad:?}"
        );
    }
    let long = "x".repeat(257);
    let oversized = Definition {
        namespace: &long,
        ..definition()
    };
    assert!(Source::resolve(&catalogued, &oversized, &oversized, WINDOW).is_err());
    for change in [
        (|d: &mut Definition<'_>| d.namespace = "elsewhere") as fn(&mut Definition<'_>),
        |d| d.instrument_id += 1,
        |d| d.revision += 1,
        |d| d.terms.tick_size = Decimal::new(1, 3),
        |d| d.validity.end += 1,
        |d| d.provenance = "substitute evidence",
    ] {
        let mut changed = definition();
        change(&mut changed);
        assert!(resolve(&changed).is_err());
    }
}

#[test]
fn validity_must_contain_the_whole_execution_interval() {
    let catalog = catalog("collector-spot.json");
    let resolve = |validity, window| {
        let reference = Definition {
            validity,
            ..definition()
        };
        Source::resolve(&catalog, &reference, &reference, window)
    };
    let source = resolve(WINDOW, WINDOW).unwrap();
    let start = T0 as i64;
    let end = WINDOW.end as i64;
    assert!(!source.0.allows_event(start - 1));
    assert!(source.0.allows_event(start) && source.0.allows_event(end - 1));
    assert!(!source.0.allows_event(end));
    for (from, to) in [
        (T0, T0),
        (T0, T0 - 1),
        (-1, T0),
        (T0, i128::from(i64::MAX) + 1),
    ] {
        let bounds = from..to;
        assert!(resolve(bounds.clone(), WINDOW).is_err());
        assert!(resolve(WINDOW, bounds).is_err());
    }
    for partial in [T0 + 1..WINDOW.end, T0..WINDOW.end - 1] {
        assert!(resolve(partial, WINDOW).is_err());
    }
}

/// Real projected single-row files for independent reader cases.
pub(crate) fn write_epoch(root: &Path, source: &Source, start: Start, segments: &[&[u64]]) {
    let identity = &source.0;
    let settings = identity.settings().unwrap();
    let mut writer = Writer::new(root, identity.clone(), LIMITS, start).unwrap();
    let mut position = 0;
    for segment in segments {
        for &id in *segment {
            let frame = wire(id, true).replace("1700000000123", "1700000000000");
            let (_, trade) = identity
                .project(settings, frame.as_bytes(), RECEIPT)
                .unwrap();
            position += 1;
            writer.append(trade, position, 1, 0).unwrap();
        }
        writer.seal().unwrap();
    }
}

#[test]
fn every_segment_and_restart_require_the_same_source() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = bound();
    write_epoch(root, &source, Start::Fresh, &[&[1], &[2, 3]]);
    let root_bytes = fs::read(root.join("writer.lock")).unwrap();
    let binding: Value = serde_json::from_slice(&root_bytes).unwrap();
    // Independent wire values catch fields lost or swapped by the resolver,
    // even if the same mistake is made on both sides of a restart.
    assert_eq!(
        binding,
        json!(["marketforge.spot-fixture/2", {
            "stream_id": "binance.spot.spot.BTCUSDT.trades",
            "instrument_id": 57, "revision": 31, "generation": 7,
            "evidence": {
                "namespace": "fixture:spot:a",
                "instrument_key": "binance/spot/spot/BTCUSDT",
                "base": "BTC", "quote": "USDT", "tick_size": "0.01",
                "kind": "fixture", "provenance": "reviewed spot fixture",
                "valid_from_ns": 1_699_999_999_999_000_000_i64,
                "valid_to_ns": 1_700_000_000_010_000_000_i64,
                "start_ns": 1_700_000_000_000_000_000_i64,
                "end_ns": 1_700_000_000_005_000_000_i64
            }
        }])
    );
    for i in [1, 2] {
        let segment = root.join(format!("committed/1/{i}"));
        let doc: Value =
            serde_json::from_slice(&fs::read(segment.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(doc["identity"], binding[1]);
        assert_eq!(doc["version"], 2);
        manifest::validate_for(&segment, 1, i, &source.0).unwrap();
    }
    let lock_inodes =
        || ["writer.lock", "inventory.lock"].map(|p| fs::metadata(root.join(p)).unwrap().ino());
    let locks = lock_inodes();
    let tail = root.join("staging/1/tail");
    fs::write(&tail, b"unpublished").unwrap();
    for other in controls() {
        let independent = tempfile::tempdir().unwrap();
        write_epoch(independent.path(), &other, Start::Fresh, &[&[1]]);
        manifest::validate_for(&independent.path().join("committed/1/1"), 1, 1, &other.0).unwrap();
        assert!(manifest::validate_for(&root.join("committed/1/2"), 1, 2, &other.0).is_err());
        assert!(Writer::new(root, other.0, LIMITS, Start::Restart).is_err());
        assert_eq!(fs::read(&tail).unwrap(), b"unpublished");
        assert!(!root.join("committed/2").exists());
        assert_eq!(locks, lock_inodes());
        assert_eq!(fs::read(root.join("writer.lock")).unwrap(), root_bytes);
        manifest::validate_for(&root.join("committed/1/2"), 1, 2, &source.0).unwrap();
    }
}

#[test]
fn strict_v2_shape_and_v1_compatibility() {
    let dir = tempfile::tempdir().unwrap();
    let source = bound();
    write_epoch(dir.path(), &source, Start::Fresh, &[&[1]]);
    let segment = dir.path().join("committed/1/1");
    let path = segment.join("manifest.json");
    let raw = fs::read_to_string(&path).unwrap();
    let reject = |bytes: &str| {
        fs::write(&path, bytes).unwrap();
        assert!(manifest::validate_for(&segment, 1, 1, &source.0).is_err());
    };
    reject(&raw.replacen("\"tick_size\":", "\"tick_size\":\"0.01\",\"tick_size\":", 1));
    reject(&format!("{raw}{}", " ".repeat(65536)));
    let doc: Value = serde_json::from_str(&raw).unwrap();
    for version in [1, 3] {
        let mut altered = doc.clone();
        altered["version"] = json!(version);
        reject(&altered.to_string());
    }
    for key in doc["identity"]["evidence"].as_object().unwrap().keys() {
        let mut altered = doc.clone();
        altered["identity"]["evidence"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        reject(&altered.to_string());
    }
    let mut altered = doc.clone();
    altered["identity"]["evidence"]["extra"] = json!(1);
    reject(&altered.to_string());
    let v1 = tempfile::tempdir().unwrap();
    crate::fixture(v1.path()).unwrap();
    assert_eq!(
        fs::read_to_string(v1.path().join("writer.lock")).unwrap(),
        r#"["marketforge.spot-fixture/1",{"stream_id":"fixture.binance.spot.trade","instrument_id":41,"revision":7,"generation":1}]"#
    );
    let old = v1.path().join("committed/1/1");
    let p = old.join("manifest.json");
    let mut legacy: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    legacy["identity"]["evidence"] = Value::Null;
    fs::write(&p, legacy.to_string()).unwrap();
    assert!(manifest::validate(&old, 1, 1).is_err());
}
