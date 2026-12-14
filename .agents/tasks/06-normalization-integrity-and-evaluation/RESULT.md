# Batch 06 execution result

**Implemented and verified within the bounds below.** Independent [review](REVIEW.md) accepted the original batch and the Bybit correction. Native coverage is partial.

- Original baseline `18a7d62e30161f7439b60d63e0e9c1cde5e7fac1`.
- Original tested, measured and locally integrated revision `439ab472e0dbdb443c4fef927790895e8d2b8cd5`. Four concurrent worktrees integrated on `batch06/stage` and fast-forwarded to local `main`. Separate report commit. No push or publication.
- Revised implementation tested on local main at `56cc6aaf4e6587d58cd617cc5b3996ea038ce4f1`. No push.
- Local cumulative `CHANGES.diff` SHA-256 `01890af33135b27baa4b2b44294398aa76c27e55e2ad2b0a17c907860d3f7a7c`. Incremental `REVISION.diff` from `439ab472` SHA-256 `bf6cf1e8ff7e3453910967b5921a395248d30943780fc7b2178f845ae030100c`. Both reproduced the revised implementation tree from their respective baselines and passed reverse checks. Generated reports and external data are excluded.

## Latest revision

D08 and D12 now reject obsolete Bybit restarts. The [D08 rules](../../../workshop/components/integrity/README.md#bybit-replacement-admission) share image ordering between Observer and Stream while preserving separate full-depth invalidation. The [D12 state](../../../workshop/components/parsing/observations/README.md#composition) checks selected values independently. Custom state decoders need comparable outputs (`PartialEq`). A rising cross-sequence permits a restart with lower update ID. Independent nonregression checks on engine and service clocks are local freshness safeguards. D08 retains generation fencing. D12 callers still bind a new State per generation.

All revision checks exited 0. No selected failures or skips.

- `cargo test --locked` for integrity, observations and depth decoding passed 21, 16 and 10 tests respectively. Isolated Live integrity and observations passed one and two cases. `cargo test --locked -p marketforge-live --all-features --tests` passed 17 including those consumers.
- Rustfmt, strict Clippy for all targets of those four packages, strict rustdoc for the two changed packages, dependency isolation, local links and Git whitespace checks passed.
- Regenerated both pinned oracles and ran release examples `verify_integrity` and `verify_observations`. The original frame, field and decision counts below were unchanged. The 185 recorded Bybit depth messages include the 30 level-one observations. None had `u=1`. Restart evidence is scripted.
- D11 remains specific to `439ab472`. The report and three manifest SHA-256 pins matched. Book implementations, benchmark sources and Cargo.lock are unchanged. No comparative measurements were repeated or attributed to the revision.

## Acceptance and evidence

| Task | Outcome |
|---|---|
| C03 | [Trades](../../../workshop/components/parsing/trades/README.md), `d7705a9b`, `46fd3f60`. 770 executions from 23 WebSocket and 27 successful GET variants, covering 146 JSON messages, 29 SBE messages and 27 pages. Checked native, separated and fused strategies. Independent fields, sides, identities, times and exact units. Preloaded transformation and consumption measured separately. |
| D08 | [Integrity](../../../workshop/components/integrity/README.md), `8f660d15`, `1f59b4ce`. Replayed 1,434 frames on 182 variants and checked 597 adjacent links. Scripted checks cover three stores, explicit REST binding, generation fencing, expiry, failure atomicity and 1,000 validated updates. |
| D11 | [Comparison](../../../workshop/benchmarking/README.md#comparing-book-policies), `46179426`. Audited all 75 prior cases and 375 files separately. Reverified 305 current configurations per trial. Ten historical i32 probes excluded for missing matching conformance. See measurements below. |
| D12 | [Family matrix and replay](../../../workshop/components/parsing/observations/COVERAGE.md), `a6a26131`, `d4d05ed5`, `439ab472`. Python expectations from pinned bytes and XML matched 2,366 native and normalized financial fields in 421 rows across 418 messages, including one empty page. Preloaded native, BBO and last-price workloads exercised 21,050 rows each. |

[Shared conversion arithmetic](../../../workshop/components/conversion/README.md) uses checked integer ratios with exact Decimal inputs for conversions. Native paths and field decoders stay independently selectable. The SDK owns the denomination vocabulary. D02 reuses the neutral arithmetic. Live consumes each feature independently. Shared, historical and legacy sources are unchanged. No recovery orchestration, Registry promotion or later roadmap work.

D08 holds exclusive access while reconciling. A failed tail clears pending authority and baseline. Historical CRC uses prospective touched levels plus retained native strings, then commits the store and checksum index. Current policy carries no checksum index. Nonzero unexpected CRC fails closed. Historical checksum and REST/WS bridging have scripted evidence only. Replay outcomes were 287 valid, 25 monotonic-only, 572 independent images, 28 REST images, 240 deltas without a bridge, 37 coverage rejections and 245 subsequently blocked frames. Twenty D02 variants remain unverified.

## Native evidence limits

All five original runs, the Batch 05 supplement and three new public runs replayed against their saved audits. Under `~/.local/share/marketforge/fixtures/`, the [oracle](../../../workshop/components/parsing/observations/oracle.py) pins each new matrix. Use the original `run.json` selections with the [B06 runner](../../../workshop/fixtures/README.md) for sampling in fresh directories. The initial local URL check refused the new paths before transmission. Only exact reviewed targets were enabled. No retries, private endpoints or access workarounds.

- `b06-b0ccf1f6-rest` supplied 15 tickers. `b06-b0ccf1f6-stream` made 13 selected attempts including liquidation streams across five venues. `b06-cf1a31d8-derivatives` added two Binance open-interest snapshots, five Gate linear liquidation orders and an empty inverse page.
- D12 verified payloads on 60 JSON streams, five SBE streams and 18 GETs. Twenty-three attempted variants lack financial evidence. Subscription acceptance alone provides none. Bitget linear uses USDT. The OKX SWAP subscription spans instruments, so cross-unit liquidation conversion is disabled.
- Bitget inverse trade history returned 40034. The captured Gate inverse multiplier was zero. Native contract quantities were verified there, cross-unit conversions were unavailable.

## Original verification at `439ab472`

All final commands exited 0 on the integrated worktree and again on local main at the same implementation revision. The isolated measurement campaign ran once on the integrated worktree. Focused repeats overlap the combined counts. No selected tests failed or were ignored.

| Selection | Outcome |
|---|---|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features --no-fail-fast` | 198 passed including SDK compile probes, rejection controls and offline Live |
| `cargo test --locked -p marketforge-engine --features historical` with 13 selected test targets | 68 book/depth and 36 historical normalization benchmark tests passed. Existing dead-code warnings |
| `cargo test --locked -p marketforge-live --features FEATURE --test TARGET` and focused package runs | Separate normalize, integrity, observations, trades, decode, numerical, subscription, books and depth with numerical. Eight trade normalization, 19 integrity and 15 observation regression cases passed |
| `cargo build --locked -p marketforge-live -p marketforge-sdk --no-default-features`, external SDK consumer, `cargo tree --locked -e normal,build` by feature | Both defaults dependency-free. No production Engine or verification tooling. No trade dependency for observations. All 448 external lock entries unchanged |
| `cargo run --locked --release` with trade replay, depth, integrity and observation verifiers | 191,152 depth levels and results above. Depth and observation JSONL hashes `78fd973d8bff862ef20f78d1b54e395bfbdc08be7cf2ba594e4d699bfb34961f` and `33bee8b327389cd36a656afdce745e30e01eb73bd8532b539ede96f8557e7209` include original paths |
| `pytest` Live startup, Workshop benchmarking and conformance evidence | One startup and 13 evidence tests passed. Guarded `marketforge_test` reported testing purpose and 27 applied migrations, no pending migrations or missing schemas. No production DB use |
| Rustfmt, strict Clippy and rustdoc on non-Engine workspace, Ruff format/check, Pyright, Git whitespace and Markdown links | Passed. Pyright reported no errors or warnings using the shared environment despite the missing worktree-local venv notice |
| `zensical build --strict` and `python docs/check_links.py` | Passed across 158 pages. Setup and testing guidance updated. The referenced documentation, style, structure and publishing standards are absent under `.agents/standards/`. No replacement policy introduced |

## D11 local measurement evidence

Original benchmark revision `439ab472e0dbdb443c4fef927790895e8d2b8cd5`.

Use `~/.local/share/marketforge/benchmarks/`. Full matrix and 100 pairwise sweeps in `d11-439ab472-20261214T200701Z.md`, SHA-256 `c32f802b93edab2ae984e61a2131088d58179d6474916da37795cdbfe86f41b4`. Each pin gives the directory UUID and SHA-256 of its `manifest.json`. These manifests bind the verification and timing executables separately, configuration, workload, case, conformance, source, environment and five files per case.

- `1ee856ce-960c-485f-99c8-71a1ecb35353:248a7ece3d93a6b59b21a453e9d9cabb3f0990647a0953ccd03dac25b2e4aa06`
- `0721b775-d195-4af0-be56-648f7d5d1ada:69d4a9b1171303c6353ac5f98c3386b132a7ecf1f490f9e1a802d6a7306943fc`
- `0d35a0dc-fe93-4b22-9ca7-9e0f89a3ac4f:81d81909396cfa4102753b53a43e2ae8d768d53f8dc4f569a83c0204fddfee64`

Measured in the retained clean `/tmp/mff-stage` worktree on Linux x86-64, Ryzen 9 9950X, rustc 1.94.1. CPU affinity 7, no concurrent builds, acquisition or other test jobs. The three serial trials reused prebuilt executables. Each trial ran 305 verification cases before its timing pass. The following commands exited 0 with the Forge environment active. For replay, substitute `--replay PIN1 PIN2 PIN3` for `--run` in the same environment. Replay validated 4,575 referenced files and reproduced the report byte for byte.

```bash
export CARGO_BUILD_JOBS=6 CARGO_TARGET_DIR="$HOME/.cache/mff-d11-target"
export CARGO_NET_OFFLINE=true TMPDIR="$HOME/.cache"
cargo test --locked --release -p marketforge-benchmarking --test book_traces --no-run
cargo bench --locked -p marketforge-benchmarking --bench books --no-run
taskset -c 7 python -m workshop.benchmarking.evaluate_books --run
```

All comparisons use matched i64 units and full coverage within the [common admissible domain](../../../workshop/benchmarking/README.md#comparing-book-policies). For example, the mixed cycle below performs 22 calls with 64 levels per side, stride three, two-row batches and no change emission. Times in ns. Criterion shows the median trial mean and outer bounds of the three 95% intervals. HDR reports medians of nine sets. Initialization includes the first image. Memory in bytes includes retained scratch, with inline bytes separate. No warmed or measured cycle allocated in this profile.

| Policy | Cycle mean [bounds] | Million calls/s | HDR cycle p50 / p99 | Init p50 / p99 | Heap / inline | Init allocations / peak extra bytes |
|---|---|---:|---|---|---|---|
| BTree | 530 [525–827] | 41.51 | 550 / 580 | 7511 / 8967 | 13520 / 400 | 33 / 13520 |
| Dense linear | 1265 [1206–1928] | 17.40 | 1270 / 1310 | 2891 / 2941 | 37632 / 560 | 5 / 37632 |
| Dense bitmap | 1179 [1168–1919] | 18.66 | 1181 / 1220 | 2771 / 3291 | 37728 / 560 | 7 / 37728 |
| Vector linear | 404 [394–601] | 54.40 | 410 / 440 | 6411 / 7283 | 11536 / 400 | 15 / 13728 |
| Vector binary | 291 [288–319] | 75.54 | 300 / 340 | 7031 / 8063 | 11536 / 400 | 15 / 13728 |

- Dense policies traded memory for lower initialization and mutation costs here. At depth 64 and stride three, four-row absolute cycles took 251–254 ns across their means. Their intervals overlap. Binary vector led tree at four edits, tree led binary vector at eight. The four-edit interval separation was under 1 ns.
- For vector lookups at stride three the lead shifted from linear to binary between 16 and 32 levels per side, with overlap at 24. Mixed cycles shifted between 8 and 24, with overlap at 16. Exact lookup always targeted the third occupied level. The results do not characterize arbitrary ranks or misses.
- For dense traversal at depth 64 the bitmap gained the lead between strides three and six, with overlap at four. At fixed span 384, linear scanning overtook the bitmap between depths 32 and 64 as occupancy increased. BTree retains dynamic capacity outside fixed-span choices. These trials only compare requests inside every policy's limits.
- These brackets are exploratory. Fixed order, clock overhead, host jitter, linked changes in occupancy and span, and repeated comparisons limit precision. Overlap remains inconclusive. No independent crossover estimate for snapshot or relative edits. The report retains individual configurations and exclusions. No universal selection follows.
