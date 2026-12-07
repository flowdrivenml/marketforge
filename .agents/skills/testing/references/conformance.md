# Conformance Testing

## 1. Purpose

Verify implementation compliance with authoritative contracts through reusable, implementation-independent verification suites.

Conformance establishes evidence of contractual correctness, not performance superiority or complete pipeline compatibility.

Follow mandatory repository standards and the current Workshop component architecture.

## 2. Contract Ownership

Conformance requirements belong to contracts, not implementations.

- Maintain shared verification suites for each contract.
- Reuse verification cases across related contracts only where guarantees are explicitly shared.
- Verify implementation-specific guarantees separately.
- Do not impose requirements based solely on component category membership.
- Verify every contract independently when an implementation supports multiple contracts.

Derive expected behaviour from authoritative contracts, data definitions, mathematical specifications, protocol semantics, lifecycle requirements and approved compatibility constraints.

Existing implementations may contain defects. Do not treat their behaviour as authoritative without independent justification.

Identify contract ambiguities rather than silently establishing implementation-specific requirements.

## 3. Conformance Dimensions

| Dimension | Verification |
|---|---|
| Input | Accepted types, representations, schemas, values and constraints. |
| Output | Emitted values, representations, ordering and semantics. |
| Numerical | Precision, units, signs, rounding, overflow and tolerances. |
| State | Initialization, updates, invariants, consistency and reset. |
| Temporal | Timestamps, causality, freshness and ordering. |
| Execution | Triggering, concurrency, blocking and synchronization guarantees. |
| Lifecycle | Readiness, transitions, recovery and resource ownership. |
| Failure | Rejection, error classification and post-failure state. |
| Configuration | Parameter constraints and supported combinations. |
| Compatibility | Interface, representation and dependency requirements. |
| Resources | Declared allocation, memory and capacity guarantees. |

Verify only applicable contractual requirements and additional declared guarantees.

## 4. Requirement Traceability

Contract requirements must have stable, machine-readable identifiers within their contract identity and version.

Each verification case must be traceable to the requirements it evaluates.

Support many-to-many relationships:

- One requirement may require multiple verification cases.
- One verification case may establish evidence for multiple requirements.
- Multiple implementations may satisfy the same requirement through different mechanisms.

Requirement identifiers must remain independent of test names, source locations and implementation identities.

Changes to requirement semantics must follow contract versioning and compatibility policies.

Test success must not automatically imply satisfaction of every associated requirement. Evaluate the completeness and scope of supporting evidence.

## 5. Reusable Conformance Suites

Maintain one authoritative collection of applicable verification cases per contract.

Execute shared cases against every implementation claiming the corresponding contract.

- Prefer direct invocation through authoritative component interfaces.
- Keep shared cases independent of internal algorithms, storage layouts and representations.
- Inspect internal state only when required by the contract or necessary to verify an explicit guarantee.
- Do not duplicate complete suites across implementation directories.
- Keep implementation-specific regression tests close to their implementations.

### Rust

Prefer ordinary generic functions and existing component interfaces.

Illustrative pattern:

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
fn tree_book_conformance() {
    verify_absolute_updates(TreeBook::new());
}

#[test]
fn dense_book_conformance() {
    verify_absolute_updates(DenseBook::new());
}
~~~

This illustrates absolute update semantics: replacement of existing quantities and removal at zero quantity. Adapt to authoritative contracts and actual SDK interfaces.

Generic verification must not require dynamic dispatch, runtime registration or production topology changes.

### Python

Use native test parameterization, such as `pytest.mark.parametrize`, to execute common cases against interchangeable implementations.

Do not introduce a dedicated conformance framework when native tests, generic functions or parameterization are sufficient.

## 6. Test Adapters

Use lightweight adapters only when necessary to connect implementations to authoritative verification interfaces.

Adapters must not:

- Correct defective outputs or implement functionality being verified.
- Conceal invalid state or unsupported behaviour.
- Normalize differences outside contractual allowances.
- Introduce behaviour absent from production execution.

Adapters must preserve the behaviour under verification.

## 7. Configuration and Capability Coverage

Select configurations according to:

- Supported parameter ranges and boundary values.
- Algorithmically distinct configurations.
- Documented compatibility guarantees.
- Resource limits and previously observed defects.
- Relevant representations, initialization states and operating conditions.

Use representative combinations rather than exhaustive Cartesian products unless additional guarantees justify them.

Distinguish mandatory requirements from optional capabilities.

- All mandatory requirements must be satisfied.
- Verify optional capabilities when declared.
- Unsupported optional capabilities are not failures.
- Declared but nonconforming capabilities are failures.
- Never silently skip mandatory requirements.

## 8. Stateful, Numerical and Failure Conformance

### Stateful

Verify meaningful transition sequences rather than isolated operations alone.

Assert applicable invariants after initialization, updates, reset, invalidation and recovery.

Use independent instances for unrelated cases. Verify state preservation or invalidation after unsuccessful operations.

### Numerical

Use exact comparisons for exact numerical contracts.

Approximate comparisons require explicitly justified tolerances. Never introduce tolerances merely to accommodate defective implementations.

Verify applicable units, dimensions, signs, precision, rounding, overflow, numerical boundaries and missing or invalid values.

Different numerical guarantees must be represented explicitly in the corresponding contracts.

### Failure

Verify applicable rejection and failure conditions, including invalid inputs, configuration, lifecycle transitions, ordering, capacity exhaustion, missing state and numerical overflow.

Verify both error classification and resulting state guarantees.

Do not require identical diagnostic messages unless their contents are contractual.

## 9. Implementation-Specific Verification

Shared conformance does not replace implementation-specific testing.

| Implementation | Additional verification |
|---|---|
| Tree-based order book | Tree-specific boundaries. |
| Dense order book | Index calculation and capacity limits. |
| Hybrid order book | Migration between storage regions. |
| Incremental computation | Numerical stability and accumulated error. |
| Specialized parser | Byte boundaries and malformed input. |
| Parallel processor | Partitioning and synchronization. |

Promote implementation-specific requirements into shared contracts only when they represent genuinely shared guarantees.

## 10. Verification Methods

Select verification mechanisms according to contractual guarantees:

- Compile-time verification.
- Example-based and regression testing.
- Property-based and differential testing.
- Mathematical verification.
- Historical or synthetic replay.
- Lifecycle and failure injection.
- Concurrency and resource-boundary testing.
- Resource and performance measurements where required.

Use applicable testing references when explicitly authorized.

Distinguish properties established statically, behaviour observed through testing, implementation declarations and empirical measurements.

Do not interpret finite test coverage or observed performance as proof of unrestricted guarantees.

## 11. Requirement-Level Evidence

Conformance results must be structured, machine-readable and queryable.

Each requirement-level result must distinguish:

| Status | Meaning |
|---|---|
| PASS | Applicable verification criteria satisfied within the recorded scope. |
| FAIL | A contractual violation was established. |
| UNSUPPORTED | An optional capability is not provided. |
| NOT_APPLICABLE | Requirement does not apply under the resolved conditions. |
| NOT_VERIFIED | Insufficient or missing verification evidence. |
| BLOCKED | Verification could not complete because of unavailable prerequisites or execution failures. |

Missing, skipped, blocked or incomplete verification must not be interpreted as successful conformance.

Unsupported mandatory requirements constitute nonconformance.

Applicability and verification status must remain distinguishable from implementation capability declarations.

## 12. Evidence Provenance

Preserve sufficient information to establish the exact scope of every conformance claim:

- Contract identity and version.
- Requirement identifiers.
- Implementation identity, version and source revision.
- Tested configuration and representation.
- Verification case, suite and fixture identities or revisions.
- Verification methodology.
- Build configuration and execution environment where relevant.
- Results, supporting evidence and limitations.

Human-readable compliance matrices should be derived from authoritative evidence rather than maintained as independent sources of truth.

Example:

| Requirement | TreeBook | DenseBook | HybridBook |
|---|---|---|---|
| L2.ABSOLUTE_UPDATE | PASS | PASS | FAIL |
| L2.BEST_PRICE | PASS | PASS | PASS |
| L2.TOP_N | PASS | UNSUPPORTED | PASS |
| L2.ALLOCATION_FREE | NOT_VERIFIED | PASS | NOT_VERIFIED |

Results are illustrative and apply only to their associated verification scope.

## 13. Contract Evolution and Evidence Invalidation

When contractual requirements change:

1. Identify affected requirements and compatibility implications.
2. Update authoritative verification cases.
3. Identify affected implementations and configurations.
4. Repeat affected verification.
5. Report compatibility failures.
6. Apply established versioning and compatibility policies.

Do not weaken contracts to accommodate defective implementations.

Preserve older contract compatibility where explicitly required.

Changes to implementation revisions, dependencies, configuration, verification cases or relevant environmental assumptions require reassessment of affected evidence.

Do not automatically transfer verification claims between revisions or configurations without establishing continued validity.

## 14. Verification Scope and Acceptance

During ordinary implementation, execute affected conformance cases and implementation-specific regression tests.

- New implementation: execute its complete applicable conformance suite.
- Contract changes: verify all affected implementations and supported compatibility configurations.
- Shared infrastructure changes: verify affected consumers.
- Unaffected implementations: avoid redundant verification without a concrete reason.

Promotion requires satisfaction of all applicable mandatory conformance requirements under the claimed support scope.

Additional declared guarantees require corresponding evidence.

Performance superiority cannot compensate for contractual violations.

## 15. Workshop Integration

Associate verification evidence with contract requirements and registered implementation identities where supported.

Conformance evidence must be suitable for subsequent compatibility resolution, implementation selection and composition validation.

Component-level conformance does not independently establish pairwise compatibility or global pipeline correctness.

Begin with native tests, reusable functions and established task evidence mechanisms.

Do not prematurely introduce runtime test registration, dedicated databases, universal testing SDKs or automated discovery infrastructure.

Concrete evidence schemas, persistence, registration integration and Builder compatibility mechanisms remain subject to separate architectural decisions.

## 16. Reporting

Report results by contract, implementation, configuration and requirement.

Identify:

- Passed and failed requirements.
- Unsupported optional capabilities.
- Inapplicable and unverified requirements.
- Missing prerequisites and blocked verification.
- Verification scope and significant limitations.

Reuse existing task reports and evidence mechanisms. Do not introduce redundant reporting infrastructure.

## Core Principle

Define guarantees once, verify every compatible implementation against them, and preserve requirement-level evidence with reproducible provenance.

Contracts establish requirements; conformance establishes evidence; Builder determines composition compatibility.
