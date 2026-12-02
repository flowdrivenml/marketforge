# Testing and Verification Standard

## 1. Purpose

This standard defines mandatory testing and verification requirements
for MarketForge development.

Every implementation must be verified before it is considered complete.

The objectives are:

- Prevent regressions.
- Verify implementation correctness.
- Preserve existing contracts and invariants.
- Detect compatibility problems.
- Ensure reliable historical and live processing.
- Maintain deterministic and reproducible tests.
- Prevent unverified changes from reaching `main`.
- Keep testing proportional to the affected functionality.

Testing is part of implementation, not a separate development task.

Agents must not defer required verification to a future task.

---

## 2. General Principles

All implementation changes require a testing impact assessment.

Agents must:

1. Understand the affected behavior.
2. Identify existing tests covering that behavior.
3. Determine whether additional tests are necessary.
4. Implement or update relevant tests.
5. Execute appropriate verification.
6. Investigate failures.
7. Verify that existing behavior remains correct.
8. Report verification results accurately.

A successful compilation does not establish behavioral correctness.

A successful unit test does not necessarily establish integration
correctness.

A successful integration test does not necessarily establish
production readiness.

Verification must match the guarantees being claimed.

---

## 3. Testing Architecture

MarketForge contains several implementation layers.

### Python — Forge

Primary location:

`forge/`

Testing locations:

- `forge/tests/unit/`
- `forge/tests/integration/`

Primary tools:

- pytest
- Ruff
- Pyright

Python tests cover:

- Configuration.
- CLI functionality.
- TUI behavior.
- Historical orchestration.
- Acquisition.
- Catalogue and registry operations.
- Dataset discovery and inspection.
- Validation and error handling.
- Integration with Rust executables.

### Rust — Engine

Primary location:

`engine/`

Testing locations include:

- `engine/tests/shared/`
- `engine/tests/historical/`
- `engine/tests/live/`

Primary tools:

- Cargo test.
- Cargo check.
- Cargo fmt.
- Clippy.

Rust tests cover:

- Data processing.
- Canonical representations.
- Historical execution.
- Live acquisition.
- Streaming protocols.
- State transitions.
- Resource management.
- Concurrency.
- Publication and persistence.
- Component contracts.

### Documentation

Primary location:

`docs/`

Documentation verification follows:

`.agents/standards/documentation-publishing.md`

Documentation must be validated alongside relevant implementation
changes.

---

## 4. Testing Strategy

Choose verification according to the affected behavior.

### 4.1 Unit Tests

Unit tests verify individual components and algorithms.

Use unit tests for:

- Pure functions.
- Data transformations.
- Mathematical calculations.
- Configuration validation.
- State transitions.
- Boundary conditions.
- Error handling.
- Individual processing components.

Unit tests should be:

- Deterministic.
- Fast.
- Isolated.
- Reproducible.
- Independent of production services.

Prefer explicit expected values over assertions that merely confirm
execution succeeded.

### 4.2 Integration Tests

Integration tests verify interactions between components.

Use integration tests for:

- Python and Rust integration.
- Database interactions.
- Configuration compilation.
- Pipeline orchestration.
- Component lifecycle management.
- Data publication.
- File and schema compatibility.
- Streaming transport.
- API and protocol boundaries.

Integration tests must verify observable behavior at the relevant
component boundary.

Do not assume that mocked behavior proves real integration.

### 4.3 End-to-End Tests

End-to-end tests verify complete supported workflows.

Examples include:

- Acquisition through normalization and merge.
- Prepared jobs executed by the real Engine.
- Publication verification and registration.
- Live stream initialization and delivery.
- CLI or TUI operations through their actual execution boundaries.

Use end-to-end testing when changes affect multiple components
whose interactions cannot be adequately verified independently.

Prefer synthetic and isolated inputs.

Do not repeatedly execute large historical workloads when smaller
tests establish the same required behavior.

### 4.4 Regression Tests

When fixing a bug:

1. Reproduce the incorrect behavior.
2. Add or update a test that detects it.
3. Verify that the test fails against the defective behavior when practical.
4. Apply the correction.
5. Verify the corrected behavior.
6. Run related regression tests.

A bug fix should not merely suppress an error.

The test must establish that the underlying behavior is correct.

### 4.5 Performance Tests

Performance-sensitive changes require appropriate performance
verification.

Examples include:

- Market-data decoding.
- Order-book processing.
- Event routing.
- Memory allocation.
- Streaming queues.
- Concurrency.
- Batch processing.
- Serialization.
- File I/O.
- Network acquisition.

Performance verification must distinguish correctness from
performance measurements.

A fast implementation that violates data contracts is invalid.

---

## 5. Test Selection

Testing should be comprehensive enough to establish the required
behavior without performing unnecessary work.

### Selection Procedure

For every implementation task:

1. Identify affected components.
2. Identify their existing tests.
3. Select the smallest tests covering the changed behavior.
4. Add tests for uncovered behavior.
5. Execute focused tests.
6. Expand verification to affected integration boundaries.
7. Run broader regression suites when the change justifies them.

Do not automatically run every available test for every small change.

Do not rely exclusively on a narrowly selected test when the change
affects shared functionality.

### Shared Components

Changes to shared interfaces or data structures may affect
multiple subsystems.

Examples:

- Canonical market-data structures.
- Event ordering.
- Timestamp semantics.
- Instrument identity.
- Stream identifiers.
- Configuration contracts.
- Publication formats.
- Shared processing components.

When shared contracts change, verify all affected consumers.

---

## 6. Python Verification

Python implementation changes must follow the existing Forge
development configuration.

### Environment

Use the repository's existing uv environment and locked dependencies.

Do not introduce a separate testing environment unnecessarily.

### 6.1 Formatting

For affected Python code:

```bash
uv run --project forge --locked --group dev ruff format --check forge/
```

Run the check against affected paths when appropriate.

Formatting must follow the project's Ruff configuration.

### 6.2 Linting

Run Ruff against affected Python code:

```bash
uv run --project forge --locked --group dev ruff check forge/
```

Resolve relevant linting errors.

Do not disable lint rules merely to bypass errors.

### 6.3 Type Checking

Use the project's strict Pyright configuration:

```bash
uv run --project forge --locked --group dev \
  pyright -p forge/pyproject.toml
```

For focused verification, select the affected paths when supported.

Type-checking errors introduced by the task must be resolved.

Do not introduce unnecessary type suppressions.

### 6.4 Unit Tests

Use pytest with the existing configuration.

Example:

```bash
uv run --project forge --locked --group dev --group lab \
  pytest -c forge/pyproject.toml forge/tests/unit/
```

For focused tests:

```bash
uv run --project forge --locked --group dev \
  pytest -c forge/pyproject.toml \
  forge/tests/unit/historical/archives/test_source_regressions.py
```

Use appropriate dependency groups for the selected tests.

The `lab` group is required for tests depending on packages such
as PyArrow or Polars.

### 6.5 Test Assertions

Python tests should verify:

- Expected outputs.
- Relevant data types.
- Error behavior.
- Validation constraints.
- Boundary conditions.
- State changes where applicable.

Avoid tests that merely assert that a function returns without
raising an exception.

Mock dependencies only when isolation is intentional.

Do not substitute mocks for real integration testing when
the integration boundary itself is under test.

---

## 7. Rust Verification

Rust changes must be verified using the project's Cargo configuration.

### 7.1 Formatting

Run:

```bash
cargo fmt --manifest-path engine/Cargo.toml --all -- --check
```

Formatting must pass before integration.

### 7.2 Compilation

Compile the relevant feature configuration.

For historical processing:

```bash
cargo check --locked \
  --manifest-path engine/Cargo.toml \
  --features historical
```

For Live:

```bash
cargo check --locked \
  --manifest-path engine/Cargo.toml \
  --features live
```

For changes affecting optional functionality, enable the relevant
feature combination.

Do not assume that successful compilation under one feature
configuration establishes correctness under every configuration.

### 7.3 Clippy

Run Clippy for the affected feature configuration.

Example:

```bash
cargo clippy --locked \
  --manifest-path engine/Cargo.toml \
  --features historical \
  --all-targets \
  -- -D warnings
```

Use the relevant feature set for the task.

Resolve introduced warnings and errors.

Do not add suppressions without a technical justification.

### 7.4 Rust Tests

Use Cargo test with the appropriate feature gates.

Example:

```bash
cargo test --locked \
  --manifest-path engine/Cargo.toml \
  --features historical \
  --test historical_normalize
```

For Live:

```bash
cargo test --locked \
  --manifest-path engine/Cargo.toml \
  --features live \
  --test live_websocket
```

Inspect the selected suite before execution to identify external
dependencies, ignored tests, or network requirements.

### 7.5 Test Selection Verification

Cargo test filters can select zero tests while returning success.

Agents must verify:

- The intended tests were selected.
- Tests actually executed.
- Expected test counts are reasonable.
- Failures and skips were inspected.

A successful command that executed zero relevant tests does not
satisfy verification requirements.

---

## 8. Historical Processing Tests

Historical processing requires exact data correctness.

Relevant subsystems include:

- Acquisition.
- Normalization.
- Merge.
- Conversion.
- Publication.
- Dataset discovery.
- Dataset inspection.

### 8.1 Canonical Data

Verify relevant:

- Field types.
- Timestamp units.
- Timestamp precision.
- Decimal precision.
- Instrument identity.
- Event ordering.
- Stream identity.
- Source provenance.
- Publication membership.

Do not use approximate comparisons where exact equality is required
by the data contract.

### 8.2 Order-Book Processing

When changing order-book processing, verify:

- Snapshot initialization.
- Absolute and relative updates.
- Level insertion.
- Level modification.
- Level removal.
- Sequence handling.
- State reconstruction.
- Boundary conditions.
- Missing or invalid updates.

Tests must establish the expected book state.

Checking only event counts is insufficient.

### 8.3 Normalization

Normalization tests should verify:

- Source interpretation.
- Profile compatibility.
- Canonical field mapping.
- Timestamp conversion.
- Numerical precision.
- Instrument metadata.
- Event ordering.
- Invalid input handling.
- Deterministic output.

### 8.4 Merge

Merge tests should verify:

- Stream compatibility.
- Event ordering.
- Timeline construction.
- Duplicate or conflicting events.
- Boundary semantics.
- Input membership.
- Output integrity.
- Publication contracts.

### 8.5 Conversion

Conversion tests should verify:

- Route selection.
- Identity conversion.
- Reference selection.
- Numerical accuracy.
- Staleness constraints.
- Missing reference behavior.
- Causal correctness.
- Publication integrity.

Avoid tests that confirm only successful job preparation when
the change affects actual conversion execution.

### 8.6 Recorded Workloads

Large historical regression workloads must be executed deliberately.

Use the maintained testing procedures under:

`scripts/engine/testing/`

The existing recorded test infrastructure may require:

- Specific recorded archives.
- Existing publications.
- Local storage.
- Feature-gated tests.
- Explicit opt-in.

Do not automatically execute expensive recorded workloads for
unrelated changes.

When recorded data is unavailable, report the limitation and
execute appropriate portable tests.

---

## 9. Live Processing Tests

Live infrastructure requires additional attention to concurrency,
state management, lifecycle behavior, and network uncertainty.

### 9.1 Exchange Connectors

Connector tests should verify relevant:

- Native subscription formats.
- Instrument and market resolution.
- Authentication requirements where applicable.
- Message decoding.
- Heartbeats.
- Subscription acknowledgments.
- Unsubscription.
- Reconnection.
- Error handling.
- Rate-limit accounting.
- Connection lifecycle.

### 9.2 Streaming

Streaming tests should verify:

- Stream registration.
- Subscription management.
- Message delivery.
- Ordering guarantees.
- Backpressure.
- Queue capacity.
- Buffer ownership.
- Resource cleanup.
- Consumer disconnection.
- Shutdown behavior.

### 9.3 Lifecycle

Lifecycle changes should verify:

- Startup.
- Initialization.
- State transitions.
- Cancellation.
- Retry.
- Reconnection.
- Restoration.
- Resource release.
- Graceful shutdown.
- Failed startup recovery.

Tests must check observable final state, not just that operations
were accepted.

### 9.4 Concurrency

Concurrency-sensitive changes require tests for relevant:

- Race conditions.
- Resource contention.
- Duplicate operations.
- Concurrent subscriptions.
- Cancellation during transitions.
- Stale generations.
- State reconciliation.
- Resource ownership.
- Shutdown ordering.

Prefer deterministic coordination using barriers, controlled
schedulers, or explicit synchronization.

Do not rely on arbitrary sleeps to establish correctness.

### 9.5 Real Exchange Testing

Real exchange tests are separate from offline correctness tests.

Live provider tests may depend on:

- Internet connectivity.
- Exchange availability.
- Rate limits.
- Instrument availability.
- External timing.
- Network conditions.

Run external network acceptance tests only when explicitly
authorized or when the established task workflow clearly requires
them and safe prerequisites are satisfied.

Never require live exchange access merely to verify pure parsing
or state-management logic.

Do not use private trading credentials for public market-data tests.

Real exchange testing does not replace deterministic offline tests.

---

## 10. Database Testing

Database tests must use the dedicated testing environment.

### Required Isolation

Never execute destructive tests against the production registry.

Use the existing testing database configuration.

The project uses:

- `marketforge_test`
- `TEST_DATABASE_KEY`
- `.secrets/postgres.env`

Inspect the existing fixture and database protections before
executing integration tests.

### Requirements

Database tests should verify:

- Schema constraints.
- Migration behavior.
- Transaction boundaries.
- Referential integrity.
- Registry consistency.
- Idempotence.
- Failure handling.
- Cleanup.

Use isolated schemas and temporary resources when supported.

Preserve unrelated persistent data.

### Missing Prerequisites

If the testing database is unavailable:

1. Do not substitute the production database.
2. Run available database-independent tests.
3. Report the skipped integration verification.
4. Explain which behavior remains unverified.

---

## 11. Test Data and Fixtures

Tests must use appropriate, controlled inputs.

### Preferred Fixtures

Prefer:

- Small synthetic datasets.
- Deterministic message sequences.
- Maintained recorded fixtures.
- Temporary files.
- Isolated databases.
- Mock HTTP responses.
- Controlled in-memory services.

Use actual recorded data when it is necessary to establish
behavior that synthetic fixtures cannot adequately represent.

### Fixture Requirements

Fixtures must:

- Have a clear purpose.
- Contain valid representative data.
- Include relevant edge cases.
- Preserve required metadata.
- Avoid credentials and sensitive information.
- Be reproducible.

Do not alter fixtures solely to make failing tests pass.

When expected results change, verify the new expectations
against the actual contract.

### Generated Test Data

Do not commit large generated market-data files or temporary
test outputs.

Preserve existing repository exceptions for source-controlled
fixtures and maintained regression evidence.

---

## 12. Determinism and Reproducibility

Tests should produce consistent results across repeated executions.

### Requirements

Avoid uncontrolled dependencies on:

- Current wall-clock time.
- Random ordering.
- External services.
- Network latency.
- Scheduling assumptions.
- Local environment configuration.
- Uninitialized state.

Where necessary:

- Use explicit timestamps.
- Seed random generators.
- Control input ordering.
- Use deterministic fixtures.
- Synchronize concurrent operations.
- Define expected outcomes precisely.

### Time-Dependent Tests

Prefer virtual clocks or controlled time sources where supported.

Do not use large arbitrary sleeps to hide synchronization problems.

Use bounded deadlines when testing actual asynchronous behavior.

### Flaky Tests

Do not treat flaky tests as acceptable merely because a rerun passes.

Investigate the cause.

Identify whether the issue involves:

- Timing.
- Shared state.
- Resource contention.
- Test isolation.
- External dependencies.
- Incorrect assumptions.

Do not increase timeouts indiscriminately.

---

## 13. Performance Verification

Performance matters for MarketForge's historical and live processing.

However, performance testing must remain separate from
functional correctness.

### 13.1 Benchmarking

Use existing benchmark infrastructure when available.

Record relevant:

- Dataset size.
- Event count.
- Hardware.
- Build configuration.
- Processing mode.
- Throughput.
- Latency.
- Memory consumption.

Do not compare measurements from incompatible environments
without explaining the differences.

### 13.2 Performance Regressions

When optimizing an implementation:

1. Establish a baseline when practical.
2. Identify the measured bottleneck.
3. Implement the change.
4. Verify functional correctness.
5. Repeat the measurement under comparable conditions.
6. Report the observed difference.

Do not claim performance improvements without measurements.

### 13.3 Resource Safety

Tests affecting resource management should verify:

- Memory limits.
- Queue capacities.
- Backpressure.
- Buffer release.
- Cancellation cleanup.
- Resource ownership.
- Shutdown behavior.

Performance optimizations must not violate correctness
or resource safety.

---

## 14. Test Failures

Every test failure must be investigated.

### Failure Procedure

1. Identify the failing test.
2. Read the actual failure.
3. Reproduce the problem when possible.
4. Determine whether it is caused by the implementation,
   test assumptions, fixtures, or environment.
5. Correct the underlying issue.
6. Rerun the affected test.
7. Run related regression tests.

Do not:

- Delete failing tests without justification.
- Remove meaningful assertions.
- Weaken expected results.
- Introduce broad exception handling to hide failures.
- Disable tests merely to obtain a passing suite.

### Existing Failures

If tests fail for reasons unrelated to the current task:

- Identify the failure.
- Determine whether it existed before the change.
- Preserve relevant evidence.
- Avoid introducing additional failures.
- Report the limitation.

Do not claim that all tests pass when known failures remain.

### Skipped Tests

Skipped tests must be reported when they affect verification claims.

Distinguish between:

- Tests not selected.
- Intentionally ignored tests.
- Missing prerequisites.
- Unsupported environments.
- Actual test failures.

A skipped test is not a successful behavioral verification.

---

## 15. Verification Before Git Integration

Before committing and pushing implementation changes:

1. Run relevant unit tests.
2. Run affected integration tests where applicable.
3. Run formatting checks.
4. Run relevant linting and type checks.
5. Verify important cross-component contracts.
6. Validate required documentation.
7. Review test results.
8. Review the final changes.

Follow:

`.agents/standards/git.md`

Do not push implementations with known unresolved regressions
to `main` merely to satisfy the automatic push requirement.

If verification cannot be completed, report the blocker.

Do not silently treat incomplete verification as success.

---

## 16. Test Documentation

Tests should be understandable and maintainable.

### Naming

Use descriptive test names.

Test names should identify the behavior or invariant being verified.

Avoid vague names such as:

- `test_basic`
- `test_stuff`
- `test_works`

### Assertions

Assertions must establish meaningful expected behavior.

Prefer exact, independently derived expectations where possible.

### Comments

Use comments when they explain:

- Non-obvious invariants.
- Important edge cases.
- Historical regressions.
- Numerical assumptions.
- Concurrency expectations.

Avoid comments that merely repeat the code.

### Documentation Synchronization

When tests establish new guarantees or reveal changed behavior,
review the corresponding public and developer documentation.

Follow:

`.agents/standards/documentation.md`

---

## 17. Verification Reporting

Every completed implementation task must include a concise
verification summary.

Report:

### Tests

- Relevant test suites executed.
- Number of tests passed, failed, and skipped when available.
- Important regression scenarios covered.
- Any tests that could not be executed.

### Static Verification

- Formatting results.
- Linting results.
- Type-checking results.
- Compilation results.

### Integration

- Integration boundaries verified.
- Database or external service dependencies.
- Any unverified runtime behavior.

### Performance

When applicable:

- Benchmarks executed.
- Measurement conditions.
- Observed results.
- Remaining limitations.

### Documentation

- Documentation validation results.
- Relevant examples verified.

Never claim that tests passed without executing them.

Do not describe mocked integration as verified real-world execution.

---

## 18. Completion Checklist

### Test Coverage

- [ ] Affected behavior was identified.
- [ ] Existing relevant tests were reviewed.
- [ ] New or modified behavior has appropriate tests.
- [ ] Important edge cases are covered.
- [ ] Relevant regressions are covered.

### Correctness

- [ ] Expected outputs are verified.
- [ ] Important state transitions are verified.
- [ ] Error behavior is verified.
- [ ] Shared contracts remain consistent.
- [ ] Tests execute deterministically where practical.

### Static Verification

- [ ] Applicable formatting checks pass.
- [ ] Applicable linting checks pass.
- [ ] Applicable type checks pass.
- [ ] Relevant compilation checks pass.

### Integration

- [ ] Affected component boundaries are tested.
- [ ] Database tests use isolated testing resources.
- [ ] External-network tests are controlled.
- [ ] Large historical workloads are executed only when justified.

### Completion

- [ ] Test results have been reviewed.
- [ ] Failures have been investigated.
- [ ] Required documentation is synchronized.
- [ ] Verification results are accurately reported.
- [ ] No known regression is silently integrated into `main`.

A task is complete only when the applicable verification
requirements are satisfied.

When verification is unavailable, explicitly report the limitation.

---

## 19. Related Standards

This standard operates alongside:

- `.agents/standards/coding.md`
- `.agents/standards/git.md`
- `.agents/standards/documentation.md`
- `.agents/standards/documentation-publishing.md`

For exact commands, existing fixtures, and environment setup,
consult the authoritative project documentation:

- `docs/content/development/testing.md`
- `docs/content/development/setup.md`
- `scripts/engine/testing/README.md`

This standard defines verification requirements.

The existing project testing documentation provides the authoritative
commands and environment-specific execution procedures.

Do not duplicate or replace that documentation unnecessarily.
