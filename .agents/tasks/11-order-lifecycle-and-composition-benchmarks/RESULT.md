# Batch 11 execution result

## Corrective revision 11.8

Local main baseline `110cd49be713c5f53e9ff02059cd2321f88dff51`.
Execution and connectivity `abc54affe32d40835f771006f5db0ff81bbf384d`.
Checked each input separately immediately before applying it, tests
first. SHA-256 identities in application order follow.

- Tests `f252ad132429d53aa9decaf5bf092771d89070c2dd0e1496c2a4d3bf68601e5b`
- Fixes `1051228d0445641f736edf37092a72460c0fe17c6c301861f351f33b90224e64`

Before applying fixes and again on settled sources, ran

~~~sh
MARKETFORGE_G04_EXTENDED=1 cargo test --locked --release -p marketforge-execution -p marketforge-auth --all-features --lib --tests --no-fail-fast -- --nocapture
~~~

Baseline reproduced 12 failures (9 execution, 3 auth), including 18
contradictory actionable sets in the added eighth configuration.
The supplied candidate passed the original selection. Independent
controls exposed additional failures detailed in [review](REVIEW.md#corrective-revision-118).
Final release passed 144 execution and 89 auth tests. Counts below
overlap. No changes to the SDK, dependencies or feature definitions.

### Actionable results and availability

Each row covers 2431 distinct sets and 773520 deliveries. Split means
multiple actionable quantity and price pairs for the same observations.
Available counts individual deliveries with an actionable pair. Final
debug and release results agree. Reproduce the isolated sweep with
`MARKETFORGE_G04_EXTENDED=1 cargo test --locked -p marketforge-execution --test contract bounded_delivery_orders -- --nocapture`
and add `--release` for the optimized run.

| Configuration | Available before | Available after | Split before | Split after |
| --- | ---: | ---: | ---: | ---: |
| Positive totals | 351900 | 351900 | 0 | 0 |
| Positive with dual-field change | 336828 | 336828 | 0 | 0 |
| Independent fields | 313212 | 313212 | 0 | 0 |
| Denial at revision 3 | 283508 | 283508 | 0 | 0 |
| Four filled, below-total price 11 | 98692 | 98692 | 0 | 0 |
| Four filled, below-total price 10 | 108899 | 104317 | 0 | 0 |
| Four filled, dual changes at 11 and 12 | 101630 | 101630 | 0 | 0 |
| Four filled, dual changes at 11 and 10 | 114787 | 107255 | 18 | 0 |
| Total | 1709456 | 1697342 | 18 | 0 |

Zero contradictory actionable sets across 19448 sets and 6188160
deliveries per profile. Availability declined from 27.625% to 27.429%
(12114 fewer actionable deliveries, 0.196 percentage points).
The two agreeing-price scenarios account for the full reduction.
This is a finite synthetic result. The separate combined denial,
partial fill and replay controls are outside the enumeration count.

### Integrated verification

Both locked profiles passed 687 default workspace tests and 607
all-feature tests excluding historical Engine. One existing
C06-dependent `generated::differential` was ignored in each all-feature
run. No new generated campaign or full Registry and Builder rerun.
[Feature and SDK results](../13-hyperliquid-testnet-integration/RESULT.md#revision-133)
cover simulated policies and disabled graphs. Rustfmt, scoped warnings-denied
all-feature all-target Clippy without dependencies for execution, auth,
benchmarking and conformance, Rustdoc for execution and auth, Zensical,
158-page site validation and whitespace checks passed. The historical
Engine dependency dead-code warning remains. Benchmarking pytest passed
33 including four guarded database cases on local socket PostgreSQL 18
(marketforge_test, testing). The database stopped before measurements.

### Release measurements

Built `cargo build --locked --release -p marketforge-auth --features orders --examples`.
Two series each ran three processes per example sequentially on CPU 10,
512 warmups and 8192 timed samples per case. First series below.
Used denotes occupancy or attempts. Retained-byte checks passed.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1239133 (1227445–1250549) | 770 | 860–1170 | 5560 | 20 / 2022 | 1427 |
| clock | 0 | 25713864 (25400605–25807915) | 20 | 20–20 | 50 | 0 / 0 | 0 |
| classify | 0 | 1232435 (1231022–1247565) | 770 | 1200–1400 | 4730 | 20 / 2022 | 1427 |
| track | 0 | 302840 (301783–303778) | 3100 | 5610–6090 | 160126 | 26 / 151614 | 151019 |
| report | 8 | 5993277 (5573968–6228886) | 130 | 150–160 | 71523 | 0 / 0 | 0 |
| duplicate | 8 | 3636767 (3475702–3652007) | 250 | 270–350 | 53933 | 0 / 0 | 0 |
| scan | 8 | 274634 (267357–277953) | 3570 | 3791–5070 | 72043 | 3 / 145056 | 145056 |
| conflict | 8 | 3212838 (3170237–3223024) | 290 | 300–310 | 3550 | 0 / 0 | 0 |
| report | 120 | 6089832 (5780547–6103030) | 140 | 160–230 | 2870 | 0 / 0 | 0 |
| duplicate | 120 | 3624153 (3550390–3629372) | 250 | 270–290 | 2950 | 0 / 0 | 0 |
| scan | 120 | 19229 (18804–19443) | 51122 | 58792–77834 | 93314 | 3 / 145056 | 145056 |
| conflict | 120 | 3137082 (3107816–3159296) | 290 | 310–410 | 3400 | 0 / 0 | 0 |
| refuse | 4 | 26661286 (26404342–26671702) | 20 | 20–20 | 200 | 0 / 0 | 0 |
| reconstruct | 4 | 7611035 (7542702–7908473) | 110 | 120–150 | 4800 | 0 / 0 | 0 |
| reconstruct | 32 | 3367844 (3267181–3374433) | 270 | 290–300 | 17011 | 0 / 0 | 0 |

Compared with the first 11.7 series, owner and four-attempt backing
remained 1872 and 149592 bytes. Ordinary report, duplicate, repeated
conflict, refusal and reconstruction incurred zero allocations. Scan
stayed at three allocations and 145056 bytes. Reconstruction medians at
four and 32 attempts were 110 / 270 ns and 100 / 280 ns on repeat,
versus 100 / 280 ns previously. First-series scan rates at 8 and 120
were 274634 / 19229 versus 271840 / 19184 ops/s.

Standalone classification fell to 1239133 and 1277783 versus 1325241
ops/s. Classification inside lifecycle reached 1232435 and 1250118
versus 1282042. Tracking reached 302840 and 309556 versus 307919.
Classification still allocated 20 times and 2022 bytes. Historical
comparisons cannot isolate the cause. First retirement under capacity
pressure and the new bounded validation passes were not timed separately.

Local scripts, logs and samples are in `~/.cache/marketforge/11.8-abc54aff`.
Workshop and docs implementation attachments through abc54aff round-tripped
against 110cd49b and 37f8da1c respectively, excluding the separate G08
conformance commit. SHA-256 identities follow.

- `9cb36aa177d1636c1c5e372407ffc79ad8b03c5f177feb299bf161dc79c4eb2b` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/REVISION.diff
- `69b31c9045b7cce619ed594ff464f503b878db1faac3f218cf88b8c0da31f572` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/CHANGES.diff

## Corrective revision 11.7

Clean local main baseline `f20e691bdb9a2961be1daf62feecef3611baca87`.
Execution `886912212f5f282b47f3989f9b53731e74cc637e`, integrated simulated
connectivity `a8e00080c9d9e4dfe45e74a96cd517fe61bb2e44`.
The supplied 11.7/13.2 patch passed `git apply --check`. SHA-256
`3929a64665dd374a5fc77d5688c23fe89102d79e696532b1f0678013ef6ace80`.

Applied only `--include='workshop/components/execution/tests/lifecycle/*'`.
Locked execution contract runs in debug and release each failed the same
ten tests and passed 115. The original implementation failed both added
extended scenarios in release. Applied the corresponding exclusion for
the remainder. The candidate passed the supplied contract in debug.
Independent controls then exposed further failures. See [review](REVIEW.md#corrective-revision-117).

### Seven configurations

Run `MARKETFORGE_G04_EXTENDED=1 cargo test --locked --release -p marketforge-execution --test contract bounded_delivery_orders -- --nocapture`.
Omit `--release` for debug. Each row represents 2431 sets and 773520
deliveries of three to six distinct observations. Available counts
deliveries yielding an executable quantity and price. Split counts
sets yielding multiple actionable pairs. Final debug and release
counts matched exactly. The baseline column uses release.

| Configuration | Available before | Available after | Split before | Split after |
| --- | ---: | ---: | ---: | ---: |
| Positive totals | 351900 | 351900 | 0 | 0 |
| Positive with dual-field change | 336828 | 336828 | 0 | 0 |
| Positive independent fields | 313212 | 313212 | 0 | 0 |
| Denial for first action at revision 3 | 353838 | 283508 | 68 | 0 |
| Four filled, below-total amendment at price 11 | 121294 | 98692 | 64 | 0 |
| Four filled, below-total amendment at price 10 | 141267 | 108899 | 64 | 0 |
| Four filled, two dual-field actions | 102111 | 101630 | 8 | 0 |
| Total | 1720450 | 1594669 | 204 | 0 |

Zero contradictory actionable outcomes across 17017 sets and 5414640
deliveries per profile. Availability fell from 31.77% to 29.45%, a net
125781 fewer actionable deliveries (2.32 percentage points). The three
positive configurations retained their exact counts. Withholding terms
during unresolved disputes accounts for the conservative tradeoff.
This synthetic workload does not estimate operational availability.

### Verification

Both profiles passed 132 execution contract tests and the original ten
in isolation. Locked workspace defaults passed 673. All features excluding
historical Engine passed 588 with the existing C06-dependent
`generated::differential` ignored once per profile. No fresh generated
campaign or full Registry and Builder rerun. [Feature and SDK evidence](../13-hyperliquid-testnet-integration/RESULT.md#revision-132)
includes the disabled graphs and optimized checks. Benchmarking pytest
passed 33 including four guarded cases on socket-only PostgreSQL 18
(marketforge_test, testing). The server stopped before measurement.
All checks used synthetic local resources.

### Release measurements

Serialized three processes per orders example pinned to CPU 10, followed
by an independent repeat of three per example. Built with
`cargo build --locked --release -p marketforge-auth --features orders --examples`.
512 warmups and 8192 measured operations per case. The first settled
series follows. Used means occupancy or attempt count.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1325241 (1267690–1333163) | 720 | 790–1280 | 4950 | 20 / 2022 | 1427 |
| clock | 0 | 25181824 (25103115–25458150) | 20 | 20–20 | 40 | 0 / 0 | 0 |
| classify | 0 | 1282042 (1265889–1365190) | 710 | 750–1300 | 19241 | 20 / 2022 | 1427 |
| track | 0 | 307919 (304972–307985) | 3010 | 5990–6301 | 148006 | 26 / 151614 | 151019 |
| report | 8 | 6226462 (5656521–6237888) | 130 | 150–160 | 91324 | 0 / 0 | 0 |
| duplicate | 8 | 3582494 (3447349–3585315) | 260 | 270–330 | 68783 | 0 / 0 | 0 |
| scan | 8 | 271840 (269452–275603) | 3630 | 3730–4930 | 49822 | 3 / 145056 | 145056 |
| conflict | 8 | 3159948 (2860087–3185037) | 290 | 310–520 | 4330 | 0 / 0 | 0 |
| report | 120 | 6129741 (5938138–6134969) | 140 | 150–160 | 2210 | 0 / 0 | 0 |
| duplicate | 120 | 3528378 (3463280–3558046) | 260 | 280–420 | 2720 | 0 / 0 | 0 |
| scan | 120 | 19184 (19137–19338) | 51312 | 59182–82833 | 92884 | 3 / 145056 | 145056 |
| conflict | 120 | 3102491 (3091309–3113444) | 300 | 320–320 | 3230 | 0 / 0 | 0 |
| refuse | 4 | 26536833 (26278899–26708137) | 20 | 20–20 | 2330 | 0 / 0 | 0 |
| reconstruct | 4 | 7809536 (6966229–7898774) | 100 | 120–130 | 2110 | 0 / 0 | 0 |
| reconstruct | 32 | 3343371 (3142793–3385528) | 280 | 290–310 | 3290 | 0 / 0 | 0 |

Against recorded 11.6, owner and four-attempt backing stayed 1872 and
149592 bytes. Report, duplicate, repeated conflict, refusal and
reconstruction paths retained zero allocations. Scan remained three
allocations and 145056 bytes. Reconstruction medians at four and 32
attempts were 100 / 280 ns and 110 / 290 ns on repeat versus 100 / 290
previously. Scan rates were 271840 / 19184 versus 272249 / 19359 ops/s.

Classification regressed. Standalone throughput was 1325241 and 1355450
versus 1435730 ops/s previously. In the lifecycle binary it was 1282042
and 1354295 versus 1393139. Tracking was 307919 and 313860 versus
317795. Classification allocations stayed 20 / 2022 bytes. Historical
comparisons cannot isolate the cost of the new validation from run noise.

Local logs and samples are in `~/.cache/marketforge/11.7-88691221`.
Combined Workshop and docs attachments through a8e00080 round-tripped
against f20e691b and 37f8da1c respectively. SHA-256 identities follow.

- `919e1a51f926aec9db9e1be8ca0a75ff1c04b7304255466f526c02b0ef7be266` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/REVISION.diff
- `42376ec1919882fe9718a6cc0f9b52fba863d46e2db6faed27d95f3885d940c4` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/CHANGES.diff

## Corrective revision 11.6

Baseline `8093a354c077519d4899fb02ac6ed7912801383c` on local main.
Lifecycle implementation `7abcf9d6359ab42293091c8923c0598c24c4f019`.
Both patches passed `git apply --check`. Lifecycle input SHA-256
`831289b514cda1630c148d86ce698d33f78f22dbe7727291dca51418f93d9a6f`.
Applied execution tests only with `--include`. Before applying the rest
with `--exclude`, all eight new tests failed in debug and release using
`cargo test --locked -p marketforge-execution --test contract evidence::`
(add `--release`). The extended release baseline also failed.
The candidate passed the supplied tests but failed three additional
controls. Follow-up review reproduced two more. See [disposition](REVIEW.md#corrective-revision-116).

### Delivery-order measurements

Run `MARKETFORGE_G04_EXTENDED=1 cargo test --locked --release -p marketforge-execution --test contract bounded_delivery_orders -- --nocapture`.
Debug and release gave identical final counts. Each configuration covers
2,431 sets of 3–6 distinct positive observations over three attempts
and four revisions, with all 773,520 permutations. Available counts
deliveries with executable quantity and price. Split counts sets that
yielded more than one such pair.

| Configuration | Baseline available | Final available | Split before | Split after |
| --- | ---: | ---: | ---: | ---: |
| Three totals | 365938 | 351900 | 276 | 0 |
| Totals with one dual-field change | 361954 | 336828 | 706 | 0 |
| Total, dual-field, price | 337788 | 313212 | 352 | 0 |
| Total | 1065680 | 1001940 | 1334 | 0 |

Zero contradictory actionable results across 2,320,560 deliveries.
Availability fell from 45.92% to 43.18%, a net reduction of 63,740
deliveries (2.75 percentage points, 5.98% relative). This is the cost
of withholding uncertain terms on this finite workload. It does not
estimate a production rate.

### Verification on settled sources

Each profile passed 113 execution contract tests, including 8 supplied
and 5 additional isolated controls. Locked workspace defaults passed
654. All features excluding historical Engine passed 563 with one
existing ignored C06-dependent `generated::differential` per profile.
Auth without defaults passed 10 / 32 / 61 for orders alone, with HTTP
and with WebSocket. Without orders HTTP, WebSocket and both passed
16 / 37 / 49. Counts overlap. Disabled graphs excluded execution.
Release classify had zero lifecycle references in nm and objdump
against positive lifecycle counts of 68 and 2144.

Rustfmt, all-target all-feature Clippy with warnings denied and no
dependencies for execution, auth, benchmarking and conformance,
execution Rustdoc, Zensical, 158-page site validation and whitespace
passed. Historical Engine dependency dead-code warning remains.
Benchmarking pytest passed 33 including four guarded cases on local
socket PostgreSQL 18 (marketforge_test, testing). No new generated
campaign, full Registry or Builder run. No external operations.

### Release measurements

Stopped PostgreSQL and serialized three independent runs each of
`target/release/examples/{classify,lifecycle}` pinned to CPU 10 after
`cargo build --locked --release -p marketforge-auth --features orders --examples`.
512 warmups, 8192 timed samples per case. Used denotes occupancy or
attempt count. All retained-byte checks passed.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1435730 (1421835–1437971) | 670 | 720–740 | 5291 | 20 / 2022 | 1427 |
| clock | 0 | 25786712 (25786712–25968262) | 20 | 20–20 | 30 | 0 / 0 | 0 |
| classify | 0 | 1393139 (1385362–1393680) | 690 | 740–750 | 5761 | 20 / 2022 | 1427 |
| track | 0 | 317795 (311972–318780) | 2950 | 5640–5920 | 49722 | 26 / 151614 | 151019 |
| report | 8 | 6123518 (6103849–6246988) | 140 | 150–170 | 2890 | 0 / 0 | 0 |
| duplicate | 8 | 3655185 (3586533–3663179) | 250 | 270–280 | 2340 | 0 / 0 | 0 |
| scan | 8 | 272249 (270924–274886) | 3590 | 3710–5680 | 99804 | 3 / 145056 | 145056 |
| conflict | 8 | 3228424 (3226085–3230219) | 290 | 300–310 | 2730 | 0 / 0 | 0 |
| report | 120 | 6045832 (6016168–6172379) | 140 | 150–160 | 2930 | 0 / 0 | 0 |
| duplicate | 120 | 3514819 (3372461–3630081) | 250 | 270–490 | 2880 | 0 / 0 | 0 |
| scan | 120 | 19359 (18818–19452) | 51212 | 58693–80924 | 92384 | 3 / 145056 | 145056 |
| conflict | 120 | 3162601 (3156397–3169735) | 290 | 310–320 | 2810 | 0 / 0 | 0 |
| refuse | 4 | 26712579 (25930369–26728267) | 20 | 20–30 | 80 | 0 / 0 | 0 |
| reconstruct | 4 | 7920478 (7129144–7927453) | 100 | 110–120 | 2060 | 0 / 0 | 0 |
| reconstruct | 32 | 3109846 (3065230–3252626) | 290 | 300–460 | 3240 | 0 / 0 | 0 |

Compared with recorded 11.5 results, removing two tie vectors reduced
owner size from 1920 to 1872 bytes. Four-slot backing stayed 149592
bytes at both occupancies. Scan throughput rose from 266369 / 18692
to 272249 / 19359 ops/s with unchanged allocation counts. Reconstruction
p50 moved from 110 to 100 ns for four attempts and regressed from 260
to 290 ns for 32 (+11.5%). The latter throughput fell from 3436034 to
3109846 ops/s. These are historical comparisons without paired attribution.
First-time veto and interrupted scan costs were not isolated.

Local logs and samples are in `~/.cache/marketforge/11.6-7abcf9d6`.
Implementation attachments round-tripped against 8093a354 and 37f8da1c
respectively through a temporary index before G08 integration. SHA-256
identities follow.

- `0dfe69d1e53f9f2482a72921524f52ee6dec4396596cdddfc82084e77df8a00e` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/REVISION.diff
- `e04c68c1c07558c29cf8402999a22418a676502fed227c1dea2391c81dfb95a2` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/CHANGES.diff

## Corrective revision 11.5

Main baseline `2c312da91dea577591698d022c4a0c8720512701`, implementation
`c38f2cc38d1fdd02c59645f37fb26a4eb0ee2db6`. Both inputs passed
`git apply --check`. Lifecycle patch SHA-256
`b1079f71c4b59ecd12c97085986c92f4d4ac46446d9e4cbaf7e447d71f4ccd52`.
Applied only `workshop/components/execution/tests/lifecycle/mod.rs` with
`--include`. In each profile `cargo test --locked -p marketforge-execution --test contract`
(add `--release`) passed 85 and failed all eight additions. Applied the
remainder with `--exclude`. Candidate debug passed 93. Six new controls
failed on that candidate and a seventh failed after the first repairs.
An independent index comparison confirmed append-only test additions.
See [review](REVIEW.md#corrective-revision-115).

### Final locked verification

Counts overlap. Both debug and release passed the following selections.

| Selection | Passed per profile |
| --- | ---: |
| Execution contract, supplied subset, extension subset | 100 / 8 / 7 |
| Workspace defaults | 638 |
| Workspace all features excluding historical Engine | 547 |
| Auth no defaults with orders, orders+HTTP, orders+WS | 10 / 32 / 61 |
| Auth HTTP, WS, both without orders | 16 / 37 / 49 |

Each all-feature run ignored the existing C06-dependent
`generated::differential`. No new generated campaign or full Registry
or Builder rerun. No-orders graphs excluded execution. Optimized
classify had zero lifecycle references in nm and objdump, versus 67
and 2059 in lifecycle. Rustfmt, warnings-denied all-target all-feature
Clippy for execution, auth and benchmarking without dependencies,
execution Rustdoc, Zensical, 158-page link validation and whitespace
checks passed. Benchmarking pytest passed 33 including four guarded
cases on local socket PostgreSQL 18 (marketforge_test, testing).

### Release workloads

After database shutdown, ran three separate processes per orders example
on CPU 10, 512 warmups and 8192 measured operations per case. Used denotes
ledger occupancy or attempt count. Setup excluded for reconstruction.
The final collision probe checks actual movement after the timed loop.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1429255 (1399599–1472004) | 670 | 700–750 | 17821 | 20 / 2022 | 1427 |
| clock | 0 | 25686451 (25157928–25945973) | 20 | 20–20 | 5810 | 0 / 0 | 0 |
| classify | 0 | 1415058 (1398426–1433964) | 680 | 720–750 | 7730 | 20 / 2022 | 1427 |
| track | 0 | 318136 (310536–319389) | 2931 | 5860–5920 | 104225 | 26 / 151614 | 151019 |
| report | 8 | 6106720 (6026831–6242323) | 140 | 150–190 | 2921 | 0 / 0 | 0 |
| duplicate | 8 | 3481819 (3452674–3560714) | 260 | 270–280 | 49202 | 0 / 0 | 0 |
| scan | 8 | 266369 (265638–272595) | 3700 | 3730–4190 | 103914 | 3 / 145056 | 145056 |
| conflict | 8 | 3165534 (3099772–3174662) | 290 | 310–320 | 3270 | 0 / 0 | 0 |
| report | 120 | 6055844 (5945430–6151429) | 140 | 160–190 | 2070 | 0 / 0 | 0 |
| duplicate | 120 | 3509594 (3275478–3514201) | 260 | 280–300 | 3420 | 0 / 0 | 0 |
| scan | 120 | 18692 (18637–19210) | 53282 | 56842–73953 | 88133 | 3 / 145056 | 145056 |
| conflict | 120 | 3040214 (2988637–3095041) | 300 | 311–480 | 14841 | 0 / 0 | 0 |
| refuse | 4 | 26429814 (26423931–26434163) | 20 | 20–20 | 530 | 0 / 0 | 0 |
| reconstruct | 4 | 7750075 (7435349–7861035) | 110 | 120–130 | 2111 | 0 / 0 | 0 |
| reconstruct | 32 | 3436034 (3400108–3541963) | 260 | 270–330 | 3750 | 0 / 0 | 0 |

Against the recorded 11.4 run, owner grew 1856 → 1920 bytes and backing
149528 → 149592 bytes at four slots for both occupancies. The interval
metadata costs 16 bytes per proof slot here. Scan allocations stayed
at three and 145056 bytes. Scan throughput changed from 265509 / 18541
to 266369 / 18692 ops/s. Reconstruction p50 rose from 90 / 160 to
110 / 260 ns at 4 / 32 actions. This measured regression accompanies
the added precedence checks on the cold bounded pass. No timing claim
for first conflict, historical collision search or aborted joins.
Historical measurements are descriptive, without paired attribution.

Local evidence under `~/.cache/marketforge/11.5-c38f2cc3` includes the
verification scripts, logs and process samples. Local implementation
attachments round-tripped through a temporary index against 2c312da9
and 37f8da1c respectively (workshop and docs). SHA-256 follows.

- `8744b1e70c8c0779f53bddd805dfebf1db83c3cd4c286a9dbab8eb1f10d1a4bb` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/REVISION.diff
- `507e842d94ab5745ed4cd928d964ed763475b8657700f86cbd77d494ffe3736d` .agents/tasks/11-order-lifecycle-and-composition-benchmarks/CHANGES.diff

## Corrective revision 11.4

Local main baseline `dfdc2cb6ca57bd126ed70b575df9f26fb5d74979`.
Settled implementation `7fe9f1413ee6739ed13a1ec1079b3c14503496a3`.
Both patches passed git apply --check before application. Lifecycle
SHA-256 `33866b042613a29caf7f113a6c14672f99c8aa113367a44208a1038a5df7f54c`.
Applied only the lifecycle test path with --include first. Locked
execution contract tests on the baseline failed eight and passed 62 in
both profiles. Of nine new cases, only
`field_confirmation_does_not_clear_another_actions_denial` passed before
correction. The failures covered delayed effects, equal witnesses,
discarded fees and five reconstruction cases. Applied the candidate with
--exclude for that path, then the ownership documentation. The candidate
passed the 70 original and supplied cases in debug. Independent checks
then exposed further defects. [Assignments and disposition](REVIEW.md#corrective-revision-114).

The coordinator serialized builds, owned all edits and verified the
supplied test bodies against the patch via a temporary index. Only
additional controls follow the supplied assertions. Four read-only
subagents worked concurrently and reviewed integrated changes afresh.
No new worktree was necessary.

### Settled verification

| Locked selection | Debug passed | Release passed |
| --- | ---: | ---: |
| Nine supplied in isolation | 9 | 9 |
| Additional review controls | 15 | 15 |
| Full execution contract | 85 | 85 |
| Workspace defaults | 623 | 623 |
| Workspace all features excluding historical Engine | 532 | 532 |
| Auth orders alone, with HTTP, with WS | 10 / 32 / 61 | 10 / 32 / 61 |
| Auth HTTP, WS, both without orders | 16 / 37 / 49 | 16 / 37 / 49 |

Counts overlap. No final failures. Each all-feature run ignored the
existing generated trade differential driver requiring an external C06
artifact. Historical Engine warnings remain. No new generated campaign
or full Registry and Builder rerun. No SDK or manifest change. Disabled
auth dependency graphs excluded execution. Optimized classify had zero
lifecycle references under nm and objdump, positive controls 60 and
1753 in lifecycle. Rustfmt, scoped Clippy with warnings denied, execution
Rustdoc, Zensical, 158-page site check and whitespace checks passed.
Benchmarking passed 33 tests including four guarded database cases on
socket-only PostgreSQL 18 with verified testing identity. Test server
stopped before measurements. No external operations or credentials.

### Resource measurements

CPU 10, release, three independent processes per binary plus a second
three-process set. Each case warmed 512 iterations and measured 8192.
Occupancy denotes fills of 128 for ledger cases and attempts for refusal
and reconstruction. Scans include allocation and join, eight rows per
page. Every warmed case retained zero additional bytes. The table shows
the first settled set, including maxima.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1413553 (1385219–1413912) | 680 | 740–760 | 5570 | 20 / 2022 | 1427 |
| clock | 0 | 25324360 (25137856–25722019) | 20 | 20–20 | 3880 | 0 / 0 | 0 |
| classify | 0 | 1450613 (1447133–1456976) | 660 | 710–960 | 3710 | 20 / 2022 | 1427 |
| track | 0 | 319780 (317706–319995) | 2920 | 5630–5750 | 93933 | 26 / 151550 | 150955 |
| report | 8 | 6234019 (5851245–6274457) | 130 | 150–150 | 81294 | 0 / 0 | 0 |
| duplicate | 8 | 3612952 (3498911–3621963) | 250 | 270–280 | 64342 | 0 / 0 | 0 |
| scan | 8 | 265509 (258380–267974) | 3710 | 3961–4471 | 90263 | 3 / 145056 | 145056 |
| conflict | 8 | 3141814 (3125380–3178238) | 290 | 310–320 | 3280 | 0 / 0 | 0 |
| report | 120 | 6151208 (6137884–6204458) | 140 | 151–160 | 2421 | 0 / 0 | 0 |
| duplicate | 120 | 3609418 (3505964–3610627) | 250 | 270–280 | 2580 | 0 / 0 | 0 |
| scan | 120 | 18541 (18257–18977) | 53752 | 56672–57633 | 70722 | 3 / 145056 | 145056 |
| conflict | 120 | 3079141 (3056884–3103486) | 300 | 320–330 | 2450 | 0 / 0 | 0 |
| refuse | 4 | 26390732 (26319594–26468327) | 20 | 20–20 | 1790 | 0 / 0 | 0 |
| reconstruct | 4 | 8499892 (8467560–8608234) | 90 | 100–110 | 2530 | 0 / 0 | 0 |
| reconstruct | 32 | 5461923 (5351489–5516617) | 160 | 160–180 | 2120 | 0 / 0 | 0 |

Against the first 11.3 settled set at 8 and 120 fills, scan medians
fell 3.3% and 5.2%, with amortized p50 costs of 3710 and 3583 ns/page.
Repeated conflict throughput rose 20.1% and 18.7%. Report medians changed
+2.7% and +0.5%. Repeat scan rates were 264820 and 18825/s. These are
separate same-host runs with no causal speedup claim. The new successful
earlier-effect pass at four and 32 occupied actions measured 90 and 160
ns p50 in both sets. No previous comparator exists for that case.

The four-attempt owner uses 1856 inline bytes (+80), backing 149528
(+2112). An intermediate variant at 120 fills allocated ten times for
194428 bytes per scan. Keeping observed forms inline restored three
allocations for 145056 bytes (+2048 against 11.3). The timed loop excludes
first-time rejection storage and nested tie reservation. Exact limits,
conservative rejection floors and unresolved native authority are
documented in the [component contract](../../../workshop/components/execution/README.md).

Logs, both inputs and prior attachments retained outside Git under
`~/.cache/marketforge/11.4-7fe9f141/`. Both updated local attachments
applied and reversed in a temporary Git index.

- `.agents/tasks/11-order-lifecycle-and-composition-benchmarks/REVISION.diff` SHA-256 `aed0707d6bc867fb5610ca5f6c6143d928728ea1e2d98e41f3bcf6130086af78`
- `.agents/tasks/11-order-lifecycle-and-composition-benchmarks/CHANGES.diff` SHA-256 `2d3485ab9f355ca7bd7ca630b09d3eab831bd73b76b50028c3296a55d0e70b6d`

## Corrective revision 11.3

Baseline `265f93664fa796dd40b30de32dd262556ced393b`. Settled execution
implementation `83b8783c4798b5b07651a721baec0bf7d590753e` on local main.
Checked both supplied patches with git apply --check before applying.
Regression patch SHA-256
`55dda060d1bf169a5651af663cbfe2bd568807681ba54c9fe39d1c2caa691794`.
Before editing, the locked execution audit selection failed all three new
cases, passed seven existing cases and filtered 46. Compared the supplied
test file via a temporary index. Only extra tests follow the patch.
[Review and disposition](REVIEW.md#corrective-revision-113).

| Locked selection | Debug passed | Release passed |
| --- | ---: | ---: |
| Supplied cases alone | 3 | 3 |
| Execution contract including five additional controls | 61 | 61 |
| Default workspace | 599 | 599 |
| All features excluding historical Engine | 508 | 508 |
| Auth orders alone | 10 | 10 |
| Auth orders plus HTTP | 32 | 32 |
| Auth orders plus WebSocket | 61 | 61 |

Counts overlap. No failures. Both all-feature selections ignored the
existing generated trade differential driver requiring a C06 artifact.
Historical Engine warnings remain. No new generated campaign. Rustfmt,
all-target all-feature Clippy for execution, auth and benchmarking with
warnings denied, execution Rustdoc, Zensical, 158-page local link check
and Git whitespace checks passed. Benchmarking passed 33 tests including
four database tests on socket-only PostgreSQL 18 with verified
`marketforge_test` testing identity. Server stopped before timing.
No Registry or persistence changes. No full Builder/Registry rerun.
The disabled auth graph excluded execution. Optimized standalone classify
had zero lifecycle matches under nm and objdump, positive controls 41 and
1000 in lifecycle. No exchange operations, credentials or worker changes.

### G04 costs on the settled implementation

CPU 10, release, three independent processes per binary, 512 warmup
and 8192 measured operations per case. Occupancy 8 or 120 of 128, four
attempts, pages of eight. Owner 1776 bytes (+32), initial backing
147416 bytes (+192). One extra allocation reserves the per-attempt proof
index at construction. No retained growth during warmed measurement.
First-time rejection allocation remains bounded separately.
The intermediate version repeated trade validation during joins. The
settled version reuses insert validation and handles failed joins separately.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1422032 (928031–1435468) | 670 | 730–1101 | 4500 | 20 / 2022 | 1427 |
| clock | 0 | 25392653 (22643283–25563014) | 20 | 20–20 | 3570 | 0 / 0 | 0 |
| classify | 0 | 1425446 (904251–1454962) | 670 | 720–1130 | 4860 | 20 / 2022 | 1427 |
| track | 0 | 321641 (234908–322259) | 2920 | 5171–7480 | 84564 | 26 / 149438 | 148843 |
| report | 8 | 6069389 (4265007–6124613) | 140 | 150–230 | 2940 | 0 / 0 | 0 |
| duplicate | 8 | 3568190 (2326062–3579869) | 260 | 280–420 | 51582 | 0 / 0 | 0 |
| scan | 8 | 274539 (189742–276293) | 3600 | 4110–5750 | 57492 | 3 / 143008 | 143008 |
| conflict | 8 | 2615760 (2585730–2660160) | 350 | 370–560 | 3590 | 0 / 0 | 0 |
| report | 120 | 6121231 (5981680–6209810) | 140 | 160–160 | 2810 | 0 / 0 | 0 |
| duplicate | 120 | 3572033 (3570630–3573404) | 260 | 280–280 | 2690 | 0 / 0 | 0 |
| scan | 120 | 19566 (19448–19848) | 50902 | 53712–54992 | 71863 | 3 / 143008 | 143008 |
| conflict | 120 | 2593491 (2472345–2619499) | 360 | 380–400 | 2850 | 0 / 0 | 0 |
| refuse | 4 | 26722164 (26666493–26788576) | 20 | 20–20 | 120 | 0 / 0 | 0 |

Against 11.2 the first settled set's median scan throughput changed
+2.3% and +2.8%, conflict throughput +7.1% and +7.7%, and reports
−0.3% and +1.2% at low and high occupancy respectively. Duplicate
p50 stayed at 260 ns. Median recovery cost per page including final join
was 3600 ns and approximately 3393 ns. One process had much lower
throughput across several cases. All runs are retained. A second set
of three confirmed 278808 and 19689 scans/s and 2563174 and 2576474
conflicts/s. Its high-occupancy report rate was 5928902/s (−2.0%).
Treat these as same-host observations with visible variation. The harness
does not measure worst-case fan-out across tied amendments.

Local logs and both patches are under `~/.cache/marketforge/11.3-83b8783c/`.
Both workshop attachments applied and reversed in a temporary Git index.

- `.agents/tasks/11-order-lifecycle-and-composition-benchmarks/REVISION.diff` SHA-256 `a7d058aa1f29efacc3265941f8ac384a9467cb9242279e2f45ceb9f4d07b5e1d`
- `.agents/tasks/11-order-lifecycle-and-composition-benchmarks/CHANGES.diff` SHA-256 `42cb7b8164614c8941188415723b506952d7d79229ddb7a3e3c3f32ce6404d93`

## Corrective revision 11.2

Local main baseline `5a89fd533757ad026a065fc0d01adde8e91c306d`.
E08 `b28db39ec7afd9c41cc3bd75272114cb596e22c6`.
G04 and settled implementation `376fadf44cf8730fccda2cf5cad1033322363160`.

Verified the supplied patch with `git apply --check` before applying.
SHA-256 `3888300ff8db58be5103e410aecadb65afe4503c3b5e2bdc536c9024d21207c1`.
Before corrections, all six `revision_` Rust tests failed (42 filtered)
and pytest `-k revision_partial` failed (23 deselected). A separate
guarded archive test failed before the E08 change. The supplied test
bodies remain unchanged. See [review](REVIEW.md#corrective-revision-112).

### Verification

| Locked selection | Debug passed | Release passed |
| --- | ---: | ---: |
| Default workspace | 591 | 591 |
| All features excluding historical Engine | 500 | 500 |
| G04 supplied cases in isolation | 6 | 6 |
| Auth orders alone | 10 | 10 |
| Auth orders with HTTP | 32 | 32 |
| Auth orders with WebSocket | 61 | 61 |

Counts overlap. Each all-feature run ignored the existing generated trade
differential driver requiring a C06 artifact. Historical Engine warnings
remain. No new generated differential campaign. Rustfmt, scoped all-target
Clippy for execution, auth and benchmarking with warnings denied,
execution Rustdoc, changed Python Ruff format and lint, strict Pyright,
Zensical build, local links across 158 pages and whitespace checks passed.

- PostgreSQL 18, socket only, verified `marketforge_test` testing identity.
  Combined Registry, Builder, conformance and benchmarking database tests
  passed 16 (98 deselected), Registry concurrency 3 (7 deselected).
  Final benchmarking suite passed 33 including four guarded tests.
  Archive probes used rollback. Server stopped before measurement.
- Re-audit of the original 96 trials against `d376f1c4` reproduced 32
  summaries and 20 comparisons exactly. All 14 retained executables passed
  synthetic preflight in scratch storage. No new timed E08 campaign.
  Digest `df8965c4dab5099fdf4f7152b39a560bccc7e6a4617f9ef03855e76ee63c1f19`.
  Old samples remain readable. E08 repeat comparisons require per-trial
  proof. Reformatting a subset of a legacy campaign may defeat archival
  detection when only aggregate and original byte hashes survive.
- Disabled auth dependency graph excluded execution. Release classify
  lacked lifecycle references in symbols and disassembly, with positive
  controls in the tracking binary. No new worker, exchange request,
  external publication or production verification.

### G04 resource measurements

Same release protocol as 11.1 on CPU 10, three processes per binary,
512 warmups then 8192 measured operations per case. Occupancy 8 and
120 of 128, scans use pages of eight. Each warmed case retained zero
additional bytes. Owner size 1744 bytes (+112), initial requested heap
147224 unchanged. First-time contradictions can allocate bounded index
storage outside warmed repeats. The rejected-fact limit is attempts plus
fills plus one. Disputed fees use at most one key per configured fill.
No hot-path history traversal. Full recovery still visits all members.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1444118 (1429890–1456807) | 660 | 710–721 | 5150 | 20 / 2022 | 1427 |
| clock | 0 | 25649455 (25412346–25751046) | 20 | 20–20 | 4120 | 0 / 0 | 0 |
| classify | 0 | 1435264 (1425943–1444255) | 670 | 711–720 | 12911 | 20 / 2022 | 1427 |
| track | 0 | 318953 (315955–320115) | 2950 | 5190–5900 | 66363 | 25 / 149246 | 148651 |
| report | 8 | 6090054 (5991567–6102076) | 140 | 160–160 | 3280 | 0 / 0 | 0 |
| duplicate | 8 | 3419307 (3367399–3487449) | 260 | 280–290 | 109194 | 0 / 0 | 0 |
| scan | 8 | 268438 (265361–271315) | 3680 | 3780–4120 | 68473 | 3 / 143008 | 143008 |
| conflict | 8 | 2442453 (2421601–2447400) | 380 | 410–411 | 3630 | 0 / 0 | 0 |
| report | 120 | 6050963 (5914776–6054716) | 140 | 160–160 | 3261 | 0 / 0 | 0 |
| duplicate | 120 | 3509608 (3505476–3522117) | 260 | 280–290 | 3140 | 0 / 0 | 0 |
| scan | 120 | 19031 (18608–19165) | 52372 | 55362–56583 | 110164 | 3 / 143008 | 143008 |
| conflict | 120 | 2408393 (2396683–2409634) | 390 | 420–430 | 3051 | 0 / 0 | 0 |
| refuse | 4 | 26429899 (26417881–26580833) | 20 | 20–20 | 2510 | 0 / 0 | 0 |

Compared with 11.1 at 8 and 120 fills, median recovery throughput fell
5.1% and 3.7%. An intermediate version was down about 17% before removing
redundant staged lookups. Exact replay checks add work on conflicts,
down 31.0% and 31.4%. Median duplicate latency stayed at 260 ns.
Recovery p50 per page was 3680 ns and about 3491 ns amortized, including
the final join. These separate runs establish local costs only.

Local evidence retained under `~/.cache/marketforge/11.2-376fadf4/`.
Both local patches were applied and reversed in a temporary Git index.

- `.agents/tasks/11-order-lifecycle-and-composition-benchmarks/REVISION.diff` SHA-256 `7e82d9fc2870e33acc55aface2304fc2149bce8b7299adf4d3c647f5acc6dbb7`
- `.agents/tasks/11-order-lifecycle-and-composition-benchmarks/CHANGES.diff` SHA-256 `9624b62d955bcf792c34f87013dd3674bb0cea342427eb6492bb633dcb0f3101`

## Corrective revision 11.1

Baseline `0b8ee215b9a9dd6c736144b8d1ae9cbc4b25106f` on local main.
The original execution record below remains historical.

| Implementation | Scope |
| --- | --- |
| `e147a5896c364a37e62314a7b11404f60726e90e` | E08 invalidation, interleaving, failure veto and canonical deduplication |
| `2e4f18a62cfcb6709adf4ecf5e3764d6c68f9eb5` | G04 financial authority, revision floors, history and arithmetic. Settled source |

Before implementation, the supplied working-tree patch had SHA-256
`93d957c9669e170ca09d6ba65c5089588e157769d02e1f998d3b2ae60e9bee36`.
All seven Rust cases failed with `cargo test --locked -p marketforge-execution audit_`.
All four Python cases failed with pytest on `workshop/benchmarking/test_matched.py`
selecting `retained_trial_failure or unreversed or failed_attempt`.
A further guarded reproduction confirmed renamed and reserialized copies
could be published twice. [Review and disposition](REVIEW.md#corrective-revision-111).
No supplied assertion was weakened. Two mock lambdas received typed
no-op replacements for strict Pyright.

### Verification on corrected inputs

| Selection | Debug | Release |
| --- | ---: | ---: |
| Locked default workspace | 580 | 580 |
| Locked all features excluding historical Engine | 489 | 489 |
| Supplied G04 regressions separately | 7 | 7 |

All passed. The all-feature runs each ignored the existing generated trade
driver that requires an external artifact. No new Builder differential
or full E08 performance campaign was run. Existing Engine unused-item
warnings remain. Rustfmt, scoped all-feature Clippy with warnings denied,
execution Rustdoc, Ruff lint and format, strict Pyright and whitespace
checks passed.

- Guarded PostgreSQL 18 used the verified testing identity of
  `marketforge_test` over a private Unix socket without TCP listeners.
  The combined Registry, Builder, conformance and benchmarking database
  selection passed 14 cases with 96 deselected. Registry concurrency passed
  3 with 7 deselected. The final benchmarking selection passed 30 cases,
  including three database tests and all four supplied Python regressions.
  Counts overlap. The added late-failure publication check ran in the final
  selection. Archive probes rolled back and the server was stopped.
- All 14 retained E08 release executables passed fresh synthetic preflight
  controls in a separate directory. Auditing the original 96 trials against
  their original source identity reproduced all 32 cell summaries and 20
  contrasts exactly. Re-publication was rejected. Canonical observation
  SHA-256 `df8965c4dab5099fdf4f7152b39a560bccc7e6a4617f9ef03855e76ee63c1f19`.
  New records retain this type of digest alongside the original byte hashes.
  No historical record was rewritten.

### G04 resource cost

Repeated the original isolated CPU 10 release protocol three times.
The tracker now occupies 1632 inline and 147224 requested backing bytes
at 8 and 120 fills, increases of 16 and 4096 bytes respectively. Each
scan allocated three times for 143008 bytes, up 4096 bytes. No net heap
growth. Reports, duplicate fills, conflicts and refusal still allocated
nothing. Report throughput medians were 6.26M and 6.21M/s. Duplicates
were 3.48M and 3.47M/s. Scan medians were 282883 and 19766/s, down
6.0% and 7.1% against the original runs. Median scan latency rose from
3270 to 3500 ns and from 46601 to 50382 ns. These are separate runs on
the same host, with no causal performance claim. The additional fixed
storage preserves exclusions without a growing snapshot log.

### Limits and attachments

G04 still depends on a trusted adapter, ordered evidence and retention
for the lifetime of the owner. E08 can reject historical duplicates by
UUID, manifest or unchanged trial hashes. Fully reserialized historical
data without a previously stored canonical digest cannot be identified
by old byte hashes alone. No exchange requests, G05/G06, workers or remote
publication. Logs and original patch retained outside Git under
`~/.cache/marketforge/11.1-2e4f18a6/`.

The local attachments cover implementation and related documentation
through the settled source. Both applied forward and in reverse with
tree checks on the implementation paths.

- `REVISION.diff` from 0b8ee215, SHA-256 `7ab5f6c93cfc75834ef723bd0c61932b75da5f709226b732b3527bbc5c4320f2`.
- `CHANGES.diff` from 37f8da1c, SHA-256 `ec9409ce0c004c292c2629ae8ad8b3e50948c201bcf901a230949ab39c08975d`.

## Identity and scope

Approved and original baseline `37f8da1c2cc85f1ca53501c0ae9baee580aabb9c`.
Implemented directly on local main. Three commits comprise the tested tree.

| Commit | Scope |
| --- | --- |
| `771d44c2c707297fc4b851a553e4485bf602cba7` | [G04](01-order-lifecycle.md) lifecycle owner and deterministic traces |
| `aec46161dcdc52cc815d48afb791c009a7e5b55e` | G03 local adapters, integration tests, owner measurements and documentation |
| `d376f1c4bf3f3559bf93cf124bd320534150c9c7` | [E08](02-composition-benchmarks.md) paired workloads and guarded evidence. Settled implementation and measurement revision |

The two tracks ran concurrently with separate file ownership and scratch
targets. One coordinator owned manifests, exports, shared verification
and commits. The explicit local-main instruction overrides the skill's
usual isolated branches. No branch, worktree, push, production operation,
native acquisition or deployment. No SDK, external pin or public Live
implementation change. E04, G05, G06 and worker implementation remain
deferred. [Independent review and disposition](REVIEW.md).

## G04 outcome

The [transition and recovery contract](../../../workshop/components/execution/README.md#local-order-lifecycle)
describes the selected single-order owner, trusted source agreement and
resource bounds. A retained submission capability and item slot identify
work before dispatch. Interrupted transmission can leave the request
unbound. The owner never predicts a serial. Physical owner, generation
and namespace fence callbacks. A separate venue ID survives replacement
and compatible client-ID enrichment. Attempts preserve request, original
decision, native clocks and later action proof independently.

The local adapter exercised Bybit Demo/Testnet and OKX Demo REST and
supported Trade/private WS paths. Bybit Demo WS ordering remains
unsupported. Test-only loopback covers reordered mixed replies, 51412,
timeouts, cancellation before and after peer visibility, lost replies,
receive cancellation, exact four-second expiry, stale ACKs, pending send
completion, generation replacement and explicit reconciliation. No
automatic submission. G02 typed traces cover instrument and unit boundaries
including quote-sized spot, linear, inverse and option cases. The category
matrix uses offline inputs. No claim that every route or product was
submitted through a socket.

Identified executions and per-asset signed fees remain independent of
report cumulative quantities. Compatible enrichment counts only missing
fee evidence. Checked decimal operations, deterministic join order,
retained conflict floors, scoped scan tokens and page completion protect
against duplicate and reordered evidence. Hot updates index by attempt
or key. Only the staged history join traverses the retained ledger.
Resource exhaustion preserves prior facts and exposes a gap or refusal.
The caller bounds concurrent trackers and owns one scope per lineage.
There is no automatic eviction, cross-process deduplication, durable
recovery, exchange authority or query transport.

### G04 release measurements

[Predeclared workload](../../../workshop/components/execution/README.md#measuring-the-owner).
Linux x86_64 CPU 10, three isolated runs of 8192 after 512 warmups.
Each row reports median run p50, observed run p99 range and largest
individual latency. Used counts refer to fills, except the saturated
four attempts for refusal. The standalone executable contains only the
classification control. The second control runs in the tracking binary.
Clock overhead stays in the measurements.

| Case | Used | ops/s median (range) | p50 ns | p99 ns range | max ns | allocations / bytes per op | peak extra bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| standalone | 0 | 1455668 (705334–1479869) | 650 | 710–750 | 3014582 | 20 / 2022 | 1427 |
| clock | 0 | 25634206 (25296989–25991250) | 20 | 20–20 | 190 | 0 / 0 | 0 |
| classify | 0 | 1449488 (1448981–1461790) | 660 | 720–890 | 9701 | 20 / 2022 | 1427 |
| track | 0 | 312476 (308862–315158) | 2970 | 6201–6360 | 107644 | 25 / 145150 | 144555 |
| report | 8 | 6043549 (6010117–6265138) | 140 | 160–160 | 2720 | 0 / 0 | 0 |
| duplicate | 8 | 3472031 (3466815–3599389) | 250 | 270–310 | 97544 | 0 / 0 | 0 |
| scan | 8 | 300844 (298887–301074) | 3270 | 3860–4260 | 64062 | 3 / 138912 | 138912 |
| conflict | 8 | 3538181 (3440693–3660688) | 251 | 270–370 | 9401 | 0 / 0 | 0 |
| report | 120 | 5932509 (5902413–6138518) | 140 | 160–170 | 2880 | 0 / 0 | 0 |
| duplicate | 120 | 3604695 (3566278–3634634) | 250 | 270–320 | 11110 | 0 / 0 | 0 |
| scan | 120 | 21269 (21011–21376) | 46601 | 55282–57282 | 355264 | 3 / 138912 | 138912 |
| conflict | 120 | 3549618 (3446873–3606869) | 250 | 290–350 | 9781 | 0 / 0 | 0 |
| refuse | 4 | 26418733 (26294926–26662067) | 20 | 20–20 | 2680 | 0 / 0 | 0 |

Every measured interval ended at zero net requested heap growth.
Owner size 1616 bytes plus 143128 heap bytes at both occupancies. Full
owner construction and teardown added five allocations and 143128 bytes
over classification, reducing median throughput by 78.4% in the same
binary. Use the steady-state rows for retained owners. One standalone
outlier reached 3.015 ms. No latency SLA or advantage inferred.
Recovery included staging, eight-row pages and the final join. Median
whole-scan latency was 3270 ns for one page and 46601 ns for 15 pages
(3107 ns/page amortized). Allocator bookkeeping and resident memory are
outside these byte counts. Allocation traffic is identical in both
classification controls. Release symbols and disassembly show no tracker
in the standalone control. The tracker adds no runtime, task or lock.

## Combined verification

Locked offline Rust 1.94.1 and Cargo 1.94.1. All positive selections below
exited zero. Repeated selections overlap. Counts are per profile.

| Selection | Debug | Release |
| --- | ---: | ---: |
| Full workspace default features | 571 | 571 |
| Workspace all features excluding historical Engine package | 480 | 480 |
| Execution alone within SDK + execution | 33 | 33 |
| SDK compile harnesses (three positive, four negative probes) | 3 | 3 |
| Auth base / HTTP / WS / both | 3 / 16 / 37 / 49 | 3 / 16 / 37 / 49 |
| Same with orders | 10 / 32 / 61 / 78 | 10 / 32 / 61 / 78 |
| Trade native / normalize | 12 / 22 | 12 / 22 |
| Live trades / WS depth / recovery depth / combined with observability and ordering | 35 / 13 / 36 / 67 | 35 / 13 / 36 / 67 |
| Trade integration + topology example | 22 + 1 | 22 + 1 |

The historical Engine dependency emitted the existing unused-item warning.
The release private WS trace probe failed as intended with E0080.
The generated trade driver is ignored in ordinary Rust selections. Builder
explicitly ran it for all eight encoding, binding and representation cases.
The 10.2/10.3 receipt, expiry, blocked flush, cancellation, Close and TLS
cases passed. Real fixture replay used only existing pinned data, 770
trades and 1434 depth frames with 191152 levels across 182 variants.
Eight Bitget and twelve Gate RPI cases lack authentic data.

Registry, Builder and conformance pytest passed 69 portable and 12 guarded
cases in separate selections, with 12 and 69 deselected respectively.
Registry races passed 3 with 7 deselected. Benchmarking passed 24 including
guarded rollback, duplicate publication, failed evidence and retry. Startup
passed one with a pytest-asyncio fixture-scope warning. PostgreSQL 18 used
the private Unix socket, empty listen addresses and verified
`marketforge_test` testing marker. Rustfmt, scoped Clippy with warnings
denied, individual Live feature lints, Rustdoc with warnings denied,
Ruff check and formatting, strict Pyright, Zensical strict build, local
links across 158 pages and Git whitespace checks passed.

Fresh empty artifact stores with reused compiler intermediates built and
reopened 23 release selections, including Bybit direct. The regular store
revalidated 22 cached selections. Aggregate plan/build/binary/assessment
digest `7ab3dea5977b74fab9ca71b05794a6488e4b810db9ef2006c2764bd5e0dcd043`.
The fresh run log includes explicit trade case receipts. Historical
evidence remains intact. Normal/build graphs keep execution out of Live,
auth out of execution, and HTTP and recovery out of WS-only depth.
The lock hash remains `8ff12e69f3896605abc38736761761d5837dfa5b0714bab837fe2ca091cc8a11`
with 448 unchanged external pins.

Optimized `nm -C` and `objdump -Cd` checks showed no book or reconstruction
calls in Bybit observation, no recovery or queue calls in WS-only paths,
no prefix calls without prefix selection and no heartbeat call on Binance
(one residual symbol). Jemalloc interval profiles showed the extra 256-byte
change staging allocation only with changes and two prefix publish
allocations totalling 192 bytes in the selected control. The ordinary
generated programs have no benchmark dependency. No claim of zero
allocation for the network stack.

## E07 and transport controls

The original E07 example ran unchanged on CPUs 10 and 11. All 18 cells
committed 32768 frames without refusal or unfinished work. At 10k and
50k the minimum achieved rates were 10004 and 50015 frames/s, and worst
scheduled p99 was 170320 and 121747 ns. Both operating points passed the
95% and 5 ms gates. At 500k, JSON completion p99 ranged 5.32–15.51 ms
and throughput fell to 463152 frames/s. SBE p99 ranged 0.084–2.664 ms.
On the slowest JSON run source lateness p99 reached 12.60 ms while consumer p99 was 30 ns. Absolute scheduling exposes both source stalls and backlog. Stress
does not authorize a worker.

The independent 10.3 WSS control used five alternating pairs of 65536
frames. One frame per record achieved median 458856 frames/s with p50/p99
33503/38591 ns. Sixteen achieved 2312207 frames/s with 5711/7723 ns.
Calls were 65536 and 4096 with 6422528 bytes each. Relative to the
[10.3 medians](../10-market-state-topologies-and-orders/RESULT.md#revision-103),
throughput moved −0.74% and −0.27%, p99 +1376 and +20 ns. Transport code
is unchanged. These unpaired runs cannot attribute a regression to the
composition changes or estimate encrypted pipeline latency.

## E08 paired results

[Frozen comparison protocol](../../../workshop/benchmarking/composition/README.md).
The two arms use separate identically placed release child processes.
A loopback source on CPU 10 times absolute 16-frame bursts. Consumer CPU 11
uses Linux CLOCK_MONOTONIC at receipt, entry and commit. Output is drained
afterward. Both use identical exact work, with the same oracle and
termination. Bench projections retain the selected generated bindings
and storage. The standalone handwritten path sets those explicitly.
The harness checks every output before reducing to a digest. Delayed
consumer, malformed input, Close, pre-ACK cancellation and OKX backward
sequence were separate preflights. Bybit measures two-level replacement
images. OKX exercises linked updates. REST bridge recovery was checked
in the separate differential suite.

Three independent replicates per arm and rate, reversing comparison order
in replicate two. The 96 measured runs span 32 cells. Completion p99 in
µs appears in run order, paired changes in percent relative to handwritten.
Throughput ranges are frames/s. A directional signal requires all three
paired p99 changes beyond 10% in the same direction. Ranges include all
outliers. Frames within bursts are correlated and supply no extra trials.

| Case | Offered/s | Hand fps | Generated fps | Hand p99 | Generated p99 | Δ p99 % | Signal |
| --- | ---: | ---: | ---: | --- | --- | --- | --- |
| bitget-json | 10000 | 10005 | 10005 | 692.9/1564.6/940.0 | 885.3/1082.9/762.9 | +27.8/-30.8/-18.8 | inconclusive |
| bitget-json | 50000 | 50017–50022 | 50022 | 771.9/780.9/1986.7 | 528.6/806.2/524.8 | -31.5/+3.2/-73.6 | inconclusive |
| bitget-json | 500000 | 500048–500054 | 499996–500058 | 2806.3/831.0/93.6 | 26.0/31.9/28.6 | -99.1/-96.2/-69.4 | lower |
| bitget-sbe | 10000 | 10005 | 10005 | 578.1/811.5/1463.6 | 1098.1/937.9/1071.1 | +89.9/+15.6/-26.8 | inconclusive |
| bitget-sbe | 50000 | 50023 | 49817–50023 | 200.0/426.5/762.3 | 1121.8/733.9/1153.5 | +460.9/+72.1/+51.3 | higher |
| bitget-sbe | 500000 | 500118–500137 | 500123–500138 | 15.5/16.5/605.9 | 15.3/1349.2/3217.6 | -1.1/+8062.9/+431.1 | inconclusive |
| bybit-observe | 1000 | 1004 | 1004 | 895.4/552.3/767.2 | 931.9/969.6/2207.9 | +4.1/+75.6/+187.8 | inconclusive |
| bybit-observe | 10000 | 10038 | 10038 | 966.4/340.2/1240.4 | 362.7/1769.6/1140.3 | -62.5/+420.2/-8.1 | inconclusive |
| bybit-book | 1000 | 1004 | 1004 | 425.8/1340.3/1385.6 | 3248.2/626.6/1444.8 | +662.9/-53.3/+4.3 | inconclusive |
| bybit-book | 10000 | 10038 | 10038 | 642.7/789.5/2008.0 | 1286.1/610.9/919.5 | +100.1/-22.6/-54.2 | inconclusive |
| bybit-direct | 1000 | 1004 | 1004 | 1100.3/611.8/304.7 | 1233.1/2076.4/1230.0 | +12.1/+239.4/+303.7 | higher |
| bybit-direct | 10000 | 10037–10038 | 10038 | 2041.9/996.0/1236.6 | 120.8/1863.5/1293.1 | -94.1/+87.1/+4.6 | inconclusive |
| bybit-prefix | 1000 | 1004 | 1004 | 1959.3/1424.9/1109.7 | 1289.1/2350.8/2244.6 | -34.2/+65.0/+102.3 | inconclusive |
| bybit-prefix | 10000 | 10038 | 10037–10038 | 65.1/2249.1/1322.5 | 649.6/1584.3/208.2 | +898.3/-29.6/-84.3 | inconclusive |
| okx-reset | 1000 | 1004 | 1004 | 1616.4/672.4/1222.4 | 843.6/810.1/1199.7 | -47.8/+20.5/-1.9 | inconclusive |
| okx-reset | 10000 | 10028–10039 | 10032–10038 | 2160.3/2467.7/869.0 | 1026.7/1549.1/1115.3 | -52.5/-37.2/+28.3 | inconclusive |

Direct → prefix on the same Bybit traces, paired p99 changes in percent.

- hand 1000 +78.1/+132.9/+264.2 higher
- hand 10000 -96.8/+125.8/+6.9 inconclusive
- generated 1000 +4.5/+13.2/+82.5 inconclusive
- generated 10000 +437.9/-15.0/-83.9 inconclusive

All 1425408 measured frames were admitted and committed. No refused or
unfinished work or failed trials. Both matched trade arms passed the
operating criteria. The maximum scheduled latency was 5.256 ms on
generated Bybit book at 1k. The 5 ms criterion applies to trade p99.

### Interpretation

- Generated SBE at 50k had higher scheduled p99 in all pairs. Generated
  source lateness p99 was 503/5/509 µs against roughly 0.1 µs handwritten.
  Receipt after source p99 was 720/600/591 µs against 62/393/750 µs.
  Processing after receipt was below 0.6 µs at p99 in both arms. Tail
  differences cannot be attributed to decoder overhead alone.
- Generated JSON at 500k had lower p99. Its source-to-receipt p99 was
  25–30 µs against 93–2805 µs, while processing p99 was 1.05–1.50 µs
  across both. This is a stress-only observation. The E07 control has
  a different peer and process layout, so do not rank the two harnesses.
- Bybit direct at 1k had higher generated p99. Generated source lateness
  p99 reached 1051 µs compared with 550 µs handwritten. Handwritten prefix
  had higher scheduled p99 than direct at 1k, with source lateness up to
  1352 µs and consumer p99 of 430–580 ns versus 380–500 ns. The effect
  did not persist at 10k. No general winner, worker or selection change.
- Quantiles for separate stages need not add. The local sample includes
  scheduler and TCP variation. The stored 95% Student intervals for
  throughput assume approximately normal independent run means with only
  two degrees of freedom. Treat them as exploratory. Paired p99 decisions
  use the observed contrasts, without a frame-level confidence claim.

### Cost and attribution

Preparation and release compilation took 2.67–22.32 s per projection
including shared dependency reuse. Incremental rebuild and hash checks
took 47–79 ms. Across all trials median child launch to accept was 1292 µs,
upgrade 46 µs, subscription request 44 µs. Warmup took 2.03–240.27 ms.
A clock read cost a median 16 ns and three reads with trace append 58 ns
(range 56–102 ns). Raw times include instrumentation. The probe does not
isolate allocator accounting cost. Transfer and verification of output
occur after financial commit.

| Case across rates and arms | Allocation calls | Peak requested bytes | Retained bytes |
| --- | ---: | ---: | ---: |
| Bitget JSON | 65537–65538 | 1786645–1917801 | 1644604–1644688 |
| Bitget SBE | 32769–32770 | 1786393–1917465 | 1644604–1644687 |
| Bybit observation | 32768 | 466029–466115 | 274363–274449 |
| Bybit book | 36864 | 466640–466723 | 274363–274446 |
| Bybit direct | 36864 | 466640–466725 | 274363–274448 |
| Bybit prefix | 36864 | 467024–467109 | 274747–274832 |
| OKX linked | 24576 | 506172–506254 | 274363–274445 |

The single-threaded meter counts allocations after warmup up to shutdown.
Backing includes trace capacity. Retention is sampled before printing.
Depth and trade sample counts differ. These figures exclude peer costs
and allocator metadata. Each process budgets a fixed number of frames.
The short cancellation control proves teardown only.

## Evidence and attachments

Raw timing samples, projected sources, recipes, executable hashes and
correctness controls remain outside Git at
`~/.cache/marketforge/eed02631-8be6-4115-ab23-5dad92ab3ebd/`.
The audit verified current bindings and workloads, checked each binary
and its correctness receipt, then archived 32 throughput measurements
in one guarded local test transaction. The database was stopped afterward.
`acceptance/archive` maps each cell to its sample UUID and contains all
stage distributions, maxima, allocation counts and paired differences.
Retain the directory with its manifest. For repeat audit use the exact
clean tested revision. No Builder promotion or exchange evidence follows.

| Local evidence | SHA-256 |
| --- | --- |
| manifest.json | `ce2cf18e09d0dda693bc43850c60b27f591d6da5667f323e722ae527239a474a` |
| builds.json | `a301ee44306740d40d1644ef59aba690e8d4f1e3ac756be7cbd85fac541a273b` |
| control-checksums (77 logs, controls and binaries) | `24bd1a9e5592da7cc756e8283b6e66103eaf9572a9470c39f6c2ea79aa91bce4` |
| CHANGES.diff (187874 bytes) | `baa8c6e951bec43561b46a774e083790784125a31ca51d44c05e0a580608e59c` |

The cumulative diff covers the approved baseline through the tested
implementation, 30 files. Applied forward and in reverse in a temporary
index with exact tree equality. Kept local via a task-specific Git exclude.
Initial assignment, no incremental revision attachment. Reports follow
in a separate local commit. No remote publication.
