# Batch 03 execution result

## Identity

- **VERIFIED** for the approved offline and guarded database scope, 2026-12-14.
- Original baseline `6360c63e15cf507628a9a6c0cbe2128edf1c409b`.
- Implementation, tested and locally integrated revision `6c436d34012327fcd4c88969bc5ea5edbf1d57a4`.
- Isolated branches for B04, B05, B07 and B10. The coordinator implemented B09, persistence, shared wiring and combined verification on `batch03/integration`. Local `main` fast-forwarded to the same revision. No remote push or publication.

## Task outcomes

| Task | Local commits | Acceptance evidence |
|---|---|---|
| B04 | `ca6d4cc0`, `6c436d34` | 11 JSON and lifecycle cases plus 4 SBE cases. All 272 catalog variants exercised for request preparation. Typed limits, partial replies, connection generations and ordered borrowed observations. Dedicated and multiplexed Live peers. |
| B05 | `fa6b0281`, `faa49762` | 8 component cases and a two-session Live check. Transport controls separate from application replies. Controlled periodic, idle, optional and disabled behavior, expiry, cancellation and clock errors. |
| B07 | `d097124b`, `faa49762` | Four isolated and combined declaration cases for validated numerical, HTTP, WebSocket and experimental catalog settings. SDK development types isolated from implementation bindings. Export excludes custom trust stores. |
| B09 | `0aa32295`, `00d9859a`, `be421770`, `36109fb4` | Reused real peer and numerical cases. Negative control caught a truncated result. Compile-pass and compile-fail ownership checks, [requirement index](../../../workshop/conformance/README.md), scoped history and stale evidence rejection. |
| B10 | `a8daf499`, `087b1d94`, `00d9859a`, `be421770` | Independent Shared histogram crate, workload preflight, Criterion timing and scoped measurements. Historical commands and tests preserved. |
| Combined | `6c436d34` | Two joint Live cases interleave synthetic Bitget JSON and SBE observations, partial acceptance, application probes and WebSocket Ping/Pong. Interrupted reads and an unresolved write preserve separate absolute deadlines. |

## Verification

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

## Evidence and measurements

Forge verified the configured and connected database name `marketforge_test` and purpose `testing`. The real migration runner applied only 25 and 26, then confirmed an empty pending set. Negative tests rolled back. All five outcomes round-tripped. Tests rejected changes to configuration types, revision, fixture, build, requirement and workload, as well as mutation of history. Production was untouched.

`python -m workshop.benchmarking.verify_cents --persist-test` exited 0. A new guarded connection read back C01.1 result `b2cb1eae-c7b8-4950-b279-51762ef0f2ea` and linked sample `9981e67a-307d-47ea-9bf0-536cede3e58e`. Only the signed scale-two fixed-point case was persisted. Registry linking and promotion await B08.

Rust 1.94.1, Linux x86_64, Ryzen 9 9950X, optimized builds on a shared host. [Backend investigation](../../../workshop/benchmarking/README.md) selected Criterion 0.8.2 and HdrHistogram 7.6.0. Metabench required a newer compiler, Divan overlapped the selected timing capability, Valgrind and Gungraun were unavailable locally and Linux perf hardware counters were denied. No performance advantage is claimed.

- The fields benchmark verified independent expectations before measuring Decimal, fixed and ticks. It used 100 ms warmup, a 250 ms target and 20 samples each. Fixed mean time for ten tokens was 140.32 ns per batch with a 95% interval of 139.81–141.05 ns.
- `cargo bench --locked --offline -p marketforge-$f --bench <target>` exited 0 for websocket/loopback, http/local, exchanges/inventory and numerical/decode. Three local WebSocket repetitions covered 9,504 messages, one or two connections, 96-byte bursts and fragmented 256 KiB snapshots. Handshakes were timed separately. HTTP completed 240 fresh or reused requests with zero failures. Catalog initialization completed 500 cycles in 13.54 ms. Numerical workloads completed 45 samples of 100,000 operations.

## Review and limitations

[Independent review](REVIEW.md) accepted the corrections. Protocol checks use documentation, schemas, synthetic inputs and loopback peers. No native availability, acceptance or liveness was verified. Gate spot SBE remains blocked. Gate futures binary OBU assumes the full JSON stream identity. Wire-identical stale heartbeat replies without a nonce remain indistinguishable inside a later valid window. No capture, Registry, Builder or subsequent roadmap work began.

## Attachment

Local `CHANGES.diff` contains all 73 implementation files, excluding reports. Reverse application checked cleanly and forward application to a temporary baseline index reproduced the exact implementation tree. SHA-256 `3542687149eaa3ae02fc809c8dc2fabb68f876706b54bd8ee01a1a6e40fdb5a2`.
