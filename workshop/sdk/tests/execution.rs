#[test]
fn execution_boundaries() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/financial.rs");
    cases.compile_fail("tests/ui/outcomes.rs");
}
