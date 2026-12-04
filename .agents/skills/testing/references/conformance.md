# Conformance Testing

## 1. Purpose

Verify that component implementations satisfy their authoritative
behavioral and data contracts.

Maintain shared verification cases for interchangeable implementations
rather than duplicating complete test suites.

Conformance establishes compatibility with a specific contract.
It does not independently establish performance superiority.

## 2. Contract Ownership

Conformance tests belong to the contract whose guarantees they verify.

In the Workshop component hierarchy:

~~~text
Component Type
└── Component Family
    └── Component Definition
        ├── Authoritative Contract
        ├── Shared Conformance Cases
        ├── Implementation A
        ├── Implementation B
        └── Implementation C
~~~

Prefer definition-level conformance suites.

Family-level or type-level suites may verify guarantees explicitly
shared by their respective definitions.

Do not impose identical behavioral requirements on components
merely because they belong to the same broad component type.

Implementations may provide additional guarantees beyond the
authoritative definition.

Verify those guarantees separately.

## 3. Conformance Dimensions

Select dimensions applicable to the component contract.

| Dimension | Verification |
|---|---|
| Input | Accepted types, schemas, values, and constraints |
| Output | Emitted values, schemas, ordering, and semantics |
| Numerical | Precision, units, rounding, overflow, and tolerances |
| State | Initialization, updates, invariants, and reset behavior |
| Temporal | Timestamps, causality, freshness, and ordering |
| Lifecycle | Supported transitions and resource ownership |
| Errors | Rejection, failure classification, and state preservation |
| Configuration | Parameter constraints and supported combinations |
| Compatibility | Declared interface and dependency requirements |
| Resources | Explicit memory, allocation, or capacity guarantees |

Test only guarantees actually established by the contract.

Do not invent universal requirements for every component.

## 4. Authoritative Expectations

Derive expected behavior from:

- Component definitions.
- Data contracts.
- Mathematical specifications.
- Authoritative protocol semantics.
- Explicit lifecycle requirements.
- Approved compatibility requirements.

Do not derive the expected behavior solely from the current
implementation.

An existing implementation may contain defects or undocumented
behavior that should not become an authoritative contract.

When the contract is ambiguous, identify the ambiguity rather
than silently institutionalizing an implementation-specific decision.

## 5. Shared Conformance Cases

Maintain one authoritative collection of behavioral cases.

~~~text
Order-book conformance
├── Initialization
├── Absolute updates
├── Level insertion
├── Level replacement
├── Level removal
├── Best-price queries
├── State reset
└── Invalid input behavior
~~~

Execute the same applicable cases against every implementation
claiming compatibility with the definition.

Do not copy the suite into each implementation directory.

Keep cases independent of implementation-specific storage layouts,
algorithms, helper functions, and internal representations.

## 6. Implementation Independence

Conformance tests should interact with implementations through
their authoritative interfaces.

Prefer:

~~~text
Input event
    |
    v
Component interface
    |
    v
Observable output and state
~~~

Avoid accessing internal structures unless the contract explicitly
exposes them or requires their verification.

Do not require a dense order book to expose a tree representation
merely because another implementation uses a tree.

Do not require an incremental mathematical implementation to
retain the entire input history unless its contract requires it.

## 7. Rust Conformance Pattern

Prefer ordinary generic functions and existing component interfaces.

Illustrative example:

~~~rust
fn verify_absolute_updates<B: OrderBook>(mut book: B) {
    book.apply_bid(100, 5).unwrap();
    assert_eq!(book.bid_quantity(100), Some(5));

    book.apply_bid(100, 8).unwrap();
    assert_eq!(book.bid_quantity(100), Some(8));

    book.apply_bid(100, 0).unwrap();
    assert_eq!(book.bid_quantity(100), None);
}

#[test]
fn tree_book_absolute_updates() {
    verify_absolute_updates(TreeBook::new());
}

#[test]
fn dense_book_absolute_updates() {
    verify_absolute_updates(DenseBook::new());
}

#[test]
fn hybrid_book_absolute_updates() {
    verify_absolute_updates(HybridBook::new());
}
~~~

This illustrates a contract where absolute updates replace quantities
and zero quantity removes a level.

Adapt the example to the actual component SDK and data contracts.

Each implementation executes the same independently defined cases.

Generic testing functions do not require dynamic dispatch,
runtime registration, or changes to production execution topology.

Prefer compile-time specialization where supported by the
existing architecture.

## 8. Python Conformance Pattern

Use parameterization when multiple implementations expose the
same authoritative interface.

Illustrative example:

~~~python
@pytest.mark.parametrize(
    "factory",
    [TreeBook, DenseBook, HybridBook],
    ids=["tree", "dense", "hybrid"],
)
def test_absolute_updates(factory):
    book = factory()

    book.apply_bid(100, 5)
    assert book.bid_quantity(100) == 5

    book.apply_bid(100, 8)
    assert book.bid_quantity(100) == 8

    book.apply_bid(100, 0)
    assert book.bid_quantity(100) is None
~~~

Use existing language conventions and testing facilities.

Do not introduce a dedicated conformance framework when ordinary
parameterization or generic functions are sufficient.

## 9. Test Adapters

A lightweight adapter may be appropriate when necessary to connect
an implementation to the authoritative test interface.

Adapters must not:

- Correct defective implementation outputs.
- Reinterpret unsupported behavior as supported.
- Hide invalid state.
- Normalize differences not permitted by the contract.
- Implement the functionality being tested.
- Introduce behavior absent from the production execution path.

Prefer direct component invocation whenever possible.

An adapter must preserve the behavior under verification.

## 10. Configuration Coverage

Verify relevant implementation configurations.

Select cases according to:

- Supported parameter ranges.
- Boundary values.
- Algorithmically distinct configurations.
- Documented compatibility guarantees.
- Resource limits.
- Previously observed defects.

For an order-book implementation, applicable configurations may
include:

- Minimum and maximum supported capacity.
- Different tick-size configurations.
- Empty and initialized states.
- Sparse and densely populated price regions.

Do not execute the complete Cartesian product of parameters
without identifying the additional guarantees it establishes.

Use representative combinations and meaningful boundaries.

## 11. Optional Capabilities

Distinguish mandatory contract requirements from optional
implementation capabilities.

~~~text
Order-book definition
├── Required
│   ├── Absolute updates
│   ├── Best-price queries
│   └── Reset
└── Optional
    ├── Top-N depth queries
    └── Additional order-count information
~~~

All compatible implementations must satisfy mandatory requirements.

Apply optional capability cases to implementations declaring
the corresponding capability.

An unsupported optional capability is not automatically a failure.

A declared capability that does not satisfy its contract is a failure.

Do not silently skip mandatory requirements.

## 12. Stateful Conformance

For stateful components, verify meaningful transitions rather
than isolated operations alone.

Illustrative scenario:

~~~text
Initial state
    |
Initialize from snapshot
    |
Verify initialized state
    |
Apply update
    |
Verify updated state
    |
Remove level
    |
Verify remaining state
    |
Reset
    |
Verify reset state
~~~

Assert applicable invariants after relevant transitions.

Use independent component instances for unrelated cases.

Verify state preservation or invalidation after rejected operations
according to the authoritative contract.

## 13. Numerical Conformance

Compare numerical results according to the numerical contract.

Use exact comparisons for values requiring exact representation.

Use explicitly justified tolerances for approximate floating-point
calculations.

Conformance may include:

- Units and dimensions.
- Decimal precision.
- Sign conventions.
- Rounding behavior.
- Overflow handling.
- Missing and invalid values.
- Numerical boundary conditions.

Do not introduce tolerances merely to accommodate a defective
implementation.

If implementations intentionally provide different numerical guarantees,
represent those differences explicitly in their contracts.

## 14. Error Conformance

Verify applicable rejection and failure behavior.

Examples:

- Unsupported input schema.
- Invalid configuration.
- Numerical overflow.
- Invalid lifecycle transition.
- Capacity exhaustion.
- Missing required state.
- Violated ordering guarantees.

Verify the relevant error category and resulting component state.

An implementation that rejects invalid input but corrupts its
internal state may still violate the contract.

Do not require identical human-readable error messages unless
message content is part of the authoritative interface.

## 15. Implementation-Specific Testing

Shared conformance does not replace implementation-specific tests.

| Implementation | Additional Verification |
|---|---|
| Tree-based order book | Tree-specific boundary behavior |
| Dense order book | Index calculation and capacity boundaries |
| Hybrid order book | Migration between storage regions |
| Incremental variance | Numerical stability and accumulated error |
| Specialized parser | Byte boundaries and malformed input |
| Parallel processor | Partitioning and synchronization |

Keep these tests close to the implementation.

Do not add implementation-specific requirements to the shared suite
unless they represent genuine shared contract requirements.

## 16. Contract Evolution

When a component definition changes:

1. Identify the changed contractual guarantees.
2. Update the authoritative conformance cases.
3. Identify affected implementations.
4. Verify each affected implementation.
5. Report compatibility failures.
6. Apply the established versioning and compatibility policy.

Do not weaken the shared contract merely to accommodate one
implementation.

Preserve compatibility with older contract versions where explicitly
required.

A new implementation must satisfy its declared contract version
rather than an arbitrarily selected set of current tests.

## 17. Workshop Integration

Use the existing Workshop component model and registration mechanisms.

Where supported, associate applicable conformance suites with
component definitions and implementation identities.

Verification should establish the relationship between:

- Component definition identity.
- Contract version.
- Implementation identity and version.
- Tested configuration.
- Applicable conformance cases.
- Implementation revision.

Do not introduce runtime test registration, a separate conformance
database, or a universal testing SDK without demonstrated need.

Begin with native language tests and ordinary reusable functions.

Introduce automated discovery or registration integration only when
actual component workflows justify it.

## 18. Verification Selection

During ordinary implementation:

- Execute relevant conformance cases for the changed implementation.
- Execute implementation-specific regression tests.
- Expand verification when shared contracts or shared machinery change.

When introducing a new implementation, execute its complete
applicable conformance suite.

When changing an authoritative contract, verify all affected
implementations and supported compatibility configurations.

Do not repeatedly execute unaffected implementations merely because
their tests share a directory.

## 19. Reporting

Report conformance results by implementation and contract.

Example:

| Implementation | Contract | Configuration | Result |
|---|---|---|---|
| TreeBook | OrderBook v1 | Default | PASS |
| DenseBook | OrderBook v1 | Bounded | PASS |
| HybridBook | OrderBook v1 | Default | FAIL |

Distinguish:

- Passed requirements.
- Failed requirements.
- Unsupported optional capabilities.
- Unverified configurations.
- Missing prerequisites.

A conformance claim applies only to the tested contract version,
implementation revision, and applicable verification scope.

Reuse existing task reports rather than introducing a separate
reporting system.

## Core Principle

Define behavioral guarantees once and verify every compatible
implementation against them.

Keep shared contracts authoritative, implementation-specific tests
independent, and testing infrastructure proportional to actual need.
