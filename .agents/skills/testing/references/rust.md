# Rust Testing & Verification

## 1. Execution Policy

Use native Cargo tooling and the smallest meaningful verification scope. Expand coverage according to affected contracts, dependants, feature configurations, and architectural boundaries.

Inspect authoritative Cargo manifests, workspace membership, package identities, features, dependencies, required feature gates, binary/test/benchmark targets, and verification documentation. Avoid repeated repository-wide discovery.

Current repository references:

- `engine/Cargo.toml`
- `engine/Cargo.lock`
- `engine/src/`
- `engine/tests/`
- `scripts/engine/testing/README.md`
- `scripts/engine/testing/bounded_tests.py`

These describe the existing architecture, not permanent package boundaries. Resolve actual configurations after Lab, Live, Workshop, Builder, or Runner restructuring. Do not verify retired implementations unless affected.

Execute from the repository root using the existing toolchain, locked dependencies, and reusable build caches. Do not update dependencies, regenerate lockfiles, change toolchains, or execute `cargo clean` to resolve ordinary failures.

Terminal examples use Bash and `cpout`. Preserve process failure propagation with `set -o pipefail`. Agents may omit `cpout` when execution infrastructure captures output and exit statuses. Never pipe interactive commands or machine-readable artifact output.

## 2. Verification Profiles

| Profile | Application | Scope |
|---|---|---|
| Focused | Ordinary implementation | Relevant unit tests, exact regressions, component tests, compilation |
| Standard | Implementation acceptance | Relevant unit/integration tests, shared contracts, formatting, Clippy, compilation, executable verification |
| Full | Cross-component or architectural changes | Affected packages/dependants, meaningful feature configurations, broad portable suites, documentation tests, representative system verification |

Select applicable checks rather than mechanically executing every command.

Full verification does not authorize recorded workloads, external connections, database operations, fuzzing, or performance campaigns.

## 3. Test Organization & Selection

Preserve established Rust conventions:

| Location | Responsibility |
|---|---|
| `#[cfg(test)]` | Local algorithms and implementation behavior |
| `tests/` | Public interfaces and integration |
| Shared helpers | Reusable fixtures and conformance cases |
| `benches/` | Dedicated benchmarks |
| Documentation tests | Executable API examples |

Keep unit tests adjacent to implementations. Group related integration cases into coherent targets; avoid creating separate executables for individual cases.

Reuse authoritative shared behavioral tests across implementations and feature configurations when they establish distinct guarantees. Prefer generic conformance functions over duplicated harnesses.

Cargo filters use substring matching; `--exact` requires fully qualified test names. Confirm intended tests actually execute. Successful zero-test execution and test discovery do not establish behavioral correctness.

## 4. Native Cargo Commands

Resolve variables from actual repository configuration.

~~~bash
set -o pipefail

C=(--locked --manifest-path "$MANIFEST")
P=()  # Or: (--package "$PACKAGE")
F=()  # Or: (--features "$FEATURES")
~~~

`P` and `F` represent applicable package and feature selectors. Omit unnecessary selectors.

### Discovery

~~~bash
cargo metadata "${C[@]}" \
    --no-deps --format-version 1 | cpout
~~~

Prefer direct manifest inspection when sufficient.

### Behavioral Verification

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
    --test "$TARGET" "$EXACT_TEST" \
    -- --exact 2>&1 | cpout

# Test discovery
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --test "$TARGET" -- --list 2>&1 | cpout

# Broader portable verification
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --tests --no-fail-fast 2>&1 | cpout

# Documentation tests
cargo test "${C[@]}" "${P[@]}" "${F[@]}" \
    --doc 2>&1 | cpout

# Explicitly justified workspace verification
cargo test "${C[@]}" "${F[@]}" \
    --workspace --no-fail-fast 2>&1 | cpout
~~~

`--no-fail-fast` continues execution across failing targets without suppressing failures.

Verify documentation tests when public examples or documented API behavior change. Verify affected dependants when public interfaces or shared contracts change.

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

Compilation establishes build/type compatibility, not runtime correctness. Ordinary `cargo test` already compiles selected targets; avoid redundant checks unless separately required.

Apply formatting only within authorized scope. Preserve user modifications. Resolve introduced lint failures without broad suppressions, warning disabling, unrelated refactoring, or unauthorized automated fixes. Document justified exceptions and distinguish pre-existing failures.

## 5. Feature & Target Resolution

Select configurations that exercise meaningful compilation or behavioral differences. Inspect transitive feature activation and required gates.

Never use `--all-features` by default: it may activate expensive workloads, test hooks, or incompatible verification configurations.

Current Engine inventory:

| Feature/configuration | Relevant domain or targets |
|---|---|
| Default | Shared canonical types; verify affected consumers |
| `parquet` | Parquet persistence |
| `historical` | `historical_normalize`, `historical_merge`, `historical_convert` |
| `historical,monitor-tui` | Historical processing with monitoring |
| `live` | `live_websocket`, `live_exchange_contracts`, `live_recovery` |
| `stream-client` | Streaming client |
| `postgres` | PostgreSQL integration |
| `monitor-tui` | Engine monitoring |
| `management-api` | Management API |
| `management-client` | Management client |
| `management-tui` | Management interface |
| `management-api,management-tui,stream-client` | `management`, `management_client`, `management_tui` |
| `normalization-test-hooks` | Normalization synchronization hooks |
| `historical-real-tests` | Bounded recorded verification |
| `historical-full-tests` | Full recorded workloads |

Shared targets include `shared_conversion` and `shared_merge`.

Representative filters:

- `historical_normalize`: `depth_boundary::`
- `historical_convert`: `portable::validation_cli_checks_inventory_and_planning_without_writing` (`--exact`)

Inventory and examples are subordinate to current manifests. Successful verification of one target or configuration does not establish correctness of unrelated components or configurations.

Do not execute multiple configurations when one establishes all applicable guarantees.

## 6. Exceptional Execution Policies

Inspect prerequisites before executing tests involving external resources, recorded datasets, ignored cases, interactive infrastructure, special permissions, or significant resource consumption.

### Diagnostics & Ignored Tests

Use native captured output and parallel execution by default.

Add harness arguments selectively:

| Argument | Application |
|---|---|
| `--nocapture` | Failure diagnostics |
| `--test-threads=1` | Shared resources or concurrency investigation |
| `--ignored --exact` | Individually selected ignored case |

Serial execution must not conceal isolation or concurrency defects. Never execute ignored tests indiscriminately or count them as passing. Required ignored cases remain unverified until successfully executed.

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

Full recorded execution requires explicit authorization, established prerequisites, and resource budgets. Inspect enabled workloads before broader execution. Keep source datasets read-only and generated outputs isolated.

### Bounded Verification

Use `scripts/engine/testing/bounded_tests.py` only when individual deadlines, process isolation, or retained diagnostics are required.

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
- Representative selection: `historical_merge` and `merge_depth_stream::.*`.

Inspect the current supervisor implementation before execution. Do not substitute it for separately documented recorded-workload commands. A timeout establishes incomplete execution, not its cause.

## 7. Build Artifacts, Executables & Performance

### Artifact Isolation

Reuse Cargo target directories when safe. Integration tests may execute binaries through stable paths overwritten by incompatible feature builds.

Execute incompatible configurations sequentially, prevent replacement of active test binaries, and verify executable revision/configuration. Use isolated `CARGO_TARGET_DIR` values for concurrent independent builds when necessary. Coordinate compilation resources; avoid unnecessary fresh build directories.

### Executable Verification

~~~bash
cargo build "${C[@]}" "${P[@]}" "${F[@]}" \
    --bin "$BINARY" 2>&1 | cpout
~~~

Example: `marketforge-convert` with `historical`.

Execute the actual resulting binary, not an older installed or managed executable. Use controlled inputs and meaningful output assertions.

Record revision, features, profile, executable identity, arguments, and execution result.

### Release Verification

Debug builds are the ordinary development default. Use `--release` when investigating production behavior, unsafe code, optimization-sensitive defects, overflow/assertion differences, production feature configurations, numerical reproducibility, or performance.

Do not duplicate all verification across debug/release without justification. Verify the intended compiler configuration.

### Benchmarking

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

For existing native benchmark targets:

~~~bash
cargo bench "${C[@]}" "${P[@]}" "${F[@]}" \
    --bench "$BENCHMARK_TARGET" 2>&1 | cpout
~~~

Follow documented workload/configuration arguments, performance methodology, and resource budgets. Debug test duration is not production performance evidence.

Optional specialized tools:

| Tool | Purpose |
|---|---|
| `proptest` | Property-based testing |
| `cargo-fuzz` | Coverage-guided fuzzing |
| Loom | Concurrency interleavings |
| Shuttle | Controlled scheduling |
| Miri | Undefined behavior investigation |
| Criterion | Statistical microbenchmarking |
| `cargo-llvm-cov` | Coverage investigation |
| `cargo-nextest` | Alternative test execution |

Check existing dependencies, installed tools, compatibility, and toolchain requirements. Do not introduce specialized infrastructure without concrete justification.

## 8. Failure Investigation

1. Inspect actual compiler/test diagnostics.
2. Confirm target, features, and executable identity.
3. Reproduce the smallest relevant failure.
4. Isolate implementation, test, or environmental causes.
5. Correct authorized defects.
6. Rerun affected verification.
7. Expand to relevant regression boundaries.

Never obtain artificial success by disabling tests, weakening assertions, suppressing diagnostics, indiscriminately updating dependencies, substituting executables without disclosure, or treating missing prerequisites as successful verification.

## 9. Reporting

Report applicable:

- Executed commands, packages, targets, features, and profiles.
- Implementation revision and executable identity.
- Process exit statuses.
- Passed, failed, ignored, and filtered test counts.
- Compilation, formatting, and Clippy outcomes.
- Unexecuted requirements, missing prerequisites, and limitations.

Distinguish `compiled`, `executed`, `passed`, `failed`, `ignored`, `filtered`, `blocked`, and `not run`.

Do not count repeated identical cases as additional unique behavioral coverage. Successful commands executing no relevant tests do not satisfy behavioral verification.

Reuse existing task reports rather than introducing a separate reporting system.

## Core Invariant

Minimize verification cost subject to establishing all affected
correctness and compatibility guarantees. Preserve reproducibility
without unnecessary compilation, execution, or infrastructure.
