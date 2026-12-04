# MarketForge — Testing Standard

## 1. General Requirements

Testing is part of implementation.

Every implementation task must establish the correctness of its
affected behavior and preserve existing contractual guarantees.

- Inspect relevant existing tests before introducing new ones.
- Add or update tests for uncovered behavior and regressions.
- Execute the smallest meaningful verification scope.
- Expand verification when shared contracts or integration boundaries change.
- Complete required verification before accepting the implementation.
- Do not defer required verification to an unspecified future task.

## 2. Verification Proportionality

Use focused verification during development and standard verification
before accepting completed implementation.

Select verification according to affected behavior, dependencies,
architectural boundaries, and regression risks.

Do not automatically execute every available test, feature configuration,
recorded workload, or benchmark.

Changes to shared interfaces and data contracts require verification
of affected consumers.

The explicitly activated `testing` skill may configure verification
depth and methodology but cannot override mandatory correctness
or safety requirements.

Do not automatically activate or read the testing skill.

## 3. Test Quality

- Verify authoritative contracts and observable behavior.
- Establish expected results independently of the implementation.
- Prefer small, deterministic, representative test cases.
- Cover meaningful boundary conditions and failure behavior.
- Preserve valuable regression coverage.
- Reuse shared conformance tests where implementations share a contract.
- Avoid redundant tests and unjustified testing infrastructure.
- Avoid assertions that freeze incidental implementation details.
- Use real implementations when verifying actual integration behavior.
- Use native testing facilities unless additional machinery is justified.

Test counts and coverage percentages are not substitutes for correctness.

## 4. Financial Correctness

Preserve applicable guarantees concerning:

- Numerical precision, rounding, overflow, and financial units.
- Timestamp semantics, event ordering, and information availability.
- Instrument, stream, and event identities.
- State reconstruction, initialization, validity, and recovery.
- Mathematical definitions and numerical stability.
- Data completeness, provenance, and publication integrity.

Use exact comparisons for exact numerical contracts.

Approximate numerical comparisons require justified tolerances.

Never introduce look-ahead bias or silently reinterpret missing,
invalid, or unavailable financial observations.

## 5. Language Verification

Use the project's existing toolchains, dependency locks,
configuration, and test organization.

| Environment | Applicable Verification |
|---|---|
| Rust | Cargo tests, compilation, Rustfmt, Clippy |
| Python | pytest, Ruff formatting, Ruff linting, strict Pyright |
| Integration | Actual affected component and process boundaries |
| Documentation | Applicable validation when documentation is changed |
| Performance | Controlled measurements when performance claims are made |

Select relevant packages, targets, feature configurations, and paths.

Successful compilation does not establish behavioral correctness.

A successful command executing zero relevant tests does not
satisfy behavioral verification.

## 6. Isolation & Resource Safety

- Never use production resources as testing substitutes.
- Use the guarded `marketforge_test` database and verify its testing purpose.
- Isolate database transactions, schemas, files, processes, and connections.
- Treat authoritative recorded datasets and publications as read-only.
- Prefer automatically managed temporary resources.
- Control randomness, timestamps, input ordering, and concurrent execution.
- Bound operations that could otherwise hang.
- Protect credentials and sensitive configuration.
- Coordinate shared resources during concurrent task execution.

Retain diagnostic artifacts only when they provide useful evidence
or are explicitly required.

## 7. Specialized Verification

The following require explicit authorization or an assignment
clearly requiring them:

- Real external-network and exchange testing.
- Large recorded historical workloads.
- Database provisioning or migration.
- Sustained fuzzing and concurrency exploration.
- Extended benchmarks, profiling, load, stress, and soak testing.
- Resource-intensive model training and backtesting.

Ordinary deterministic synthetic and captured-fixture tests
do not require separate authorization.

Full portable verification does not independently authorize
specialized workloads.

## 8. Failure Handling

Investigate actual verification failures.

- Identify the violated requirement and underlying cause.
- Distinguish implementation defects from incorrect tests,
  existing failures, and unavailable prerequisites.
- Correct defects within the authorized task scope.
- Repeat affected verification after corrections.
- Preserve meaningful failure evidence.

Never weaken valid assertions, disable meaningful tests, introduce
unjustified suppressions, or repeatedly rerun flaky tests merely
to obtain passing results.

Missing prerequisites and skipped tests are not successful verification.

## 9. Integration & Completion

Verify the implementation intended for acceptance.

Repeat affected checks after integration, conflict resolution,
or implementation corrections.

Do not present partially verified or known-invalid implementations
as complete.

Follow the mandatory Git standard for committing, integration,
and publication.

Work-in-progress commits do not establish implementation correctness.

## 10. Reporting

Report concise, factual verification results:

- Commands executed and actual exit statuses.
- Tested implementation revision and configurations.
- Passed, failed, ignored, and skipped tests where available.
- Applicable formatting, linting, and type-checking results.
- Important guarantees established.
- Unverified behavior, blockers, and limitations.

Distinguish compilation, mocked behavior, actual integration,
numerical correctness, and measured performance.

Never claim verification that was not performed.

Reuse existing task reports when applicable.

## Core Principle

Establish the required guarantees through the simplest reliable
verification methods.

Increase testing complexity and execution scope only when
correctness risks justify it.
