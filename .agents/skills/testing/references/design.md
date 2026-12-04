# Test Design

## 1. Purpose

Design maintainable, inexpensive, deterministic tests that establish
meaningful behavioral guarantees.

Prefer tests that detect actual defects over tests that merely increase
coverage statistics or test counts.

## 2. Testing Scope

Select the smallest boundary capable of establishing the required
guarantee.

| Scope | Responsibility |
|---|---|
| Unit | Individual functions, transformations, and algorithms |
| Component | Observable behavior of an isolated component |
| Contract | Guarantees shared by compatible implementations |
| Integration | Interactions between components |
| System | Behavior of a complete application or executable |
| End-to-end | Complete operational workflows |

Do not introduce a broader test scope when a smaller test establishes
the same guarantee.

Use broader tests when correctness depends on interactions that
isolated tests cannot establish.

## 3. Behavioral Testing

Test authoritative contracts and observable behavior rather than
incidental implementation details.

Prefer assertions concerning:

- Returned values.
- Resulting state.
- Emitted events.
- Documented ordering.
- Numerical accuracy.
- Error semantics.
- Resource ownership.
- Preserved invariants.

Avoid assertions concerning:

- Private helper invocation counts.
- Incidental internal representations.
- Arbitrary intermediate calculations.
- Debug formatting.
- Undocumented operation ordering.
- Implementation-specific behavior not required by the contract.

Internal behavior may be tested when it represents a meaningful
algorithmic, safety, or performance guarantee.

## 4. Arrange–Act–Assert

Use Arrange–Act–Assert as the default structure for ordinary tests.

1. Arrange the required initial state and inputs.
2. Execute the behavior under verification.
3. Assert the independently established expected outcome.

Illustrative Rust example:

~~~rust
#[test]
fn absolute_update_replaces_existing_quantity() {
    let mut book = test_book();
    book.set_bid(100, 5);

    book.apply_absolute_bid(100, 8).unwrap();

    assert_eq!(book.bid_quantity(100), Some(8));
}
~~~

Illustrative Python example:

~~~python
def test_absolute_update_replaces_existing_quantity():
    book = make_test_book()
    book.set_bid(100, 5)

    book.apply_absolute_bid(100, 8)

    assert book.bid_quantity(100) == 8
~~~

Adapt examples to the actual component API.

Explicit Arrange, Act, and Assert comments are unnecessary when the
test structure is already obvious.

## 5. Example-Based Testing

Use explicit input-output examples for deterministic behavior.

Derive expected results from the specification, mathematical
definition, protocol, or independently understood source data.

Prefer small inputs that make the expected outcome obvious.

Include applicable:

- Representative valid inputs.
- Boundary values.
- Invalid inputs.
- Empty inputs.
- Important state transitions.
- Previously observed defects.

Do not generate arbitrary combinations without identifying the
additional guarantee they establish.

## 6. Table-Driven Testing

Use table-driven or parameterized tests when multiple cases verify
the same behavior with different inputs.

Illustrative Rust example:

~~~rust
#[test]
fn parses_integer_quantities() {
    let cases = [
        ("0", Some(0)),
        ("1", Some(1)),
        ("100", Some(100)),
        ("invalid", None),
        ("", None),
    ];

    for (input, expected) in cases {
        assert_eq!(
            parse_quantity(input).ok(),
            expected,
            "input: {input:?}",
        );
    }
}
~~~

Illustrative Python example:

~~~python
@pytest.mark.parametrize(
    ("input_value", "expected"),
    [
        ("0", 0),
        ("1", 1),
        ("100", 100),
    ],
)
def test_parses_valid_quantity(input_value, expected):
    assert parse_quantity(input_value) == expected
~~~

Keep distinct behavioral requirements separate.

Do not combine unrelated assertions into one large parameterized
test merely to reduce the number of test functions.

Include sufficient case identity in failure messages.

## 7. Expected Results

Expected results must be established independently of the behavior
under verification.

Suitable sources include:

- Explicit contract requirements.
- Manually calculated examples.
- Mathematical identities.
- Authoritative protocol examples.
- Independently implemented reference algorithms.
- Previously validated regression fixtures.

Avoid calculating expectations using the same production function
being tested.

Do not reproduce the implementation's algorithm inside the test
unless constructing a genuinely independent reference.

Agreement between two implementations does not independently
establish correctness.

## 8. Assertions

Assertions must establish the intended guarantee directly.

Prefer precise assertions over superficial success checks.

Weak assertion:

~~~rust
assert!(result.is_ok());
~~~

Stronger assertion:

~~~rust
let event = result.unwrap();

assert_eq!(event.timestamp_ns, expected_timestamp);
assert_eq!(event.price, expected_price);
assert_eq!(event.quantity, expected_quantity);
~~~

A successful result may be sufficient when acceptance itself is
the behavior being tested.

For invalid inputs, verify meaningful error categories or error
properties when the distinction matters.

Prefer structured errors over exact human-readable messages,
unless message content is part of the public interface.

Avoid assertions that merely confirm test setup or restate
implementation constants without establishing behavior.

## 9. Fixture Design

Use the smallest fixture capable of exercising the required behavior.

Prefer:

- Explicit values.
- Small deterministic event sequences.
- Simple reusable constructors.
- Temporary files and directories.
- Representative captured protocol messages.
- Controlled local services.

Fixtures should make relevant assumptions visible.

Avoid hiding important test behavior behind deeply nested builders,
large configuration files, or generalized fixture frameworks.

Introduce shared helpers when actual repetition justifies them.

Keep helpers close to the tests they support until broader reuse
becomes necessary.

Do not create universal fixture abstractions speculatively.

## 10. Test Doubles

Use test doubles selectively at meaningful boundaries.

| Double | Purpose |
|---|---|
| Stub | Return controlled responses |
| Fake | Provide a lightweight functional implementation |
| Mock | Verify required interactions |
| Spy | Record observable interactions |

Prefer real implementations for inexpensive computational
components.

Useful test-double boundaries include:

- External network services.
- Clocks.
- Filesystem failures.
- External execution processes.
- Controlled data sources.
- Database-independent orchestration.

Do not mock the behavior that the test is intended to establish.

A mocked executable invocation verifies invocation behavior,
not executable correctness.

A mocked exchange response verifies local interpretation,
not current exchange compatibility.

## 11. Scenario-Based Testing

Use scenario-based tests when correctness depends on multiple
related operations.

Example:

~~~text
Initialize order book
Apply valid update
Observe sequence gap
Verify invalid state
Apply authoritative snapshot
Verify recovered state
~~~

Assert meaningful intermediate states, not only the final outcome.

Keep scenarios short enough to identify which transition caused
a failure.

Use specialized lifecycle or replay methodologies when scenarios
require more extensive stateful verification.

## 12. Snapshot & Golden Testing

Use stored expected outputs when they represent stable,
meaningful contracts.

Suitable applications include:

- Canonical serialized records.
- Versioned schemas.
- Stable generated source.
- Explicit numerical regression fixtures.
- Documented publication formats.

Avoid snapshots of incidental debug output, unstable identifiers,
temporary paths, or nondeterministic metadata.

Prefer structured comparisons where practical.

When updating a golden fixture:

- Identify the intended behavioral change.
- Establish why the previous expectation is no longer correct.
- Review the new expected output independently.
- Preserve unaffected guarantees.

Never regenerate snapshots solely to make failing tests pass.

## 13. Regression Testing

When correcting a defect:

1. Identify the violated requirement.
2. Reproduce the defect using the smallest representative input.
3. Add or update a test that detects it.
4. Demonstrate failure against the defective behavior when practical.
5. Correct the implementation.
6. Verify the corrected behavior.
7. Run directly affected regression tests.

Prefer adding a case to an existing suitable test suite over
creating a separate framework or fixture hierarchy.

Preserve the reason for unusual inputs or non-obvious expectations.

## 14. Test Organization

Follow existing project and language conventions.

Organize tests around:

- Component responsibilities.
- Behavioral contracts.
- Distinct integration boundaries.

Avoid creating a separate file for every trivial function.

Avoid excessively large test modules that combine unrelated
responsibilities.

Keep reusable contract tests authoritative in one location.

Execute them across different implementations or configurations
only when doing so establishes additional guarantees.

Do not duplicate a test merely because the same functionality is
reachable through multiple modules.

## 15. Determinism & Isolation

Ordinary tests should be reproducible and independent.

Control applicable:

- Input ordering.
- Timestamps.
- Random seeds.
- Initial state.
- Filesystem paths.
- External responses.
- Concurrent execution.

Do not depend on execution order between tests.

Avoid arbitrary sleeps as synchronization mechanisms.

Use explicit synchronization when testing concurrent behavior.

Use automatically cleaned temporary resources by default.

Retain failed-test diagnostics or successful artifacts only when
they provide useful verification evidence.

## 16. Testing Proportionality

Select tests according to the consequences of incorrect behavior.

| Risk | Appropriate Verification |
|---|---|
| Simple deterministic transformation | Small example-based tests |
| Input validation | Representative valid and invalid cases |
| Shared financial contract | Exact values and boundary conditions |
| Stateful market-data processing | Transition and recovery scenarios |
| Optimized implementation | Behavioral equivalence |
| Persistent publication | Integration and failure verification |
| External protocol | Controlled fixtures and applicable acceptance tests |

Do not require every test category for every change.

Avoid fixed test-count targets or coverage percentages as
substitutes for meaningful verification.

Coverage information may identify untested behavior, but does not
independently establish correctness.

## 17. Test Maintenance

Treat test code as maintained engineering code.

- Use descriptive names identifying behavior and conditions.
- Keep fixtures understandable.
- Remove unnecessary duplication.
- Avoid speculative abstractions.
- Preserve valuable regression cases.
- Update expectations only when the authoritative behavior changes.
- Keep failure messages actionable.

Consolidate redundant tests only after establishing that their
distinct guarantees remain covered.

Do not delete tests solely because they fail after a refactoring.

## 18. Completion

Establish that:

- Changed behavior has appropriate verification.
- Expected results are independently justified.
- Relevant edge cases and regressions are covered.
- Tests remain deterministic and isolated where practical.
- Assertions establish meaningful guarantees.
- Additional infrastructure is justified by actual requirements.

Report actual verification results through the existing
task workflow.

## Core Principle

Write the smallest maintainable test that reliably detects
a violation of the required behavior.

Increase test complexity only when the required guarantee
cannot be established more simply.
