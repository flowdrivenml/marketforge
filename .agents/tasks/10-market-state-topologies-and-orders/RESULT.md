# Batch 10 local integration

## Revision 10.3

Tested local main implementation `4610e0015ff00a9d95fd580841a0b0981254da48`. Original baseline
`d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`, previous implementation
`fdde1315c4e34ded56e85dc6ac18629d3012d883`, revision input
`81a3d508a19e9e7d8cca0e7add2c22e1ea5c87d0`.
[Independent review](REVIEW.md) closed the candidate follow-up.
No change to the SDK, request owners, dependency graph or lock.
Only synthetic peers and read-only local replay. No exchange requests,
real credentials, production actions, branch creation, worktrees or push.

### Evidence and correction

Inspected `marketforge-10.2-tls-receipt.patch` before applying it.
SHA-256 `57868e467475d6b2173d952a0019e305a3701d4f8144873a6dedc68ba904c85c`.
The original production sources with just the adapted test failed
`cargo test --locked --offline -p marketforge-websocket --lib tls_buffered_frame`
in debug and release (101 each). The fixture verified pending plaintext
after the 4096-byte upgrade read. At dispatch 4, both old and new messages
received identity 5. The supplied patch passed that case. Its initial
use of poll_fill_buf could bypass an earlier TLS error. Reproduced this
second failure before correcting it. A temporary test import error during
fixture extraction was fixed before acceptance.

The final adapter preserves tokio-rustls poll_read for fresh input and
limits its destination to a pending plaintext chunk when necessary.
Ordinary plaintext and writes delegate directly. Retained all earlier
regressions. A second duplex scenario cancels a partial continuation,
blocks a 128 KiB write on a 64 KiB pipe, reads two frames during flush,
checks independent dispatch boundaries, accepts fresh input and verifies
retirement on send cancellation. The separate error test combines a good
record and a malformed record after partial progress.

### WSS measurements

[Release example](../../../workshop/components/connectivity/websocket/examples/wss.rs)
built against baseline and revised B01 with identical dependencies.
Ran on CPU 10, one current-thread loopback runtime, ephemeral certificates.
Five repetitions per shape, alternating shape order. Each excluded handshake
and 64 warmup bursts, then checked 4096 bursts of 16 ordered binary frames
with 96-byte payloads. Each 98-byte or 1568-byte TLS write was flushed
separately. Latency spans burst start to receipt, including peer writes.
Thread-local allocation traffic covers client receive intervals including
runtime work. Allocation totals are per 65536 frames and identical in every
repetition of each shape.

| Frames per write | Median frames/s, baseline → revised | Median p50 ns | Median p99 ns | Allocation calls | Bytes requested |
|---|---:|---:|---:|---:|---:|
| 1 | 459348 → 462274 | 33567 → 33311 | 37183 → 37215 | 65536 | 6422528 |
| 16 | 2318364 → 2318486 | 5711 → 5711 | 7711 → 7703 | 4096 | 6422528 |

Small-record median p99 increased 32 ns and coalesced median throughput
rose 122 frames/s. The ranges overlap. The largest small-record p99
rose from 37567 to 37823 ns. The example does not force the buffered
branch on each read. These closed-loop measurements cannot isolate that
branch or demonstrate a speedup. See duplex fixtures for causal assertions.

Baseline executable `c7159b2bd989c9f4158067b5fc46bd6b719f3c0a51e5253dd99b8fe5b6880e4b`
used the frozen baseline release library and the same harness. Final
executable `a91abb16ceff8291da8ebf587694e74bba2f12b3e558fb8fa93b7b0132483406`.

A supplementary forced-buffer run used a single TLS write containing
upgrade, padding frame to byte 4096 and 16 further 98-byte frames.
Each client consumed the padding and took a boundary before timing the
remaining frames. All receipts checked as already read. Five repetitions
each timed 128 connections after eight warmups (2048 frames per sample),
excluding setup and peer writes. Median frames/s rose 4245836 → 4365258,
p50 fell 2581 → 2501 ns and p99 rose 3761 → 3891 ns. Individual p99
ranges overlapped (3731–9111 and 3631–8815 ns). Receive allocations fell
from 128 calls requesting 524288 bytes to zero in this interval only.
The diagnostic harness and raw results are retained in the local cache.

### Combined acceptance

Same Linux x86_64 offline locked commands and feature combinations as
[10.2](#settled-verification). All positive Rust selections exited 0.
Debug and release each passed 459 workspace tests excluding the historical
Engine package, including three positive and four negative SDK probes.
The six supplied 10.2 regressions passed unchanged in each profile.
Auth with neither, HTTP, WS and both passed 3/16/37/49, or 10/30/58/73
with orders. Trades native/normalize passed 12/22 and Live trade,
WS-only depth, recovery depth and combined passed 35/13/36/67.
The separate trade and topology selection passed 22 + 1 in each
profile. The one ignored generated driver was exercised via Builder.
Release trace logging on private WS failed as required (E0080, exit 101).
Checked 35 distinct normal/build graphs and 448 unchanged external pins.

Replay covered 770 trades and 1434 depth frames with 191152 levels across
182 variants. No new acquisition. Eight Bitget and twelve Gate RPI cases
remain without authentic fixtures. Rustfmt, scoped Clippy and Rustdoc
with denied warnings, standalone Live feature lint, offline startup, Ruff,
strict Pyright, Zensical, 158-page local links and Git whitespace passed.
The inherited Engine dependency still emits its unused-item warning.

Forge pytest across Registry, Builder, conformance and benchmarking
passed 76 non-database tests (12 deselected), 12 database tests (76
deselected) and separately three Registry races (seven deselected).
Guarded PostgreSQL 18 used the local testing marker and private socket,
then stopped before isolated measurements. All 22 executable identities
were absent from the pre-run cache inventory, then reused with verified
hashes. Checked eight C06 differential receipts against the driver
`7699cffe30c321590ca07b3defab37c8c707bda6a385b80c32054ddc458f1aa2`.
Repeated 10.2 handwritten/generated control, timing, publication and
invalidation comparisons. TLS ordering itself is verified at the shared
transport boundary. Generated peers remain plaintext loopback.

### Plaintext and generated performance controls

The 5120-frame release client probe matched the 10.2 table in all four
traffic metrics for both formats (10540 JSON and 5418 SBE allocations).
Timer `073cf79797689d3190aacac248c5e810936094dbbbba924ce5e3f3f04dc20751`
and allocation probe `9046b36a0c7a69216af32b3d0728bc10a8ff20659b141e41020a0a5c73220a40`.

D13 jemalloc cumulative totals matched 10.2 in all four cases. Demangled
symbol and call inspection of five binaries retained observation without
book storage, prefix only on indexed selections, no WS-only recovery or
mpsc, and zero application heartbeat calls in the Binance control.
Inlining limits symbol evidence.

Three [E07](E07.md) runs using the unchanged workload on CPUs 10 and 11
with no concurrent build committed all 589824 frames. Through 50k/s every
cell met 95% throughput and the 5 ms ceiling. The worst 50k SBE p99 rose
from 122510 to 804097 ns with source p99 700962 ns. JSON fell from
116771 to 112675 ns. At 500k, worst JSON/SBE p99 rose from
2589864/323892 to 5640584/7210456 ns. Minimum stress throughput fell
to 460106/450130 frames/s. The worst runs had source lateness p99
5630851/7205646 ns and callback p99 30/30 ns.

A follow-up ran the preserved 10.2 and revised binaries sequentially
in baseline/revised/revised/baseline order on the same cores. All frames
committed and operating targets passed. The two revised 50k SBE p99
values were 107418 and 111346 ns versus 1444925 and 114618 ns on
baseline. Revised 500k SBE reached 1199362 ns versus baseline 2573309 ns
at worst. Variation did not consistently follow the change. These samples
cannot establish cause or sustained saturation. E07 workers remain deferred.
The original runs below use nearest-rank p50/p99/p99.9/max.



- Run 1 `c50eba5c-73f3-4f24-9bc5-41166f38fa56` JSONL SHA-256 `1a92301da4232467b165d9e49144424308334401a7b7c3218c22d64c78a17eff`
- Run 2 `97f4758a-fe40-4eac-8dbb-0033fe78c115` JSONL SHA-256 `c10c89b2c93eab0da645eb71d4be3fb78f47bd180aaffb79ab2b3a0592a9356d`
- Run 3 `7b8e52ed-3c18-47c8-9844-6bcd65ac1912` JSONL SHA-256 `f276e246be2bae47d7430029301f60db379f0b1e1c382d7c6877f4d940b635ef`

Each row records 32,768 committed attempts, zero refusals and zero
unfinished. Times are ns. Throughput is rounded to whole frames/s.

| Run | Format | Offered/s | Achieved/s | Source lateness | Scheduled completion | Consumer |
|---|---|---:|---:|---|---|---|
| 1 | JSON | 10000 | 10004 | 69569/123825/559762/1067678 | 85300/150724/1065689/2655538 | 20/80/120/470 |
| 1 | SBE | 10000 | 10005 | 70290/125309/529590/772665 | 78487/145176/723513/2103216 | 20/80/110/2900 |
| 1 | JSON | 50000 | 50021 | 64315/80058/117228/584482 | 75594/105617/346925/643084 | 20/40/80/2641 |
| 1 | SBE | 50000 | 50017 | 66442/265827/1737862/2321899 | 72578/311607/1916379/2537288 | 20/50/90/540 |
| 1 | JSON | 500000 | 460106 | 2820190/5630851/5686982/5704227 | 2831244/5640584/5698404/5714377 | 20/30/40/90 |
| 1 | SBE | 500000 | 450130 | 3747409/7205646/7268920/7287432 | 3752191/7210456/7274046/7292802 | 20/30/40/530 |
| 2 | JSON | 10000 | 10005 | 73758/126070/890046/1274585 | 95648/164706/921337/1313677 | 20/110/140/320 |
| 2 | SBE | 10000 | 10005 | 74702/129890/1904513/3476622 | 84170/156758/1912763/3489412 | 20/81/111/190 |
| 2 | JSON | 50000 | 50018 | 64675/83341/170522/586513 | 79514/108846/188785/652155 | 20/40/80/600 |
| 2 | SBE | 50000 | 50019 | 66314/700962/2479616/3068814 | 72421/804097/2734936/3357226 | 20/50/70/140 |
| 2 | JSON | 500000 | 499663 | 40427/77299/126844/150971 | 56945/89274/148233/172600 | 20/30/40/130 |
| 2 | SBE | 500000 | 499877 | 53435/1860188/1980285/2005568 | 62180/5120562/5529425/5578475 | 20/30/40/590 |
| 3 | JSON | 10000 | 10005 | 70546/124896/182682/321121 | 84634/141738/260036/377430 | 20/80/130/680 |
| 3 | SBE | 10000 | 10004 | 71241/126139/573453/2094138 | 79614/150895/595814/2101709 | 20/80/130/230 |
| 3 | JSON | 50000 | 50017 | 64742/83181/152617/471297 | 78443/112675/188258/538780 | 20/60/90/3560 |
| 3 | SBE | 50000 | 50018 | 67264/125144/1302776/1887234 | 73657/135435/1308027/1893674 | 20/60/100/770 |
| 3 | JSON | 500000 | 499871 | 40241/80245/179088/198367 | 57190/102029/203057/224546 | 20/30/40/2220 |
| 3 | SBE | 500000 | 499603 | 40855/121112/168281/184800 | 46749/136502/185090/231849 | 20/30/40/120 |


### Evidence refresh

Live rows give feature, analytics, source, feature digest and settings.
Suite scope matches 10.2. Ordered case identity digest `7ab3dea5977b74fab9ca71b05794a6488e4b810db9ef2006c2764bd5e0dcd043`.
Detailed hashes, logs, receipts, timed samples and `buffered.rs` are in
`$HOME/.cache/marketforge/10.3-4610e001` on this machine.

```text
live-trades False cee5401da7f66c467c334526b9991be41f762167b6e2ebc449712296a71ea3d8 da05f988dc029b9c4d14ac530d6bf3039d75471f2e839afd737662f3f214b476 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
live-depth-ws False b0a6ee2dd9dba25fbab7f4ba38df19708898de0b0538ff838fc7180d88c5e909 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
live-depth-ws True 262ca9acf3bbf577d8d6369e608fb9fdeeba758443bf56cbee7b5610b4bc3bc8 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
live-depth True 74c64a66ed40e92b8c239b321f3765cfc755b8a56751612eb2da079b3d5edf79 fcb8cb3972f2f42445bfdcdfd83a01cb0ac4e5741543a99db2dfe63e3c7f75a5 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
Cargo.lock 8ff12e69f3896605abc38736761761d5837dfa5b0714bab837fe2ca091cc8a11
engine/src/live/tests/support/bitget.rs 57b68559ed00174a72b58a6a03e48fcf17441b3dbc2b0175509953f996891931
engine/src/live/tests/live_trades.rs b0054483849736a523e80e4903b68b992f0bff39d84d87789eef163e16bc2104
engine/src/live/tests/combined/generated.rs bce78dbf63748b2406f84a69dd00ae2004e916a212603d9e73035a80aabdec70
workshop/builder/depth_peers.py 17b93e58819b5bf9019d4e559fb63653547e2095f8d2da0493ad85027668034d
workshop/builder/test_session_timing.py fbb3250046eb26f655422dec56a9f149181a4cae5d0c37278d32139b2a6bc2c4
workshop/builder/test_depth.py 14ecaf553ed7e7e48864c4e83a873a42dddae061522c5f6b19921fab815dd44f
engine/src/live/examples/trade_topology.rs e13031f682670dad8485aaf11eb4e828141376ab8d4293b31281d64a7dd102a5
workshop/builder/test_artifact.py 7e776f16e7836d07f197dc40c556f46a66346f63fbebb2dfa334b2ee99740a2c
Rust rustc 1.94.1 (e408947bf 2026-03-25) cargo 1.94.1 (29ea6fb6a 2026-03-24)
suite 2fb604ff4c31f62dc95a63daac5bea225bcf72aee9d338f589edf280fc215411
```

| Case | Plan | Build | Executable | Assessment |
|---|---|---|---|---|
| bybit | `d86bdcf0059efe21` | `14c8f0758e5b0bc3` | `0f4bd0f4818e478c` | `29ab61cfeadabe4c` |
| bybit-one | `90dafbba632cc124` | `77a45a81a1f4e2d1` | `012db7eec577fcc4` | `45774605e276e075` |
| gate | `6e0d2c5c1505f280` | `e6df538c3bd50c7a` | `6d5b0585c899187c` | `2c7370f3396eff79` |
| gate-sbe | `5ee84f8719c28f18` | `37176f7b2242efee` | `6e96a006144c0591` | `7f91f7c983cfb255` |
| gate-observation | `1a33eaecdcfc70cd` | `599ddae0aaf42334` | `3cfd895ca4155384` | `88d07fcc5229fe47` |
| bitget | `1527638b9a185455` | `f90eb785971f2fa9` | `731f2b605a85fae4` | `42b6607fa5ffccc8` |
| bitget-sbe | `59141005c15d0ca7` | `54a90a2ce1dd91c7` | `9d1ed8dea5d6eaa6` | `45f9641f54087543` |
| okx | `78ac6289bd3be3e1` | `6934306e53835c04` | `9715850370a4d104` | `21a72694ecf7f3e9` |
| binance | `1764c542a02ffa83` | `42d61b31f4e09bac` | `f6e0a4664d376eb5` | `aeff3d1b0dd9966e` |
| binance-direct | `b1ae1dbf392fd118` | `c85392e34baf9048` | `49ea594593918bc0` | `ff5edb70aa932d73` |
| okx-prefix | `adf19d5ae5d77319` | `ad1644236b8e2a74` | `26e44b71e63bfab6` | `685709d85c33eef1` |
| bybit-prefix | `0085837624560ce8` | `771f2b8e2e3be5c8` | `45d7283574004d8b` | `ba20de6de6640abe` |
| bybit-changes | `4c3c356bc7d6a89c` | `8cda918e65c13dd0` | `d742ea7b2ae93951` | `855223e4bf1a3d56` |
| okx-linear | `d673011860736fa5` | `7882bb0cf7bffaaf` | `f44dc4ceec32d61e` | `6c51dbef364f5524` |
| trade-json-1-decimal | `c4e510e378d86f12` | `b1d81dc866b07f5a` | `ad11ed93785a4eaa` | `9ca9deb525f685fc` |
| trade-json-1-fixed | `80fa9d5a4002e446` | `18cc5b5de72aed88` | `287b5f293f9f2359` | `8b35c6b5b17dc8b0` |
| trade-json-2-decimal | `68e3bf1387d6d194` | `2d057e66ac8c7255` | `f02e27a134748644` | `a0be3fe59dd92ad7` |
| trade-json-2-fixed | `e65a9cdff0175b0c` | `da31c016e08044cd` | `52bb019a2458164b` | `624d2c206779ab85` |
| trade-sbe-1-decimal | `ad9c1d81e3ee240d` | `433fa4679bbf14ae` | `a55bea02ebe09d9b` | `2657d78744d2f9ec` |
| trade-sbe-1-fixed | `bc3a47acdd476f56` | `c6ffc023c4df030f` | `28dc71288d27d0a7` | `4a87b3576f58c93e` |
| trade-sbe-2-decimal | `95321dbf048f0b45` | `57dad73a6c835dd5` | `f25fa50d702aa0d5` | `54dace15a695144f` |
| trade-sbe-2-fixed | `b4a221a3e788b933` | `07f857a661a35efc` | `bc3d11aedfb5054a` | `331a59d19d3a7bdf` |

Ignored `REVISION.diff` replays `81a3d508..4610e001` (three files, SHA-256
`0c9b987248c341c4f9e2c11dc2d427d2e7126d3664e23fbf5bd38ce06fa8f365`).
`CHANGES.diff` SHA-256
`845408a1493faeb6c8bb8bc9634f6a2c399a364a8d0df1e693ffc3a0a2ebe0a8`
retains the first 5617 lines of the historical projection. Apply the 09.4
prerequisite between that section and the combined implementation delta
from `b91c4afc`. Forward and reverse temporary-index checks passed.
No open review finding or unexpected final failure.

## Revision 10.2

[Approved plan](PLAN-10.2.md) · [independent review](REVIEW.md).
Original Batch 10 implementation baseline
`d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`. Previous implementation
`57ba6dd9cb0c7f7b16479540e3913936952ded9b`. Approved revision input
`24e0409320b7b75ec406b1ff6d273ff37bcb91fa` includes the six supplied
regressions. Tested implementation on local main `fdde1315c4e34ded56e85dc6ac18629d3012d883`.
The coordinator serialized shared files and shared-target checks. Focused
worker builds used separate target directories. No new branches, worktrees,
remote actions, credentials, exchange calls, new acquisition or Batch 11 work.

### Corrections and regression evidence

| Commit | Scope |
|---|---|
| `48e701e5a96aea3c8b0fa48f814e4a9b5eb684d8` | B01 receipt evidence |
| `b76c3aaac38ce396865fcfa22c26009f1d7e9d99` | G01/G03 owner correlation and frame separation |
| `fdde1315c4e34ded56e85dc6ac18629d3012d883` | Public subscriptions, heartbeat, Close and executable comparisons |

All six [audit cases](PLAN-10.2.md#reproduction-record) reproduced on
the approved input in debug and release (four Cargo exits 101). After
correction each profile passed all five auth tests and one Live test
(four exits 0). Both original appended test blocks remain byte-for-byte
intact. SHA-256 for Live is
`1212d7eedaba17c77c4cb36526e82072b4b999dc488c0434f1509dd84d97b9f7`
and auth is
`de8c1fe8e7d4711b85026184fb2b0e05a388fe4c6cddbbc339ec2bd44313e689`.

- B01 retains the successful read count with each queued frame. The
  connection owner captures independent pre-dispatch snapshots. Stored
  counters saturate and fail closed. Receipt is determined when enough
  input has been read below TLS and codec to complete the frame. Duplex
  tests cover split frames, multiple old pongs, blocked flush and a later
  request's reply queued during the first write.
- G01/G03 check receipt before resolving the corresponding obligation.
  Stale success or refusal retires the owner without completing orders,
  granting readiness or extending liveness. Control field presence and
  status checks cover both Session and Client. Follow-up corrections and
  initial red results are recorded in the review.
- C04 and D10 accepted buffered upgrade replies in the additional
  reproduction. Live now checks the matched request through Plan::ack_if
  before confirmation. Request grouping, early-data policy and transport
  controls remain independent of heartbeat marks.
- C04 cancels only the unsent probe window still open at Close observation.
  ACK expiry, sent-probe expiry, retirement, pending confirmation and the
  transport read bound retain precedence. The 2050 ms case observes zero
  attempted probes and a successful peer handshake. D10 retains immediate
  invalidation and auth retains disconnect on observed Close.

### Settled verification

Linux x86_64, offline locked Cargo. The following overlapping selections
exited 0 in both debug and release. Counts exclude ignored cases.

| cargo test --locked selection | Debug | Release |
|---|---:|---:|
| --workspace --exclude marketforge-engine --all-features | 456 | 456 |
| -p marketforge-auth, neither / HTTP / WS / both | 3 / 16 / 37 / 49 | 3 / 16 / 37 / 49 |
| Same with orders | 10 / 30 / 58 / 73 | 10 / 30 / 58 / 73 |
| -p marketforge-trades, native / normalize | 12 / 22 | 12 / 22 |
| -p marketforge-live, live-trades / live-depth-ws / live-depth | 35 / 13 / 36 | 35 / 13 / 36 |
| Live live-trades,live-depth,observability,ordering | 67 | 67 |
| Live --test live_trades --example trade_topology with live-trades | 22 + 1 | 22 + 1 |

Workspace conformance includes three SDK compile successes and four
expected compile failures per profile. Trade-enabled runs ignore the
Builder-only generated differential driver, exercised separately below.
Release auth with websocket,log/release_max_level_trace deliberately
failed E0080 (101). Checked 35 distinct normal/build graphs and all 448
external pins. Default Live and SDK stay dependency-free, public data
excludes auth and execution, WS-only depth excludes HTTP and recovery.
Release replay and depth oracle verified 770 trades and 1434 depth frames
with 191152 levels across 182 variants. The previous eight Bitget and
twelve Gate RPI fixture gaps remain. No synthetic evidence promotion.

Workspace Rustfmt, scoped all-target Clippy and Rustdoc (warnings denied,
no dependencies), individual Live Clippy, startup, Ruff check and format,
strict Pyright on four Builder files, strict Zensical, 158-page local link
check and Git whitespace checks exited 0. The historical Engine dependency
still emits its unused associated items warning.

### Executable checks and guarded persistence

The first non-database run exited 1 (75 passed, 1 failed, 12 deselected).
The new D13 stale-upgrade check expected empty output. Delivery::drop
revokes authority even on setup failure. Confirmed the actual diagnostic
against the existing drop contract. The corrected test requires exactly
one invalidation for subscription 0 generation 1, Correlation and no
publication. Handwritten output and generated trade output must be empty.
The independent reviewer checked this follow-up. Only the Python peer
test changed after the final Rust matrix. Repeated static checks, refreshed
the suite hash and reran the Python selection.

Forge `python -m pytest -c forge/pyproject.toml workshop/{registry,builder,conformance,benchmarking} -q`
with `-m 'not database'` passed 76 (12 deselected). With `-m database`
it passed 12 (76 deselected). Registry `-k 'contention or concurrent'`
passed 3 (7 deselected). All exited 0. Used guarded local PostgreSQL 18.7
`marketforge_test` with testing marker, 27 migrations, private Unix socket
and no TCP listener. Stopped the disposable cluster before timing.

Compared the pre-run artifact inventory to all 22 new build directories,
then required reuse and rehashed each binary. All eight C06 cases
(JSON/SBE, one/two bindings, fixed/decimal) passed the explicitly invoked
generated differential driver. Verified their case receipts against
driver `ddc482a0335453bb37cb74129a5acabe7576a164d58b2c5e20463292a68634a6`,
suite, fixture, Bitget helper and assessment. Fourteen depth selections
covered observation, storage, changes, analytics and recovery. Handwritten
and generated Bitget trade and Bybit depth peers rejected upgrade ACKs,
expired unanswered probes and rearmed after timely pongs with two transport
Pings. Trade peers also distinguished confirmed Close from Incomplete.

### Optimized code and memory

Release E07 allocation probe
`d7121e86249bd2a79ff05f4daf50e111007ada7d7d78de23c5995d587167a267`.
Client-side traffic including warmup (5120 frames), thread-local bytes,
excluding process RSS.

| Format | Allocations | Requested | Released | Peak extra |
|---|---:|---:|---:|---:|
| JSON | 10540 | 7837124 | 7844812 | 183625 |
| SBE | 5418 | 5215440 | 5223504 | 183158 |

Both allocation counts match 10.1. **Requested and released increased
128 bytes each, peak extra increased 96 bytes.** Release objdump on
the archived and current allocation probes shows the Runtime::block_on
allocation growing from 27504 to 27600 bytes (0x6b70 to 0x6bd0), on top
of 10.1's 160-byte increase. The other 32 bytes are consistent with
four existing queue slots gaining an eight-byte read counter. Measured
Message and stamped tuple sizes on this host are 56 and 64 bytes.
The queue cap stays at four by default with the adjusted representability
guard. No new queue or per-frame allocation. C04 reserves one counter
per static binding, D10 one dispatch during confirmation, and auth two
independent counters plus one when orders are enabled. These fixed costs
avoid copying frames or draining the socket to establish receipt order.

D13 jemalloc cumulative interval-one totals matched 10.1 exactly
(allocations / bytes). Observation 522 / 501512, BTree 526 / 502120,
changes 528 / 509544, prefix 528 / 502504. Release `nm -C` and
`objdump -Cd` on five executables retained Observer without Stream,
book, prefix or recovery on Bybit one-level. BTree and changes retained
storage. Only indexed selections showed prefix calls. No WS-only mpsc.
Binance retained recovery and mpsc with zero application heartbeat calls.
Inlining limits symbol evidence. Whole-process allocation traces include
startup and formatting.

### E07 operating decision

Unchanged [workload](E07.md) with one current-thread client and one
synthetic peer, pinned CPUs 10 and 11. PostgreSQL stopped and compilation
idle. Bitget spot BTCUSDT, two rows per frame, fixed scales, direct
i128 turnover and one commit per frame. Absolute bursts of 16, warmup
1024, then 32768 per cell. Release timer
`30c7b638797b8e723ed6851da8b180bb4e922915766027c0b03da69af3c6d689`.

Eight build jobs, settings
`1cd9d04fd0fe894925873347320c545e75ead66889381c6e4df6b2a602715227`.
All three isolated runs passed (exit 0). All 589824 frames committed.
At 10k and 50k throughput met the 95% threshold in every cell, with
slight overshoot from the final burst. Worst completion p99 was 167594 ns
against the 5 ms ceiling. Timing columns give nearest-rank p50/p99/p99.9/max.

| Offered/s | JSON worst p99 ns, 10.1 → 10.2 | SBE worst p99 ns, 10.1 → 10.2 |
|---|---:|---:|
| 10000 | 168295 → 167594 | 156357 → 162029 |
| 50000 | 102858 → 116771 | 133916 → 122510 |
| 500000 stress | 2605715 → 2589864 | 2013564 → 323892 |

At 50k JSON all three p99 observations exceeded the prior maximum.
The worst run also had higher source p99 (85832 vs prior maximum 79225 ns)
and unchanged callback p99 (50 ns). At 10k SBE the worst source p99
rose from 130206 to 132618 ns, with peak callback p99 unchanged at 110 ns.
Stress JSON remained variable (198622–2589864 ns) with run 3 source
lateness p99 of 1436370 ns. Three runs do not establish attribution.
No operating miss or consumer bottleneck justifies workers. Deferral stands.

- Run 1 `619a7ada-e11e-461c-8483-029027286bfc` JSONL SHA-256 `6f7e5e93221723313b8cc9e49a9b57212ea8246229198addfe26c4d45d58a8c5`
- Run 2 `05fb4bbe-9fc4-47ce-9db2-4debc31055ed` JSONL SHA-256 `99cf633caefbf40884fa55c09c0c4253cae05b30a78823deeae299dc022a0dcf`
- Run 3 `af680266-f323-476f-bb60-6032751523a9` JSONL SHA-256 `24e1d51524aa4e4d202b8dca53168b38c5fb2ce96c7bf1b0ee3e0b1d508d439c`

Each row records 32,768 committed attempts, zero refusals and zero
unfinished. Times are ns. Throughput is rounded to whole frames/s.

| Run | Format | Offered/s | Achieved/s | Source lateness | Scheduled completion | Consumer |
|---|---|---:|---:|---|---|---|
| 1 | JSON | 10000 | 10005 | 69494/121136/582228/703914 | 87242/157280/615389/746685 | 30/110/140/320 |
| 1 | SBE | 10000 | 10005 | 72978/132618/543530/991312 | 85164/162029/548990/996902 | 30/110/140/410 |
| 1 | JSON | 50000 | 50018 | 64681/81994/574072/867801 | 77001/107965/648655/948854 | 30/50/80/1790 |
| 1 | SBE | 50000 | 50018 | 67041/99241/424682/717731 | 73093/113439/429212/723481 | 20/50/70/1281 |
| 1 | JSON | 500000 | 499552 | 41633/343550/435946/461906 | 56405/361458/458796/479696 | 30/40/40/200 |
| 1 | SBE | 500000 | 499655 | 41280/276966/360269/379287 | 47449/323892/398751/433089 | 20/40/40/110 |
| 2 | JSON | 10000 | 10004 | 71098/126354/1373005/2949204 | 90200/167594/1406426/2983015 | 40/110/160/2660 |
| 2 | SBE | 10000 | 10004 | 73492/129816/1797619/3368838 | 84417/152713/1853302/3443801 | 30/110/150/210 |
| 2 | JSON | 50000 | 50018 | 64478/79062/293346/877493 | 77344/104423/330527/907505 | 30/50/90/3140 |
| 2 | SBE | 50000 | 50018 | 66296/98371/507101/796380 | 72185/111496/513871/806020 | 20/50/90/5180 |
| 2 | JSON | 500000 | 498322 | 40248/76931/130128/154276 | 56396/198622/333937/365525 | 30/40/40/2370 |
| 2 | SBE | 500000 | 499658 | 40597/181131/265824/282815 | 46531/208886/282516/306861 | 20/40/40/170 |
| 3 | JSON | 10000 | 10004 | 70816/123946/1261765/2834734 | 88480/157016/1284356/2857785 | 30/90/130/190 |
| 3 | SBE | 10000 | 10005 | 75669/127591/208724/2671344 | 87038/152512/237856/2686665 | 30/90/130/210 |
| 3 | JSON | 50000 | 50018 | 64750/85832/678041/978200 | 78955/116771/754354/1052443 | 30/50/80/2510 |
| 3 | SBE | 50000 | 50018 | 66836/107469/742116/1053096 | 73053/122510/762257/1146980 | 20/50/80/2060 |
| 3 | JSON | 500000 | 499629 | 48966/1436370/1643491/1666898 | 125214/2589864/2671318/2702436 | 30/40/41/162897 |
| 3 | SBE | 500000 | 499794 | 40908/144933/210154/230191 | 47281/277492/451776/496426 | 20/40/40/1880 |

### Inputs and identities

Live rows list feature, analytics, source, feature digest and settings.
Suite covers Rust Live tests, Python Builder and Registry tests, and auth
integration tests by path. Source and receipt identities are local to
this verification. Historical rows below retain their original scope.

~~~text
live-trades False e3004cd72fca1a86320ea4b8b3b244809e0fe64c0e4acafc324a2480f2d1a6b2 da05f988dc029b9c4d14ac530d6bf3039d75471f2e839afd737662f3f214b476 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
live-depth-ws False 2de10fd648d89c93011fbf1aaa477e79e414b234b6d50a09944796235eb4437d 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
live-depth-ws True 28577a660d2ebf27d2e72f0b1314bc821f3e0a7a9f6001c0088feb8d1646d272 7ed5c2d5b224b8538c18d80bc88945c796a441dd0fe9abe5f4ad28cb39d2d5da 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
live-depth True 60ef747357b276f62102e2196ba6dae1eba04e7139c64dc85e341d9711612f43 fcb8cb3972f2f42445bfdcdfd83a01cb0ac4e5741543a99db2dfe63e3c7f75a5 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a
Cargo.lock 8ff12e69f3896605abc38736761761d5837dfa5b0714bab837fe2ca091cc8a11
engine/src/live/tests/support/bitget.rs 57b68559ed00174a72b58a6a03e48fcf17441b3dbc2b0175509953f996891931
engine/src/live/tests/live_trades.rs b0054483849736a523e80e4903b68b992f0bff39d84d87789eef163e16bc2104
engine/src/live/tests/combined/generated.rs bce78dbf63748b2406f84a69dd00ae2004e916a212603d9e73035a80aabdec70
workshop/builder/depth_peers.py 17b93e58819b5bf9019d4e559fb63653547e2095f8d2da0493ad85027668034d
workshop/builder/test_session_timing.py fbb3250046eb26f655422dec56a9f149181a4cae5d0c37278d32139b2a6bc2c4
workshop/builder/test_depth.py 14ecaf553ed7e7e48864c4e83a873a42dddae061522c5f6b19921fab815dd44f
engine/src/live/examples/trade_topology.rs e13031f682670dad8485aaf11eb4e828141376ab8d4293b31281d64a7dd102a5
workshop/builder/test_artifact.py 7e776f16e7836d07f197dc40c556f46a66346f63fbebb2dfa334b2ee99740a2c
Rust rustc 1.94.1 (e408947bf 2026-03-25) cargo 1.94.1 (29ea6fb6a 2026-03-24)
suite 2fb604ff4c31f62dc95a63daac5bea225bcf72aee9d338f589edf280fc215411
~~~

The ordered full plan, build, executable and assessment mapping has
Registry digest `3d90c488dbbfa2f98cb5ee2d6dba6484eb9c6376009c270292cffb3d50d3cc1b`. Identity prefixes follow.

| Case | Plan | Build | Executable | Assessment |
|---|---|---|---|---|
| bybit | `26cb03a2eb18dd47` | `579317fa67626cdc` | `0261defe9b9f41c5` | `1b5b889cf0cf6ef1` |
| bybit-one | `86549c0079c83674` | `0546565ff73c2dd7` | `383eb42a968fd98a` | `86a58c4859488ff3` |
| gate | `96df1aea37b57cc0` | `508c953e679e5ddd` | `344ff62955ce9e2c` | `84aca1219d2605f2` |
| gate-sbe | `a00a78f5c0a40529` | `c490bc8e63db0368` | `8bdca4d702fa3b96` | `45dc5f7d13413e62` |
| gate-observation | `d0a7b743145bc09a` | `566524363b84d8ad` | `4725b51e97b14aca` | `6d9b67b3fc7b864b` |
| bitget | `203560ea79148df4` | `ad00d4b6f9534cb7` | `7ce7d2e4a12a380d` | `22f9567eab83a6fe` |
| bitget-sbe | `37c53d7dc3415da6` | `30f93705ad2f4b67` | `7b89a1def6246341` | `7942e1936ccac314` |
| okx | `089b46a1b06a35bb` | `ac16c3f9e35da9ab` | `6681eaf2c692d48d` | `c439db6345372ba8` |
| binance | `552bf14a4adf8151` | `2525380962096470` | `ad612ee356a10012` | `07e8b8f916698691` |
| binance-direct | `ff09415425a1d34f` | `44dbe69831153ca1` | `07942f8c7a5d11a3` | `6239af67bf7b4fc7` |
| okx-prefix | `36eecf29e1df0b05` | `91cd2f0b93dd3d0e` | `0e9394577668e682` | `654fcfbb84a38b1b` |
| bybit-prefix | `d9806452cb39b728` | `cc955b6363da2b0b` | `a1e773ee6ddd1027` | `032450675e223515` |
| bybit-changes | `e197a70bb3b5a6eb` | `d5379d310f17c713` | `60295aa582ef6cc9` | `418d7b7fb571cca3` |
| okx-linear | `ea4aee0e65ea4f34` | `1d2dd6203866a4ea` | `4113dbbf8108c10e` | `9d8862db32257bc7` |
| trade-json-1-decimal | `1b2ed8b2c7c04fc4` | `2df1c5b198754255` | `d5174929bd550aa6` | `469406b3fa0870c7` |
| trade-json-1-fixed | `71559b3331f01435` | `9f44d125b547afb4` | `3794f93930c60c2c` | `45c8c399ec7eda25` |
| trade-json-2-decimal | `5de9e2bc54763016` | `6e215e2b6e04be5f` | `1377ad746eb467da` | `4791547d9d8c8cc4` |
| trade-json-2-fixed | `c372e4f37fe9b109` | `271e5ff07ad5cd57` | `bd7c7a8c62eaf44c` | `95bec4f84005ddc9` |
| trade-sbe-1-decimal | `448b603cf8ef8fc6` | `d5bf7f79319544b2` | `fe359468792852be` | `c094b2e0bd1b5f1b` |
| trade-sbe-1-fixed | `92d9cb6e2253a0d1` | `1caa140d0f2dcc57` | `f2a74043799f229e` | `1bea268a999aae5f` |
| trade-sbe-2-decimal | `a55fd0473d4e8e2d` | `ffc7f67e332f6be9` | `8c043ec748b2778b` | `ca3b073f94f48179` |
| trade-sbe-2-fixed | `21efe42b1cc7354c` | `b98d3e9d866faebd` | `698e172d9e13c633` | `4ca5f14ea1aff566` |

### Attachments

Ignored local `REVISION.diff` (2339 lines, 21 files)
`bc38927bac486321188fbb5ec3e4b95ade452f1a272379aa863b9175505f5e16`
covers the previous implementation `57ba6dd9` through `fdde1315`,
including the supplied tests in `24e04093` and excluding task reports.
Use `git diff 24e04093 fdde1315` for only the new implementation edits.
`CHANGES.diff` (9328 lines)
`8801fa3cec25f5cc7af626b3a77af404d81bc0303730f5bc8cfe2110b84aa8bf`
retains the first 5617 lines of the historical projection described below.
Apply Batch 09's 09.4 REVISION.diff between that section and the combined
`b91c4afc..fdde1315` implementation delta. Temporary-index forward and
reverse checks matched the selected Engine, Workshop, Cargo and
development documentation paths. All 21 working file hashes matched
the tested inputs after commit. Local logs and raw measurements are in
`$HOME/.cache/marketforge/10.2-fdde1315`. No unexpected verification
failure remains.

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
