# Python Testing & Verification

## 1. Execution Policy

Use native pytest, Ruff, Pyright, and the existing locked Python environment. Select the smallest meaningful verification boundary; expand according to affected contracts, dependants, integration boundaries, and correctness risks.

Current repository configuration:

~~~text
forge/
├── pyproject.toml
├── uv.lock
└── tests/
    ├── unit/
    └── integration/
~~~

Inspect authoritative configuration before execution. Adapt to future Forge and Workshop package boundaries without assuming package paths, dependency groups, or test locations.

| Tool | Responsibility |
|---|---|
| `uv` | Environment and dependency management |
| pytest | Behavioral verification |
| pytest-asyncio | Asynchronous verification |
| Ruff | Formatting and linting |
| Pyright | Static type checking |
| PyArrow / Polars | Columnar and dataset verification |

Current dependency groups:

| Group | Dependencies |
|---|---|
| `dev` | pytest, pytest-asyncio, Ruff, Pyright |
| `lab` | PyArrow, Polars, JupyterLab, ipykernel |

Use `dev` ordinarily; include `lab` when scientific or columnar dependencies are required. Forge currently requires Python >=3.12; Ruff and Pyright target Python 3.12.

Use `--locked`. Do not modify dependency declarations, lockfiles, or Python versions merely to resolve verification failures. Avoid independent environments, redundant synchronization, unnecessary dependency groups, and additional execution frameworks.

Commands assume repository-root execution and Bash syntax. Preserve failure propagation with `set -o pipefail`. Agents may omit `cpout` when execution infrastructure captures output and exit statuses. Never pipe interactive commands or machine-readable artifact output.

Coordinate synchronization when concurrent workers share an environment.

## 2. Verification Profiles

| Profile | Application | Scope |
|---|---|---|
| Focused | Ordinary development | Affected modules, exact regressions, formatting, linting, focused typing |
| Standard | Implementation acceptance | Relevant unit/integration tests, Ruff, strict Pyright, regressions, applicable cross-language verification |
| Full | Shared contracts or architectural changes | Broad portable suites, affected dependants, project-level typing, formatting/linting, representative workflows |

Select applicable checks rather than mechanically executing every command.

Full verification does not authorize database provisioning, real network testing, large recorded workloads, or complete model-training campaigns.

## 3. Native Verification Commands

Resolve actual paths and dependency groups.

~~~bash
set -o pipefail

PROJECT=forge
CONFIG="$PROJECT/pyproject.toml"
G=(--group dev)

# Include when required:
# G+=(--group lab)

RUN=(uv run --project "$PROJECT" --locked "${G[@]}")
PT=("${RUN[@]}" pytest -c "$CONFIG")
~~~

Reconstruct `RUN` and `PT` after changing dependency groups.

### Environment

~~~bash
uv sync --project "$PROJECT" --locked "${G[@]}" 2>&1 | cpout
"${RUN[@]}" python --version | cpout
~~~

Synchronize or inspect the interpreter only when necessary.

### Behavioral Verification

~~~bash
# Focused module or directory
"${PT[@]}" "$TEST_PATH" 2>&1 | cpout

# Exact test
"${PT[@]}" "$TEST_FILE::$TEST_NAME" 2>&1 | cpout

# Name expression
"${PT[@]}" "$TEST_PATH" -k "$TEST_EXPRESSION" 2>&1 | cpout

# Collection
"${PT[@]}" "$TEST_PATH" --collect-only -q 2>&1 | cpout

# Broader unit verification
"${PT[@]}" "$PROJECT/tests/unit/" 2>&1 | cpout

# Portable candidate selection
"${PT[@]}" "$PROJECT/tests/" \
    -m "not database and not network and not engine and not terminal" \
    2>&1 | cpout
~~~

Inspect actual fixtures and prerequisites, including collection hooks. Test collection imports modules and may execute hooks; successful collection is not behavioral verification.

Current markers:

| Marker | Meaning |
|---|---|
| `integration` | Component integration |
| `database` | Configured testing database |
| `network` | Explicitly enabled external-network verification |
| `engine` | Actual Rust executables |
| `terminal` | Terminal or PTY interaction |

Markers classify tests; they are not security boundaries. Unmarked tests and tests under `unit/` may require external resources. Some marked tests may be portable. Do not silently exclude required verification.

### Formatting, Linting & Typing

~~~bash
"${RUN[@]}" ruff format --check "$SOURCE_PATH" 2>&1 | cpout
"${RUN[@]}" ruff check "$SOURCE_PATH" 2>&1 | cpout
"${RUN[@]}" pyright -p "$CONFIG" "$SOURCE_PATH" 2>&1 | cpout

# Project-level typing
"${RUN[@]}" pyright -p "$CONFIG" 2>&1 | cpout
~~~

Apply formatting or automated fixes only within authorized scope and with understood effects. Include affected tests. Preserve unrelated user modifications.

Forge's current Pyright configuration references a repository-root `.venv`, whereas uv normally uses `forge/.venv`. When necessary, select the verified actual interpreter:

~~~bash
"${RUN[@]}" pyright -p "$CONFIG" \
    --pythonpath "$PWD/forge/.venv/bin/python" \
    "$SOURCE_PATH" 2>&1 | cpout
~~~

Preserve strict typing. Resolve introduced errors without replacing meaningful types with `Any`, broad casts, unnecessary suppressions, or disabled lint rules. Distinguish introduced failures from pre-existing failures.

## 4. Test Design

Preserve existing pytest organization:

~~~text
tests/
├── unit/<component>/
└── integration/<boundary>/
~~~

Organize tests around behavioral responsibilities. Use descriptive names, nearby fixtures, and `conftest.py` for genuine reuse. Avoid excessive test-file fragmentation and universal fixture-management frameworks.

### Behavioral Cases & Assertions

- Use `pytest.mark.parametrize` for repeated behavioral cases.
- Derive expected values independently of the implementation.
- Separate distinct guarantees; use descriptive parameter identifiers when needed.
- Avoid Cartesian products without meaningful additional coverage.
- Use `pytest.raises` with appropriate exception categories; match messages only when contractually relevant.
- Verify state preservation or invalidation after rejection.
- Do not catch unrelated exceptions merely to satisfy tests.

### Fixtures & Resources

| Fixture | Responsibility |
|---|---|
| `tmp_path` | Isolated temporary filesystem |
| `monkeypatch` | Controlled dependency/environment replacement |
| `capsys` | Console output |
| `caplog` | Logging |
| Local fixtures | Reusable component initialization |

Prefer automatically managed temporary resources. Account for pytest's configured temporary-directory retention. Do not permanently retain artifacts from every successful test.

Serialization requires independent format/content assertions: writer-reader round trips may preserve shared defects.

### Asynchronous Verification

Use existing pytest-asyncio configuration: strict mode and function-scoped asynchronous fixture loops.

Use `@pytest.mark.asyncio` for asynchronous cases and `pytest_asyncio.fixture` for asynchronous fixtures. Prefer explicit synchronization over arbitrary sleeps; bound potentially hanging operations and verify cleanup of tasks, connections, and resources.

Do not introduce asynchronous execution into synchronous components solely for testing.

### Mocking

Mock meaningful external boundaries: HTTP, subprocess invocation, environment, clocks, service failures, and source discovery.

Prefer actual computational implementations when inexpensive. Never mock the behavior under verification.

Mocked subprocess invocation does not establish executable correctness; mocked database responses do not establish PostgreSQL transaction or constraint semantics.

## 5. Component & Interface Verification

### Providers & HTTP

Current regression location:

~~~text
forge/tests/unit/historical/archives/
├── fixtures/
└── test_source_regressions.py
~~~

Use sanitized fixtures and controlled transports.

Verify URL/parameter construction, archive discovery, pagination, dates/intervals, malformed responses, provider failures, and market/instrument selection.

Real external requests require authorized network verification scope.

### CLI

Prefer direct invocation and existing CLI fixtures.

Verify argument parsing, configuration selection, exit status, structured output, diagnostics, invoked execution boundaries, and expected side effects.

Representative integration targets:

~~~text
forge/tests/integration/cli/test_config.py
forge/tests/integration/cli/test_merge.py
~~~

Inspect actual infrastructure requirements. Distinguish command invocation from complete workflow verification.

### TUI

Use existing Textual testing facilities and deterministic application state.

Verify screen transitions, navigation, keyboard actions, selection, filtering, configuration editing, command dispatch, error presentation, cancellation, and state refresh.

Prefer focused interaction tests over broad visual snapshots. Avoid incidental widget-position assertions unless explicitly required.

Use PTY integration only when actual terminal behavior is under verification. Keep ordinary portable tests noninteractive.

## 6. Database Verification

Use exclusively the configured MarketForge testing database and existing guarded connection mechanisms.

Current configuration:

~~~text
Database: marketforge_test
Purpose marker: testing
Credential key: TEST_DATABASE_KEY
Credential file: .secrets/postgres.env
~~~

Verify identity and testing purpose before operations. Inspect fixtures requiring `TEST_DATABASE_KEY` in the environment. Never substitute production credentials/resources or expose credentials and connection strings.

### Preparation

~~~bash
uv run --project forge --locked \
    mf database status --testing 2>&1 | cpout

# Only when explicitly authorized:
uv run --project forge --locked \
    mf database migrate --testing 2>&1 | cpout
~~~

Inspect current setup documentation before provisioning or migration. Persistent infrastructure modifications require authorization and necessity.

Never automatically provision, reset, migrate, or delete databases to resolve missing prerequisites. Report unavailable infrastructure as a verification limitation.

### Isolation

| Mechanism | Applicable boundary |
|---|---|
| Transaction rollback | Operations sharing the same transaction |
| Test-owned schemas | Independent connections and subprocess integration |
| Dedicated testing database | Database-level verification |

Reuse existing guarded fixtures. Current integration fixtures support transaction rollback; complete workflow integration additionally uses test-owned schemas.

Rollback does not protect operations through independent connections. Verify ownership before cleanup. Never delete shared or production resources.

## 7. Cross-Language & Workflow Verification

### Python-to-Rust Integration

Use freshly built, compatible Rust executables for actual integration.

Current conversion regression:

~~~bash
cargo build --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --bin marketforge-convert 2>&1 | cpout
~~~

After successful compilation, with `dev` and `lab` enabled:

~~~bash
MARKETFORGE_TEST_CONVERT_BINARY="$PWD/engine/target/debug/marketforge-convert" \
"${PT[@]}" \
    forge/tests/unit/historical/conversion/test_conversion.py \
    -k forge_prepared_job_runs_in_real_engine \
    2>&1 | cpout
~~~

Resolve actual executable paths, including custom Cargo target directories. Verify revision and feature configuration. Never silently substitute older installed executables.

The representative conversion test uses controlled synthetic inputs. Distinguish mocked invocation, executable acceptance, and actual output correctness.

### Complete Forge Workflow

Requires explicit opt-in and established prerequisites:

- Guarded testing database and schema-creation privileges.
- Fresh compatible normalization executable.
- Historical runtime configuration and normalization profiles.
- Isolated output directories.

Representative synthetic workflow, with `dev` and `lab` enabled:

~~~bash
MARKETFORGE_FORGE_INTEGRATION=1 \
"${PT[@]}" \
    forge/tests/integration/forge_workflow/test_workflow.py::test_trade_depth_registration_prepare_edit_execute_retry \
    2>&1 | cpout
~~~

The fixture supports executable selection through `MARKETFORGE_TEST_NORMALIZE_BINARY`.

Do not enable the complete workflow suite indiscriminately. Some cases require recorded external datasets or retain additional generated outputs. Execute the smallest relevant workflow.

Repository-specific commands remain subordinate to current manifests and fixtures.

## 8. Scientific & Financial Verification

### Dataset Contracts

Use existing PyArrow and Polars dependencies through `lab`.

Current test location:

~~~text
forge/tests/unit/datasets/
~~~

Verify applicable:

- Column names/types, timestamp units/precision, decimal precision.
- Null semantics, event ordering, instrument/stream identity.
- Financial quantity denominations, source provenance, manifest consistency.

Prefer small generated datasets with independently established expected values. Successful DataFrame loading or matching row counts alone are insufficient.

Avoid floating-point conversion where exact financial representation is required.

### Numerical Correctness

Use independently established mathematical expectations through exact arithmetic, hand-calculated cases, `decimal.Decimal`, `fractions.Fraction`, validated reference implementations, differential comparison, invariants, and metamorphic testing.

Use exact equality for exact numerical contracts. Floating-point comparisons require contract-specific justified relative and absolute tolerances, e.g. `math.isclose`.

Never introduce universal floating-point tolerances.

### Financial Features & Research

| Domain | Required applicable guarantees |
|---|---|
| Financial features | Mathematical definition, numerical representation, window boundaries, initialization/warm-up, missing observations, temporal alignment, information availability, historical/live equivalence |
| Research pipelines | Chronological splitting, feature/target alignment, future-data leakage prevention, transformation fitting restricted to authorized training data, reproducible configuration, correct evaluation metrics |

Distinguish software correctness from empirical validity. Passing tests do not establish predictive power; favorable model performance does not establish mathematical correctness.

Keep full training and extensive backtesting outside ordinary software verification.

## 9. Diagnostics, Parallelism & Performance

### Diagnostics

Use ordinary captured execution by default. Expand diagnostics only when investigating failures.

| pytest option | Purpose |
|---|---|
| `-q` / `-v` | Concise output / detailed case identities |
| `-x` / `--maxfail=N` | Bound failures |
| `--tb=short` | Concise tracebacks |
| `-s` | Disable output capture |
| `-ra` | Additional test outcomes |
| `--durations=N` | Identify slow tests |
| `--collect-only` | Discovery |

Avoid extensive diagnostics for successful routine verification.

### Parallel Execution

Use ordinary pytest execution unless parallelism offers meaningful benefits and tests support safe isolation.

Coordinate database schemas, temporary resources, executable builds, environments, filesystem outputs, and external connection budgets.

Do not introduce parallel execution dependencies merely because suites are large. Do not conceal isolation defects through permanent serialization.

### Performance

Use dedicated measurement mechanisms, such as `time.perf_counter_ns`, with repeated representative workloads, appropriate warm-up, explicit measurement boundaries, and controlled conditions.

Ordinary pytest duration is not reliable production performance evidence. Use dedicated performance verification for optimization comparisons.

Optional tools:

| Tool | Purpose |
|---|---|
| Hypothesis | Property-based testing |
| pytest-cov | Coverage |
| pytest-xdist | Parallel execution |
| pytest-benchmark | Benchmark integration |
| pyperf | Controlled performance measurement |
| cProfile | CPU profiling |
| tracemalloc | Allocation investigation |

Inspect existing tooling before introducing dependencies. Prefer standard facilities when sufficient. Keep specialized verification dependencies outside production requirements where practical.

## 10. Failure Investigation

1. Inspect actual failure diagnostics.
2. Confirm interpreter, dependencies, configuration, and test selection.
3. Reproduce the smallest relevant failure.
4. Isolate implementation, test, or environmental causes.
5. Correct authorized defects.
6. Rerun affected verification.
7. Expand to relevant regression boundaries.

Never obtain artificial success by disabling tests, weakening assertions, introducing broad type suppressions, indiscriminately updating dependencies, substituting mocks for required integration, or treating skipped tests as successful verification.

Preserve unrelated user modifications.

## 11. Reporting

Report actual applicable:

- Commands, dependency groups, interpreter, and implementation revision.
- Selected test paths, markers, and process exit statuses.
- Passed, failed, skipped, and deselected test counts.
- Formatting, linting, and strict type-checking outcomes.
- Actual executable and infrastructure dependencies.
- Missing prerequisites, unexecuted requirements, and remaining limitations.

Distinguish `passed`, `failed`, `skipped`, `deselected`, `blocked`, and `not executed`.

Do not claim complete verification when required integration tests were skipped or unavailable.

Reuse existing task reports rather than introducing a separate Python verification reporting system.

## Core Invariant

Minimize verification cost subject to establishing all affected
software, scientific, financial, and integration guarantees.
Preserve reproducibility, isolation, and correctness without
unnecessary testing infrastructure.
