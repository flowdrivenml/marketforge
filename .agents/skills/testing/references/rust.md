# Rust Testing & Verification

## 1. Execution Policy

Use native Cargo tooling and the smallest verification scope establishing affected correctness and compatibility guarantees.

Inspect authoritative manifests, workspace membership, package identities, features, dependencies, required feature gates, compilation targets and verification documentation. Avoid repeated repository-wide discovery.

Existing repository references:

- `engine/Cargo.toml`
- `engine/Cargo.lock`
- `engine/src/`
- `engine/tests/`
- `scripts/engine/testing/README.md`
- `scripts/engine/testing/bounded_tests.py`

These describe existing architecture, not permanent package boundaries. Resolve actual configurations following repository restructuring. Do not verify retired implementations unless affected.

Execute from the repository root using existing toolchains, locked dependencies and reusable build caches.

Do not update dependencies, regenerate lockfiles, change toolchains or execute `cargo clean` to resolve ordinary failures.

Terminal examples use Bash and `cpout`. Preserve failure propagation through `set -o pipefail`. Agents may omit `cpout` when execution infrastructure captures output and exit statuses. Never pipe interactive commands or machine-readable artifact output.

## 2. Verification Profiles

| Profile | Scope |
|---|---|
| Focused | Relevant unit tests, exact regressions, component tests and compilation. |
| Standard | Relevant unit/integration tests, shared contracts, formatting, Clippy, compilation and executable verification. |
| Full | Affected packages/dependants, meaningful feature configurations, broad portable suites, documentation tests and representative system verification. |

Expand verification according to affected contracts, dependants, feature configurations and architectural boundaries.

Select applicable checks rather than mechanically executing every command.

Full verification does not authorize recorded workloads, external connections, database operations, sustained fuzzing or performance campaigns.

## 3. Test Organization

| Location | Responsibility |
|---|---|
| `#[cfg(test)]` | Internal algorithms and implementation behaviour. |
| `tests/` | Public interfaces and integration. |
| Shared helpers | Reusable fixtures and conformance cases. |
| `tests/ui/` | Compile-fail and compile-pass fixtures where justified. |
| `benches/` | Dedicated benchmarks. |
| Documentation tests | Executable API examples. |

Keep unit tests adjacent to implementations. Group related integration cases into coherent targets; avoid separate executables for individual cases.

Prefer generic conformance functions over duplicated harnesses. Reuse shared behavioural cases across implementations and configurations when they establish distinct guarantees.

Cargo filters use substring matching; `--exact` requires fully qualified test names. Confirm intended tests actually execute. Discovery and zero-test execution do not establish behavioural correctness.

## 4. Native Cargo Commands

Resolve variables from actual repository configuration.

~~~bash
set -o pipefail

C=(--locked --manifest-path "$MANIFEST")
P=()  # Or: (--package "$PACKAGE")
F=()  # Or: (--features "$FEATURES")
~~~

Omit unnecessary selectors. Include `--no-default-features` in `F` when required.

### Discovery

~~~bash
cargo metadata "${C[@]}" --no-deps --format-version 1

cargo tree "${C[@]}" "${P[@]}" "${F[@]}" -e features | cpout
~~~

Prefer direct manifest inspection when sufficient.

### Behavioural Verification

~~~bash
# Library tests
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --lib 2>&1 | cpout

# Focused library tests
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --lib "$MODULE_FILTER" 2>&1 | cpout

# Integration target
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --test "$TARGET" 2>&1 | cpout

# Filtered integration cases
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --test "$TARGET" "$TEST_FILTER" 2>&1 | cpout

# Exact regression
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --test "$TARGET" "$EXACT_TEST" -- --exact 2>&1 | cpout

# Test discovery
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --test "$TARGET" -- --list 2>&1 | cpout

# Broader portable verification
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --tests --no-fail-fast 2>&1 | cpout

# Documentation tests
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --doc 2>&1 | cpout

# Justified workspace verification
cargo test "${C[@]}" "${F[@]}" \
    --workspace --no-fail-fast 2>&1 | cpout
~~~

`--no-fail-fast` continues execution across failing targets without suppressing failures.

Verify documentation tests when public examples or documented API behaviour changes. Verify affected dependants when public interfaces or shared contracts change.

### Compilation & Static Analysis

~~~bash
cargo check "${C[@]}" "${P[@]}" "${F[@]}" \
    2>&1 | cpout

cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --tests --no-run 2>&1 | cpout

cargo fmt --manifest-path "$MANIFEST" \
    --all -- --check 2>&1 | cpout

cargo clippy "${C[@]}" "${P[@]}" "${F[@]}" \
    --all-targets -- -D warnings 2>&1 | cpout
~~~

Use `--all-targets` with `cargo check` when tests/examples are affected; use `--lib` for focused Clippy verification.

Ordinary `cargo test` compiles selected targets. Avoid redundant compilation checks unless separately required.

Compilation establishes type/build compatibility, not behavioural correctness.

Restrict formatting and lint corrections to authorized scope. Preserve unrelated changes. Do not suppress warnings broadly, perform unrelated refactoring or apply unauthorized automated fixes.

Document justified exceptions and distinguish pre-existing failures.

## 5. Compile-Time Contract Verification

Verify interface guarantees through Rust's type system wherever expressible.

Include positive and negative compilation cases for applicable:

- Associated-type compatibility.
- Input/output representation compatibility.
- Generic bounds and required capabilities.
- Ownership, borrowing and lifetime constraints.
- Thread-safety and transfer requirements.
- Unsupported structural configurations.
- Required and excluded implementation capabilities.

Test only restrictions actually encoded in static interfaces. Runtime-dependent contractual conditions require corresponding runtime verification.

Successful compilation does not establish semantic compatibility beyond properties enforced by the type system.

### Compile-Fail Testing

Use native `compile_fail` documentation tests for simple negative cases.

Consider `trybuild` when reusable negative interface tests or diagnostic verification justify dedicated infrastructure.

Resource: https://docs.rs/trybuild/

Illustrative harness:

~~~rust
#[test]
fn interface_contracts() {
    let tests = trybuild::TestCases::new();

    tests.pass("tests/ui/pass/*.rs");
    tests.compile_fail("tests/ui/fail/*.rs");
}
~~~

Maintain minimal fixtures with independently identifiable intended failures.

Negative cases must fail for the intended contractual restriction, not unrelated syntax errors, missing dependencies or incorrect imports.

Positive cases must demonstrate accepted usage. `trybuild` pass cases also execute the compiled program.

Maintain expected `.stderr` diagnostics for compile-fail fixtures.

Do not automatically accept changed diagnostics. Investigate whether changes arise from compiler revisions, modified contracts or implementation defects.

Use `TRYBUILD=overwrite` only for intentional diagnostic updates followed by diff review.

Preserve compatibility with the established Rust toolchain.

## 6. Generic Specialization Verification

Where applicable, verify that:

- Multiple concrete implementations satisfy the same generic interface.
- Associated types resolve correctly.
- Differently specialized instances coexist within one compiled binary.
- Const-generic and type-level configurations preserve contractual behaviour.
- Invalid combinations are rejected where statically expressible.
- Same-thread borrowing does not require unnecessary ownership conversion.
- Optional features remain correctly isolated.
- Lab-specific dynamic adapters do not impose dynamic dispatch on Live.

Use compile-pass, compile-fail and behavioural tests according to the investigated guarantee.

Compilation alone does not establish elimination of allocations, indirect calls, runtime branches or other abstraction overhead.

Use the applicable `rust-performance` references for compiled-code inspection and performance verification when explicitly assigned.

## 7. Feature & Target Resolution

Select configurations exercising meaningful compilation or behavioural differences.

Inspect transitive feature activation and required gates. Verify enabled and disabled optional functionality where affected.

Do not use `--all-features` by default; it may activate expensive workloads, test hooks or incompatible configurations.

Cargo features are additive and may be unified across dependency paths. `--no-default-features` alone does not establish exclusion of optional functionality.

Current Engine inventory, subordinate to authoritative manifests:

| Feature/configuration | Domain or targets |
|---|---|
| Default | Shared canonical types; affected consumers. |
| `parquet` | Parquet persistence. |
| `historical` | `historical_normalize`, `historical_merge`, `historical_convert`. |
| `historical,monitor-tui` | Historical processing with monitoring. |
| `live` | `live_websocket`, `live_exchange_contracts`, `live_recovery`. |
| `stream-client` | Streaming client. |
| `postgres` | PostgreSQL integration. |
| `monitor-tui` | Engine monitoring. |
| `management-api` | Management API. |
| `management-client` | Management client. |
| `management-tui` | Management interface. |
| `management-api,management-tui,stream-client` | `management`, `management_client`, `management_tui`. |
| `normalization-test-hooks` | Normalization synchronization hooks. |
| `historical-real-tests` | Bounded recorded verification. |
| `historical-full-tests` | Full recorded workloads. |

Shared targets: `shared_conversion`, `shared_merge`.

Representative filters:

- `historical_normalize`: `depth_boundary::`
- `historical_convert`: `portable::validation_cli_checks_inventory_and_planning_without_writing` (`--exact`).

Successful verification of one configuration does not establish correctness of unrelated configurations.

Avoid redundant configurations when one establishes all applicable guarantees.

## 8. Exceptional Execution Policies

Inspect prerequisites before executing tests involving external resources, recorded datasets, ignored cases, interactive infrastructure, special permissions or significant resource consumption.

### Diagnostics & Ignored Tests

Use native captured output and parallel execution by default.

| Harness argument | Application |
|---|---|
| `--nocapture` | Failure diagnostics. |
| `--test-threads=1` | Shared resources or concurrency investigation. |
| `--ignored --exact` | Individually selected ignored case. |

Serial execution must not conceal isolation or concurrency defects.

Never execute ignored tests indiscriminately or count them as passing. Required ignored cases remain unverified until successfully executed.

### Recorded Historical Verification

Consult `scripts/engine/testing/README.md`.

Current bounded recorded conversion:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical-real-tests \
    --test historical_recorded_convert \
    validates_canonical_recorded_prefix_with_causal_prehistory \
    -- --exact --nocapture 2>&1 | cpout
~~~

Requires the documented recorded source publication; not a portable synthetic test.

Current full recorded conversion:

~~~bash
cargo test --locked \
    --manifest-path engine/Cargo.toml \
    --features historical-full-tests \
    --test historical_recorded_convert \
    publishes_canonical_recorded_conversion \
    -- --ignored --exact --nocapture 2>&1 | cpout
~~~

Full recorded execution requires explicit authorization, established prerequisites and resource budgets.

Inspect enabled workloads before broader execution. Keep source datasets read-only and generated outputs isolated.

### Bounded Verification

Use `scripts/engine/testing/bounded_tests.py` only when individual deadlines, process isolation or retained diagnostics are required.

~~~bash
run_dir=$(mktemp -d)

cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --test "$TARGET" \
    --no-run --message-format=json \
    > "$run_dir/artifacts.jsonl" && \
python3 scripts/engine/testing/bounded_tests.py \
    "$run_dir/artifacts.jsonl" \
    "$run_dir/results" \
    --targets "$TARGET_REGEX" \
    --cases "$CASE_REGEX" \
    --run 2>&1 | cpout
~~~

Current supervisor semantics:

- 30-second per-case deadline.
- Full-match target/case regular expressions.
- Without `--run`, discovery only.
- Representative selection: `historical_merge`, `merge_depth_stream::.*`.

Inspect the current supervisor implementation before execution.

Do not substitute it for separately documented recorded-workload commands. A timeout establishes incomplete execution, not its cause.

## 9. Build Artifacts & Executable Verification

Reuse Cargo target directories when safe.

Prevent incompatible feature builds from replacing binaries used by active verification. Execute incompatible configurations sequentially or isolate `CARGO_TARGET_DIR` where necessary.

Coordinate compilation resources; avoid unnecessary fresh build directories.

~~~bash
cargo build "${C[@]}" "${P[@]}" "${F[@]}" \
    --bin "$BINARY" 2>&1 | cpout
~~~

Example: `marketforge-convert` with `historical`.

Execute the actual resulting binary, not an older installed or managed executable.

Use controlled inputs and meaningful output assertions.

Record revision, features, profile, executable identity, arguments and execution result.

### Release Verification

Debug builds are the ordinary development default.

Use release or representative production profiles when investigating:

- Production behaviour and feature configurations.
- Unsafe code and optimization-sensitive defects.
- Overflow and assertion differences.
- Numerical reproducibility.
- Performance.

Do not duplicate all verification across debug/release without justification.

## 10. Benchmark Execution

Current benchmarking binaries:

- `marketforge-normalize-benchmark`
- `marketforge-merge-benchmark`
- `marketforge-convert-benchmark`

Inspect actual interfaces:

~~~bash
cargo run "${C[@]}" "${P[@]}" "${F[@]}" \
    --release --bin "$BENCHMARK_BINARY" \
    -- --help 2>&1 | cpout
~~~

Native benchmark targets:

~~~bash
cargo bench "${C[@]}" "${P[@]}" "${F[@]}" \
    --bench "$BENCHMARK_TARGET" 2>&1 | cpout
~~~

Prefer reusable generic benchmark workloads exercising concrete implementations through authoritative interfaces.

Keep benchmark harnesses and dependencies outside production execution.

Follow documented workload arguments, resource budgets and measurement methodology.

Debug test duration is not production performance evidence.

Benchmarking methodology and candidate measurement libraries are maintained in `performance.md`. Do not duplicate their definitions here.

## 11. Specialized Verification Tools

| Tool | Purpose |
|---|---|
| `trybuild` | Compile-pass/fail and compiler diagnostic verification. |
| `proptest` | Property-based testing. |
| `cargo-fuzz` | Coverage-guided fuzzing. |
| Loom | Supported concurrency interleaving exploration. |
| Shuttle | Controlled scheduling exploration. |
| Miri | Undefined behaviour investigation. |
| `cargo-llvm-cov` | Coverage investigation. |
| `cargo-nextest` | Alternative test execution. |

Inspect existing dependencies, installed tools, platform compatibility and toolchain requirements.

Use specialized tools only when they establish meaningful additional guarantees.

Do not introduce generalized verification infrastructure without demonstrated requirements.

## 12. Failure Investigation

1. Inspect actual compiler/test diagnostics.
2. Confirm target, features and executable identity.
3. Reproduce the smallest relevant failure.
4. Isolate implementation, test or environmental causes.
5. Correct authorized defects.
6. Repeat affected verification.
7. Expand to relevant regression boundaries.

Never obtain artificial success by disabling tests, weakening assertions, suppressing diagnostics, indiscriminately updating dependencies, substituting executables without disclosure or treating missing prerequisites as successful verification.

## 13. Reporting

Report applicable:

- Commands, packages, targets, features and profiles.
- Implementation revision and executable identity.
- Process exit statuses.
- Passed, failed, ignored and filtered test counts.
- Compilation, formatting and Clippy outcomes.
- Unexecuted requirements, missing prerequisites and limitations.

Distinguish `compiled`, `executed`, `passed`, `failed`, `ignored`, `filtered`, `blocked` and `not run`.

Do not count repeated identical cases as additional unique coverage. Zero-test execution does not satisfy behavioural verification.

Preserve requirement-level conformance evidence where applicable. Reuse existing task reports rather than introducing redundant reporting systems.

## Core Invariant

Minimize verification cost subject to establishing all affected correctness and compatibility guarantees.

Preserve reproducibility without unnecessary compilation, execution or infrastructure.
