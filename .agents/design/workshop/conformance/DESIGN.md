# Conformance Design

## 1. Purpose

Conformance establishes whether component implementations satisfy their declared SDK contracts.

Correctness is evaluated independently of implementation strategy, numerical representation, memory layout and execution topology.

Only implementations satisfying the required contractual guarantees are eligible for the corresponding Builder compositions.

Performance improvements cannot compensate for correctness violations.

## 2. Responsibility Separation

| Domain | Responsibility |
|---|---|
| SDK | Contract requirements and reusable verification interfaces. |
| Components | Executable implementations and implementation-specific tests. |
| Registry | Implementation discovery, declarations and revision identities. |
| Conformance | Verification execution, correctness evidence and promotion eligibility. |
| Benchmarking | Performance measurement. |
| Builder | Evidence-backed compatibility resolution and composition. |

Conformance verifies declared guarantees rather than defining financial semantics.

## 3. Requirement Traceability

Every independently verifiable contractual requirement must have a stable identifier.

Associate verification cases with:

- Contract identity and revision.
- Requirement identifiers.
- Applicable implementation capabilities.
- Configuration and operating conditions.
- Expected verification outcome.

One verification case may establish evidence for multiple requirements.

One requirement may require multiple complementary verification mechanisms.

Do not treat successful test execution as evidence for unrelated requirements.

## 4. Conformance Dimensions

| Dimension | Verification scope |
|---|---|
| Financial semantics | Correct interpretation and transformation of financial observations. |
| Numerical | Precision, range, rounding, overflow and numerical equivalence. |
| Representation | Required fields, metadata, units and representation compatibility. |
| Interface | Typed inputs, outputs and capability compatibility. |
| Ownership | Lifetimes, borrowing, Send and Sync constraints. |
| Lifecycle | Initialization, readiness, reset, invalidation and recovery. |
| Integrity | Identity, ordering, continuity and coverage guarantees. |
| State | Mutation correctness, atomicity and auxiliary state consistency. |
| Resource | Declared capacity, allocation and resource constraints. |
| Specialization | Elimination of disabled capabilities where guaranteed. |
| Protocol | Native exchange compatibility. |
| Composition | Correct interaction between compatible implementations. |

Apply only dimensions relevant to the declared contracts.

## 5. Verification Mechanisms

| Mechanism | Application |
|---|---|
| Shared contract tests | Verify equivalent implementations against common requirements. |
| Authentic fixtures | Verify native protocol compatibility. |
| Synthetic fixtures | Exercise controlled numerical and semantic cases. |
| Negative tests | Verify malformed input, unsupported operations and failure behavior. |
| Differential testing | Compare contractually equivalent implementations. |
| Property-based testing | Verify invariants across generated input domains. |
| Compile-pass testing | Verify supported concrete compositions. |
| Compile-fail testing | Verify rejection of incompatible types, capabilities and ownership constraints. |
| Compiled-code inspection | Verify declared structural specialization guarantees. |
| Integration testing | Verify actual external protocol behavior. |

Reuse established Rust testing infrastructure.

Use `trybuild` for applicable compile-pass and compile-fail verification.

Negative compilation tests must fail for the intended contractual reason rather than unrelated compilation errors.

Do not build custom testing frameworks where existing tools are sufficient.

## 6. Shared Conformance Suites

Conformance suites belong to contracts rather than individual implementations.

For example, BTreeBook, DenseBook and SortedVecBook must execute the same applicable absolute L2 order book conformance cases.

Support generic test construction and implementation-specific initialization adapters.

Do not require identical internal representations.

Compare observable contractual behavior and resulting financial state.

Allow implementation-specific tests to supplement shared suites.

An implementation satisfying multiple contracts must establish evidence independently for each contract.

## 7. Fixture Architecture

Support:

| Fixture category | Purpose |
|---|---|
| Authentic | Independently captured exchange messages and REST responses. |
| Sequential | Ordered observations and state-dependent scenarios. |
| Synthetic | Controlled semantic and numerical cases. |
| Boundary | Precision, range, capacity and lifecycle limits. |
| Negative | Malformed and unsupported observations. |
| Regression | Previously discovered correctness failures. |

Preserve fixture identity, revision and provenance.

Authentic fixtures must preserve native payload bytes and required message ordering.

Expected results must originate from authoritative specifications, independently verified calculations or suitable reference implementations.

Do not derive expected results exclusively from the implementation under test.

Reuse applicable existing MarketForge fixtures and tests where authorized by component specifications.

Keep ordinary conformance execution deterministic and offline.

Live exchange capture and integration verification must be explicitly invoked.

Authenticated execution verification is restricted to Bybit and OKX Demo/Testnet environments.

## 8. Configuration and Specialization Coverage

Conformance evidence must identify the tested configuration and specialization.

Relevant dimensions include:

- Numerical representation and parameters.
- Enabled metadata and capabilities.
- Integrity and recovery policies.
- Storage implementation and capacity.
- Execution topology.
- Cargo features and platform constraints.
- Borrowed and owned representations.

Do not assume verification of one specialization establishes correctness for every specialization.

Use representative configurations, boundary cases, property-based tests and compiler-established invariants.

Generalize evidence across configurations only where the verification method establishes the applicable guarantee.

Avoid exhaustive Cartesian-product testing without justification.

## 9. Composition Verification

Individual component conformance does not independently establish complete pipeline correctness.

Support verification of composed capabilities and representative pipelines.

Examples:

- Native decoding and normalization.
- Normalization and integrity.
- Depth synchronization and order book mutation.
- Order book mutation and auxiliary indexing.
- Historical replay and live handover.
- Market observations and execution processing.

Verify ordering, ownership, state consistency, representation compatibility and financial equivalence across component boundaries.

Builder owns final composition validation.

### 9.1 Ownership of local verification peers

**Implemented H05.4.** A verification call owns its scheduled
observations through retirement. Cancelling an await does not stop a
blocking worker. Signal cancellation per call, prevent subsequent cases
and controls from starting and drain the active worker through repeated
cancellation. Reap children and close listeners under existing peer
deadlines before propagating cancellation. A queued worker must check
cancellation before starting a peer. Preserve cancellation if cleanup
also reports a failed observation. Never serialize unrelated sessions.
On a driver or tool deadline terminate its owned process group, including
any generated child or compiler, and reap the leader before returning.

Stage observations privately until both scope and current resolution
have been rechecked. Discard the whole pending set on cancellation or
drift. Completed adverse observations remain part of history.

### 9.2 Completing an existing local suite

**Implemented H05.5 and H08.4.** An explicit completion request derives the
whole ordered obligation set from the supported concrete subjects and
the existing fixture selectors. Reject unsupported combinations before
construction. Never infer coverage from a caller-selected subset, a
similar topology or a matching executable alone.

Resolve every exact case in the same session. Run only `NOT_VERIFIED`
cases. Reuse an exact pass, preserve the veto of any failure and report
execution errors separately until an explicit forced retry. Keep lookup
and forced execution available with their current semantics. Return one
result per obligation, identifying reused passes and counts of passed
and required cases. Only a nonempty all-pass set is complete. Recheck
even a fully warm set using §9.1. This is diagnostic coverage of named
fixtures only. It confers no persistent registration or promotion.

Serialize overlapping fills within a session so the second request sees
the first publication. Bind the execution driver and its preparation
inputs before running any case. Recheck them before publication. Include
the effective deadline even when it differs from the plan default.
Pin Python code at module import and reject subsequent source drift.
Hashing only newly read source could attribute a result to code that
the running process never loaded.
Keep the supported case tables immutable. A caller retaining a constructor
argument or inspecting one session must never be able to remove an
obligation from a second session.
The [OKX trade cases](../../../../workshop/conformance/okx_pair_cases.py)
distinguish both mixed-feed orientations from each other and from
homogeneous shared and dedicated plans.

## 10. Verification Results

Distinguish:

| Result | Meaning |
|---|---|
| Passed | Required verification completed successfully. |
| Failed | Contractual requirement violated. |
| Not verified | Required evidence is unavailable or incomplete. |
| Not applicable | Requirement does not apply to the evaluated configuration. |
| Execution error | Verification could not complete reliably. |

Skipped, unavailable and incomplete verification must not establish successful conformance.

Conditional guarantees retain their applicability conditions.

## 11. Evidence Persistence

Reuse existing MarketForge PostgreSQL infrastructure.

Store structured correctness evidence within the `workshop_conformance` schema.

Each verification result must retain applicable:

- Implementation identity and immutable revision.
- Contract and requirement identities.
- Verification case and suite revisions.
- Fixture identities.
- Resolved configuration and specialization.
- Dependency revisions, build features and Rust toolchain.
- Relevant execution environment.
- Verification timestamp.
- Outcome, failure details and verified scope.

Reference registered implementation and contract identities from `workshop_registry`.

Store large fixtures, logs and detailed artifacts externally with reproducible references.

Preserve historical verification results. Do not overwrite previous evidence with subsequent runs.

### 11.1 Recording checked composition attempts

**Implemented H05.6.** Record exact observations through the existing
[B09 results](../../../../forge/shared/database/sql/core/0025_workshop_conformance.sql)
only on explicit request. Preserve §§9.1–9.2. Capture the ordered new
observations accepted by the session after all rechecks. An earlier
failure can determine the reported verdict after a later pass. A warm
error may have no reuse flag. Neither the verdict nor that flag
identifies what actually ran.

Use a versioned composition scope distinct from component requirements.
Bind the precise suite, case, expected result, effective invocation,
ordered subjects and controls, assessment and executable digests,
revision and build provenance, harness, fixture and environment. Use
exact references for large inputs. Keep observation time distinct
from storage time and separate from case applicability. A comparison
of multiple releases is one observation with multiple subjects.
Never represent it as a pass on one component or invent a component
verification binary to satisfy [Registry matching](../../../../workshop/registry/evidence.py).

Keep the archive operation separate from evaluating peers. Append a
checked set atomically and return its result identities in order.
Retain the checked set’s delivery identity while it is pending. If commit
acknowledgment is lost, the same session retries with the original row
identities and validates their contents before retiring the set. A new
observation receives a new identity. An enclosing transaction still owns
its final commit. Preserve each attempted outcome and bounded diagnostic. Lookup,
reused results, missing obligations and discarded pending work supply
no new rows. Report storage errors independently. A failed write cannot
erase session history or turn an observation into a different verdict.
Reading history never seeds a new session, promotes a binding or changes
an assessment. Cross-session reuse needs a separate applicability policy.

Use the batch UUID and zero-based position to derive each new result
UUID. Verify that association on readback. Preserve prior random UUID
receipts under their original checksum and scope rules.

### 11.2 Inspecting historical case applicability

The typed composition history inspectors compare supplied receipts
with the exact obligations derived by the current suite. Report every
matching attempt, its outcome and time, and which supplied receipts fall
outside the current scope. An obligation with no supplied match says
nothing about other records in storage. Inspecting receipts has no
effect on Ledger history or peer scheduling. The approved authority for
exact composition reuse is the live session. Historical inspection uses
the same typed verifier and rechecks obligations after archive I/O.

## 12. Evidence Validity

Reassess affected evidence when changes alter:

- Implementation behavior.
- Contract requirements.
- Numerical or representation semantics.
- Dependencies.
- Verification suites.
- Fixture assumptions.
- Relevant configuration or execution constraints.

Previous evidence remains historical but must not automatically authorize modified implementations.

Track current applicability independently of historical verification outcomes.

## 13. Registration and Promotion

Allow unverified development candidates to participate in conformance.

Promote implementation revisions only for contracts and applicability domains satisfying required verification criteria.

Distinguish partial contract compliance from complete compliance.

Failed or unavailable required evidence excludes the corresponding implementation configuration from verified Builder selections.

Do not reject unrelated verified capabilities merely because another capability lacks evidence.

Registry records promotion eligibility derived from conformance results.

## 14. Production Isolation

Conformance infrastructure must remain independent of production execution.

Do not introduce mandatory:

- Test registries.
- Fixture loaders.
- Verification databases.
- Assertion frameworks.
- Evidence collectors.
- Runtime conformance checks.

Distinguish development-time verification from operational validation required by financial contracts.

## 15. Implementation Strategy

1. Establish stable contract requirement identities.
2. Define reusable conformance interfaces.
3. Implement shared suites for representative component families.
4. Integrate authentic, synthetic and negative fixtures.
5. Establish differential and property-based verification.
6. Implement compile-pass and compile-fail verification.
7. Integrate structured PostgreSQL evidence persistence.
8. Associate evidence with Registry revisions.
9. Expose verified guarantees and applicability conditions to Builder.

Develop verification mechanisms alongside concrete components.

Do not attempt to define an exhaustive universal conformance framework before representative implementations exist.
