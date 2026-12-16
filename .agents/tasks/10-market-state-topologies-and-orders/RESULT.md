# Batch 10 local integration

Tested implementation `8e5608db2748ac00e110409c10a403a8dd348e34` on
`batch10/integration`. Starting HEAD and unchanged local main
`d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`. Local integration only.
No remote publication, deployment, exchange requests or native acceptance.

## Baseline and ownership

Verified ancestry of [09.2](../09-generation-analytics-and-execution/REMEDIATION-09.2.md)
through `1dc50c14` and report `2788d4b2`, and [09.3](../09-generation-analytics-and-execution/REMEDIATION-09.3.md)
through `dfcd9f5e` and report `bfd592c3`. Subsequent baseline changes were
documentation and branding. Relative to 09.2 the affected implementation
inputs were authentication, trade projections and Registry. Rechecked the
actual locked graphs and trade provenance. The initial Rust workspace
selection below passed 386 with one ignored artifact driver. The initial
Python selection passed 54 including the guarded Registry races and C06.
Historical results retain their original scope.

Three worktrees started from the same commit. The integrator owned the
shared feature and dependency edits, Cargo.lock, the peer harness, additional
quota and evidence checks, public documentation and final verification.

| Worktree | Integrated head | Decision |
|---|---|---|
| [D13](D13.md) | `703d9706` | Generate experimental depth sessions. Share stream identity and frame input through depth with D09 re-exports. Keep the handwritten CLI fixed BTree. |
| [E07](E07.md) | `9afcdbd8` | Retain inline consumption for the measured operating envelope. |
| [G03](G03.md) | `bb01493c` | Activate typed simulated orders explicitly in auth. Preserve standalone transport and execution contracts. |

Reconciled the shared peer file with its OKX reset extension. Added
[restart and failed maintenance cases](../../../workshop/builder/test_revocation.py),
[depth evidence vetoes](../../../workshop/builder/test_plan.py), the extracted
Bitget fixture hash in trade receipts and [inverse and batch checks](../../../workshop/components/connectivity/auth/tests/orders.rs).
During integration a new test reproduced false acknowledgment of a Bybit
WebSocket response with malformed Timenow. The corrected classifier keeps
that result unresolved and rejects extra rows on single requests.
The focused regression passed and the Rust matrix was repeated.

## Integrated verification

Linux x86_64, rustc and Cargo 1.94.1. Commands used offline Cargo and
locked builds. Counts overlap. Each final positive command exited zero.

| Selection | Debug | Release |
|---|---:|---:|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features` | 403 | 403 |
| `cargo test --locked -p marketforge-auth` with no features, http, websocket, both | 3 / 15 / 23 / 34 | 3 / 15 / 23 / 34 |
| Same four selections with orders | 10 / 29 / 37 / 51 | 10 / 29 / 37 / 51 |
| Live live-trades, live-depth, live-depth-ws individually | 22 / 30 / 11 | 22 / 30 / 11 |
| Live live-trades with `--example trade_topology --test live_trades` | 12 | 12 |

Release adds `--release`. Each workspace and Live trade selection ignored
one generated differential driver. Builder ran that exact driver explicitly
for eight release binaries. The SDK harnesses exercised three positive and
four negative compile probes per profile. Combined Workshop conformance,
G02 financial validation, named trade records, G01 Close and scheduled
heartbeat behavior, Gate null sides, Bitget sequence semantics and D09
cooperative drainage remained covered. Optional native recordings were
not acquired. No additional native coverage is claimed.

- `python -m pytest -c forge/pyproject.toml workshop/registry workshop/builder workshop/conformance workshop/benchmarking -q`
  passed 82. The isolated Unix-socket PostgreSQL 18 cluster used
  `marketforge_test` with Forge testing identity and migrations 1–27.
  Both selection types checked linked and unlinked UUIDs, stale and
  unrelated evidence, exact failures before and after registration and
  contradictions after compilation. Transactions rolled back and the
  cluster was stopped. No persistent promotion.
- Offline startup passed outside the repository. Inspected locked
  normal/build graphs across 35 selections including each Live feature,
  combined trades, depth, ordering and observability, all eight auth
  selections, SDK and execution. Default Live and SDK have no normal or
  build dependencies. Market data has no auth or order dependency.
  Development tooling remains outside these production paths.
- Workspace Rustfmt, Clippy on affected packages and all targets with
  `--no-deps --all-features -- -D warnings`, individual Live paths,
  Rustdoc with warnings denied, Forge Ruff lint and format and strict
  Pyright on 13 changed Python files passed. Zensical strict build,
  internal links across 158 pages and Git whitespace checks passed.
  The historical Engine dependency retains the dead-code warning
  and unrelated Clippy findings recorded in D13. The startup pytest
  environment warns about the default async fixture scope.

## Current evidence

All 448 external package versions and checksums stayed fixed. Cargo.lock
SHA-256 changed from `c30a7fde093d71ca751e75d9b45296463e718fbd9483352b8227e8bebcbf90bf`
to `4de92cc3672854dacce27243fb294fae574d97f948d0a54a4fac085755f386a6`.
The original C06 source fingerprint was `9ef561f4f821d3341a0b4b255d492558bae2f92b9d3d033630bb17d2ae16ce42`.
Fresh Builder source fingerprints on integration follow. Analytics
adds its source to the input set. The artifact recipe records actual
generated features and compiler settings.

| Live path | Analytics | Source SHA-256 |
|---|---|---|
| live-trades | False | `2c35a37bfb894fa8b729605a42372d06bfb518a02d157e31badf9880c0403c85` |
| live-depth-ws | False | `cf77bcd04332c124b7f78cf262dba4b2c4c3c8f0724cb7d3cfdb1f781d1b177b` |
| live-depth-ws | True | `7c4e7e3ac8ab7215523020dad60409893b3dac742c689accfa288cd1b1399fb9` |
| live-depth | True | `ba1a50579a5a05fb254c0d2d6a779341bfc5155be5359efa6b371eaa603a3f27` |

[Depth peer](../../../workshop/builder/depth_peers.py) SHA-256
`69bc84085d435a0a4349ab27abd100b8077f738eaf517bb407497473ef568c15`.
[Order fixture](../../../workshop/components/connectivity/auth/src/sample.rs)
`f6c0f2b146c22fdc090b1f84439b8d583e063b8452bea81f5448d679c1144b8d`.
The Bitget fixture and timing executable match E07. All 21 artifacts
below were resolved again on integration, reused after validation and
rehash checked. Each C06 case matched its current assessment and shared
fixture. Full hashes reside in the local Builder stores. The canonical
digest of the map from row name to full plan, build and executable hashes
is `880ef399b7583a75441abbb9b0310c2ba97aa9200ab7836c5158da02a1ea8445`.
Table values are SHA-256 prefixes.

| Case | Plan | Build | Executable |
|---|---|---|---|
| bybit | `93ba1d57d75d2ad7` | `213d4759a82097db` | `ea651de07a5ab2ae` |
| bybit-one | `1d66df36132322e7` | `0dde9b6ca0d822ac` | `ddc643fabf8e3d9d` |
| gate | `3c9b0b8c35b0f0a9` | `e4038a50d40f9f63` | `ac4371b4eac9ab11` |
| gate-sbe | `c41210634327296b` | `7fd2c17440b9ce6a` | `0ab998ac3a6fa681` |
| gate-observation | `d0a85c3ab2d6662a` | `fafb4670159f50f6` | `4995b068fa48b838` |
| bitget | `5448d599781f6bfc` | `2ae2bbb6e402b90d` | `e9026dad485aacf8` |
| bitget-sbe | `bde8f792ca9cdff3` | `a6a847bb0cc091e7` | `5f8edb8981c69e81` |
| okx | `c6cdba7701433c4c` | `476f91697b876aa9` | `711467d7090886eb` |
| binance | `7fffa9589f09eda6` | `b981fd875448ed01` | `3a337761a965db03` |
| binance-direct | `05bf9f59f8cc3194` | `c6257a08af6064ab` | `abea8195e085d722` |
| okx-prefix | `de3de347a8f63f2d` | `1d65dfce0ab19cad` | `3156c039a7cfa3dd` |
| bybit-prefix | `60ea192841a307a8` | `8deb3689441ca414` | `91be99966126b8f0` |
| bybit-changes | `eb1537974a35cdf3` | `28ea443a94ddf8ae` | `f6c434b6eeb870fa` |
| trade-json-1-decimal | `055e9f76ae4feb43` | `558ba35f815300e8` | `70cfffb4da664cb9` |
| trade-json-1-fixed | `797e089d745975b6` | `13a9078a23d9145f` | `67146a0400a0ec96` |
| trade-json-2-decimal | `56b9a5a8908f01c8` | `1db8dab963497f54` | `121d07fd39d64358` |
| trade-json-2-fixed | `1affe9f403f94129` | `c9486f04eb3d0868` | `d025c586c4b2beaf` |
| trade-sbe-1-decimal | `c25b3672c9e4ebd7` | `9875d0d7f8b6b146` | `d1668ca25cd56caa` |
| trade-sbe-1-fixed | `bae0b9ed7ea5d1f5` | `99996c0e598c73d5` | `8425d79607c93fd5` |
| trade-sbe-2-decimal | `b9da29d2cd99b157` | `7055e869261516f6` | `2518ead9ba821175` |
| trade-sbe-2-fixed | `75c88d16034b15ac` | `5122f6fa4973823f` | `b41cd73e90019153` |

### Depth exclusion and authority

Repeated D13's cumulative jemalloc procedure against the integrated
release builds. Observation used 522 allocations and 501,512 bytes,
BTree 526 and 502,120, changes enabled 528 and 509,544, prefix enabled
528 and 502,504. Whole-process byte counts were 96 higher in each case.
The relative differences and allocation stacks agreed with the individual
controls. No universal resource claim follows.

Inspected `nm -C` and `objdump -Cd`. The Bybit observation retained
Observer calls and protocol symbols with no Stream, book, prefix or
recovery symbols. BTree retained sparse storage and mutation calls.
Prefix calls appeared in the indexed control. Bybit WS-only samples had
no Tokio mpsc symbols. Binance recovery retained HTTP transport machinery,
mpsc and D09 cooperation. Protocol clocks and generation checks remain.
Symbol absence alone cannot exclude inlined code. These observations
complement the graph, behavior and allocation checks.

Direct and prefix results agreed through same-generation Binance recovery
and a linked OKX reset. Bybit's unverified edit revoked the view before
the next valid image. A valid pair of fixed-point fields whose product
was inexact in cents caused callback refusal and retirement without a
second answer. No session caches query answers. The composition remains
experimental even when catalog requirements pass.

### Integrated direct trade repeats

Rebuilt the locked release example and repeated the [E07](E07.md)
procedure with the same executable hash, placement, rates, consumer,
warm-up and deadlines. Compilation was idle and the database stopped.
Both allocation controls reproduced the E07 counts and bytes. For the
operating rates through 50,000 frames/s, completion p99 ranged from
92,360 to 181,709 ns over three runs. All 589,824 measured attempts
including stress committed. At 500,000 frames/s, SBE completion p99
varied from 1.41 to 2.07 ms with similar source lateness. Three repeats
do not characterize extreme tails or establish a saturation point.
No measured operating miss justified a computational handoff. Worker
implementation, comparison, queue limits, failure, cancellation, fencing
and shutdown checks remain deferred. Columns report p50/p99/p99.9/max.

- Run 1 `7dd453ca-4e75-4df1-8967-ddc723349909` JSONL SHA-256 `226fd09f20cec3ce012ed0c504b8f564bc3a83b0fd8053e1c2cfeb8920b2ab87`
- Run 2 `9eda99a6-0ec8-4986-96af-e3407c6903b7` JSONL SHA-256 `b2b8d8e5384b6cfb151fa5157983af6b813c8d9247c9e883dae0db0d7cd94071`
- Run 3 `2549b791-b752-4f36-b7da-507dadc824df` JSONL SHA-256 `99c3d842e4ed1062a6698946039aade0cd20457be61c572f9ce62a0e6b68292e`

Each row records 32,768 committed attempts, zero refusals and zero
unfinished. Times are ns. Throughput is rounded to whole frames/s.

| Run | Format | Offered/s | Achieved/s | Source lateness | Scheduled completion | Consumer |
|---|---|---:|---:|---|---|---|
| 1 | JSON | 10000 | 10004 | 89513/147244/213550/338645 | 119268/174028/230261/1546109 | 50/150/160/5980 |
| 1 | SBE | 10000 | 10005 | 79062/143654/153549/199697 | 96303/152827/183362/232669 | 40/140/141/850 |
| 1 | JSON | 50000 | 50017 | 68093/85244/95137/182875 | 81052/100899/120015/197466 | 40/50/80/5020 |
| 1 | SBE | 50000 | 50017 | 67935/93915/110412/148089 | 75142/114569/125106/156579 | 30/50/60/1980 |
| 1 | JSON | 500000 | 499483 | 43991/85617/98532/104200 | 69855/111022/123838/131640 | 40/50/50/2980 |
| 1 | SBE | 500000 | 499614 | 696902/1405177/1413416/1416883 | 703922/1412315/1420416/1426633 | 20/40/50/1920 |
| 2 | JSON | 10000 | 10004 | 93237/144167/150503/178541 | 120659/181709/214145/240228 | 50/150/160/240 |
| 2 | SBE | 10000 | 10005 | 73601/140331/158928/233361 | 87740/149730/187034/273823 | 30/140/160/980 |
| 2 | JSON | 50000 | 50017 | 67881/85118/97642/191560 | 80978/100497/122446/206791 | 40/50/60/2730 |
| 2 | SBE | 50000 | 50017 | 67536/86379/105043/120060 | 74738/110957/121139/132390 | 30/50/60/2450 |
| 2 | JSON | 500000 | 499642 | 51686/98732/106324/110131 | 76389/121679/127737/131517 | 40/50/50/120 |
| 2 | SBE | 500000 | 499889 | 820297/1490724/1500459/1504455 | 827352/1497373/1507593/1510656 | 20/40/40/550 |
| 3 | JSON | 10000 | 10004 | 91234/144000/150303/167992 | 122909/179508/208297/226612 | 50/150/150/240 |
| 3 | SBE | 10000 | 10005 | 74944/142663/158462/236137 | 90207/152177/189052/257468 | 40/140/160/380 |
| 3 | JSON | 50000 | 50017 | 67864/85001/92733/109132 | 80960/100318/112923/125213 | 40/50/60/1910 |
| 3 | SBE | 50000 | 50018 | 67615/85132/91505/109371 | 74828/92360/98500/115251 | 30/50/50/1330 |
| 3 | JSON | 500000 | 498221 | 143915/419658/427487/431256 | 173224/447164/454735/459264 | 40/50/50/630 |
| 3 | SBE | 500000 | 497641 | 1301123/2059466/2066553/2070030 | 1307688/2066042/2073970/2079589 | 20/40/50/340 |
