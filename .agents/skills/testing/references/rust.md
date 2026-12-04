# Rust Testing & Verification

## 1. Purpose

Execute appropriate Rust verification using native Cargo tooling,
existing project configurations, and selectively chosen test targets.

Keep ordinary verification focused and inexpensive.

Expand compilation, testing, and feature coverage when the affected
contracts justify broader verification.

## 2. Repository Configuration

Inspect the current Cargo configuration before selecting commands.

Relevant repository files currently include:

~~~text
engine/Cargo.toml
engine/Cargo.lock
engine/src/
engine/tests/
scripts/engine/testing/README.md
scripts/engine/testing/bounded_tests.py
~~~

These locations describe the existing Engine architecture.

Adapt commands to the actual workspace, packages, feature flags,
and test targets after architectural restructuring.

Do not assume historical or legacy Live target names remain
authoritative indefinitely.

## 3. Command Execution

Commands in this reference assume execution from the repository root.

Use the project's existing Rust toolchain and dependency configuration.

Prefer:

- Native Cargo commands.
- Locked dependency resolution.
- Existing build caches.
- Focused test selection.
- Explicit feature configurations.
- Actual process exit statuses.

Use `--locked` where supported.

Do not automatically update dependencies, regenerate lockfiles,
or change the Rust toolchain to resolve ordinary test failures.

Terminal examples use Bash-compatible syntax and `cpout`.

When piping command output, preserve failure propagation:

~~~bash
set -o pipefail
~~~

Agents may execute commands directly without `cpout` when their
execution environment already captures output and exit statuses.

Do not pipe interactive commands or machine-readable artifact output.

## 4. Configuration Discovery

Inspect applicable:

- Cargo manifests.
- Workspace membership.
- Package names.
- Feature definitions.
- Test target declarations.
- Benchmark targets.
- Binary targets.
- Required feature gates.
- Existing repository verification documentation.

When useful, inspect Cargo metadata:

~~~bash
cargo metadata \
    --locked \
    --manifest-path engine/Cargo.toml \
    --no-deps \
    --format-version 1 | cpout
~~~

Prefer direct manifest inspection when it provides sufficient
information.

Do not repeatedly enumerate the entire repository when the relevant
package and test target are already established.

## 5. Rust Test Organization

Use native Rust testing conventions.

| Test Location | Responsibility |
|---|---|
| `#[cfg(test)]` modules | Local algorithm and implementation tests |
| `tests/` | Public interface and integration verification |
| Shared test helpers | Reusable conformance cases and fixtures |
| `benches/` | Dedicated benchmarks, when configured |
| Documentation tests | Executable public API examples |

Preserve established project organization unless restructuring
is explicitly authorized.

Do not create a separate integration test executable for every
small test case.

Group related integration tests into coherent targets.

## 6. Unit Tests

Keep unit tests close to the functionality they verify.

Illustrative example:

~~~rust
fn midpoint(bid: f64, ask: f64) -> f64 {
    bid + (ask - bid) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoint_is_centered_between_bid_and_ask() {
        assert_eq!(midpoint(100.0, 102.0), 101.0);
    }
}
~~~

The example illustrates test organization, not a universal
financial midpoint implementation or numerical contract.

Run library tests:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --lib 2>&1 | cpout
~~~

Select a relevant module:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --lib \
    "$MODULE_FILTER" 2>&1 | cpout
~~~

Enable required features when the selected module is feature-gated.

## 7. Integration Tests

Use explicitly registered Cargo test targets where applicable.

Current historical examples:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_normalize 2>&1 | cpout
~~~

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_merge 2>&1 | cpout
~~~

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_convert 2>&1 | cpout
~~~

Execute only the targets relevant to the changed behavior.

Do not interpret the successful execution of one integration target
as verification of unrelated components.

## 8. Focused Test Selection

Use Cargo target and test-name filtering to minimize unnecessary
execution.

### Module Filter

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_normalize \
    depth_boundary:: 2>&1 | cpout
~~~

### Exact Test

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_convert \
    portable::validation_cli_checks_inventory_and_planning_without_writing \
    -- --exact 2>&1 | cpout
~~~

### List Available Tests

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_normalize \
    -- --list 2>&1 | cpout
~~~

Use fully qualified test names with `--exact`.

Cargo's ordinary test-name filter performs substring matching.

A successful command may execute zero tests.

Always confirm that the intended tests actually ran.

Listing tests establishes discovery, not execution correctness.

## 9. Compilation Verification

Compile the affected feature configuration.

~~~bash
cargo check --locked \
    --manifest-path engine/Cargo.toml \
    --features historical 2>&1 | cpout
~~~

Include applicable test and example targets when their
compilation is affected:

~~~bash
cargo check --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --all-targets 2>&1 | cpout
~~~

Compilation verification establishes type and build compatibility.

It does not establish runtime correctness.

Avoid redundant compilation commands when existing successful
verification already establishes the same compilation guarantee,
unless mandatory project requirements prescribe separate checks.

## 10. Formatting

Check Rust formatting:

~~~bash
cargo fmt \
    --manifest-path engine/Cargo.toml \
    --all \
    -- --check 2>&1 | cpout
~~~

Apply formatting only within the authorized modification scope.

Do not introduce unrelated formatting changes.

Preserve existing user modifications.

## 11. Clippy

Run Clippy for the affected package, targets, and features.

Current historical example:

~~~bash
cargo clippy --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --all-targets \
    -- -D warnings 2>&1 | cpout
~~~

For focused library verification:

~~~bash
cargo clippy --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --lib \
    -- -D warnings 2>&1 | cpout
~~~

Resolve introduced warnings and errors.

Do not:

- Introduce broad lint suppressions.
- Disable warnings merely to obtain successful verification.
- Refactor unrelated components to eliminate existing warnings.
- Apply automated fixes across unauthorized files.

Document justified exceptions.

Distinguish pre-existing lint failures from introduced failures.

## 12. Feature Configuration

The current Engine uses feature gates to separate functionality.

| Feature | Responsibility |
|---|---|
| Default | Core shared functionality |
| `parquet` | Parquet persistence |
| `historical` | Historical processing |
| `live` | Existing Live functionality |
| `stream-client` | Streaming client |
| `postgres` | PostgreSQL integration |
| `monitor-tui` | Engine monitoring interfaces |
| `management-api` | Live management API |
| `management-client` | Management client |
| `management-tui` | Management terminal interface |
| `normalization-test-hooks` | Normalization synchronization test hooks |
| `historical-real-tests` | Recorded historical verification |
| `historical-full-tests` | Full recorded historical workloads |

Inspect current feature dependencies before execution.

Some features implicitly enable other features.

Select configurations that exercise meaningful differences
in compilation or behavior.

Do not automatically use `--all-features`.

Combining all features may enable expensive workloads,
test hooks, or configurations outside ordinary verification.

Successful verification under one feature configuration
does not establish correctness under every configuration.

## 13. Focused Feature Verification

Select feature combinations according to the affected component.

| Change | Suggested Starting Configuration |
|---|---|
| Shared canonical types | Default and affected consumers |
| Parquet persistence | `parquet` |
| Normalization | `historical` |
| Merge | `historical` |
| Conversion | `historical` |
| Existing Live transport | `live` |
| Stream client | `stream-client` |
| Monitoring interface | Applicable processing feature and `monitor-tui` |
| Management interfaces | Applicable management features |

These selections describe the current architecture.

Future Workshop, Lab, Builder, and Runner packages must use
their own authoritative Cargo configurations.

Do not verify retired implementations unless they remain
affected by the assignment.

## 14. Shared Contract Tests

Reuse authoritative shared test targets.

Current examples:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --test shared_conversion 2>&1 | cpout
~~~

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --test shared_merge 2>&1 | cpout
~~~

Execute shared behavioral cases across different implementations
or feature configurations when they establish distinct guarantees.

Do not duplicate the same tests through unrelated integration
harnesses merely because shared functionality is accessible there.

Prefer ordinary generic functions for implementation conformance.

## 15. Broader Portable Verification

For changes affecting multiple historical components:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --tests \
    --no-fail-fast 2>&1 | cpout
~~~

For historical processing with monitoring support:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical,monitor-tui \
    --tests \
    --no-fail-fast 2>&1 | cpout
~~~

These are broader verification recipes.

Select the configurations actually required.

Do not execute both automatically when one establishes all
applicable guarantees.

Inspect selected tests for external dependencies and other
nonportable prerequisites before execution.

`--no-fail-fast` allows Cargo to continue executing other test
targets after a target fails.

It does not convert failures into successful verification.

## 16. Existing Live Verification

The following targets belong to the existing Live implementation.

Representative transport verification:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features live \
    --test live_websocket 2>&1 | cpout
~~~

Representative protocol and recovery verification:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features live \
    --test live_exchange_contracts \
    --test live_recovery 2>&1 | cpout
~~~

Representative management verification:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features management-api,management-tui,stream-client \
    --test management \
    --test management_client \
    --test management_tui 2>&1 | cpout
~~~

Inspect actual test prerequisites before execution.

These commands do not independently authorize real exchange
connections, authenticated requests, or database operations.

Adapt or retire these recipes when the existing Live
implementation becomes legacy functionality.

## 17. Compile-Only Verification

Compile tests without executing them when investigating build
compatibility or unavailable runtime prerequisites.

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --tests \
    --no-run 2>&1 | cpout
~~~

Compile-only verification does not establish that tests pass.

Report it explicitly as compilation verification.

Avoid running `--no-run` immediately before ordinary execution
unless separate compilation is useful for the investigation.

Ordinary `cargo test` already compiles the selected targets.

## 18. Documentation Tests

Execute documentation tests when public Rust examples or
documented API behavior are affected.

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --doc 2>&1 | cpout
~~~

Use the applicable package and feature configuration.

Do not assume documentation examples are tested by every
unit or integration test invocation.

## 19. Workspace Verification

For multi-package Rust workspaces, select the affected package.

Illustrative command:

~~~bash
cargo test --locked \
    --manifest-path "$WORKSPACE_MANIFEST" \
    --package "$PACKAGE" 2>&1 | cpout
~~~

For an explicitly justified workspace-wide check:

~~~bash
cargo test --locked \
    --manifest-path "$WORKSPACE_MANIFEST" \
    --workspace \
    --no-fail-fast 2>&1 | cpout
~~~

Resolve actual workspace and package identities.

Do not invent package names or assume future Workshop crate
boundaries before inspecting their manifests.

Verify affected dependants when public interfaces or shared
contracts change.

## 20. Test Execution & Output

Rust's native test harness normally captures test output.

Use ordinary captured execution by default.

Expose diagnostic output when investigating a failure:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_normalize \
    "$TEST_FILTER" \
    -- --nocapture 2>&1 | cpout
~~~

Use serialized test execution when shared test resources
or a specific investigation require it:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_normalize \
    -- --test-threads=1 2>&1 | cpout
~~~

Do not disable test parallelism universally.

Serial execution must not conceal incorrect test isolation
or concurrency defects.

## 21. Ignored Tests

Ignored tests may require:

- Recorded datasets.
- External network access.
- Testing databases.
- Special permissions.
- Large resource budgets.
- Interactive infrastructure.
- Performance measurement conditions.

Inspect the test and its prerequisites before execution.

Prefer explicit selection of an individual ignored case:

~~~bash
cargo test --locked \
    --manifest-path "$MANIFEST" \
    --features "$FEATURES" \
    --test "$TARGET" \
    "$EXACT_TEST" \
    -- --ignored --exact 2>&1 | cpout
~~~

Resolve all variables from the actual repository.

Do not execute all ignored tests indiscriminately.

Do not interpret ignored tests as passing tests.

A required ignored test remains unverified until explicitly
executed successfully.

## 22. Recorded Historical Verification

Use the existing historical verification guide for detailed
recorded workload selection.

~~~text
scripts/engine/testing/README.md
~~~

Current bounded conversion regression:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical-real-tests \
    --test historical_recorded_convert \
    validates_canonical_recorded_prefix_with_causal_prehistory \
    -- --exact --nocapture 2>&1 | cpout
~~~

This test requires the documented recorded source publication.

It is not a portable synthetic test.

Current full recorded conversion:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical-full-tests \
    --test historical_recorded_convert \
    publishes_canonical_recorded_conversion \
    -- --ignored --exact --nocapture 2>&1 | cpout
~~~

Execute full recorded workloads only when explicitly authorized
and their prerequisites and resource budgets are established.

Do not run broad test suites under `historical-full-tests`
without understanding the workloads enabled by that feature.

Keep source datasets read-only and generated outputs isolated.

## 23. Bounded Verification

Use the existing bounded test supervisor when individual
test deadlines, process isolation, or retained diagnostics
are necessary.

Do not make it the ordinary test execution mechanism.

Illustrative focused supervisor execution:

~~~bash
run_dir=$(mktemp -d)

cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_merge \
    --no-run \
    --message-format=json \
    > "$run_dir/artifacts.jsonl" && \
python3 scripts/engine/testing/bounded_tests.py \
    "$run_dir/artifacts.jsonl" \
    "$run_dir/results" \
    --targets historical_merge \
    --cases 'merge_depth_stream::.*' \
    --run 2>&1 | cpout
~~~

The existing supervisor uses a 30-second per-case deadline.

Its target and case selections use full-match regular expressions.

Without `--run`, it discovers tests without executing them.

Inspect its current implementation and documentation before use.

Do not use the bounded supervisor for recorded workloads that
require their separately documented exact Cargo commands.

A timeout identifies incomplete execution, not independently
the cause of that failure.

## 24. Build Artifact Isolation

Cargo build artifacts may be shared across verification commands.

However, integration tests can launch executables through stable
binary paths that are overwritten by builds using different
feature configurations.

When sharing a Cargo target directory:

- Execute incompatible build and test configurations sequentially.
- Prevent concurrent replacement of binaries used by active tests.
- Confirm that executed binaries correspond to the intended revision.

For concurrent independent builds, use isolated target directories
when required.

Illustrative isolated verification:

~~~bash
CARGO_TARGET_DIR="$ISOLATED_TARGET_DIR" \
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --test historical_convert 2>&1 | cpout
~~~

Do not create fresh build directories for every ordinary test.

Reuse build caches when safe.

Coordinate compilation resources during parallel task execution.

Do not automatically run `cargo clean` to investigate ordinary
test failures.

## 25. Executable Verification

Build actual binaries when executable behavior is under verification.

Current historical example:

~~~bash
cargo build --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --bin marketforge-convert 2>&1 | cpout
~~~

Use the resulting executable from the intended build directory.

Do not silently substitute an older managed or installed binary.

Record relevant:

- Implementation revision.
- Enabled features.
- Build profile.
- Executable identity.
- Invocation arguments.
- Execution result.

Compilation alone does not establish executable correctness.

Use controlled inputs and meaningful output assertions.

## 26. Release Verification

Use release builds when investigating production-specific behavior,
optimization-sensitive defects, or performance.

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --release \
    --features historical \
    --test historical_convert 2>&1 | cpout
~~~

Do not execute every test in both debug and release configurations
without justification.

Debug testing is generally appropriate for ordinary development.

Additional release verification may be required for:

- Unsafe code.
- Optimization-sensitive behavior.
- Overflow and assertion differences.
- Production feature configurations.
- Numerical reproducibility.
- Performance-sensitive implementations.

Verify the actual intended compiler configuration.

## 27. Benchmark Execution

Inspect existing benchmark targets and binaries.

Current Engine benchmarking binaries include:

~~~text
marketforge-normalize-benchmark
marketforge-merge-benchmark
marketforge-convert-benchmark
~~~

Inspect their actual command-line interfaces before execution.

For example:

~~~bash
cargo run --locked \
    --manifest-path engine/Cargo.toml \
    --release \
    --features historical \
    --bin marketforge-normalize-benchmark \
    -- --help 2>&1 | cpout
~~~

Use the benchmark's documented workload and configuration
arguments.

For a registered native Cargo benchmark target:

~~~bash
cargo bench --locked \
    --manifest-path "$MANIFEST" \
    --bench "$BENCHMARK_TARGET" 2>&1 | cpout
~~~

This command applies only when the target actually exists.

Follow the requested performance methodology and workload budget.

Do not use ordinary debug test duration as production
performance evidence.

## 28. Optional Specialized Tools

Introduce specialized verification tools selectively.

| Tool | Purpose |
|---|---|
| `proptest` | Property-based testing |
| `cargo-fuzz` | Coverage-guided fuzzing |
| Loom | Concurrency interleaving exploration |
| Shuttle | Controlled scheduling exploration |
| Miri | Detection of certain undefined behavior |
| Criterion | Statistical microbenchmarking |
| `cargo-llvm-cov` | Coverage investigation |
| `cargo-nextest` | Alternative test execution |

These are optional tools, not mandatory MarketForge dependencies.

Inspect installed tools, project dependencies, toolchain
requirements, and compatibility before use.

Do not install additional infrastructure simply because
a specialized testing technique is available.

Native Cargo testing remains the default.

## 29. Verification Profiles

### Focused

Select applicable:

- Relevant library tests.
- Exact regression cases.
- Affected component tests.
- Relevant compilation checks.

Use during ordinary implementation.

### Standard

Select applicable:

- Relevant unit and integration targets.
- Affected shared contracts.
- Formatting.
- Clippy.
- Compilation and executable verification.
- Important regression cases.

Use before accepting completed implementation.

### Full

Expand to:

- Affected packages and dependants.
- Meaningful feature configurations.
- Broad portable unit and integration suites.
- Relevant documentation tests.
- Representative system verification.

Full verification does not independently authorize recorded,
external-network, fuzzing, or performance campaigns.

## 30. Failure Investigation

When Rust verification fails:

1. Inspect the actual compiler or test failure.
2. Confirm the selected target and feature configuration.
3. Reproduce the smallest relevant failure.
4. Identify whether the implementation, test, or environment is
   responsible.
5. Correct authorized defects.
6. Rerun affected verification.
7. Expand to relevant regression boundaries.

Do not:

- Disable failing tests to obtain passing results.
- Weaken meaningful assertions.
- Introduce unjustified lint suppressions.
- Update dependencies indiscriminately.
- Substitute a different executable without disclosure.
- Treat missing prerequisites as successful verification.

## 31. Reporting

Report actual applicable:

- Cargo commands.
- Selected package and test targets.
- Feature configurations.
- Build profiles.
- Implementation revision.
- Process exit statuses.
- Passed, failed, and ignored test counts.
- Filtered or unexecuted requirements.
- Formatting and Clippy outcomes.
- Compilation outcomes.
- Missing prerequisites.
- Remaining limitations.

Avoid counting repeated execution of identical cases as
additional unique behavioral coverage.

Distinguish:

- Compiled.
- Executed.
- Passed.
- Failed.
- Ignored.
- Filtered.
- Blocked.
- Not run.

A successful command that executes no relevant tests does not
satisfy behavioral verification.

Reuse existing task reports rather than introducing a
separate Rust verification reporting system.

## Core Principle

Use native Cargo tooling and the smallest meaningful test
selection by default.

Expand verification according to affected contracts,
feature configurations, and architectural boundaries.

Preserve reproducibility without introducing unnecessary
compilation, execution, or test-management overhead.
