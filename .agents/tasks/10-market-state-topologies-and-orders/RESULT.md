# Batch 10 local integration

## Revision 10.1

Tested implementation `57ba6dd9cb0c7f7b16479540e3913936952ded9b`
includes `2c0d1429` (02 and 03), `270233eb` (04) and `57ba6dd9` (01 and 05).

Original baseline `d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`. Previous
integrated source `3daa4b18d19ed525e1e43d7ba367e6692f6c368a` matches Engine,
Workshop and Cargo inputs at the [plan](PLAN-10.1.md) baseline `c2584fa7`
and approved HEAD `b91c4afc0be3b8f4f78ad55101effaaab49900d2`.
Implemented directly on local main. [Independent review](REVIEW.md)
was read-only. No branch, worktree, push, deployment, exchange requests,
credentials, new native fixtures or Batch 11 changes.

### Reproductions and corrections

| ID | Before correction on the approved baseline | Revised behavior |
|---|---|---|
| 01 | LocalOkx delivered the trade, ran the 1050 ms consumer and issued a second probe after a single unsolicited pong in the same TCP write. | B01 marks the underlying successful read count and queued prefix immediately before dispatch. Complete codec-buffered replies stay stale. A reply requiring another read can qualify even during blocked flush. Ordinary sends preserve the mark. LocalOkx with one and two pongs now times out after one probe and one trade. |
| 02 | Confirmed Orders remained ready exactly four seconds after submission before receive. | Readiness fails and the next matching mutable entry retires the owner. Stale generations cannot retire it. The prior order remains unresolved. New attempts make no reservation, serial advancement or transmission. |
| 03 | OKX id/code contamination returned Private. | Reject contradictory top-level fields on OKX and Bybit while retaining legitimate update identifiers and nested order fields. A matching cancel-order response with a private arg or channel cannot complete an operation. The arg guard already existed in Prepared. |
| 04 | Native depth accepted an ETHUSDT wrapper on an otherwise valid BTCUSDT stream. | The same borrowed route checks apply to wrapper and payload. Invalid data cannot advance sequence or publish analytics. Pending recovery and recovered-book failures invalidate without a tentative update. |
| 05 | Close across a probe deadline returned Send with NotSent and Closed. | The automatic reply runs under the read bound. Observed Close suppresses dispatch. The blocked TCP test exhausts cooperative budget before the reply write, advances time across the deadline and observes zero attempted probes. Confirmed Close succeeds, pending fails Incomplete and expiries retain precedence. |

Receipt means enough bytes reached user space to complete a message.
The implementation cannot infer remote send time or kernel arrival.
A fragmented message completes with its final bytes. No extra frame queue
or speculative drain. B01 duplex checks separate codec buffering from
TCP segmentation and force an inbound response while flush is pending.
The specific 1050 ms stall uses a handwritten test profile. Generated peers
use production intervals and compare externally observable controls.

### Verification matrix

Locked offline Cargo on Linux x86_64. Selections overlap. Both profiles use
the same feature choices, with release adding `--release`.

| Selection | Debug | Release |
|---|---:|---:|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features` | 432 | 432 |
| Auth neither, HTTP, WebSocket, both | 3 / 16 / 27 / 39 | 3 / 16 / 27 / 39 |
| Same with orders | 10 / 30 / 43 / 58 | 10 / 30 / 43 / 58 |
| Trades native and normalize | 12 / 22 | 12 / 22 |
| Live live-trades, live-depth, live-depth-ws | 30 / 34 / 11 | 30 / 34 / 11 |
| Live combined trade, depth, observability and ordering | 61 | 61 |
| Live trade_topology example and live_trades tests | 20 | 20 |

The workspace included conformance, three passing SDK compile cases and
four required compile failures per profile. Release auth with WebSocket
and trace logging failed intentionally at E0080. The trade-enabled suites
ignored one artifact-only driver, exercised separately by Builder.
The 35 distinct normal/build graph checks retained dependency-free default
Live and SDK, WS-only depth isolation and no order dependencies in public
market data. All 448 external pins and the lock hash remained unchanged.

Existing B04 replay passed 770 trades and 1,434 depth frames with 191,152
levels across 182 variants. Eight Bitget and twelve Gate RPI selections
still lack authentic fixtures. Synthetic cases do not certify venue support.

Workspace Rustfmt, scoped all-target Clippy with warnings denied and no
dependency linting, individual Live feature Clippy, Rustdoc with warnings
denied, Ruff lint and format and strict Pyright on three Python files passed.
Offline startup passed once. Strict Zensical and local links across 158 pages
passed. The historical Engine dependency still emits its dead-code warning.

### Persistence and executable equivalence

Forge pytest across Registry, Builder, conformance and benchmarking passed
76 non-database tests (12 deselected) and 12 database tests (76 deselected).
Registry contention and concurrency separately passed 3 (7 deselected).
Used guarded `marketforge_test` on disposable PostgreSQL 18 over a private
socket with the Forge marker and migrations 1–27. Stopped the cluster.
No evidence promotion. Shared-target builds ran serially.

Builder ran the ignored generated differential driver on eight fresh C06
release binaries covering JSON/SBE, one/two and fixed/decimal. Checked
passing receipts and hashes. Driver SHA-256
`a254a0423071cd5a5ce6ef518b7b422de75936cf1d6d8485688ca089bf13ab58`.
D13 covered fresh and cached artifacts and conflicting wrapper identity.
Both handwritten and generated peers at Bitget text and Bybit JSON cadence
timed out on an ignored probe. A timely pong coalesced with two transport
Pings rearmed the next probe, which expired unanswered. Trade peers also
distinguished confirmed Close from Incomplete before acknowledgement.

Baseline failures captured the first failing examples per finding.
The single pong and OKX failures stopped those tests before their second
variants. The expanded two-pong and Bybit cases passed on revised sources.
The first Close fix broke Send. A retained compile guard passed after
correction. Review also caught a dispatch mark overwritten by subscription
writes. No unexpected final failures remain.

### Allocation and optimized code

D13 release jemalloc interval-one cumulative samples matched prior totals
(allocations / bytes) for observation 522 / 501512, BTree 526 / 502120,
changes 528 / 509544 and prefix 528 / 502504. Demangled nm and objdump
inspection of five binaries found observation and heartbeat without book
stream, prefix or recovery on Bybit observation. Storage remained in BTree
and changes, prefix calls only in indexed output, and no mpsc in WS-only.
Binance retained recovery and mpsc with no disabled application heartbeat
calls. Inlining limits conclusions from symbol absence alone.

For 5120 client frames including warmup, thread-local JSON measured 10540
allocations, 7836996 bytes requested, 7844684 released and 183529 peak
extra. SBE measured 5418, 5215312, 5223376 and 183062 respectively.
Counts were unchanged. Each byte metric increased by **160 bytes** in
both formats. Comparing the archived 09.4 example and current disassembly
showed one Runtime::block_on allocation growing from 27344 to 27504 bytes,
consistent with a fixed future cost. These figures exclude process RSS.
Consumer retention stayed at one Rc with a 16-byte i128 and no frame
backing. No new per-frame allocation, lock, routing or message copy.

### E07 decision

Three isolated runs pinned to CPUs 10 and 11 with PostgreSQL stopped and
compilation idle used synthetic two-row Bitget BTCUSDT, absolute burst 16,
1024 warmup and 32768 measured frames per cell. Build jobs 8.
Settings `1cd9d04fd0fe894925873347320c545e75ead66889381c6e4df6b2a602715227`,
timer `c839fa81896d3ccf69933052eb60f7623848fdfe72bb6f8dbd8e0eea4e74210a`,
allocation probe `73376ef5a6dd6c9ae2116d4af59ba171a722386aa53b8a874e7be44fd9d79355`.

All 589824 frames committed. Through 50k/s every cell achieved at least
the offered rate (95% required, final burst affects rounding). Completion
p99 ranged from 99025 to 168295 ns versus prior 109455 to 871902.
At 50k SBE worst p99 increased from 119264 to 133916 ns.
At 500k worst JSON p99 rose from 1520438 to 2605715 ns and SBE from
1276473 to 2013564 ns. Minimum JSON throughput fell from 490893 to
488311/s. Both worst tails occurred in run 2 with source lateness p99
1582771 and 1289091 ns and callback p99 40 and 30 ns respectively.
Three runs cannot attribute this degradation or establish saturation.
No reproducible operating miss justifies workers. Deferral stands.
Timing columns give nearest-rank p50/p99/p99.9/max.


- Run 1 `faea2cd8-9a4a-4e5f-a97f-ce74aad49704` JSONL SHA-256 `0e00f983d457941477f55893a7c0dbb2e7cba19f9694dccb79a9d72407da9321`
- Run 2 `79ab64e4-bdc0-4ee5-b79d-f7e0f6ea4e3c` JSONL SHA-256 `c51cc4ef1ff34dd06d5e158867ddeb34c6e5e842d5a141177bd1cd721fe8158d`
- Run 3 `76150d6a-6f3a-4a19-a7c2-7e93c1c3b802` JSONL SHA-256 `c64eccb556bfb0dc8ed034aed0862ec6e4ec692ea132df781239742e21fc4212`

Each row records 32,768 committed attempts, zero refusals and zero
unfinished. Times are ns. Throughput is rounded to whole frames/s.

| Run | Format | Offered/s | Achieved/s | Source lateness | Scheduled completion | Consumer |
|---|---|---:|---:|---|---|---|
| 1 | JSON | 10000 | 10004 | 72912/125994/1850225/3418104 | 90923/168295/1958609/3531608 | 20/110/130/170 |
| 1 | SBE | 10000 | 10004 | 75799/130206/972234/2287859 | 88408/156357/984575/2332781 | 30/110/120/470 |
| 1 | JSON | 50000 | 50017 | 64860/78596/87408/161461 | 75335/99025/116899/182002 | 20/50/70/1820 |
| 1 | SBE | 50000 | 50018 | 65272/95341/220212/556865 | 71063/111200/1424490/2045699 | 20/40/50/1560 |
| 1 | JSON | 500000 | 499801 | 40076/76053/80973/99186 | 56684/204671/267717/292656 | 20/30/40/90 |
| 1 | SBE | 500000 | 499691 | 40042/75424/77972/82238 | 45779/81166/84427/97238 | 20/30/40/2651 |
| 2 | JSON | 10000 | 10004 | 74918/127642/143335/1062135 | 92268/147329/195977/1091096 | 20/80/140/2830 |
| 2 | SBE | 10000 | 10005 | 73948/129047/793098/2335148 | 83197/150832/817439/2349349 | 20/80/120/2870 |
| 2 | JSON | 50000 | 50018 | 64542/79225/132723/599232 | 78006/102224/142694/618152 | 20/50/60/150 |
| 2 | SBE | 50000 | 50018 | 65923/96196/111304/191714 | 71889/109023/127367/198754 | 20/40/50/1430 |
| 2 | JSON | 500000 | 488311 | 46815/1582771/1668889/1692666 | 78770/2605715/2686255/2713941 | 20/40/40/282471 |
| 2 | SBE | 500000 | 499881 | 48916/1289091/1409625/1434895 | 55362/2013564/2438247/2488637 | 20/30/40/2170 |
| 3 | JSON | 10000 | 10005 | 67756/111995/1203953/2534864 | 82660/139208/1210173/2573276 | 20/80/120/9070 |
| 3 | SBE | 10000 | 10004 | 70000/125305/1905622/2283733 | 79542/148685/1943114/3250409 | 20/80/130/300 |
| 3 | JSON | 50000 | 50017 | 64557/79029/695929/1006758 | 76068/102858/725678/1075051 | 20/50/70/180 |
| 3 | SBE | 50000 | 50018 | 66939/128739/2476188/3062766 | 72864/133916/2714798/3336357 | 20/40/50/4330 |
| 3 | JSON | 500000 | 499874 | 40313/115878/236311/260309 | 57047/305681/387105/414115 | 20/30/40/140 |
| 3 | SBE | 500000 | 499926 | 40123/75612/78445/92123 | 45742/81350/85124/97633 | 20/30/40/170 |


### Refreshed evidence

Live rows give feature, analytics flag, source and feature hashes.
Suite covers Live Rust tests, Builder and Registry Python tests and auth
integration tests by path.

```text
live-trades False b61a06e52c50f8f6528c854be0ce8838e589070b8b802dcc451645de162670cd da05f988dc029b9c4d14ac530d6bf3039d75471f2e839afd737662f3f214b476
live-depth-ws False 16d837d7916a920f18ac13e5d8fa753ffba51902ba77de44f482c1b3a73f173a 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da
live-depth-ws True 5b510a082f083dcdc76eb250f6de1509efb5eb0c820210e754337f8dd52b39b8 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da
live-depth True caa4149240e48d23e1fb9e329af349d186c2fc16a772869e6d9e054c85faf2bc fcb8cb3972f2f42445bfdcdfd83a01cb0ac4e5741543a99db2dfe63e3c7f75a5
Cargo.lock 8ff12e69f3896605abc38736761761d5837dfa5b0714bab837fe2ca091cc8a11
engine/src/live/tests/support/bitget.rs 57b68559ed00174a72b58a6a03e48fcf17441b3dbc2b0175509953f996891931
engine/src/live/tests/live_trades.rs bdcc7006e7bd31aa9d3741ce1303818d30b16dcd8db8deab4a2ff0745f352e28
engine/src/live/tests/combined/generated.rs bce78dbf63748b2406f84a69dd00ae2004e916a212603d9e73035a80aabdec70
workshop/builder/depth_peers.py 32bbd40562a4c098e648858346f8a21d6fd6378f1a69cfb82ada0ef5f8900ced
workshop/builder/test_session_timing.py 84d0516c01243c2861d9d09ed5e684cba824a95e6659ad60a9b01c743ad93a19
workshop/builder/test_depth.py 14ecaf553ed7e7e48864c4e83a873a42dddae061522c5f6b19921fab815dd44f
engine/src/live/examples/trade_topology.rs e13031f682670dad8485aaf11eb4e828141376ab8d4293b31281d64a7dd102a5
workshop/builder/test_artifact.py 7e776f16e7836d07f197dc40c556f46a66346f63fbebb2dfa334b2ee99740a2c
Rust rustc 1.94.1 (e408947bf 2026-03-25) cargo 1.94.1 (29ea6fb6a 2026-03-24)
suite 1e1210dc4dc0184b4e1d4ada16aa90bccb6ba5438d7c9f2f57d8427bd64e9fbf
```

All 22 selections resolved again with cache reuse and executable hashes
checked. C06 assessments passed. Registry digest of ordered full identity
tuples `52fd91669275edf6ef38d1d2f9c5722ae1a246dedeadf3045586c10692d0c978`.
Prefixes follow.

| Case | Plan | Build | Executable | Assessment |
|---|---|---|---|---|
| bybit | `0d2346c5dc50fd4d` | `455ddc06ece21056` | `b03642376a7dc879` | `0aa356a0ad9b6992` |
| bybit-one | `c28a7ff593dc16f2` | `ca20896b61cebba4` | `7b2893662b4a306f` | `9879ef38b3a6aa8b` |
| gate | `5b66e37ce8e7b216` | `3e9016515cd30404` | `948a44c0f20ab5ed` | `fee8722f85d29570` |
| gate-sbe | `37cdd1e8d3271c56` | `397ed649ce78a2f1` | `a041959950f0bbb1` | `5723fe63b8e34a17` |
| gate-observation | `5f766d08ca7ea404` | `36211bb73f348aef` | `b68e3311b8c84220` | `857f291eb118edbf` |
| bitget | `c8c41d56d264b914` | `22a747bd5e08c9d1` | `cec104e43d02aab0` | `1e496d18de594ef1` |
| bitget-sbe | `a1a828304e6a71f3` | `149ebb981ff579cf` | `29bbfc95a887aabf` | `352092f6dd1e6b95` |
| okx | `af958c641c031c84` | `82bfab76cc6343ca` | `ef46d555e670ce9e` | `c0473dc70fd9d735` |
| binance | `b812eb0577ad2aae` | `7db358ffb811d93e` | `2ef1cc31157a9f90` | `e524c253961a4c17` |
| binance-direct | `bc646a6c5aff7aca` | `5bf4e6c2e10f4481` | `bcabcc4d54f32a9b` | `c3a91f425589967e` |
| okx-prefix | `2d88046732b9e019` | `f4abb8790756f302` | `473fec215d7d4ec5` | `69914fc76e85de10` |
| bybit-prefix | `6e6e951bfa782ffa` | `0891be86f6cc2ad8` | `739a2a86af1ec36f` | `93e1d1a9bcb76c5e` |
| bybit-changes | `948b099b37b73d28` | `17a52ec857673fe5` | `d1a91cccfe614c40` | `b71f7fa3fb4f0eb4` |
| okx-linear | `2345a1c8814eea18` | `70b87f4e4100c968` | `ea8c20c17ac65656` | `7382d1e99cb3f872` |
| trade-json-1-decimal | `5cba5b07bffbccf4` | `a254775f91224950` | `27834183b70a4b6f` | `251331508d8756ef` |
| trade-json-1-fixed | `d7ea1bc3d041ea70` | `4797cc4b205c09a2` | `c39f721efa8a1033` | `5e1c1d1999e521fe` |
| trade-json-2-decimal | `fef69d176ec0f764` | `fe0db0ec11777c18` | `e9d133cb06b2beed` | `ee5b5b038b5bebbd` |
| trade-json-2-fixed | `4574bb04e6cd4604` | `54778d94a5bd09ed` | `3e54d0fa32687742` | `af1a9f8463796dd9` |
| trade-sbe-1-decimal | `4b223ae55303e529` | `ae47961d14c7e548` | `4029d2b126f4fece` | `2e90b3c6470a66b9` |
| trade-sbe-1-fixed | `3369c6b4aa903b10` | `093c3e4856efdbc0` | `5eef7f27b8887bd6` | `c5cf9ebc926e327e` |
| trade-sbe-2-decimal | `97513d55a6063ed0` | `372667154e4d9fd0` | `130c7a7d5a6b51af` | `936926d81c05a8a9` |
| trade-sbe-2-fixed | `78df3fe8942ae2ea` | `0fc8bfaf36fed152` | `abc1532d7bbe0774` | `de2d36d696bad180` |

### Local review attachments

Ignored `REVISION.diff` (1856 lines, 19 files, SHA-256
`2634dc59bda3d7fbc4b5192a4195c1a6189037d844521e73c43f3295654c7172`)
replays `b91c4afc..57ba6dd9` exactly. Ignored `CHANGES.diff` (7473 lines,
`d87745be90e124c7648f8235c913b5eade960694712df1cb622c83305647dec7`)
starts with 5617 lines from `d8f5b34f` to the historical projection
`f474fcbccb68eedcc26866360e26b36f6942b4b8` reconstructed from `8e5608db`
with `f6f616eb`, `a2d9466b` and `3b61152a`. Apply Batch 09's 09.4
`REVISION.diff` between that section and the remaining 10.1 delta.
Forward and reverse temporary index checks matched Engine, Workshop,
Cargo and development documentation for cumulative replay and the full
tree for standalone revision.

## Historical record through 09.4

## Current implementation after 09.4

Local main fast-forwarded from `d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`
to `8f88fffc3ae3e81cd2c474bb940a42141f9a829e`. All 50 incoming commits
were confirmed reachable. Verification on that main revision reproduced
the combined matrix and generated identities. The final reporting commits
change task records only. The agent issued no push. During reporting,
`origin/main` advanced to `8f88fffc` at 17:32:02 UTC on 2026-12-16.
The tracking reflog records an update by push. A read-only remote lookup
confirmed that tip. The initiating actor is unknown.

The original baseline is `d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`.
Previous tested implementation `8e5608db2748ac00e110409c10a403a8dd348e34`
and reviewed branch tip `a4a8aafdd5a7038dc786c81faab88b2569530e3c` have
identical code. The revised implementation and tested integration commit
is `3daa4b18d19ed525e1e43d7ba367e6692f6c368a`. See [review](REVIEW.md)
and [combined verification](../09-generation-analytics-and-execution/REMEDIATION-09.4.md).
The original record below retains the earlier measurements and identities.

D13 now rejects unrepresentable price, size and contract products before
compilation. The selection adapter uses the same valuation constructor as
the generated runtime. Depth evidence, Close invalidation and public probe
timing, trade identity and G03 control and response handling inherit 09.4.
Existing G03 scope and the E07 worker decision criteria are unchanged.
`d8d39623` records L04, T03 and RB01–05 planning only. `687ac05a` makes
local main the default for future authorized implementation with explicit
remote publication permission still required.

### Local attachments

CHANGES.diff and REVISION.diff compare the original and previous Batch 10
implementations respectively to a task-only projection. A temporary index
starting at `8e5608db` applied the exact patches from `f6f616eb`,
`a2d9466b` and `3b61152a`, yielding tree
`f474fcbccb68eedcc26866360e26b36f6942b4b8`.
Apply Batch 09 REVISION.diff on top to reach the tested source. The split
preserves ownership of shared Builder files. Forward and reverse index
checks and source comparisons passed. Workflow, roadmap, report and
generated attachments are separate from implementation patches.

### Refreshed identities

Builder hashes the selected Rust inputs and normal/build graph, toolchain
and settings. The lock digest is shared. The strings below include source
then feature identity for each path, followed by fixture and harness hashes.
The suite digest covers Live test Rust files, Builder and Registry test
modules and auth integration tests by relative path. Case receipts retain
the exact differential driver, fixtures, assessment and executable.

```text
live-trades False 6cded0d45d2d5fb02bbdec0cf0db37faf495f3bb10f86c65111cb0ee227e6c83 da05f988dc029b9c4d14ac530d6bf3039d75471f2e839afd737662f3f214b476
live-depth-ws False 7aedd4cd0b81aac2e03a1bf7730da718d61cfbbd6b1dccefc4b867c7289dc099 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da
live-depth-ws True 07a7605727a0b2dcb7223b59b280054063c874ac5d9fb14771790c3b52b15e69 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da
live-depth True 775e0d746f474d4b7d0e608c19e017c194a9b100fdaadc53ab7bff394664331a fcb8cb3972f2f42445bfdcdfd83a01cb0ac4e5741543a99db2dfe63e3c7f75a5
Cargo.lock 8ff12e69f3896605abc38736761761d5837dfa5b0714bab837fe2ca091cc8a11
engine/src/live/tests/support/bitget.rs 57b68559ed00174a72b58a6a03e48fcf17441b3dbc2b0175509953f996891931
engine/src/live/tests/live_trades.rs c9ce735ba457c1c4678d555d456739efcd24e23d4cb9acb6b0f46c63497ffd0e
engine/src/live/tests/combined/generated.rs bce78dbf63748b2406f84a69dd00ae2004e916a212603d9e73035a80aabdec70
workshop/builder/depth_peers.py 28500afc0d344fc7e2a9a430e844d1dc2ab8257fd2e04e78ba010c98ebcb12ec
workshop/builder/test_session_timing.py d5434fa66f37313c6d62902afaffbf03d71c103cffb8c77b0c030402e78c8ace
workshop/builder/test_depth.py 48b26c6c5cf28e9c87ac4044c2e2b3608d46a4b18a4de713dd82e6e89ca34f60
engine/src/live/examples/trade_topology.rs e13031f682670dad8485aaf11eb4e828141376ab8d4293b31281d64a7dd102a5
workshop/builder/test_artifact.py 7e776f16e7836d07f197dc40c556f46a66346f63fbebb2dfa334b2ee99740a2c
Rust rustc 1.94.1 (e408947bf 2026-03-25) cargo 1.94.1 (29ea6fb6a 2026-03-24)
suite 5675fd014a30908038419ff05e143db05d50eda9a7f7682800220d629bcc5d5c
```

All 22 selections were resolved again and reused with matching executable
bytes. Digest of the mapping from case name to full plan, build, binary
and assessment hashes in that order is
`53a6270b59dc891798d3aa9db196589fbfc6c8542234559c2773c87e6a923214`.
Prefixes below are for lookup. No historical receipt was promoted.

| Case | Plan | Build | Executable | Assessment |
|---|---|---|---|---|
| bybit | `2ed53433a6b200fa` | `a5c01e09862234b1` | `3a32c59561672936` | `d64683e89d14d9d8` |
| bybit-one | `d303dce7e09681d5` | `61080d9f6f9cb475` | `2ba3a7df774d94a2` | `2eb80e2f12d23a28` |
| gate | `6b7fc10904fb5b1b` | `8c32614663056e12` | `9dee253da898ca8b` | `49fe1c0ebb922968` |
| gate-sbe | `18465bb920bf21ab` | `76ef4119415dbe9e` | `7686d3a5c3397130` | `5559f3fe8ffdb09c` |
| gate-observation | `3fe04ed432c18a6a` | `646dd424065dda66` | `43500caa5196ce1f` | `43e18c870769812b` |
| bitget | `b80bd6faf9ae04a5` | `1b799b61f4bcf3a0` | `d4c2b4e66b686126` | `c100da36082bc9d3` |
| bitget-sbe | `6626062572254f88` | `c4d5a9c73aced4b3` | `67a43d212dd7ff2b` | `2a7dcdb7e2dec8fb` |
| okx | `5a99415685f42af3` | `5564b2cee4114b80` | `5b2b1fdef3dc8999` | `b2f8e9873fccd8f9` |
| binance | `87d0656f8b7eb97f` | `02ec124b7063324c` | `2513abe4fa2c34ef` | `000272bb0377be0a` |
| binance-direct | `556e25c9a8bd06fe` | `9be4ae96c06a16f8` | `008ce89ce02e3cb1` | `7bbde509f9dfb50a` |
| okx-prefix | `6e41725cce3629c5` | `7d03f80d62522b0c` | `e7bb7da5f12bdb1e` | `0cc8733a11ba92d1` |
| bybit-prefix | `3eb9a60f869cb80f` | `db1343b37384f9f5` | `fd19496a96913ef7` | `70778615bcb172b2` |
| bybit-changes | `7d673d411b03cd38` | `6f313e275e8ff382` | `bd08f6dcaaff2a53` | `e93ae527a423cdf6` |
| okx-linear | `21efad4669b69b2f` | `26ef22599feb1139` | `294978e8f68b6487` | `ce467a968cb2eacc` |
| trade-json-1-decimal | `06010f187ac6edca` | `b82d6b37a0990940` | `539d90ae5840b035` | `2b170d9617a64fcf` |
| trade-json-1-fixed | `63df66241f012626` | `d5ad3285f00d8dc9` | `9a538058d3840dc5` | `b549518651393e5b` |
| trade-json-2-decimal | `81c77b6c25a40e12` | `fc984243d8b66427` | `b23914da8656776a` | `7ab894814d7ca3fc` |
| trade-json-2-fixed | `9473397951734f00` | `d28a5fabdb0ac107` | `f9ebf1e6b3763b7f` | `e260826d8880eb12` |
| trade-sbe-1-decimal | `f0b95d1d14608dd0` | `0a15280c9e891725` | `cc5d213f817d91a6` | `b5c7378a6fe4df04` |
| trade-sbe-1-fixed | `13edf18eb65ad6a1` | `e605046dc9589e8c` | `8188a75b3c4ade8b` | `55c5cff0e16a73b8` |
| trade-sbe-2-decimal | `1e935f6aeb7e0013` | `e93738d08bb0bf24` | `e433c9f07f7d3acf` | `2594d99a9a7ede3b` |
| trade-sbe-2-fixed | `1b081fb382549fd4` | `b964f30bdae7caed` | `d7f4044c4b3327aa` | `7cfcfccc95fa81d8` |

### Static and allocation controls

Repeated the [D13](D13.md) release jemalloc cumulative profile with
sampling interval one. Bybit observation, BTree, changes enabled and
prefix enabled used respectively 522 / 501,512, 526 / 502,120,
528 / 509,544 and 528 / 502,504 allocations / requested bytes across
the process. Tree writes, added mutation staging and prefix publication
appeared in their corresponding stacks. These are local controls only.

`nm -C` and `objdump -Cd` showed Observer and heartbeat calls in observation
with no Stream, book, prefix or recovery symbols. BTree retained mutation
and storage. Prefix calls appeared in the indexed case. Tokio mpsc was
absent from those WS-only binaries and present with Binance recovery.
Symbols alone cannot exclude inlined work. Graph and behavioral checks
also exercised changes, query equivalence, reset, invalidation and recovery.

### E07 pre-integration runs

Used the [original decision contract](E07.md) with the same warm-up,
placement on CPUs 10 and 11, workload, clock boundaries and burst sizes.
Cargo was idle and the database stopped. The release executable SHA-256
is `5af6abfe6bf98fe0354fa2b82eafe5b1bf08d42094caf35c941f25e0c0e9fe03`
with the original B10 settings hash and eight build jobs. Allocation
counts, requested bytes and peak increments reproduced the original E07
JSON and SBE values. The client keeps just the local turnover cell between
callbacks. Across three processes all 589,824 measured attempts committed.
Operating p99 ranged from 99,089 to 178,539 ns and throughput exceeded
95% of offered. Stress JSON p99 varied from 87,981 to 3,898,521 ns.
Three runs show spread only. No sustained consumer bottleneck or worker
justification. Worker implementation and worker-only checks remain deferred.
Distributions below give p50/p99/p99.9/max.

- Run 1 `00227128-1524-4f00-84e3-d68cbf73b5c8` JSONL SHA-256 `5d8eafd282f6b832211c17032456e96ddd30cb048392ff8733a6d81957082d52`
- Run 2 `9ca76978-895a-4104-a969-f8fbac857682` JSONL SHA-256 `69d82e5b51b44f318679917b9fbc3563322252d31c46ed676431ff9433d189cb`
- Run 3 `4a24439b-b692-4a33-bd2f-d437fd7952cb` JSONL SHA-256 `9ce7c4fccfacc82f2abde5e53dbad0ddab77bd6f7460c4fcff97e0902d8be43c`

Each row records 32,768 committed attempts, zero refusals and zero
unfinished. Times are ns. Throughput is rounded to whole frames/s.

| Run | Format | Offered/s | Achieved/s | Source lateness | Scheduled completion | Consumer |
|---|---|---:|---:|---|---|---|
| 1 | JSON | 10000 | 10005 | 68599/105593/149653/206299 | 84377/136480/172301/241780 | 30/80/130/190 |
| 1 | SBE | 10000 | 10005 | 71522/126264/204671/2276463 | 81193/151113/582114/2289103 | 20/80/120/8981 |
| 1 | JSON | 50000 | 50016 | 64715/80087/145089/729536 | 75216/99089/163939/751137 | 20/40/70/610 |
| 1 | SBE | 50000 | 50018 | 65143/100784/1864980/2451138 | 70971/113806/1869840/2463858 | 20/40/70/90 |
| 1 | JSON | 500000 | 499595 | 39949/76550/106833/128690 | 55539/88314/134141/159420 | 20/40/40/1570 |
| 1 | SBE | 500000 | 499742 | 40710/206215/299534/318845 | 46496/247441/360960/406059 | 20/30/40/2031 |
| 2 | JSON | 10000 | 10004 | 72959/125947/2013676/3016447 | 92077/159569/2059498/3068409 | 30/110/130/290 |
| 2 | SBE | 10000 | 10005 | 73926/129229/1322095/2894443 | 82997/149128/1535124/3078072 | 20/80/120/180 |
| 2 | JSON | 50000 | 50018 | 64959/84409/434122/1017680 | 79141/114690/451933/1037951 | 20/40/80/500 |
| 2 | SBE | 50000 | 50016 | 65367/92603/108585/134974 | 71218/106399/126836/149685 | 20/40/70/2400 |
| 2 | JSON | 500000 | 499706 | 50214/1823281/1946311/1968671 | 65536/3898521/4116947/4151006 | 20/40/40/2000 |
| 2 | SBE | 500000 | 499777 | 39957/75585/78256/80983 | 45623/81171/84806/87443 | 20/30/40/530 |
| 3 | JSON | 10000 | 10005 | 72222/125441/1329813/2913512 | 95205/172767/1367825/2944774 | 30/120/130/380 |
| 3 | SBE | 10000 | 10005 | 74684/142738/759063/3334394 | 85146/178539/780644/3340084 | 20/80/110/3360 |
| 3 | JSON | 50000 | 50017 | 65079/82046/93887/179238 | 76882/105120/119913/216089 | 20/40/70/1951 |
| 3 | SBE | 50000 | 50018 | 65209/92340/105833/115072 | 70880/105740/119716/124121 | 20/40/50/110 |
| 3 | JSON | 500000 | 499892 | 40075/75960/79004/87969 | 56953/87981/91402/98550 | 20/40/40/2650 |
| 3 | SBE | 500000 | 499973 | 41076/237455/308560/319787 | 46842/464131/874655/919934 | 20/30/40/140 |

### E07 on local main

Repeated the same procedure after fast-forward. Timing executable,
B10 settings and fixture hashes matched. The release allocation test
SHA-256 was `de4f00e9e78072ff68de16315c56bd63a94bff564c03e944834f126ddd7b72f7`.
The original [allocation controls](E07.md) matched again. The 589,824
measured frames all committed. At operating rates, scheduled completion
p99 ranged from 109,455 to 871,902 ns, below 5 ms. Minimum achieved
throughput was 99.77% of offered through 50k. Stress p99 ranged from
81,583 to 1,520,438 ns. Three repeats cannot establish the tail beyond
this workload. No worker threshold was crossed. Columns give
p50/p99/p99.9/max.

- Run 1 `9ad82124-2916-49c1-936d-9cf5b04f8277` JSONL SHA-256 `c0f4d30a5f76d15f8e30ed0411a86fc82990c960d718c464391eac1162274d9b`
- Run 2 `c30fff5d-a629-46ce-873f-d1eec5e5881b` JSONL SHA-256 `6b979fb3356c1e52e9fa70051d65d47eb6428d9a150ab7c3d13733914ae2b416`
- Run 3 `6d4551c7-4058-4b18-b7d3-1fce78939740` JSONL SHA-256 `b94fa9301e9a0d5a8052942fec16699824acac7d86b4d765634c7e679485b184`

Each row records 32,768 committed attempts, zero refusals and zero
unfinished. Times are ns. Throughput is rounded to whole frames/s.

| Run | Format | Offered/s | Achieved/s | Source lateness | Scheduled completion | Consumer |
|---|---|---:|---:|---|---|---|
| 1 | JSON | 10000 | 10004 | 72113/124310/912408/2486117 | 96446/155590/939499/2514328 | 30/110/120/180 |
| 1 | SBE | 10000 | 10005 | 71849/128682/1081025/2536345 | 81047/156138/1087175/2585667 | 20/80/120/240 |
| 1 | JSON | 50000 | 50017 | 64890/737430/3237888/3732218 | 77177/871902/3343362/3752779 | 20/40/60/230 |
| 1 | SBE | 50000 | 50018 | 67034/97008/487917/779856 | 73000/109455/546800/857459 | 20/40/70/2730 |
| 1 | JSON | 500000 | 499779 | 40028/76627/129282/153471 | 56034/175142/285054/304791 | 20/40/40/1780 |
| 1 | SBE | 500000 | 499873 | 41257/331406/376563/393673 | 47047/751846/1154789/1203499 | 20/30/40/100 |
| 2 | JSON | 10000 | 10005 | 71659/123539/257354/720624 | 92631/161322/293595/728864 | 20/110/130/260 |
| 2 | SBE | 10000 | 10005 | 69739/136151/1799475/3363044 | 78105/160641/1844134/3369194 | 20/80/110/2530 |
| 2 | JSON | 50000 | 50018 | 65115/84840/382612/680611 | 78629/115999/506036/785168 | 20/40/80/780 |
| 2 | SBE | 50000 | 50018 | 67201/100802/132447/662592 | 73108/119264/141367/671543 | 20/40/70/4430 |
| 2 | JSON | 500000 | 499787 | 40257/77520/148865/171073 | 55550/90414/173583/195202 | 20/40/40/2210 |
| 2 | SBE | 500000 | 499996 | 40143/75842/79091/86122 | 45812/81583/85531/93242 | 20/30/40/1370 |
| 3 | JSON | 10000 | 10004 | 71490/131928/1878831/2679390 | 89031/165029/1942213/2714122 | 20/80/130/5410 |
| 3 | SBE | 10000 | 10000 | 75290/160590/2361656/2771566 | 84991/225038/2374207/2787407 | 20/80/120/1910 |
| 3 | JSON | 50000 | 49885 | 64681/272371/2933857/3520635 | 80771/295637/2952368/3539496 | 20/40/70/570 |
| 3 | SBE | 50000 | 50019 | 67204/102000/540426/1027781 | 73404/119252/546947/1123275 | 20/40/80/2020 |
| 3 | JSON | 500000 | 490893 | 43556/838727/1101417/1123408 | 61186/1520438/1706255/1735044 | 20/30/40/540 |
| 3 | SBE | 500000 | 499867 | 53484/803469/1122065/1159624 | 65445/1276473/1483549/1530519 | 20/30/40/2720 |

## Historical record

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
