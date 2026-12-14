#[test]
fn capability_and_state_borrow() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/best_only.rs");
    cases.compile_fail("tests/ui/depth_borrow.rs");
    cases.compile_fail("tests/ui/depth_capability.rs");
}
