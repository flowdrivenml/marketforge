# Testing

Choose the smallest test that crosses the boundary you changed. Commands on this page start at the checkout root unless noted.

| Change | Focused starting point | What it establishes |
| --- | --- | --- |
| Provider requests and archive discovery | `forge/tests/unit/historical/archives/test_source_regressions.py` | Scope, intervals and rejection of malformed listings with controlled HTTP responses |
| Forge CLI, job preparation and managed installation | `forge/tests/integration/cli/test_config.py`, `forge/tests/integration/cli/test_merge.py`, `forge/tests/unit/historical/{conversion,engine}/` | Command behavior, artifact retention and handoff structure under test-controlled inputs |
| Profile interpretation and historical normalization | Cargo target `historical_normalize`, filter `profiles::` or the relevant worker test | The parser, compiler or processing behavior selected by the test |
| Exact depth boundaries and source order | Cargo target `historical_normalize`, filter `depth_boundary::`, plus relevant CSV/depth tests | Boundary state and fingerprint semantics. Decode and replay tests exercise additional invariants |
| Merge or conversion validation and persistence | Cargo targets `historical_merge` and `historical_convert` | Engine behavior under generated or explicitly selected committed inputs |
| Registry lineage, migrations, and cross-language execution | `forge/tests/integration/forge_workflow/test_workflow.py` | The selected real Forge/Rust/PostgreSQL scenario with fixture-owned schemas |
| Python publication discovery and readers | `forge/tests/unit/datasets/` | Manifest handling, provenance conflicts, timestamp and decimal fidelity, and selected-file inspection |
| Documentation | Strict Zensical build, link checker and browser preview | Site generation, available targets and rendered diagrams |

Inspect the selected test and its fixture before relying on it. A mocked Engine invocation can establish a CLI preflight branch. A real loader test can establish input acceptance. A committed publication assertion can establish the publication behavior it observes. Exact value and state assertions are still needed to prove data semantics.

## Focused commands

Use the environments in [Local development](setup.md). Python tests use the pytest configuration in `forge/pyproject.toml`. The lab group provides Arrow and Polars for dataset tests. The selected tests below use fixtures or mocks and require no external service. Three optional conversion cases skip unless you supply a fresh converter.

```bash
uv run --project forge --locked --group dev --group lab pytest -c forge/pyproject.toml \
  forge/tests/unit/historical/archives/test_source_regressions.py \
  forge/tests/unit/datasets forge/tests/unit/historical/conversion \
  forge/tests/integration/cli/test_config.py forge/tests/integration/cli/test_merge.py
```

To exercise the real converter with Forge-generated jobs and synthetic merge input, build the debug binary and opt in explicitly. These tests use temporary directories and substitute fixture discovery, so they exercise the process handoff and committed output without a database.

```bash
cargo build --locked --manifest-path engine/Cargo.toml --features historical,monitor-tui --bin marketforge-convert
MARKETFORGE_TEST_CONVERT_BINARY="$PWD/target/debug/marketforge-convert" \
  uv run --project forge --locked --group dev --group lab pytest -c forge/pyproject.toml \
  forge/tests/unit/historical/conversion/test_conversion.py -k forge_prepared_job_runs_in_real_engine
```

Use pytest `-k` to filter names or give an exact `path::test_name`. Check the test count, skips, and exit status. For a changed Python source, run the configured Ruff linter and formatter and strict Pyright on the affected paths. For example:

```bash
uv run --project forge --locked --group dev ruff check forge/historical/archives/sources
uv run --project forge --locked --group dev ruff format --check forge/historical/archives/sources
uv run --project forge --locked --group dev pyright -p forge/pyproject.toml forge/historical/archives/sources
```

Pyright's configuration targets Python 3.12 and names the repository-root `.venv`. If your project environment lives elsewhere, use Pyright's `--pythonpath` to point to that environment's interpreter, such as `forge/.venv/bin/python`.

For a Rust change, enable the feature gate of the affected target. These examples compile the requested features and run only the named test selection. Test-generated files use the fixture's temporary or retained output directories.

```bash
cargo fmt --manifest-path engine/Cargo.toml --all -- --check
cargo check --locked --manifest-path engine/Cargo.toml --features historical
cargo test --locked --manifest-path engine/Cargo.toml --features historical \
  --test historical_normalize depth_boundary::
cargo test --locked --manifest-path engine/Cargo.toml --features historical \
  --test historical_merge merge_depth_stream::
cargo test --locked --manifest-path engine/Cargo.toml --features historical \
  --test historical_convert portable::validation_cli_checks_inventory_and_planning_without_writing -- --exact
```

Cargo's name filter can select zero tests and still exit successfully. Confirm that the intended case ran. For a wider portable check, feature matrix, Clippy target selection, and per-case deadline tooling, start with the [bounded Rust verification guide](https://github.com/flowdrivenml/marketforge/blob/main/scripts/engine/testing/README.md). Run feature configurations in sequence when they share a Cargo target directory. Engine CLI harnesses can launch the binary at Cargo's stable path. The per-case supervisor lists unless passed `--run` and fails an empty runnable selection.

There is no checked-in CI workflow defining an additional required matrix in this checkout. Repository guidance calls for the applicable formatting, lint/type, and focused verification checks. Run opt-in network or recorded workloads deliberately. A marker or feature gate alone does not imply that an ignored case will run.

## Testing database and artifacts

The guarded CLI and shared fixture resolver use `TEST_DATABASE_KEY` first and can fall back to the same key in `.secrets/postgres.env`. The connection checks for `marketforge_test` and the `testing` purpose marker. Some pytest integration fixtures explicitly skip without the environment variable. Follow the [testing registry setup](setup.md#set-up-the-testing-registry-when-needed) and inspect the selected fixture before running it. These operations can write real files and database records.

The Forge workflow fixture additionally requires `MARKETFORGE_FORGE_INTEGRATION=1`, a managed normalizer, historical runtime settings and profiles, and a testing role with schema creation privileges. It redirects catalogue, historical, ranking and Workshop SQL to randomly named schemas, applies migrations there, and drops those schemas on fixture cleanup. Its ordinary cases use pytest temporary roots. The optional Databento BYOD case has external JSONL prerequisites and retains isolated output under `data/tests/historical/normalize/`. Other integration fixtures have their own cleanup scope. [Workflow fixture and tests](https://github.com/flowdrivenml/marketforge/blob/main/forge/tests/integration/forge_workflow/test_workflow.py) · [BYOD example](../examples/bring-your-own-data/databento/index.md)

To run the synthetic trade/depth workflow case after setting up the guarded registry and normalizer:

```bash
MARKETFORGE_FORGE_INTEGRATION=1 uv run --project forge --locked --group dev --group lab \
  pytest -c forge/pyproject.toml \
  forge/tests/integration/forge_workflow/test_workflow.py::test_trade_depth_registration_prepare_edit_execute_retry
```

Inspect skips and prerequisite failures separately from assertions. Use [recorded Engine smoke selections](https://github.com/flowdrivenml/marketforge/blob/main/scripts/engine/testing/README.md#recorded-smoke-tests) only when the required archives or committed publications are available. Normalization uses feature gates including `historical-real-tests` and `historical-full-tests`. The recorded conversion target has a bounded prefix test and a separately ignored full publication case. Relocation variables in the verifier guide are for exact copies of the documented inputs.

## Write and maintain meaningful fixtures

A depth snapshot opens a book at a known state. Suppose it contains bid 100 with quantity 2 and ask 101 with quantity 3. An absolute update to the bid at 100 with quantity 1 should leave bid 100 at quantity 1 and the ask unchanged. If the applicable source operation interprets a zero as removal, a subsequent bid update to zero should remove that bid. This is a synthetic oracle. State which source rule applies, then assert the levels, boundary type, and event offsets or zero-row observation expected from the test. Checking only a total row count could miss a side swap or a failure to remove a level.

| Fixture family | Maintenance |
| --- | --- |
| Forge provider listings | Keep sanitized responses next to the tests in `forge/tests/unit/historical/archives/fixtures/`. Reproduce relevant URI and calendar evidence with a mock transport. Preserve positive and negative cases and omit private credentials or signed links. |
| Synthetic Rust records and publications | Use the nearby support builders or temporary fixtures in `engine/tests/historical/`. Express expected values independently and retain the reason for unusual timestamps, decimals, sequences or boundaries. |
| Python inspection | `docs/content/examples/notebooks/dataset_fixtures.py` constructs small Parquet and manifest examples. Temporary tests verify discovery and exact values without a registry. |
| Recorded historical workloads | The maintained normalization batch is `engine/tests/historical/fixtures/normalize.json`. The merge fixture is alongside it. Conversion also has committed job fixtures under `engine/tests/historical/convert/fixtures/jobs/`. The documents identify dependencies. Large raw and publication bytes are separate local inputs. |
| Generated output | Keep recordings and generated data outside Git. Use a fresh output root for each run and preserve persistent historical regression evidence. Derive new expectations from source records and the contract before updating snapshots, counts or hashes. |

Missing recorded input is a prerequisite failure or an explicit skip under the suite's configured rules. A fixture change should explain why its previous expectation changed and which consumer or invariant it exercises. [Historical verifier](https://github.com/flowdrivenml/marketforge/blob/main/scripts/engine/testing/README.md) · [Notebook fixture builder](https://github.com/flowdrivenml/marketforge/blob/main/docs/content/examples/notebooks/dataset_fixtures.py)

## Conversion verification

The portable conversion suite generates small causal publications and exercises the production binary. The test below builds a complete output without database or provider access.

```bash
cargo test --locked --manifest-path engine/Cargo.toml --features historical \
  --test historical_convert
```

To inspect a portable output directly, export the 12-row dashboard fixture into a temporary directory and run it with the managed historical converter.

```bash
mf engine build convert
preview=$(mktemp -d)
MARKETFORGE_CONVERSION_PREVIEW_DIR="$preview" \
  cargo test --locked --manifest-path engine/Cargo.toml --features historical \
  --test historical_convert portable::export_conversion_dashboard_preview -- --ignored --exact
job=$(find "$preview" -name job.json -print -quit)
.bin/marketforge-convert --job "$job" --validate
.bin/marketforge-convert --job "$job" --run
jq '{statistics, integrity}' "$(dirname "$job")/converted/manifest.json"
```

Expect 12 physical rows, including one reconstruction record, with six identity, five converted and one unavailable valuation. Both `source_preservation` and `conversion_validation` pass. To inspect the monitor, use `--run --tui` in an interactive terminal with a fresh fixture destination.

The optional recorded check requires the exact pinned Bybit publication. A relocated copy can be selected with `MARKETFORGE_RECORDED_CONVERT_INPUT`. The prefix case materializes 4,096 events, including causal reconstruction and reference prehistory. The ignored `publishes_canonical_recorded_conversion` test is the full recorded replay and requires space for the converted publication.

```bash
cargo test --locked --manifest-path engine/Cargo.toml --features historical-real-tests \
  --test historical_recorded_convert validates_canonical_recorded_prefix_with_causal_prehistory \
  -- --exact --nocapture
```

## Workshop component verification

Run these offline conformance cases before measuring a workload. Cargo
may need to fetch the locked dependencies on the first build. Network
tests create bounded local peers and ephemeral TLS identities.

```bash
cargo test --locked -p marketforge-websocket -p marketforge-http -p marketforge-exchanges -p marketforge-numerical
cargo bench --locked -p marketforge-websocket --bench loopback
cargo bench --locked -p marketforge-http --bench local
cargo bench --locked -p marketforge-exchanges --bench inventory
cargo bench --locked -p marketforge-numerical --bench decode
```

Check ordering, control frames and bounded read-ahead during WebSocket
writes. Cancelling a pending WebSocket receive preserves partial frames
and pending control replies so the caller can send and resume reading.
Cancelling a pending send closes the connection and leaves delivery
uncertain. HTTP permits one request at a time per handle. A cancelled
exchange discards its leased connection. Inspect `failed_transmission()`
before starting the next operation. Test oversized responses both with and
without a declared length.

Compare like-for-like workloads only. Record the revision, build profile,
runtime, connection count, payload distribution, timing boundaries, sample
count and failures. Separate setup from steady-state transfer and successful
decoding from rejection. Catalog loading measures initialization only.
See [Live component checks](setup.md#live-component-checks) for the combined
test and its evidence limits.

### Protocol and contract verification

Run the following checks from the repository root. They use local peers,
synthetic messages and controlled monotonic deadlines.

```bash
cargo test --locked -p marketforge-subscription -p marketforge-websocket
cargo test --locked -p marketforge-live --features subscription --test subscription
cargo test --locked -p marketforge-live --features heartbeat --test heartbeat
cargo test --locked -p marketforge-live --features subscription,heartbeat --test protocols
cargo test --locked -p marketforge-sdk --test composition
cargo test --locked -p marketforge-declarations -p marketforge-conformance --all-features
cargo test --locked -p marketforge-measurement -p marketforge-benchmarking
```

The compiler checks include an intentionally invalid overlapping borrow.
The combined case distinguishes transport Pong from an application reply
and checks that traffic cannot extend a pending subscription deadline.
A bounded WebSocket write stays pending across acknowledgment expiry.
Subscription tests check exact JSON numbers, borrowed envelopes and SBE
root timestamps and exponents. The JSON tree is a reference implementation.
Synthetic schema fixtures establish no native subscription acceptance.

Use the Forge environment on a clean checkout to run
`python -m workshop.benchmarking.verify_cents`. It verifies a signed
scale-two field before running bounded Criterion samples. The mean and
confidence interval cover a batch of ten fields. The default command
requires no database. Keep the printed manifest and its raw Criterion
files together. Use `--artifacts DIR` outside the checkout to choose their
location. The manifest identifies verification and benchmark builds
separately and binds the measurement to its verified case.
Optional testing-only evidence storage is described
in `workshop/benchmarking/README.md`. Measurements apply only to the
recorded workload, build, configuration and host.

## Depth and fixture checks

Run these checks offline. Depth tests compare supported behavior with
Shared and independently calculated states. The Live case consumes a
bounded image without a book storage implementation. Unknown liquidity
outside the image cannot be treated as an empty price level.

```bash
cargo test --locked -p marketforge-sdk --test depth
cargo test --locked -p marketforge-depth -p marketforge-fixtures
cargo test --locked -p marketforge-live --features depth,numerical --test depth
cargo run --locked -p marketforge-fixtures -- list
```

Only explicit acquisition commands contact exchanges. Follow the
[fixture guide](https://github.com/flowdrivenml/marketforge/blob/main/workshop/fixtures/README.md)
for public route selection, limits and offline replay. Keep the matrix
and original application bytes outside Git. Check transport outcomes,
subscription replies and observed records separately.

## Native decoding and L2 storage

Use the following offline cases to test the selected bindings separately.
They use synthetic inputs by default. The shared book cases check ordered
reads, rejection without partial mutation and exact units. They compare
snapshots and absolute updates with Shared where the contracts agree.

```bash
cargo test --locked -p marketforge-trades -p marketforge-depth-decoding -p marketforge-books
cargo test --locked -p marketforge-live --features trades --test trades
cargo test --locked -p marketforge-live --features decode --test decode
cargo test --locked -p marketforge-live --features books --test books
cargo test --locked -p marketforge-conformance --features books --test books
```

For the original public samples, verify the matrices, records and pinned
schemas using the [trade replay](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/parsing/trades/README.md)
and [depth oracle](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/parsing/depth/README.md).
The following example requires the Binance spot snapshot from the original
capture. Its body SHA-256 is `5eb0b5fc0b59457e696d95703914057b9bddfb35e7b31f789425ccbbf356b1af`.

```bash
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
export MARKETFORGE_B04_DEPTH_RUN="$MARKETFORGE_B04_FIXTURES/b04-19d8a39d"
cargo test --locked -p marketforge-live --features trades,decode --test trades --test decode
cargo run --locked -p marketforge-live --features books,decode --example checked_snapshot -- "$MARKETFORGE_B04_DEPTH_RUN/0105/1.bin"
```

The example checks all 100 levels in aggregate, then applies controlled
synthetic edits. It establishes local storage compatibility only. Stream
synchronization and recovery remain outside these checks. The
[book workloads](https://github.com/flowdrivenml/marketforge/blob/main/workshop/benchmarking/README.md#book-workloads)
measure validated operations in separate development binaries.

### Normalization, integrity and comparison

Run each optional consumer separately to detect accidental feature dependencies.

```bash
cargo test --locked -p marketforge-live --features normalize --test normalize
cargo test --locked -p marketforge-live --features integrity --test integrity
cargo test --locked -p marketforge-live --features observations --test observations
```

The [trade normalization replay](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/parsing/trades/README.md)
checks exact execution values against captured messages. The
[depth integrity checks](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/integrity/README.md)
separate native sequence evidence from scripted snapshot reconciliation.
[Observation coverage](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/parsing/observations/COVERAGE.md)
distinguishes captured financial fields from accepted subscriptions without data.

Run the [book policy comparison](https://github.com/flowdrivenml/marketforge/blob/main/workshop/benchmarking/README.md#comparing-book-policies)
only after builds, tests and fixture acquisition finish. Retain the tested checkout,
build environment and external run manifests for replay.

### Typed Live trades and depth recovery

Run the executable and component checks against local peers. The same
aggregate arrives twice in `trade_consumers`. With admission enabled the
consumer suppresses the second copy. With causal conversion enabled it
checks the quote amount using the execution price. Both options are
independent of the socket and subscription code.

```bash
cargo test --locked -p marketforge-live --features live-trades --test live_trades
for selection in live-trades live-trades,admission live-trades,causal live-trades,admission,causal
do
    cargo test --locked -p marketforge-live --features "$selection" --test trade_consumers
done
cargo test --locked -p marketforge-live --features admission --test admission
cargo test --locked -p marketforge-live --features causal --test causal
cargo test --frozen -p marketforge-trade-recovery
cargo test --frozen -p marketforge-live --features trade-recovery --test trade_recovery
cargo test --locked -p marketforge-live --features recovery --test recovery
```

[Admission](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/admission/README.md)
fences connection generations independently of retained financial identities.
[Conversion](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/conversion/README.md)
checks both event time and when each price became available.

[Offline trade recovery](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/trade-recovery/README.md)
tests pagination, independent historical coverage and atomic delivery
with a synthetic consecutive sequence. Two loopback peers also exercise
one native Binance spot page while WebSocket trades and heartbeats
continue. A matching execution leaves admission suspended because REST
and WebSocket identity equivalence and interval coverage remain unproven.

With the existing B04 archive, run the two opt-in replay tests separately.
They check the pinned index, request and payload integrity, exact trade
fields and recorded receipts. The historical body travels unchanged
through loopback with a fresh receipt time. The tests reject substituted
or corrupted inputs and make no external requests.

```bash
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
cargo test --frozen -p marketforge-trade-recovery --test native_replay -- --ignored
```

[Depth recovery](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/recovery/README.md)
restores current book authority within the reconciled coverage. Gaps in the
observation history remain. The scripted peers establish local behavior.
Separate captures of snapshots and updates cannot prove a native bridge.

### Ordering and operational measurements

Run these checks with local peers. The trade test compares the same
two-row messages with diagnostics disabled and enabled. A tie in the
exchange timestamp exercises source ranking while each message keeps
its original availability. The depth test observes recovery and passes
complete publications to the ordering component.

```bash
cargo test --locked -p marketforge-live --features live-depth --test live_depth
cargo test --locked -p marketforge-live --features ordering,live-trades,decode,causal --test ordering
cargo test --locked -p marketforge-live --features ordering,diagnostics,live-trades --test live_trades
cargo test --locked -p marketforge-live --features ordering,diagnostics,live-depth --test live_depth
cargo test --locked -p marketforge-ordering -p marketforge-observability --all-features
```

[Ordering](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/ordering/README.md)
can wait for every source or release under a bounded policy. A silent
source can resume with older events. Check the selected policy before
interpreting delivery order as chronology.
[Diagnostics](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/observability/README.md)
are independent of required receipt metadata and protocol deadlines.
Run [overhead measurements](https://github.com/flowdrivenml/marketforge/blob/main/workshop/benchmarking/observe/README.md)
separately from builds and other tests. On Linux x86-64, run the inspection
first. Keep the allocation test separate from the timed workload.

```bash
bash workshop/benchmarking/observe/inspect.sh
cargo test --locked --release -p marketforge-benchmarking --test observability -- --nocapture
cargo bench --locked -p marketforge-benchmarking --bench observability
```

### Direct trade consumption

Run the two-row JSON and SBE workload against a local peer. The test
checks complete batch delivery and turnover with a thread-local consumer.
The release example measures completion from scheduled arrival. Run it
separately from compilation and other workloads.

```bash
cargo test --locked --release -p marketforge-live --features live-trades --example trade_topology -- --nocapture
cargo build --locked --release -p marketforge-live --features live-trades --example trade_topology
target/release/examples/trade_topology
```

See the [workload definition](https://github.com/flowdrivenml/marketforge/blob/main/workshop/benchmarking/README.md)
for offered rates, warm-up and interpretation. The synthetic venue runs
on its own thread. The consumer executes inline.

### Trade plan compatibility

The [Builder example](https://github.com/flowdrivenml/marketforge/blob/main/workshop/builder/README.md)
uses the same preflight as the diagnostic trade session. Run
`python -m pytest -c forge/pyproject.toml workshop/builder -m 'not database'`
to check plans offline. Run the database selection with the guarded
[Registry setup](#workshop-registry). A verified feed selection covers
the exact catalog checks only. The composition remains experimental.

The Builder tests also compile generated trade sessions with the local Cargo
cache and compare their output with handwritten sessions on loopback peers.
Allow time for a release build on the first run. The database test reuses
a compiled executable while changing the evidence for its selection.
It checks that a missing suite or a conflicting result prevents admission
under a mandatory proof requirement.

### Generated depth sessions

Run `python -m pytest -c forge/pyproject.toml workshop/builder/test_depth.py`
for loopback depth generation. The handwritten CLI uses fixed-point
BTree storage. Generated sessions can also select dense and sorted-vector
books, independent tick fields and direct or indexed queries. Observation
feeds deliver validated rows without reconstructing a book. A recovery
test holds the HTTP snapshot open until the WebSocket peer receives a Pong.

With the [Registry setup](#workshop-registry), run
`python -m pytest -c forge/pyproject.toml workshop/builder -m database`
to check trade and depth evidence on fresh and cached builds. An exact
current failure vetoes the selection even before registration.

### Book analytics

Run the [analytics tests](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/book-analytics/README.md)
and the Live depth tests together to check replacement and recovery.
A partial range can have a known subtotal while liquidity beyond the
published coverage remains unknown. Compare direct and indexed results
at the same publication and include index maintenance in timed comparisons.

```bash
cargo test --locked -p marketforge-book-analytics --all-features
cargo test --locked -p marketforge-live --features live-depth --test live_depth
```

### Simulated execution

These checks use synthetic inputs and local peers. They require no
exchange keys. Exercise [authenticated connectivity](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/connectivity/auth/README.md)
separately from [financial contracts](https://github.com/flowdrivenml/marketforge/blob/main/workshop/components/execution/README.md)
before checking their composition.

```bash
cargo test --locked -p marketforge-auth --features http
cargo test --locked -p marketforge-auth --features websocket
cargo test --locked -p marketforge-execution
cargo test --locked -p marketforge-auth --features orders,http,websocket
cargo test --locked -p marketforge-conformance --features http --test execution
```

The combined test uses a scripted [Bybit wallet update](https://bybit-exchange.github.io/docs/v5/websocket/private/wallet).
It checks the account, simulated environment and connection generation.
A separate local peer drops an HTTP response after reading the request.
The resulting uncertainty supplies no evidence of acceptance or rejection.
The `orders` tests use local peers to inspect simulated submissions,
amendments and cancellations. They check shared quota windows and per-item replies.
The lifecycle tests reserve item identities before dispatch, retain uncertainty
across reconnects and reconcile order status separately from identified
fills and fees. These tests use explicitly scoped synthetic history.
An unresolved response requires independent review
before any further action. No requests go to exchanges.
Exchange authentication, listing availability and
account permissions remain unverified.

## Workshop Registry

Use the Forge environment from the repository root. The first check
discovers typed declarations without PostgreSQL. The second requires
the verified testing database with core migration 0027 installed.

```bash
python -m pytest -c forge/pyproject.toml workshop/registry -m 'not database'
python -m pytest -c forge/pyproject.toml workshop/registry -m database
```

The [Registry guide](https://github.com/flowdrivenml/marketforge/blob/main/workshop/registry/README.md)
explains immutable implementation revisions, configuration snapshots
and evidence links. Eligibility requires complete, consistent evidence
for the requested scope. The historical signed cents example verifies
one requirement and cannot promote the full numerical contract.
