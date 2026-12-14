# Batch 03 execution result

## Latest revision

Previous implementation `6c436d34012327fcd4c88969bc5ea5edbf1d57a4`. Revised implementation `f377f29659f2f66a23f716dcb663ac30f37a3c50` integrated locally on main. The intervening commit `56ba0720` contained only reports. All requested corrections and both required [review findings](REVIEW.md) are resolved. No push or publication.

- B04 preserves borrowed frame context with ordered observations. The reference JSON tree retains exact numbers and envelope fields. The SDK permits alternative representations. All nine eligible SBE templates have explicit root timestamp and scale availability tests. Gate ticker exponents remain per record. The [protocol evidence](../../../workshop/components/connectivity/subscription/README.md) distinguishes documented Bitget symbol requests from product-only confirmations. Each row is checked locally. Native filtering remains unverified.
- B04/B05 exercise actual interrupted reads in Live and a stalled partial write in the WebSocket component. The latter uses test-only dependencies and a bounded stream. It replaces the simulated write in the joint Live suite.
- B09/B10 bind measurements to canonical case digests, distinct Cargo build identities and portable Criterion references. Older records remain readable. Status, doctor, migration bootstrap checks and disposable schemas include both Workshop namespaces. No new migrations. No financial decoding or subsequent roadmap work.

### Revision verification

The following affected checks passed on the revised implementation except for the baseline diagnostics described below. Isolated and combined Rust counts overlap.

| Check | Evidence |
|---|---|
| Locked package and feature commands listed below | 64 component cases, 7 single-feature Live cases, 1 joint Live case and 4 declaration checks passed. |
| Locked all-feature workspace tests excluding Engine | 83 passed, zero ignored or failed, repeated on local main. Includes compiler fixtures. |
| Cargo format, strict Clippy and Rustdoc on the affected workspace, feature tree checks, external SDK consumer and default Live startup | Passed. Default SDK and Live remain dependency-free. Historical Engine suites were outside the affected checks. |
| Pytest with Forge configuration | 50 database CLI, doctor and environment tests, 13 evidence and migration tests, 1 isolated workflow and 1 standalone Live startup test passed. Only verified `marketforge_test` was used for persistence. All 26 migrations were present with no missing schemas. |
| Ruff, Pyright and documentation | Ruff lint and format passed. Pyright passed on 10 changed files. Including `test_workflow.py` reproduced the identical 35 baseline errors in that fixture. Strict Zensical, 158 HTML pages, 25 internal Workshop links and diff checks passed. |

The guarded `python -m workshop.benchmarking.verify_cents --persist-test` run verified signed fixed cents, then collected 20 samples in each of three workloads. A fresh testing connection confirmed result `f070cad8-e298-4859-a09a-b8f40a147c0d`, sample `e3b01e1e-aa3f-4fc3-b012-af6625a009cf`, the complete manifest and all 12 SHA-256 digests. Retain `~/.local/share/marketforge/benchmarks/f59b21f5-5d94-4ddb-9e6d-ef2765b24be3/` with its manifest. Fixed mean was 138.87 ns per ten fields on this host. No performance comparison is inferred.

### Local attachments

Both patches exclude reports, pass reverse checks and reproduce the implementation tree excluding reports from their respective baselines in temporary Git indexes.

| Attachment | Files | SHA-256 |
|---|---|---|
| `CHANGES.diff` from original baseline | 83 | `3f352f85d80a7a5fec3a5f10e268a0e14a276e45b4d88be6ad076353c80d0183` |
| `REVISION.diff` from previous implementation | 29 | `eb148ebbe43f3694f07c4e4c4bec69a6776ea09d817da329314439f67df8aaac` |

## Original execution identity

- **VERIFIED** for the approved offline and guarded database scope, 2026-12-14.
- Original baseline `6360c63e15cf507628a9a6c0cbe2128edf1c409b`.
- Implementation, tested and locally integrated revision `6c436d34012327fcd4c88969bc5ea5edbf1d57a4`.
- Isolated branches for B04, B05, B07 and B10. The coordinator implemented B09, persistence, shared wiring and combined verification on `batch03/integration`. Local `main` fast-forwarded to the same revision. No remote push or publication.

### Task outcomes

| Task | Local commits | Acceptance evidence |
|---|---|---|
| B04 | `ca6d4cc0`, `6c436d34` | 11 JSON and lifecycle cases plus 4 SBE cases. All 272 catalog variants exercised for request preparation. Typed limits, partial replies, connection generations and ordered borrowed observations. Dedicated and multiplexed Live peers. |
| B05 | `fa6b0281`, `faa49762` | 8 component cases and a two-session Live check. Transport controls separate from application replies. Controlled periodic, idle, optional and disabled behavior, expiry, cancellation and clock errors. |
| B07 | `d097124b`, `faa49762` | Four isolated and combined declaration cases for validated numerical, HTTP, WebSocket and experimental catalog settings. SDK development types isolated from implementation bindings. Export excludes custom trust stores. |
| B09 | `0aa32295`, `00d9859a`, `be421770`, `36109fb4` | Reused real peer and numerical cases. Negative control caught a truncated result. Compile-pass and compile-fail ownership checks, [requirement index](../../../workshop/conformance/README.md), scoped history and stale evidence rejection. |
| B10 | `a8daf499`, `087b1d94`, `00d9859a`, `be421770` | Independent Shared histogram crate, workload preflight, Criterion timing and scoped measurements. Historical commands and tests preserved. |
| Combined | `6c436d34` | Two joint Live cases interleave synthetic Bitget JSON and SBE observations, partial acceptance, application probes and WebSocket Ping/Pong. Interrupted reads and an unresolved write preserve separate absolute deadlines. |

### Verification

The following checks exited 0 unless stated. The isolated runs overlap the combined counts. Cargo used the integrated lockfile. A temporary storage quota interrupted an initial link. Moving build outputs to disk-backed storage allowed the full run to complete.

| Commands or checks | Observed result |
|---|---|
| `cargo test --locked -p marketforge-$f` and `cargo test --locked -p marketforge-live --features $f --test $f` for websocket, http, numerical, exchanges, heartbeat and subscription | 59 component cases and 7 individual Live cases passed. |
| `cargo test --locked -p marketforge-live --features heartbeat,subscription --test protocols` and `cargo test --locked -p marketforge-declarations --features $f --test consumer` for each Batch 02 family | 2 combined protocol cases and 4 individual declaration cases passed. |
| `cargo test --locked --workspace --exclude marketforge-engine --all-features --no-fail-fast` | 79 passed, 0 failed or ignored, repeated on main. Includes 10 Live tests and both compiler fixtures under one trybuild test. The negative diagnostic was E0499. |
| `cargo check --locked --workspace --all-targets --all-features`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --exclude marketforge-engine --all-targets --all-features -- -D warnings`, strict Rustdoc on the same packages | Passed. Existing Engine warnings include unused helpers and a test variable. |
| `cargo tree --locked --offline -e normal,build` per feature, minimal build, external SDK and measurement consumers, optimized code inspection | Default Live and SDK have no dependencies. No tooling in Live production graphs. 428 external lock entries retained and 20 added. Disabled heartbeat reduced to a constant return. Dedicated subscription IR used direct topic comparison. |
| `cargo test --locked -p marketforge-engine --no-default-features --tests` and historical `--features historical --tests --no-fail-fast` | 231 minimal and 1,433 historical passed. 10 opt-in recorded, benchmark and preview cases ignored. Includes 165 normalization and 36 historical benchmark cases. |
| Historical `--test historical_normalize_benchmark` and benchmark CLI smoke checks | 36 passed again. Normalize help exited 0. Merge and convert rejected zero workers with expected exit 1. |
| `python -m pytest -c forge/pyproject.toml -q workshop/conformance/test_evidence.py forge/tests/unit/shared/test_migrations.py` and separate startup pytest | 11 passed, plus 1 startup check. Existing pytest-asyncio deprecation warning. Ruff lint, format checks and strict Pyright passed. |
| `zensical build --strict` from docs, `python docs/check_links.py`, local Workshop link checks, `git diff --check` | 158 HTML pages and 24 internal Workshop links checked. |

### Evidence and measurements

Forge verified the configured and connected database name `marketforge_test` and purpose `testing`. The real migration runner applied only 25 and 26, then confirmed an empty pending set. Negative tests rolled back. All five outcomes round-tripped. Tests rejected changes to configuration types, revision, fixture, build, requirement and workload, as well as mutation of history. Production was untouched.

`python -m workshop.benchmarking.verify_cents --persist-test` exited 0. A new guarded connection read back C01.1 result `b2cb1eae-c7b8-4950-b279-51762ef0f2ea` and linked sample `9981e67a-307d-47ea-9bf0-536cede3e58e`. Only the signed scale-two fixed-point case was persisted. Registry linking and promotion await B08.

Rust 1.94.1, Linux x86_64, Ryzen 9 9950X, optimized builds on a shared host. [Backend investigation](../../../workshop/benchmarking/README.md) selected Criterion 0.8.2 and HdrHistogram 7.6.0. Metabench required a newer compiler, Divan overlapped the selected timing capability, Valgrind and Gungraun were unavailable locally and Linux perf hardware counters were denied. No performance advantage is claimed.

- The fields benchmark verified independent expectations before measuring Decimal, fixed and ticks. It used 100 ms warmup, a 250 ms target and 20 samples each. Fixed mean time for ten tokens was 140.32 ns per batch with a 95% interval of 139.81–141.05 ns.
- `cargo bench --locked --offline -p marketforge-$f --bench <target>` exited 0 for websocket/loopback, http/local, exchanges/inventory and numerical/decode. Three local WebSocket repetitions covered 9,504 messages, one or two connections, 96-byte bursts and fragmented 256 KiB snapshots. Handshakes were timed separately. HTTP completed 240 fresh or reused requests with zero failures. Catalog initialization completed 500 cycles in 13.54 ms. Numerical workloads completed 45 samples of 100,000 operations.

### Review and limitations

[Independent review](REVIEW.md) accepted the corrections. Protocol checks use documentation, schemas, synthetic inputs and loopback peers. No native availability, acceptance or liveness was verified. Gate spot SBE remains blocked. Gate futures binary OBU assumes the full JSON stream identity. Wire-identical stale heartbeat replies without a nonce remain indistinguishable inside a later valid window. No capture, Registry, Builder or subsequent roadmap work began.
