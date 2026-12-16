# Batch 09 execution result

## Batch 09.4

Local main fast-forwarded from `d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`
to `8f88fffc3ae3e81cd2c474bb940a42141f9a829e`. All 50 incoming commits
were confirmed reachable. Verification on that main revision reproduced
the combined matrix and generated identities. The final reporting commits
change task records only. The agent issued no push. During reporting,
`origin/main` advanced to `8f88fffc` at 17:32:02 UTC on 2026-12-16.
The tracking reflog records an update by push. A read-only remote lookup
confirmed that tip. The initiating actor is unknown.

Previous implementation `dfcd9f5eb1fc40b9ebe56a9aa1ed38652ac74ae8`.
Execution base `a4a8aafdd5a7038dc786c81faab88b2569530e3c` includes Batch 10.
Revised and tested implementation `3daa4b18d19ed525e1e43d7ba367e6692f6c368a`.
All eight defects reproduced and corrected. See [remediation and matrix](REMEDIATION-09.4.md),
[independent review](REVIEW.md#094-independent-review) and
[refreshed evidence](../10-market-state-topologies-and-orders/RESULT.md).
The original baseline and prior results follow unchanged.

## Historical record

- Original baseline `dd2acc8c04ef7ea41e374a170c72768eb80e6a3c`.
- Initial implementation, tested and locally integrated revision `a27895633626ccfdb30bf2176bf01150a69e85cd`. Four isolated implementation branches integrated on `batch09/stage`. Local `main` fast-forwarded. Reports committed separately. No push, publication or deployment.
- [Cargo.lock](../../../Cargo.lock) SHA-256 `c30a7fde093d71ca751e75d9b45296463e718fbd9483352b8227e8bebcbf90bf`. All 448 external package versions and checksums preserved.

## Latest revision

**VERIFIED locally** for G01-R3, G01-R4, G02-R4 and G02-R5. Both [independent reviews](REVIEW.md#additional-findings-and-re-review) accepted the corrections before commit. No deferred findings. No native exchange acceptance, authenticated requests, credential access, database work, deployment or remote push.

- Previous implementation `a27895633626ccfdb30bf2176bf01150a69e85cd`. Reviewed HEAD `0ecaef1eddf6026cb8d6a5ec1a67303395c0963c`.
- Parallel corrections `95f498ff` (G01) and `539f35e2` (G02). Combined, tested and locally integrated implementation `ab88b3e9cdc8de429aaaa4022303d5f0d3a5a4ed`. Local `main` fast-forwarded from the reviewed HEAD. The reports follow in a separate commit. Unrelated staged and unstaged work was preserved.
- [G01](../../../workshop/components/connectivity/auth/README.md) requires exact OKX subscription confirmation arguments while preserving private push metadata and generation checks. UTF-8 and JSON validation precede quota, signing and transmission. Valid POSTs keep the original bytes.
- [G02](../../../workshop/components/execution/README.md#interpreting-observations) treats Bybit 170007 as unresolved for both environments and guards known timeout codes at both levels. Definitive OKX outcomes must agree with the envelope. Bybit mixed results, unresolved items and empty lists retain independent semantics.

### Revision verification

The workers ran failing regressions before correction. Replaying only the final test changes on `0ecaef1e` with `cargo test --locked --no-fail-fast -p marketforge-auth -p marketforge-execution --all-features` independently reproduced the failures. Authentication had 25 passes and two failures. Execution had 11 passes and four failures. Both Bybit environments admitted contradictory item and envelope outcomes and all five contradictory OKX combinations passed validation incorrectly.

After review, all positive checks below exited 0 on the integration branch and local `main`. Counts overlap across feature selections. No selected tests were skipped. Existing Engine dead-code and pytest-asyncio fixture-scope warnings remain.

| Check | Debug | Release |
|---|---|---|
| `cargo test --locked -p marketforge-auth --no-default-features` with no features, `http`, `websocket`, then both | 3, 15, 16, 27 passed | 3, 15, 16, 27 passed |
| `cargo test --locked -p marketforge-execution -p marketforge-sdk` | 15 financial cases and 3 SDK suites passed | 15 financial cases and 3 SDK suites passed |
| `cargo test --locked -p marketforge-conformance --features http --test execution` | 2 passed | 2 passed |

- SDK suites exercised three positive and four negative compile probes per selection. The standalone SDK consumer and wallet example passed. The deliberate `cargo check --locked --release -p marketforge-auth --features websocket,log/release_max_level_trace` negative check failed with E0080 at the production guard as required.
- `cargo tree --locked -e normal,build` confirmed independent transport selections, no G01/G02 cross-dependency, dependency-free SDK and default Live, and unchanged production isolation. `python -m pytest -q scripts/engine/testing/test_live_startup.py` passed. Cargo manifests, lockfile and SDK were unchanged.
- `cargo fmt --all -- --check`, Git whitespace checks, Clippy on all affected targets and feature selections with warnings denied, strict rustdoc, strict Zensical build and `python docs/check_links.py` passed across 158 HTML pages. Component guides were updated. The four missing documentation standards remain unavailable.
- C06 and E03 source, fixtures and measurement inputs were unchanged. Rechecked the eight existing artifact identities and all 389 analytics evidence checksums. No regeneration or retiming. The original measurements, coverage and limitations below remain scoped to `a2789563`.

### Revision attachments

Generated from Git with full object IDs and five context lines. Both diffs reconstruct implementation-only tree `edfc7aded5606034a328b33cffe1d3008e162724` in temporary indexes and pass reverse application checks. Only the two earlier report files were removed from the comparison tree. The incremental patch also matches the diff from the reviewed HEAD byte for byte.

| Local file | Comparison | SHA-256 |
|---|---|---|
| `CHANGES.diff` | `dd2acc8c..ab88b3e9` excluding reports, 54 files | `44d4e6ae9e38a84f7d9229fda482afd1a395dfbffcf64c58a7fa76ee042f0434` |
| `REVISION.diff` | `a2789563..ab88b3e9` excluding reports, 8 files | `47bdb949d605ef3cf1ed88f4cb5229334b867979659ba8da4a1f1db07c9a703b` |

## Initial acceptance

| Assignment | Result and supporting evidence |
|---|---|
| [C06](../../../workshop/builder/README.md) · `f00bcc4a`, `4a4453eb`, `d3dbc433`, `a2789563` | PASS. Standalone locked release builds with concrete C04 profiles and per-subscription settings. Eight Bitget spot selections passed accepted, refused and malformed scenarios against actual handwritten sessions with independent row and timing checks. Generated sources, optimized calls and dependency graphs checked. Concurrent reuse, material input changes, corruption, interruption, cancellation and closed or blocked stdout exercised. [Registry regression](../../../workshop/builder/test_plan.py) admits identical compiled bytes with new scoped evidence, then rejects missing proof and contradictory results while retaining both assessments. |
| [E03](../../../workshop/components/book-analytics/README.md) · `b9c4d738`, `2ebc7ab3` | PASS. Checked integer arithmetic with explicit scales, denominations and multipliers including inverse quote notionals. Direct queries and occupied prefix sums compared with independent states across five storage policies. [D10 cases](../../../engine/src/live/tests/combined/analytics.rs) exercise publication, revocation, rejection, generation changes and recovery. Each committed publication rebuilds the optional index. This works without change emission or stable tick coordinates. The design documents the Fenwick and segment tree trade-offs. |
| [G01](../../../workshop/components/connectivity/auth/README.md) · `11a9bea3`, `5abe0032`, `a82d8a16` | PASS locally. Closed global Bybit Demo, Bybit Testnet and OKX Demo endpoint choices, simulation header, bounded time probes, scoped credentials, HMAC and applicable RSA signatures. Independent vectors and synthetic loopback traffic cover exact bytes, channel readiness, correlation, deadlines, quota, cancellation, backpressure, disconnect and reauthentication. No production fallback or order operation. |
| [G02](../../../workshop/components/execution/README.md) · `58aa69a2`, `865f7032`, `b83367e3`, `10398e6c` | PASS locally. Separate venue intents and typed financial projections for the documented spot, linear and inverse perpetual and expiry, and option subsets. Exact grids, independent numeric fields, restrictions, category and revision binding, sparse account changes, mixed items and repeated reports covered. Standalone consumer returned 1,050 cents. Negative probes check static separation of transport, reply, fill and account facts. |
| [Joint test](../../../workshop/conformance/tests/execution.rs) · `18380e06` | PASS. Shared SDK account and environment identities with independent packages. A scripted wallet delta and execution pass through private channel admission. A loopback GET lost its response after receipt. A separate scripted acknowledgment supplies no fill quantity. Account, environment, request and generation mismatches fail. |

## Initial verification

Successful selections below exited 0. Workspace, Live, merge, startup, graph, Python, static and documentation checks passed again on local `main`. Counts overlap. Offline Cargo used the existing local cache. An initial unfiltered metadata command requested uncached Windows `winapi-util` and stopped offline. Filtering metadata to the tested Linux host resolved integration without downloading packages.

| Command or selection | Result |
|---|---|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features --no-fail-fast` | 354 passed, one artifact-dependent Rust driver ignored here and run separately through Builder. |
| `cargo test --locked -p marketforge-live --all-features --tests -- --nocapture` | 55 passed, same one driver ignored. Individual Live and component feature checks also passed. |
| [Focused checks](../../../docs/content/development/testing.md#simulated-execution) | 82 overlapping passes. G01 default, HTTP, WebSocket and combined selections. Eleven execution cases, eight analytics checks per selection including compile-fail, two joint tests. Three SDK harnesses include positive and negative compiler probes. |
| `cargo test --locked --release -p marketforge-auth --all-features` | 23 passed. Separate `cargo check --locked --release -p marketforge-auth --features websocket,log/release_max_level_trace` intentionally failed with E0080 at the production guard. |
| `cargo test --locked -p marketforge-engine --features historical` on affected book, depth, normalization, conversion and merge targets | 501 passed. Nine existing recorded-data and cursor benchmark opt-ins ignored. Existing Engine dead-code warning remains. |
| Default builds, `cargo tree -e normal,build`, external SDK consumer and `python -m pytest -q scripts/engine/testing/test_live_startup.py` | Default Live and SDK have no dependencies. Isolated startup passed. Trade and depth production graphs exclude authenticated connectivity, execution, indexing and development tooling. G01 and G02 remain independent. |
| `python -m pytest -c forge/pyproject.toml -q -s workshop/registry workshop/builder workshop/benchmarking workshop/conformance/test_evidence.py` | 52 passed. Private disposable PostgreSQL 18 cluster on a Unix socket, synthetic local role, verified `marketforge_test` purpose testing, 27 migrations, all schemas present. Shut down and removed after testing. No stored credentials or production database access. |
| Rustfmt including standalone session and writer, strict all-target Clippy and rustdoc on workspace excluding Engine, Ruff lint and format, Pyright and Git whitespace checks | Passed. Generated crate also checked separately. |
| `zensical build --strict` in docs, `python docs/check_links.py` and internal links | 158 HTML pages passed. The four documentation standards referenced by AGENTS.md were absent. Used established component and public documentation conventions. |

## Evidence limits

- Only official documentation, local synthetic peers and existing public market-data captures were used. The [connectivity](../../../workshop/components/connectivity/auth/README.md) and [execution](../../../workshop/components/execution/README.md) guides record V5 sources, supported parameter subsets and exclusions. Bybit POST signing uses a test-only route. Trading, credential validity, native authentication, regional access, permissions, quotas and listings remain unverified. The authentication WebSocket feature caps the shared `log` version at Info in that build.
- The eight generated cases cover Bitget spot loopback data. They establish scoped differential behavior. Plans remain experimental. The Linux GNU builder trusts the installed toolchain and local Cargo cache. A bounded diagnostic writer can lose accepted output on I/O failure or drain timeout. An interrupted assessment can leave compiled bytes requiring reassessment.
- Nine fixture audits reproduced byte-for-byte. The existing trade executable replayed 21 sessions, 159 delivered frames and 224 rows with four early rows excluded. Eight depth confirmation/image pairs replayed. Depth and integrity oracles covered 1,434 frames, 191,152 levels, 182 variants and 597 adjacent links. The observations oracle checked 2,366 exact fields across 421 rows. The [prior limitations](../08-builder-market-state-and-observability/RESULT.md#evidence-limits) remain. Three D11 manifests and the comparison report retained their original hashes.

## Generated trade evidence

The final local `main` run used the [C04 fixture](../../../engine/src/live/tests/live_trades.rs) and [differential driver](../../../engine/src/live/tests/combined/generated.rs). Each row selects one or two subscriptions. The actual generated workspace, executable, plan receipt and case identity remain under `target/workshop/trades/`. The release artifacts were checked against manifest inputs and test records. `readelf`, `nm -C` and `objdump -Cd` identified LLD 21.1.8, direct preflight and normalization calls, and no symbols from the handwritten CLI, execution components or Workshop test infrastructure.

All eight plan, build and executable hashes matched across the isolated integration tree and local main. Fixture SHA-256 `5aaa702f9af86e75f1db6fd60d0e2aeee96c5fb02c8d83c156ae3f127e25b274`, suite SHA-256 `bce78dbf63748b2406f84a69dd00ae2004e916a212603d9e73035a80aabdec70`. Each case records its own driver digest.

| Encoding, representation and count | Plan identity | Build identity | Executable SHA-256 |
|---|---|---|---|
| json decimal1 |`a449196f1e1cfbb4227182d46b56b3c94f61615e7a79b9677a6ab78a5534d3c8` | `f4fb4212aef9a0ae0d4ac2e5e3124d9c5ec6f486e9042cb42e309d550fe7342f` | `e3da5bffc075295c3acd6753008d320435b56348385de463c970e4af49bba863` |
| sbe decimal1 |`266f457ea97f3142fdb7f760114445b00118143ff4b258a7e0f0f250d2582f68` | `6d55a23e8b086c1d32e0318d80c562f931056521ccdf6e4d57862eca7a26dde1` | `760aecba1f428405a966b17a03a41ff0ed0f056f747d51ca06f9bac2045152e4` |
| json decimal2 |`af5d92e6bc606314dc1ec06e8ce8335b33cf344800ee30d84d871a6303ee1308` | `2e8c977b389b58f9f84e5dca93bb12ee38393915695f6a4d772e80fcdcc11e41` | `f4074b6c5c5893da3dc3af6e57fdb9bf4fd7c71176eeca02b9180262496ed33e` |
| sbe decimal2 |`ebc09a4b8a52fa6145441ff8d0a850242e7c2900274c607d2dbc8d35a2a088cd` | `e70bb84a6c65d1055843540486d0ae27db73a1aba6cc2fd798111804d5fdf1c1` | `de22e8e0694464556485ea46f7019528db7f1b94fc91a60dbf942d5dc4d8338b` |
| json fixed1 |`7571d8decac9abe1809dfa323d90a69ab7be87cf4df8df0312b17423c1701b7c` | `d084496d4b871c2d38c5839bb4d4b3b67d573dca6d52a6b807d5b36ce0d4004e` | `0731da9fc88ed899081e268adc42887eb8070b15108a55b0b2ae645f22a2ad9d` |
| sbe fixed1 |`a98bcb898da0a7e0c97b0f09295975030e5b5dd2d028fbff6a505301a36f2d01` | `84c9d3cb6cce090e506ee3fc843544ad5aee8bdb03a993a0440c7c38e8a4ce8d` | `9d3c42476bc46bc646c45f3d9b800cb3fa94aca6ab4a870bc85f29cf91e93ed1` |
| json fixed2 |`f7154578bb7287a6f0cf9a5804e5ee58692c23f81e27f7aef02bc48446f42ce7` | `53a50f2226e193a40d861b21bf79b7ea9e170760ddf1f9ddba6a4d78c810e981` | `5c6f7386ca180d5ad7cf3910c2950c21f7f5b0cba5620a92c3c62dad661cd7c6` |
| sbe fixed2 |`f283db3f2556cba4b0285bf407b3832fdbe7a5b171fa31769e17491579f959d2` | `318300bd769a3b5766972b41b1d3790035cbb28fafd5feef4e833e2db732e163` | `86d0ee11c14ee1021414df7b28656f3bbdf6fdcb7da0d29ad66d1fc82c9d71d2` |

## Isolated analytics measurements

[Workload definitions and commands](../../../workshop/benchmarking/README.md#book-analytics). Linux x86-64, Rust 1.94.1, Ryzen 9 9950X, SMT enabled, logical CPU 7. Measured release and bench binaries directly on the tested revision with no competing builds, acquisition or other benchmarks. Allocation probe SHA-256 `e763e0b7d522aa64e5fd1e685226ccc33d89eb88c3192cf5dcee3ffa5450dc14`, timing executable `b40bf5f1be20b3841f925666224d738f8147c274af5dafb06551c72a4df966ae`. Both release memory checks passed. Raw measurements, build log and summary remain local in `~/.cache/tmp.eTfPzmtRD5/`. The 389-entry `checksums` file has SHA-256 `376b78fa97ab6d71a2b3482e9e6315ecaa9542c5b9a72fd06114052cc5fed072`. The first parser missed one record prefixed by the Rust test name. Reading the marker within each line recovered all 48 without changing raw data.

One mixed cycle includes two validated two-edit commits, each followed by full maintenance and one or sixteen reads. Direct traversal was faster at one read across these cases. At sixteen full-width reads the prefix path was faster for both tested depths and strides. For 64 levels and stride 3, the mixed cycle went from 366.5 ns direct versus 647.7 ns indexed at one read to 2,806.0 versus 1,339.9 ns at sixteen. For two-level reads at that depth direct still led at sixteen. The measurements bracket a reversal without identifying a precise threshold. The index retained 768 extra heap bytes at depth 8 and 6,144 at depth 64, plus 96 inline bytes. Warm mixed and query paths added no heap allocations. Replacement includes fresh allocation traffic in both paths.

The scope is synthetic, fully covered BTreeBook with i64 spot units. Three spacing/depth combinations and two read ratios do not predict production mixes, other stores, network latency or tail behavior under load. Short samples, clock cost, CPU scaling and outliers limit precision. Criterion used 20 samples per case, 50 ms warm-up, 150 ms target and 95% mean intervals. HDR columns are medians of three closed-loop runs of 1,024 samples each. Throughput is the reciprocal of the mean. Retained bytes measure net heap growth in the corresponding operation.

| Path, depth, stride, width, operation | Mean ns [95% CI] | Million cycles/s | p50 ns | p99 ns | Allocations | Requested B | Retained B |
|---|---:|---:|---:|---:|---:|---:|---:|
| direct-d8-s3-build | 1129.0 [1101.9, 1169.5] | 0.886 | 1100 | 1180 | 9 | 2588 | 1584 |
| direct-d8-s3-rebuild | 583.3 [581.8, 584.9] | 1.714 | 580 | 600 | 2 | 384 | 0 |
| direct-d8-s3-w2-query | 21.2 [21.1, 21.3] | 47.170 | 40 | 40 | 0 | 0 | 0 |
| direct-d8-s3-w2-mixed1 | 229.4 [228.9, 230.2] | 4.360 | 240 | 260 | 0 | 0 | 0 |
| direct-d8-s3-w2-mixed16 | 883.5 [881.8, 885.2] | 1.132 | 890 | 910 | 0 | 0 | 0 |
| direct-d8-s3-w8-query | 25.4 [25.3, 25.4] | 39.389 | 40 | 50 | 0 | 0 | 0 |
| direct-d8-s3-w8-mixed1 | 238.9 [238.5, 239.5] | 4.185 | 250 | 270 | 0 | 0 | 0 |
| direct-d8-s3-w8-mixed16 | 1025.4 [1023.3, 1027.8] | 0.975 | 1031 | 1060 | 0 | 0 | 0 |
| prefix-d8-s3-build | 1205.3 [1202.5, 1208.0] | 0.830 | 1210 | 1290 | 13 | 3740 | 2352 |
| prefix-d8-s3-rebuild | 605.5 [603.9, 607.0] | 1.652 | 610 | 630 | 2 | 384 | 0 |
| prefix-d8-s3-w2-query | 16.2 [16.1, 16.2] | 61.910 | 30 | 40 | 0 | 0 | 0 |
| prefix-d8-s3-w2-mixed1 | 287.8 [287.0, 288.6] | 3.475 | 300 | 320 | 0 | 0 | 0 |
| prefix-d8-s3-w2-mixed16 | 793.9 [792.9, 795.3] | 1.260 | 800 | 840 | 0 | 0 | 0 |
| prefix-d8-s3-w8-query | 16.1 [16.1, 16.2] | 61.936 | 30 | 40 | 0 | 0 | 0 |
| prefix-d8-s3-w8-mixed1 | 289.4 [288.5, 290.4] | 3.456 | 310 | 320 | 0 | 0 | 0 |
| prefix-d8-s3-w8-mixed16 | 796.1 [795.3, 797.0] | 1.256 | 800 | 1010 | 0 | 0 | 0 |
| direct-d64-s3-build | 7783.8 [7764.7, 7809.0] | 0.128 | 7691 | 10167 | 33 | 22860 | 13520 |
| direct-d64-s3-rebuild | 4807.8 [4801.5, 4815.5] | 0.208 | 4783 | 6083 | 20 | 4032 | 0 |
| direct-d64-s3-w2-query | 22.8 [22.8, 22.9] | 43.809 | 40 | 50 | 0 | 0 | 0 |
| direct-d64-s3-w2-mixed1 | 254.1 [253.9, 254.3] | 3.936 | 260 | 290 | 0 | 0 | 0 |
| direct-d64-s3-w2-mixed16 | 969.2 [963.0, 977.5] | 1.032 | 960 | 980 | 0 | 0 | 0 |
| direct-d64-s3-w64-query | 83.0 [81.9, 84.1] | 12.049 | 90 | 100 | 0 | 0 | 0 |
| direct-d64-s3-w64-mixed1 | 366.5 [364.3, 369.0] | 2.729 | 380 | 660 | 0 | 0 | 0 |
| direct-d64-s3-w64-mixed16 | 2806.0 [2781.3, 2832.0] | 0.356 | 2841 | 2971 | 0 | 0 | 0 |
| prefix-d64-s3-build | 8093.5 [8077.2, 8110.6] | 0.124 | 8083 | 10471 | 43 | 34764 | 19664 |
| prefix-d64-s3-rebuild | 4999.2 [4987.5, 5012.4] | 0.200 | 4971 | 7031 | 20 | 4032 | 0 |
| prefix-d64-s3-w2-query | 22.3 [22.3, 22.3] | 44.823 | 40 | 50 | 0 | 0 | 0 |
| prefix-d64-s3-w2-mixed1 | 634.3 [631.1, 637.8] | 1.577 | 650 | 670 | 0 | 0 | 0 |
| prefix-d64-s3-w2-mixed16 | 1337.4 [1335.1, 1340.0] | 0.748 | 1360 | 1500 | 0 | 0 | 0 |
| prefix-d64-s3-w64-query | 22.4 [22.3, 22.4] | 44.713 | 40 | 41 | 0 | 0 | 0 |
| prefix-d64-s3-w64-mixed1 | 647.7 [645.9, 649.7] | 1.544 | 670 | 680 | 0 | 0 | 0 |
| prefix-d64-s3-w64-mixed16 | 1339.9 [1337.1, 1342.8] | 0.746 | 1340 | 1400 | 0 | 0 | 0 |
| direct-d64-s12-build | 7647.8 [7633.3, 7667.6] | 0.131 | 7683 | 9767 | 33 | 22860 | 13520 |
| direct-d64-s12-rebuild | 4774.3 [4765.6, 4783.7] | 0.209 | 4723 | 6443 | 20 | 4032 | 0 |
| direct-d64-s12-w2-query | 22.8 [22.8, 22.8] | 43.848 | 40 | 50 | 0 | 0 | 0 |
| direct-d64-s12-w2-mixed1 | 254.2 [253.8, 254.6] | 3.934 | 260 | 290 | 0 | 0 | 0 |
| direct-d64-s12-w2-mixed16 | 960.1 [956.4, 963.4] | 1.042 | 970 | 1000 | 0 | 0 | 0 |
| direct-d64-s12-w64-query | 80.6 [80.2, 81.0] | 12.408 | 100 | 110 | 0 | 0 | 0 |
| direct-d64-s12-w64-mixed1 | 362.9 [362.2, 363.5] | 2.756 | 370 | 390 | 0 | 0 | 0 |
| direct-d64-s12-w64-mixed16 | 2728.8 [2723.8, 2733.1] | 0.366 | 2711 | 2771 | 0 | 0 | 0 |
| prefix-d64-s12-build | 8213.5 [8178.7, 8254.2] | 0.122 | 8091 | 10167 | 43 | 34764 | 19664 |
| prefix-d64-s12-rebuild | 4973.5 [4969.1, 4977.4] | 0.201 | 4991 | 5531 | 20 | 4032 | 0 |
| prefix-d64-s12-w2-query | 22.3 [22.2, 22.3] | 44.920 | 40 | 50 | 0 | 0 | 0 |
| prefix-d64-s12-w2-mixed1 | 641.3 [639.8, 642.9] | 1.559 | 640 | 660 | 0 | 0 | 0 |
| prefix-d64-s12-w2-mixed16 | 1372.9 [1364.9, 1379.7] | 0.728 | 1340 | 1850 | 0 | 0 | 0 |
| prefix-d64-s12-w64-query | 22.4 [22.4, 22.4] | 44.656 | 40 | 50 | 0 | 0 | 0 |
| prefix-d64-s12-w64-mixed1 | 629.5 [628.6, 630.4] | 1.589 | 640 | 651 | 0 | 0 | 0 |
| prefix-d64-s12-w64-mixed16 | 1373.9 [1366.4, 1380.2] | 0.728 | 1340 | 1710 | 0 | 0 | 0 |

## Original attachment history

The previous `CHANGES.diff` covered the implementation from the baseline through `a2789563`, excluding these reports and unrelated edits. Its 54 files reconstructed the exact tested Git tree in a temporary index and passed reverse application checks. Original SHA-256 `86b6c9c19aac03ed099a8d33f6f48414fac8a5151b74df6e8582f48da31a7ac3`. The initial temporary index exhausted the system temporary quota. Repeating in private local cache storage succeeded.
