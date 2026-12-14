# Batch 07 execution result

**VERIFIED** within the evidence limits below. All four assignments passed [independent review](REVIEW.md) after the original five corrections. The subsequent D09 scheduling correction also passed review.

- Original baseline `1825cd8c97c0b91d03df537d2d1a92a9862d9a31`.
- Original tested and locally integrated implementation `a6aac92ee975d49059567816b20ff273ce0cc871`. Four isolated implementation branches merged on `batch07/stage`. Local `main` fast-forwarded. Report commit separate. No push or documentation publication.
- [Cargo.lock](../../../Cargo.lock) SHA-256 `b318084f819e3a98e507de7418d99ed24d242feec213a7ec198291f45db0ad7b`. All 448 external package identities and checksums preserved.

## D09 scheduling revision

**RESOLVED** at `3f9f52258c7ceec3475e18d6bae08843d77622b0` on local main. Previous implementation `a6aac92e`. Revision parent `a79d31d8` also contained reports and unrelated deployment documents. No push.

The [loopback regression](../../../workshop/components/recovery/tests/bridges.rs) exhausted the original queue with `Overflow` and `NotSent` (exit 101). [Buffer::during](../../../workshop/components/recovery/src/lib.rs) now polls the pinned acquisition or backoff after every retained or ignored input. Eight pending iterations trigger a cooperative yield. Absolute deadlines, retention accounting, cancellation, generation checks and ready-tail validation remain in force. A slow peer can still exceed the configured limits.

Final checks after independent review exited 0 with no failures or ignored tests. Selections overlap.

- `cargo test --locked` for marketforge-recovery, marketforge-http, marketforge-depth-decoding and marketforge-integrity passed 20, 9, 10 and 23 tests respectively. All 20 recovery cases passed again with `--release`.
- `cargo test --locked -p marketforge-live --features recovery --test recovery` passed the isolated check with the existing captured pair. The Live run with `--all-features --tests` passed 33 tests. No new acquisition.
- Recovery formatting, locked check, strict rustdoc, strict all-target Clippy for recovery and Live, dependency isolation, local links and Git whitespace checks passed.
- Repeating the release recovery command below on CPU 7 took 1.707017 ms for 32 loopback requests with commits and checks. This single diagnostic establishes no speedup. Other original measurements and native evidence limits remain scoped as recorded.

Local attachments exclude generated reports and unrelated changes. Both patches reproduced task tree `997f67916c64e49ccb39416a4bdc5c84e9fd5529` from their respective baselines in an isolated index and passed reverse checks.

- `CHANGES.diff` from `1825cd8c`, SHA-256 `644ceec75242c63d1e0db81f763db30ad28c40e759f30a6c9660335c10c7e0f8`.
- `REVISION.diff` from `a6aac92e`, SHA-256 `3ebf398730f809c3863df5c9c72d8bdd18d6ee28ec1f275a19877c1aadfefedf`.

## Acceptance

| Task and commits | Result and supporting evidence |
|---|---|
| [C04](../../../engine/src/live/README.md) · `3f57c348`, `1cecbdb7`, `a6aac92e` | PASS. Opt-in socket through subscription, liveness, frame projection, normalization and synchronous typed delivery. Independent subscription settings, dedicated and multiplexed JSON and SBE, interrupted operations, deadline ties, retirement, atomic rejection and backpressure. CLI supports one or two symbols. Generic composition uses a static count and shared decoder types with per-subscription values. |
| [C07](../../../workshop/components/admission/README.md) · `647d91c2`, `b571cdec`, `90a3a333` | PASS. Five retention options, separate ordering and response policies, collision-safe content checks, bounded atomic staging, generation fences and actual liquidation instruments. Three pinned Bitget messages established five trades and one sampled order. Repeats and reconnects scripted. No native consecutive or recovery guarantee inferred. |
| [D09](../../../workshop/components/recovery/README.md) · `7a5544ab`, `9dbf2793`, `f7ef685f` | PASS. Eleven scripted route variants through B02, D02, D08 and BTreeBook, including Binance RPI, Gate full replacement and Bybit full reset. Checks include exact requests and weights, budget refusal, deadlines, cancellation, stale attempts, backing capacity, retries, queued failures and subsequent updates. Disabled composition uses D08 invalidation alone. Restores current covered liquidity only. |
| [E02](../../../workshop/components/conversion/README.md) · `2a74bcb2`, `a628ab8f`, `d917098f` | PASS. Direct, inverse and composed exact conversions, source and revision checks, bounded as-of selection with event time and information cutoffs, ties, eviction and explicit failures. Bybit files `b04-19d8a39d/0012/2.bin` and `0235/1.bin` are independent captures. Availability times scripted. Decimal inputs and checked i128 intermediate capacity apply. |
| [Integration](../../../engine/src/live/tests/trade_consumers.rs) | PASS. The same loopback aggregate reached plain Live and both optional consumers separately and together. Repeats passed through unless suppression was selected. Exact quote quantity checked. Production trees exclude historical Engine and verification tooling. |

Shared, archived code, design documents, previous reports and D11 workloads were unchanged. No historical initialization, Recorder, Bootstrap, handover, F-stage work, database access or new market-data acquisition. The four documentation standards referenced by AGENTS.md were absent. Existing component guidance and public documentation conventions were used.

## Original verification at `a6aac92e`

Successful commands exited 0 on the integration worktree and local main. Counts overlap across feature selections. No failed or ignored cases in these suites. Cargo used the offline cache and locked dependencies. For captured checks set `MARKETFORGE_B04_FIXTURES=$HOME/.local/share/marketforge/fixtures` and `MARKETFORGE_B04_DEPTH_RUN=$MARKETFORGE_B04_FIXTURES/b04-19d8a39d`.

| Commands and selections | Result |
|---|---|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features --no-fail-fast` | 264 passed, including SDK harnesses with two positive and three negative compilation probes. |
| `cargo test --locked -p marketforge-live --all-features --tests` and [individual checks](../../../docs/content/development/testing.md#typed-live-trades-and-depth-recovery) | 33 passed together. Ten isolated C04 cases, one admission, one recovery, two causal and four pairings of `trade_consumers`. Also three causal tests with normalization and observations. |
| `cargo test --locked -p marketforge-conversion -p marketforge-admission -p marketforge-recovery --all-features` | 13 conversion, 15 admission, 18 recovery. Also exercised admission with trades and liquidations independently. |
| `cargo test --locked -p marketforge-engine --features historical` with selected `--test` targets | 68 across five book and seven depth targets, 36 historical normalization benchmark tests, 67 Shared conversion tests. |
| `cargo build --locked -p marketforge-live -p marketforge-sdk --no-default-features`, standalone SDK consumer, `cargo tree -e normal,build`, `python -m pytest -q scripts/engine/testing/test_live_startup.py` | Both default trees dependency-free. Feature graphs checked separately and together. One fresh-build and isolated startup test passed. |
| `cargo fmt --all -- --check`, `git diff --check 1825cd8c HEAD`, strict Clippy and rustdoc for the workspace excluding Engine | Passed with all features, Clippy all targets, dependencies excluded and warnings denied. |
| `zensical build --strict` in docs, `python docs/check_links.py` and local Markdown target checks | 158 HTML pages and 77 local links including reports passed. |

## Native evidence

- Replayed nine fixture directories using `marketforge-fixtures replay` and compared saved audits. Ran [trade replay](../../../workshop/components/parsing/trades/README.md), `verify_admission`, `checked_snapshot`, both Python oracles, `verify_depth`, `verify_integrity` and `verify_observations`.
- Original 770 trades passed across 146 text and 29 binary messages and 27 REST pages. C04 replay used original acknowledgments and trades on loopback. Of 23 WebSocket selections across five venues, 21 delivered 159 frames and 224 rows. Four pre-acknowledgment OKX rows were excluded. Two [Gate futures](https://www.gate.com/docs/developers/futures/ws/en/) JSON selections used integer sizes and were rejected. Negotiated fractional contract support is scripted only.
- Preserved [Batch 06 gaps](../06-normalization-integrity-and-evaluation/RESULT.md#native-evidence-limits), including unavailable inverse conversions and the Bitget history error. Depth matched 1,434 frames, 191,152 levels, 182 variants and 597 adjacent links. Twenty depth variants remain unverified. The pinned REST/WS pair failed reconciliation as expected. No authentic successful bridge. D12 matched 2,366 fields across 421 rows in 418 frames with [23 unverified variants](../../../workshop/components/parsing/observations/COVERAGE.md).
- Verified both Batch 06 diff checksums, original D11 report and three manifest SHA-256 pins. Measurements stay scoped to `439ab472`. No new book comparison.

## Bounded release diagnostics

At `a6aac92e`, Linux x86_64, rustc 1.94.1. Prebuilt release targets ran sequentially on logical CPU 7 after compilation. All four commands exited 0. Single runs include timer overhead and host noise. These numbers characterize only the selected inputs.

| Selection | Observed work |
|---|---|
| `cargo test --locked --release -p marketforge-live --features live-trades --test live_trades executable_dedicated_and_multiplexed -- --nocapture` | 395,126 ns total decoding and inline consumption of 159 delivered captured frames, including first-row formatting. Peer waits, control handling and printing excluded. |
| `cargo test --locked --release -p marketforge-recovery --test bridges bounded_loopback_workload -- --nocapture` | 1.77497 ms for 32 loopback requests, decoding, reconciliation, tree commits and assertions. |
| `cargo run --locked --release -p marketforge-conversion --features causal --example evaluate` | With 64 retained observations, 100,000 operations each took 3,206,916 ns for selection, 11,477,140 ns for validated arithmetic and 14,925,655 ns combined. |
| `cargo test --locked --release -p marketforge-admission --lib profile -- --nocapture` | Dense increasing numeric keys, window 512, 512 samples per operation. Complete batches had 15 new rows and one repeat. Results below. |

| Policy | Insert p50/p99 ns | Lookup | Insert with eviction | Batch of 16 | Inline / heap payload bytes |
|---|---|---|---|---|---|
| Bitmap | 20/20 | 20/20 | 20/20 | 980/1,070 | 48 / 64 |
| FIFO hash | 30/50 | 30/30 | 50/80 | 1,720/2,231 | 104 / 40,960 |

Occupied payload excludes spare capacity, allocator and hash control overhead, and temporary staging. Retention guarantees coincide for this workload only.
