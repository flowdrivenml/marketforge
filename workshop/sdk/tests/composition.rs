#[test]
fn transport_ownership() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/interrupt.rs");
    cases.compile_fail("tests/ui/overlap.rs");
}
