# Batch 08 execution result

**VERIFIED** within the [evidence limits](#evidence-limits). The [independent reviews](REVIEW.md) closed all required findings.

- Original baseline `19f2c11d6f779d4bf4b32476fa91b5d67cd94e54`.
- Implementation, tested and locally integrated revision `c8574bc3ea901f0b987583a95f4f0150b3b3b2d7`. Four isolated implementation branches merged on `batch08/stage`. Local `main` fast-forwarded. Reports committed separately. No push, publication or deployment.
- [Cargo.lock](../../../Cargo.lock) SHA-256 `6ac4455f4b731add3ef306ca66177f429df390d49ba5243307a819a6aaa6b680`. All 448 external package versions and checksums preserved.

## Acceptance

| Assignment and commits | Result and supporting evidence |
|---|---|
| [C05](../../../workshop/builder/README.md) · `dd7b9a9d`, `43c4a361`, `b379ab6b`, `39d1361e` | PASS. Shared trade preflight for one or two subscriptions, JSON and eligible SBE, Decimal and fixed fields. Reordering, ambiguity, changed inputs, stale imports, partial passes and contrary evidence exercised. The independent [catalog suite](../../../workshop/conformance/catalog.py) pins two exact B03.1 cases. Only those checks can establish verified catalog compatibility. Plans remain experimental or incompatible. |
| [D10](../../../engine/src/live/DEPTH.md) · `5702922f`, `c66d3661`, `c8574bc3` | PASS. Dedicated generation per subscription, isolated ordinary and RPI sessions, bounded inline delivery and recovery. Five JSON venue families, eligible SBE, heartbeat during stalled HTTP, sustained deltas, lost authority, interrupted operations, invalid tails, resets, checksum and backpressure. Five store policies agree within tested coverage. Only committed continuous edits carry differences. Unread buffered tails prevent automatic retry. |
| [E01](../../../workshop/components/ordering/README.md) · `82fe9566`, `89b35256`, `8b26da38` | PASS. Direct, strict and bounded delivery. Controlled clocks cover silence, resumption, deadlines, watermarks, late outcomes and exhaustion. [Two sockets and E02](../../../engine/src/live/tests/ordering.rs) preserve source order and original knowledge time. The standalone Shared package compiles the same merge source as Lab, which retains its local type for inherent methods. |
| [E06](../../../workshop/components/observability/README.md) · `7dd008cd`, `de09b45a`, `120f20e5` | PASS. Static counters, gauges, health and full or sampled timing. Bounded HDR and pull reporting remain optional. Disabled delivery preserves protocol clocks, receipt metadata and frame limits. The trade CLI prints copied first-row fields at shutdown. Typed consumers retain full metadata. |
| Integration · `de09b45a`, `c66d3661`, `81c899b4` | PASS. [Trade checks](../../../engine/src/live/tests/combined/trades.rs) compare disabled and enabled metrics on equal-time JSON and SBE batches with distinct scales. Tie-breaking preserves both rows and original availability. [Depth checks](../../../engine/src/live/tests/combined/depth.rs) pass full committed images through ordering and verify recovery, coverage, the first subsequent change and invalidation through health signals. |

## Verification

Final commands exited 0. After fast-forward, the workspace, Live, merge, startup, graph, Python, static and documentation checks passed again on local `main`. Counts overlap across selections. Offline Cargo used the local cache. No public exchange requests.

| Command or selection | Result |
|---|---|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features --no-fail-fast` | 304 passed including SDK harnesses with two positive and three negative compilation probes. |
| `cargo test --locked -p marketforge-live --all-features --tests -- --nocapture` | 52 passed. [Individual feature checks](../../../docs/content/development/testing.md#ordering-and-operational-measurements) also passed. |
| `cargo test --locked` for the individual ordering, measurement, recovery, WebSocket, observability and Live selections | 110 overlapping passes. Release recovery and release Live depth passed 21 and 12 cases respectively. A second release depth run supplied the fixture directory omitted by the first invocation and exercised all eight captured pairs. Declarations consumer passed 5 cases. |
| `cargo test --locked -p marketforge-engine --features historical` on affected targets | 501 passed including 330 merge checks. Nine existing opt-ins skipped, eight recorded-data checks and a cursor benchmark. The existing Engine dead-code warning remains. |
| `cargo build --locked -p marketforge-live -p marketforge-sdk --no-default-features`, standalone SDK probe, `cargo tree -e normal,build`, `python -m pytest -q scripts/engine/testing/test_live_startup.py` | Both default trees dependency-free. One isolated startup test passed. Trade and depth graphs exclude ordering, operational collectors, historical Engine and verification tools. Only the distribution selection adds HDR. |
| `python -m pytest -c forge/pyproject.toml -q workshop/registry workshop/builder workshop/benchmarking workshop/conformance/test_evidence.py` | 36 passed. Guarded `marketforge_test` reported testing purpose, 27 migrations, complete schemas, none pending. No production database access. |
| `cargo fmt --all -- --check`, standalone session rustfmt, Git whitespace checks, strict Clippy and rustdoc, Ruff check and format, strict Pyright | Passed. Rust static checks used all features, workspace excluding Engine, no dependency linting, warnings denied. Clippy included all targets. |
| `zensical build --strict` in docs, `python docs/check_links.py` and internal links | 158 HTML pages and 94 internal links passed. The four documentation standards referenced by AGENTS.md were absent. Existing component and public documentation conventions were followed. |

## Evidence limits

- Nine local fixture audits reproduced byte-for-byte. The trade executable replayed 21 accepted sessions, 159 delivered frames and 224 rows. Four early OKX rows were excluded. Two Gate integer-mode selections still fail closed. Fractional Gate negotiation is scripted.
- The depth executable replayed eight captured confirmation/image pairs. REST reconciliation succeeded on scripted peers only. The existing nonoverlapping captured pair remained invalid. The depth oracle, `verify_depth` and `verify_integrity` checked 1,434 frames, 191,152 levels, 182 variants and 597 adjacent links. Twenty variants remain unverified. The observations oracle checked 2,366 fields across 421 rows. The [prior evidence limits](../06-normalization-integrity-and-evaluation/RESULT.md#native-evidence-limits) remain. Three D11 manifests and the comparison report matched original hashes.
- No global chronology is inferred from silence, bounded release or cross-venue clocks. Recovery restores a current covered view only. The plan describes the diagnostic trade entry point with catalog defaults. No native support or composition verification is inferred. No excluded lifecycle or subsequent roadmap work.

## Isolated measurements


Release builds on Linux x86-64, Ryzen 9 9950X, rustc 1.94.1. Prebuilt executables ran sequentially under `taskset -c 7` with no overlapping compilation or acquisition. The exact [workload and procedure](../../../workshop/benchmarking/observe/README.md) exclude network waits, reporting and initialization from frame timing.

- `bash workshop/benchmarking/observe/inspect.sh` passed. The disabled Binance peer retained two wall-clock and nine Tokio clock call sites. No diagnostic clock or collector calls were found. Optimized synchronous direct and disabled wrappers matched after address normalization. The async test preserved receipt time and the frame limit.
- `cargo build --locked --release -p marketforge-ordering --example ordering_cost` and three runs of the resulting binary. Each phase checked 25,000 messages from four continuously active sources with rank ties, one head per source and time validation. Selection p50/p99 in ns was 30/40–70 for Strict and 30–40/40–50 for Window. Admission through delivery was 50/50 and 50/60 respectively. Clock overhead matters at this scale. Neither result describes idle or late traffic.
- `cargo test --locked --release -p marketforge-benchmarking --test observability --no-run` and the resulting binary with `--nocapture` passed one allocation test across nine cases. Each 64-frame run allocated and freed 94,208 bytes in 128 allocations with 1,472 peak extra bytes. The table separates inline collector size and retained heap storage from that common traffic.
- `cargo bench --locked -p marketforge-benchmarking --bench observability --no-run` and the resulting binary with `--bench` measured identical two-row Bitget JSON frames at fixed scales 2 and 3. Criterion used 50 samples with 95% confidence intervals. HDR columns show ranges over five trials of 20,000 frames per case, including external clock overhead.

| Selection | ns/frame [95% CI] | M frames/s | p50 ns | p99 ns | p99.9 ns | Inline / heap bytes |
|---|---|---|---|---|---|---|
| plain | 724.9 [724.1, 726.0] | 1.379 | 740–750 | 820–830 | 1290–1320 | 0 / 0 |
| disabled | 725.2 [724.1, 726.4] | 1.379 | 750–750 | 820–830 | 1290–1320 | 0 / 0 |
| frames | 728.1 [727.1, 729.3] | 1.374 | 760–760 | 840–850 | 1280–1340 | 16 / 0 |
| batch | 726.5 [725.6, 727.7] | 1.376 | 760–760 | 831–850 | 1270–1330 | 16 / 0 |
| health | 736.4 [735.3, 737.9] | 1.358 | 750–750 | 820–840 | 1280–1340 | 16 / 0 |
| elapsed | 758.7 [757.7, 760.0] | 1.318 | 760–780 | 840–860 | 1331–1390 | 16 / 0 |
| sample16 | 733.3 [730.2, 737.2] | 1.364 | 750–750 | 840–860 | 1240–1350 | 208 / 172032 |
| full | 748.3 [747.2, 749.9] | 1.336 | 770–770 | 840–840 | 1290–1320 | 208 / 172032 |
| combined | 844.0 [842.1, 845.8] | 1.185 | 850–850 | 920–930 | 1420–1540 | 672 / 516096 |

The combined counter, gauge, health and three full histograms added about 119 ns per frame (16.4%) on this workload. Direct and disabled intervals overlap. Sampling every 16 attempts reduces collection frequency without reducing reserved histogram memory. Single-host estimates do not establish production latency or universal overhead.

Local Criterion directory `~/.cache/tmp.lCmscjwF9j`. The run log `~/.cache/mfh-window.log` has SHA-256 `83dc5b41dbfecfeeb0819eaecfa01f511235f39d5f568591d7e9762264332bf1` and includes measurement, allocation, ordering and IR hashes. Criterion executable SHA-256 `df27da9d8beffe378e49f07af92ae2e69911ff59b1f14dac745ef94020151496`.

## Attachment

Local `CHANGES.diff` covers the implementation from the original baseline through `c8574bc3` across 70 files. The temporary index reproduced the implementation tree and passed reverse validation. Generated reports and attachments are excluded. SHA-256 `c8ea4ab1ce86c7bdb58f9e472cbd8f0b5610d43299170282ad17b9542950e6ef`.
