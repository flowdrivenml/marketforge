# Python Testing & Verification

## 1. Purpose

Verify Python implementation correctness using the existing
MarketForge development environment and native testing tools.

Keep verification focused, reproducible, and proportional
to the affected functionality.

Use existing project configuration rather than introducing
independent testing environments or execution frameworks.

## 2. Repository Configuration

The current Forge configuration includes:

~~~text
forge/
├── pyproject.toml
├── uv.lock
└── tests/
    ├── unit/
    └── integration/
~~~

Current development tools:

| Tool | Responsibility |
|---|---|
| `uv` | Environment and dependency management |
| pytest | Test discovery and execution |
| pytest-asyncio | Asynchronous test execution |
| Ruff | Formatting and linting |
| Pyright | Static type checking |
| PyArrow | Columnar data verification |
| Polars | DataFrame and dataset verification |

Inspect the actual project configuration before execution.

Adapt commands when Forge or Workshop package organization changes.

Do not assume future package paths or dependency groups.

## 3. Development Environment

Use the existing project environment and locked dependencies.

The current Forge project defines:

| Dependency Group | Purpose |
|---|---|
| `dev` | pytest, pytest-asyncio, Ruff, Pyright |
| `lab` | PyArrow, Polars, JupyterLab, ipykernel |

Use `dev` for ordinary Python development.

Include `lab` when selected functionality requires scientific
or columnar data dependencies.

Do not unnecessarily synchronize or install every available
dependency group.

Use `--locked` to prevent unintended dependency resolution changes.

Do not modify `pyproject.toml`, `uv.lock`, or the Python version
merely to resolve an ordinary verification failure.

## 4. Command Execution

Commands assume execution from the repository root.

Use Bash-compatible syntax and preserve command failure propagation
when piping output:

~~~bash
set -o pipefail
~~~

Terminal examples use `cpout`.

Agents may execute commands directly when their environment
already captures output and process exit statuses.

Do not pipe interactive commands or machine-readable artifact output.

Coordinate environment synchronization when concurrent workers
share the same Python environment.

## 5. Environment Preparation

When environment preparation is necessary:

~~~bash
uv sync --project forge --locked --group dev 2>&1 | cpout
~~~

For scientific and dataset development:

~~~bash
uv sync --project forge --locked \
    --group dev \
    --group lab 2>&1 | cpout
~~~

Do not repeatedly synchronize an already suitable environment
unless dependency requirements change.

Verify the selected interpreter when necessary:

~~~bash
uv run --project forge --locked python --version | cpout
~~~

The current Forge configuration requires Python 3.12 or newer,
while Ruff and Pyright target Python 3.12.

Preserve compatibility with the declared project requirements.

## 6. Unit Tests

Use pytest with the authoritative project configuration.

Run a focused test module:

~~~bash
uv run --project forge --locked --group dev \
    pytest -c forge/pyproject.toml \
    forge/tests/unit/historical/archives/test_source_regressions.py \
    2>&1 | cpout
~~~

For dataset verification:

~~~bash
uv run --project forge --locked --group dev --group lab \
    pytest -c forge/pyproject.toml \
    forge/tests/unit/datasets/ 2>&1 | cpout
~~~

For broader unit verification:

~~~bash
uv run --project forge --locked --group dev --group lab \
    pytest -c forge/pyproject.toml \
    forge/tests/unit/ 2>&1 | cpout
~~~

Inspect selected fixtures and prerequisites.

A test located under `unit/` is not necessarily independent
of external executables or other resources.

## 7. Test Selection

Select the smallest relevant test boundary.

### Exact Test

~~~bash
uv run --project forge --locked --group dev \
    pytest -c forge/pyproject.toml \
    "$TEST_FILE::$TEST_NAME" 2>&1 | cpout
~~~

### Name Expression

~~~bash
uv run --project forge --locked --group dev \
    pytest -c forge/pyproject.toml \
    "$TEST_PATH" \
    -k "$TEST_EXPRESSION" 2>&1 | cpout
~~~

### Test Discovery

~~~bash
uv run --project forge --locked --group dev \
    pytest -c forge/pyproject.toml \
    "$TEST_PATH" \
    --collect-only -q 2>&1 | cpout
~~~

Resolve actual paths and test names before execution.

Test collection imports test modules and may execute
collection hooks.

Inspect prerequisites before collecting unfamiliar suites.

Successful collection does not establish test correctness.

## 8. Test Markers

The current Forge configuration defines:

| Marker | Meaning |
|---|---|
| `integration` | Component integration |
| `database` | Requires the configured testing database |
| `network` | Explicitly enabled external-network verification |
| `engine` | Requires real Rust Engine executables |
| `terminal` | Requires terminal or PTY interaction |

Use marker expressions when they accurately describe
the selected test population.

Illustrative portable selection:

~~~bash
uv run --project forge --locked --group dev --group lab \
    pytest -c forge/pyproject.toml \
    forge/tests/ \
    -m "not database and not network and not engine and not terminal" \
    2>&1 | cpout
~~~

Inspect actual tests before relying on marker exclusions.

Markers are classification mechanisms, not security boundaries.

Unmarked tests may still require external resources.

Some marked tests may be entirely portable.

Do not silently exclude required verification.

## 9. Formatting

Check formatting for affected paths:

~~~bash
uv run --project forge --locked --group dev \
    ruff format --check "$SOURCE_PATH" 2>&1 | cpout
~~~

Apply formatting only within the authorized modification scope:

~~~bash
uv run --project forge --locked --group dev \
    ruff format "$SOURCE_PATH" 2>&1 | cpout
~~~

Preserve existing unrelated changes.

Do not reformat the entire repository for a localized correction.

## 10. Linting

Run Ruff using the existing configuration:

~~~bash
uv run --project forge --locked --group dev \
    ruff check "$SOURCE_PATH" 2>&1 | cpout
~~~

Include affected tests when test code changes.

Apply automated fixes only when their effects are understood
and remain within the authorized scope.

Do not disable lint rules merely to obtain passing verification.

Distinguish introduced lint failures from existing failures.

## 11. Static Type Checking

Use the project's strict Pyright configuration.

Focused verification:

~~~bash
uv run --project forge --locked --group dev \
    pyright -p forge/pyproject.toml \
    "$SOURCE_PATH" 2>&1 | cpout
~~~

Broader verification:

~~~bash
uv run --project forge --locked --group dev --group lab \
    pyright -p forge/pyproject.toml 2>&1 | cpout
~~~

The current configuration references a repository-root `.venv`,
while uv normally uses `forge/.venv`.

When necessary, explicitly select the actual project interpreter:

~~~bash
uv run --project forge --locked --group dev --group lab \
    pyright -p forge/pyproject.toml \
    --pythonpath "$PWD/forge/.venv/bin/python" \
    "$SOURCE_PATH" 2>&1 | cpout
~~~

Use this interpreter path only when it corresponds to the
actual environment.

Resolve introduced type errors.

Do not replace meaningful types with `Any`, broad casts,
or unnecessary type suppressions merely to satisfy Pyright.

## 12. Python Test Organization

Follow the existing pytest organization.

~~~text
tests/
├── unit/
│   └── <component>/
└── integration/
    └── <boundary>/
~~~

Organize tests around behavioral responsibilities.

Use nearby fixtures and `conftest.py` files when they provide
genuine reuse.

Prefer descriptive test names.

Avoid creating a separate file for every trivial function.

Do not introduce a universal fixture-management framework.

## 13. Parameterized Testing

Use pytest parameterization for repeated behavioral cases.

Illustrative example:

~~~python
import pytest


@pytest.mark.parametrize(
    ("price", "quantity", "expected"),
    [
        (100, 2, 200),
        (50, 4, 200),
        (25, 0, 0),
    ],
)
def test_quote_quantity(
    price: int,
    quantity: int,
    expected: int,
) -> None:
    assert calculate_quote_quantity(price, quantity) == expected
~~~

Derive expectations independently.

Keep distinct behavioral requirements separate.

Use descriptive parameter identifiers when case identity
would otherwise be unclear.

Avoid large Cartesian products without meaningful
additional verification.

## 14. Fixtures & Temporary Resources

Prefer native pytest facilities.

| Fixture | Responsibility |
|---|---|
| `tmp_path` | Isolated temporary filesystem |
| `monkeypatch` | Controlled environment and dependency replacement |
| `capsys` | Captured console output |
| `caplog` | Captured logging |
| Local fixtures | Reusable component initialization |

Illustrative example:

~~~python
from pathlib import Path


def test_output_creation(tmp_path: Path) -> None:
    output = tmp_path / "result.json"

    write_result(output, {"events": 10})

    assert output.is_file()
    assert read_result(output) == {"events": 10}
~~~

Use independent format or content assertions when testing
serialization semantics.

A writer-reader round trip alone may preserve shared defects.

Prefer automatically managed temporary resources.

Note that pytest may retain recent temporary directories
according to its configured retention policy.

Do not introduce permanent artifact retention for every
ordinary successful test.

## 15. Exception Testing

Verify meaningful error behavior.

Illustrative example:

~~~python
import pytest


def test_rejects_negative_window() -> None:
    with pytest.raises(ValueError):
        create_window(size=-1)
~~~

Prefer structured error categories where available.

Use message matching only when relevant to the guarantee.

Verify state preservation or invalidation after rejection
when applicable.

Do not catch unrelated exceptions merely to satisfy a test.

## 16. Asynchronous Testing

Use existing pytest-asyncio configuration.

Forge currently uses strict asynchronous test mode and
function-scoped asynchronous fixture loops.

Illustrative example:

~~~python
import pytest


@pytest.mark.asyncio
async def test_consumer_receives_observation() -> None:
    consumer = make_test_consumer()

    await consumer.submit({"price": 100})

    observation = await consumer.receive()

    assert observation["price"] == 100
~~~

Use `pytest_asyncio.fixture` for asynchronous fixtures
under strict mode.

Prefer explicit synchronization over arbitrary sleeps.

Bound operations that could otherwise hang.

Verify cleanup of test-owned tasks, connections, and resources.

Do not introduce asynchronous execution into synchronous
computational components solely for testing.

## 17. Mocking & Dependency Replacement

Use mocks at meaningful external boundaries.

Suitable examples include:

- HTTP responses.
- External process invocation.
- Environment variables.
- Clocks.
- External service failures.
- Controlled source discovery.

Prefer actual computational implementations when inexpensive.

Do not mock the function or component whose behavior is
under verification.

Mocked subprocess tests establish invocation behavior,
not Rust executable correctness.

Mocked database responses do not establish PostgreSQL
transaction or constraint semantics.

## 18. Provider & HTTP Verification

Prefer controlled provider responses.

Existing provider fixtures are located under:

~~~text
forge/tests/unit/historical/archives/fixtures/
~~~

Representative regression command:

~~~bash
uv run --project forge --locked --group dev \
    pytest -c forge/pyproject.toml \
    forge/tests/unit/historical/archives/test_source_regressions.py \
    2>&1 | cpout
~~~

Verify applicable:

- URL and parameter construction.
- Archive discovery.
- Pagination.
- Date and interval interpretation.
- Malformed responses.
- Provider error behavior.
- Market and instrument selection.

Use sanitized fixtures and controlled transports.

Real external requests require an authorized network
verification scope.

## 19. CLI Verification

Prefer direct command invocation or existing CLI test
fixtures for ordinary command behavior.

Verify applicable:

- Argument parsing.
- Configuration selection.
- Exit status.
- Structured output.
- Error diagnostics.
- Invoked execution boundaries.
- Expected side effects.

Current representative tests:

~~~bash
uv run --project forge --locked --group dev --group lab \
    pytest -c forge/pyproject.toml \
    forge/tests/integration/cli/test_config.py \
    forge/tests/integration/cli/test_merge.py \
    2>&1 | cpout
~~~

Do not assume all CLI integration tests have identical
infrastructure requirements.

Inspect fixtures before execution.

Distinguish command invocation tests from complete
execution-workflow verification.

## 20. TUI Verification

Use the existing Textual testing facilities and project
TUI conventions.

Prefer controlled application state and deterministic
interaction scenarios.

Verify applicable:

- Screen transitions.
- Navigation.
- Keyboard actions.
- Selection behavior.
- Filtering.
- Configuration editing.
- Command dispatch.
- Error presentation.
- Cancellation.
- State refresh.

Use focused interaction tests rather than broad
visual-output snapshots.

Avoid asserting incidental widget positions or presentation
details unless they represent explicit UI requirements.

Use PTY integration only when actual terminal behavior
is the guarantee under verification.

Do not introduce interactive terminal requirements into
ordinary portable tests.

## 21. Testing Database

Use only the explicitly configured MarketForge testing database.

Current configuration:

~~~text
Database: marketforge_test
Purpose marker: testing
Credential key: TEST_DATABASE_KEY
Credential file: .secrets/postgres.env
~~~

Use existing guarded database connection mechanisms.

Never substitute production credentials or production
database resources.

Some pytest fixtures explicitly require `TEST_DATABASE_KEY`
in the environment.

Inspect the selected fixture.

Do not print connection strings, credentials, or
sensitive configuration in test output.

## 22. Database Preparation

Database preparation may create or modify persistent
testing infrastructure.

Perform it only when authorized and required.

Inspect the current setup guide before provisioning
or migrating testing resources.

Existing testing registry commands:

~~~bash
uv run --project forge --locked \
    mf database status --testing 2>&1 | cpout
~~~

When migration is explicitly authorized:

~~~bash
uv run --project forge --locked \
    mf database migrate --testing 2>&1 | cpout
~~~

Verify the database identity and testing purpose marker.

Do not automatically provision, reset, migrate, or delete
databases merely because a test prerequisite is unavailable.

Report missing infrastructure as a verification limitation.

## 23. Database Isolation

Reuse existing database fixtures.

Select isolation according to the actual execution boundary.

| Mechanism | Appropriate Use |
|---|---|
| Transaction rollback | Operations using the same transaction |
| Test-owned schemas | Multiple connections and process integration |
| Dedicated testing database | Database-level verification |

The current Forge integration fixture provides guarded
database access with transaction rollback.

The Forge workflow integration additionally uses
test-owned schemas.

Do not assume transaction rollback protects operations
performed through independent connections.

Verify ownership before cleanup.

Never delete shared or production resources.

## 24. Python-to-Rust Integration

Use a freshly built Rust executable when verifying
actual cross-language execution.

Current conversion example:

~~~bash
cargo build --locked \
    --manifest-path engine/Cargo.toml \
    --features historical \
    --bin marketforge-convert 2>&1 | cpout
~~~

After successful compilation:

~~~bash
MARKETFORGE_TEST_CONVERT_BINARY="$PWD/engine/target/debug/marketforge-convert" \
uv run --project forge --locked --group dev --group lab \
    pytest -c forge/pyproject.toml \
    forge/tests/unit/historical/conversion/test_conversion.py \
    -k forge_prepared_job_runs_in_real_engine \
    2>&1 | cpout
~~~

Resolve the actual executable path when a custom
Cargo target directory is used.

Verify the build revision and feature configuration.

The selected test uses controlled synthetic inputs and
exercises the actual converter.

Do not silently substitute an older installed executable.

Distinguish mocked invocation from actual executable
acceptance and output correctness.

## 25. Complete Forge Workflow Verification

The existing Forge workflow integration requires
explicit opt-in.

Representative synthetic workflow:

~~~bash
MARKETFORGE_FORGE_INTEGRATION=1 \
uv run --project forge --locked --group dev --group lab \
    pytest -c forge/pyproject.toml \
    forge/tests/integration/forge_workflow/test_workflow.py::test_trade_depth_registration_prepare_edit_execute_retry \
    2>&1 | cpout
~~~

Establish prerequisites before execution:

- Guarded testing database.
- Required schema creation privileges.
- Fresh compatible normalization executable.
- Historical runtime configuration.
- Required normalization profiles.
- Isolated output directories.

The fixture supports an explicitly selected normalizer
through `MARKETFORGE_TEST_NORMALIZE_BINARY`.

Do not enable the complete workflow suite indiscriminately.

Some cases require external recorded datasets or retain
additional generated output.

Execute the smallest relevant workflow.

## 26. Dataset Verification

Use existing PyArrow and Polars dependencies when verifying
historical publications or scientific data processing.

Current representative command:

~~~bash
uv run --project forge --locked --group dev --group lab \
    pytest -c forge/pyproject.toml \
    forge/tests/unit/datasets/ 2>&1 | cpout
~~~

Verify applicable:

- Column names and types.
- Timestamp units and precision.
- Decimal precision.
- Null semantics.
- Event ordering.
- Instrument and stream identity.
- Financial quantity denominations.
- Source provenance.
- Manifest consistency.

Prefer small generated datasets with independently
established expected values.

Do not rely exclusively on successful DataFrame loading
or matching row counts.

Avoid unnecessary conversion to floating-point representations
when exact financial values are required.

## 27. Scientific & Numerical Verification

Use independently established mathematical expectations.

Applicable mechanisms include:

- Exact arithmetic.
- Hand-calculated examples.
- Python `decimal.Decimal`.
- Python `fractions.Fraction`.
- Independently validated scientific implementations.
- Differential comparison.
- Mathematical invariants.
- Metamorphic testing.

Use exact equality for exact numerical contracts.

For floating-point calculations, use justified tolerances.

Illustrative example:

~~~python
import math


def test_population_variance() -> None:
    observations = [2.0, 4.0, 6.0]
    expected = 8.0 / 3.0

    actual = population_variance(observations)

    assert math.isclose(
        actual,
        expected,
        rel_tol=VARIANCE_REL_TOL,
        abs_tol=VARIANCE_ABS_TOL,
    )
~~~

Tolerance constants must follow the actual
numerical contract.

Do not introduce a universal floating-point tolerance.

## 28. Financial Feature & Research Verification

Distinguish software correctness from empirical
research validity.

For financial features, verify applicable:

- Mathematical definition.
- Numerical representation.
- Window boundaries.
- Initialization and warm-up.
- Missing observations.
- Temporal alignment.
- Information availability.
- Historical-to-live equivalence.

For research pipelines, verify applicable:

- Chronological data splitting.
- Feature and target alignment.
- Prevention of future-data leakage.
- Transformation fitting on authorized training data.
- Reproducible experiment configuration.
- Correct evaluation metric calculations.

A passing software test does not establish that a
financial feature is predictive.

Favorable model performance does not establish that
the implementation is mathematically correct.

Keep full model training and extensive backtesting
outside ordinary software verification.

## 29. Test Diagnostics

Expose additional information only when necessary.

Useful pytest options:

| Option | Purpose |
|---|---|
| `-q` | Concise output |
| `-v` | Detailed case identities |
| `-x` | Stop after the first failure |
| `--maxfail=N` | Bound failure count |
| `--tb=short` | Concise failure tracebacks |
| `-s` | Disable output capture |
| `-ra` | Report additional test outcomes |
| `--durations=N` | Identify slow tests |
| `--collect-only` | Inspect test discovery |

Example failure investigation:

~~~bash
uv run --project forge --locked --group dev \
    pytest -c forge/pyproject.toml \
    "$TEST_PATH" \
    -x --tb=short 2>&1 | cpout
~~~

Use ordinary captured execution by default.

Do not produce extensive diagnostic output for
successful routine verification.

## 30. Parallel Testing

Use ordinary pytest execution by default.

Introduce parallel execution only when it provides
meaningful benefits and tests support safe isolation.

Coordinate:

- Testing database schemas.
- Temporary resources.
- Shared executables.
- Python environments.
- Filesystem outputs.
- External connection budgets.

Tools such as pytest-xdist are optional.

Do not introduce parallel execution dependencies merely
because the test suite contains many tests.

Do not conceal isolation defects by permanently
serializing otherwise independent tests.

## 31. Optional Specialized Tools

Potential additional tools include:

| Tool | Purpose |
|---|---|
| Hypothesis | Property-based testing |
| pytest-cov | Coverage investigation |
| pytest-xdist | Parallel test execution |
| pytest-benchmark | Benchmark integration |
| pyperf | Controlled Python performance measurements |
| cProfile | Standard-library CPU profiling |
| tracemalloc | Python allocation investigation |

These are optional, not mandatory Forge dependencies.

Inspect existing tooling before introducing new packages.

Prefer standard language facilities when sufficient.

Keep specialized testing dependencies outside
production requirements where practical.

## 32. Performance Verification

Use dedicated measurement mechanisms when investigating
Python performance.

For ordinary computational measurements, Python provides:

~~~python
from time import perf_counter_ns


started = perf_counter_ns()
result = operation()
elapsed_ns = perf_counter_ns() - started
~~~

This illustrates elapsed-time measurement, not a complete
benchmark methodology.

Use repeated representative measurements, appropriate warm-up,
controlled workloads, and explicit measurement boundaries.

Do not interpret ordinary pytest duration as reliable
production performance evidence.

Use dedicated performance verification for meaningful
optimization comparisons.

## 33. Verification Profiles

### Focused

Select applicable:

- Affected test module.
- Exact regression cases.
- Relevant formatting and lint checks.
- Focused type checking.

Use during ordinary development.

### Standard

Select applicable:

- Relevant unit tests.
- Affected integration boundaries.
- Ruff formatting and linting.
- Strict Pyright verification.
- Important regressions.
- Applicable cross-language verification.

Use before accepting completed implementation.

### Full

Expand to applicable:

- Broad portable unit and integration suites.
- Shared interfaces and affected dependants.
- Broader formatting and linting.
- Project-level static type checking.
- Representative system workflows.

Full portable verification does not independently authorize
database provisioning, real network testing, large recorded
workloads, or complete model-training campaigns.

## 34. Failure Investigation

When Python verification fails:

1. Inspect the actual failure.
2. Confirm the selected interpreter and dependencies.
3. Confirm the intended tests were selected.
4. Reproduce the smallest relevant failure.
5. Identify implementation, test, or environment responsibility.
6. Correct authorized defects.
7. Repeat affected verification.
8. Expand to relevant regression boundaries.

Do not:

- Disable failing tests to obtain passing results.
- Weaken meaningful assertions.
- Introduce broad type suppressions.
- Update dependencies indiscriminately.
- Substitute mocks for required integration verification.
- Treat skipped tests as successful verification.

Preserve existing unrelated user changes.

## 35. Reporting

Report actual applicable:

- Verification commands.
- Dependency groups.
- Python environment.
- Implementation revision.
- Selected test paths and markers.
- Process exit statuses.
- Passed, failed, skipped, and deselected tests.
- Formatting results.
- Lint results.
- Type-checking results.
- Actual executable and infrastructure dependencies.
- Remaining limitations.

Distinguish:

- Passed verification.
- Failed verification.
- Skipped verification.
- Unavailable prerequisites.
- Tests not selected.
- Tests not executed.

Do not claim complete verification when required
integration tests were skipped.

Reuse existing task reports instead of introducing a
separate Python verification reporting system.

## Core Principle

Use native pytest, Ruff, Pyright, and the existing
locked Python environment.

Select the smallest meaningful verification boundary,
expand according to actual correctness risks, and
preserve scientific and financial semantics without
unnecessary testing infrastructure.
