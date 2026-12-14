//! Concrete B07 declaration and B09 case used by the evidence example.
#[path = "../../components/numerical/fixtures/common.rs"]
mod common;
use marketforge_numerical::Domain;

#[test]
fn signed_fixed_cents() {
    let (definition, decoder) = marketforge_declarations::fixed(2, Domain::Signed).unwrap();
    assert!(definition.requirements.contains(&"C01.1"));
    println!(
        "declaration={}",
        serde_json::to_string(&definition).unwrap()
    );
    marketforge_conformance::exact_cents(&decoder, common::CENTS, |v| v.units(), |n| n);
    use marketforge_sdk::numerical::DecodeNumber;
    for &invalid in common::MALFORMED.iter().chain(common::OUT_OF_RANGE) {
        assert!(decoder.decode_text(invalid).is_err());
    }
}
