//! Offline G08-A SYN fixture only. No SDK venue, native metadata or adapter.
use marketforge_numerical::{Decimal, DecimalDecoder, Domain, IntegerTickDecoder};
use marketforge_sdk::numerical::DecodeNumber;
use serde_json::{Value, json};

fn fixture() -> Value {
    let data: Value = serde_json::from_slice(include_bytes!(
        "../../../.agents/tasks/13-hyperliquid-testnet-integration/fixture.json"
    ))
    .unwrap();
    assert_eq!(data["schema"], "marketforge.g08.synthetic.v1");
    assert_eq!(data["origin"], "synthetic");
    assert_eq!(data["native_capture"], false);
    data
}

// The replay scope includes the expected association. It supplies no order proof.
fn matches_scope(scope: &Value) -> bool {
    scope
        == &json!({
            "environment":"HyperliquidTestnet", "account":"acct-A", "signer":"signer-B",
            "delegated_authority":"grant-C", "subaccount":null, "market":"standard",
            "product":"perpetual", "symbol":"SYN", "asset_index":37, "instrument_revision":7,
            "quantity_unit":"base", "settlement":"USDC", "szDecimals":3, "multiplier":"1",
            "min_notional":"10", "attempt":"P1", "slot":0, "order_id":"901"
        })
}

fn positive(text: &str) -> Option<Decimal> {
    let n = DecimalDecoder::new(Domain::NonNegative)
        .decode_text(text.as_bytes())
        .ok()?;
    (n > Decimal::ZERO).then(|| n.normalize())
}

fn grid(price: &str, size: &str) -> bool {
    let (Some(p), Some(q)) = (positive(price), positive(size)) else {
        return false;
    };
    q.scale() <= 3 && (p.scale() == 0 || (p.scale() <= 3 && p.mantissa() < 100_000))
}

// Multiplier one. Compare coefficients directly so no product is rounded.
fn minimum(price: &str, size: &str) -> bool {
    let (Some(p), Some(q)) = (positive(price), positive(size)) else {
        return false;
    };
    p.mantissa()
        .checked_mul(q.mantissa())
        .zip(10_i128.checked_pow(1 + p.scale() + q.scale()))
        .is_some_and(|(amount, threshold)| amount >= threshold)
}

#[test]
fn scope_precedes_dispatch_admission() {
    let data = fixture();
    let dispatch = &data["events"][0];
    assert_eq!(dispatch["kind"], "dispatch");
    let price = dispatch["price"].as_str().unwrap();
    let size = dispatch["size"].as_str().unwrap();
    let admit = |scope: &Value| matches_scope(scope) && grid(price, size) && minimum(price, size);
    let scope = &data["scope"];
    assert!(admit(scope));
    for (field, wrong) in [
        ("environment", json!("BybitTestnet")),
        ("environment", json!("BybitDemo")),
        ("environment", json!("OkxDemo")),
        ("environment", json!("unknown")),
        ("account", json!("signer-B")),
        ("instrument_revision", json!(6)),
        ("szDecimals", json!(4)),
        ("asset_index", json!(38)),
        ("quantity_unit", json!("contracts")),
    ] {
        let mut other = scope.clone();
        other[field] = wrong;
        assert!(!admit(&other), "{field}");
    }
    let mut missing = scope.clone();
    missing
        .as_object_mut()
        .unwrap()
        .remove("instrument_revision");
    assert!(!admit(&missing));
}

#[test]
fn exact_grid_rejects_excess_significance_even_on_tick() {
    let data = fixture();
    let cases = data["grid_cases"].as_array().unwrap();
    assert_eq!(cases.len(), 8);
    for case in cases {
        assert_eq!(
            grid(case[0].as_str().unwrap(), case[1].as_str().unwrap()),
            case[2].as_bool().unwrap(),
            "{case}"
        );
    }
    for (p, valid) in [
        ("999.99", true),
        ("1000.01", false),
        ("1000.1", true),
        ("1234.500", true),
        ("-1", false),
        ("123456.000", true),
        ("1234.50000000000000000000000000001", false),
        ("79228162514264337593543950336", false),
    ] {
        assert_eq!(grid(p, "1"), valid, "{p}");
    }
    assert!(grid("1.2345e3", "1.0010"));
    assert!(!grid("1_000", "1"));
    let fixed = IntegerTickDecoder::new(Some(Decimal::new(1, 3)), Domain::NonNegative).unwrap();
    assert_eq!(fixed.decode_text(b"1234.56").unwrap().ticks(), 1_234_560);
    assert!(!grid("1234.56", "1"));
}

#[test]
fn exact_minimum_is_inclusive_and_separate_from_grid() {
    let data = fixture();
    let cases = data["notional_cases"].as_array().unwrap();
    assert_eq!(cases.len(), 2);
    for case in cases {
        assert_eq!(
            minimum(case[0].as_str().unwrap(), case[1].as_str().unwrap()),
            case[2].as_bool().unwrap(),
            "{case}"
        );
    }
    assert!(grid("9.999", "1"));
    assert!(!minimum("9.999", "1"));
    assert!(minimum("12.5", "0.8"));
    assert!(!minimum("12.5", "0.799"));
    assert!(minimum("2.5", "4.000"));
    assert!(minimum("1234.56", "1"));
    assert!(!minimum("100000000000000000000", "100000000000000000000"));
}
