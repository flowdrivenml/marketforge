# Workshop measurements

## Reuse and backend selection

Inspected on 2026-12-14 with Rust 1.94.1 on x86_64 Linux. The existing
[Lab normalization tools](../../engine/src/lab/normalize/benchmark/)
measure child processes, check resource availability and retain job,
trial and comparison provenance. The merge CLI measures a merge job and
the convert CLI times materialization and publication subprocesses.
Keep those boundaries and their reports intact. Their process metrics,
dataset identity rules and per-trial statistics are specific to historical
jobs. Linking the Engine to time a field or socket would bring in unrelated
dependencies. Keep its benchmark commands and consumers independent.

Batch 02 already supplies generic WebSocket burst and HTTP fresh/reused
workloads, full catalog initialization, and decoder initialization, text,
scaled and failure strata. Reuse those peers and independent cents fixtures.
Use statistical timing for a shared valid text batch and a bounded histogram
for individual burst latencies. Keep these questions separate.

| Candidate and primary source | Compatibility and decision |
|---|---|
| [Metabench](https://docs.rs/metabench/) | Investigated first for combined reports. Version 0.3.2 requires Rust 1.95 and there is no need to run multiple profilers for this workload. |
| [Criterion](https://docs.rs/criterion/0.8.2/criterion/struct.Criterion.html) | Selected 0.8.2, Rust 1.86 minimum. Repeated wall-clock samples with bootstrap intervals and external JSON. Disable parallel analysis and plotting. |
| [Divan](https://docs.rs/divan/) | 0.1.21 supports this toolchain. Timing overlaps Criterion. Its allocator wrapper would add instrumentation to a workload without an allocation question. |
| [Gungraun](https://docs.rs/gungraun/) | 0.20.1 supports this compiler. Valgrind and the runner are absent. Simulated cache and instruction profiles would require separate runs and cannot substitute for wall-clock timing. |
| [HdrHistogram](https://docs.rs/hdrhistogram/7.6.0/hdrhistogram/struct.Histogram.html) | Selected 7.6.0, Rust 1.88 minimum. Fixed storage and precision for event latencies. Disable synchronization and serialization. |
| [Linux perf](https://www.kernel.org/doc/html/latest/admin-guide/perf-security.html) | A bounded cycles check was denied with perf_event_paranoid set to 4. No permission changes. Hardware count and profiling evidence is unavailable. |

Version checks used Cargo package metadata. Only the selected libraries
are build dependencies. Reassess compatibility on a different toolchain.

## Reproduction

Run from the repository root with locked dependencies. Use a fresh results
directory for each fields run. A pre-existing cents group fails closed to
avoid automatic comparisons to an unverified baseline.

```sh
cargo test --locked -p marketforge-measurement -p marketforge-benchmarking -p marketforge-numerical -p marketforge-websocket
results=$(mktemp -d)
CRITERION_HOME="$results" cargo bench --locked -p marketforge-benchmarking --bench fields
cargo bench --locked -p marketforge-websocket --bench loopback
cargo test --locked -p marketforge-engine --features historical --test historical_normalize_benchmark
```

[Fields](benches/fields.rs) preflights every representation against the
[common exact fixture](../components/numerical/fixtures/common.rs).
The signed Decimal, scale-two fixed and 0.05 tick decoders each process
the same ten ASCII tokens per iteration in fixture order. The timed loop
includes iteration, input and output optimization barriers, decoding and
error handling. An error aborts the run. Construction, preflight, warm-up
(100 ms), analysis and reporting are separate. The 250 ms measurement
target collects 20 samples per representation. Backend controls apply to
the unmodified command above.

Read `cents/fixed/new/` under the results directory for the fixed case.
Check `benchmark.json` for identity and element count, `sample.json` for
iteration counts and durations, and `estimates.json` for the mean and
its 95% confidence interval in nanoseconds **per batch**. Derive fields
per second using the element count. A fit reported by the CLI can differ
from the mean. Retain raw files externally with reproducible references.
Record build, host, workload, fixture and correctness provenance before
comparing runs. No ranking follows from these smoke workloads.

The [WebSocket workload](../components/connectivity/websocket/README.md)
uses a development-only dependency on [Shared measurement](../../engine/src/shared/measurement/).
A separate Rust crate can consume this package by path without the Engine
or any Workshop dependencies. The histogram rejects durations above the
selected limit, including values within the same HDR bucket. An empty
histogram has no summary. Recording, synchronization and reporting are
absent from ordinary transport builds. Percentiles summarize each of three
closed-loop repetitions. Use their spread to assess variation. No
open-loop queueing or exchange latency is measured.

## Scoped development evidence

On a clean checkout, run `python -m workshop.benchmarking.verify_cents`
from the repository root using the Forge environment. It checks the
declared fixed-point configuration against independent expectations
and runs a fresh Criterion workload. Each run retains raw Criterion
outputs under `~/.local/share/marketforge/benchmarks/<UUID>/`. Use
`--artifacts DIR` to choose another root outside the checkout.
Keep the run directory with its `manifest.json`. This file records the
case, both builds, the fixed-point measurement and SHA-256 digests of
the relative `cents/*/new/*.json` files. After copying the run, use
`measurement.artifacts.verify(root)` to check the files against the
persisted digests. The database holds references, not the files.

With Forge test credentials and core migrations 25 and 26 installed on
the guarded testing database, append `--persist-test` to store the check
and the linked fixed-point measurement. Database work stays outside the
timed interval. The verification and measurement use separate transactions.
A failed measurement leaves the independent case history intact. No other
representation inherits this evidence. The comparison helper accepts
only repeated runs with the same scope, workload, builds and measurement
settings. Both the sample IDs and artifact run UUIDs must differ.
Multiple samples attached to the same run do not establish repetition.

Each measurement binds the exact canonical verification scope by SHA-256.
The release test and bench target have separate executable and numerical
library digests. Their dependency graphs can produce different archives.
Linkage requires matching common build settings and Cargo-reported
numerical features and profile. Build profile comparisons preserve JSON
scalar types, so a Boolean cannot match an integer. The benchmark has its own settings digest
including bench overrides. This checks compatibility without claiming
binary identity. Older records without these fields remain readable but
cannot qualify for new comparisons.

## Book workloads

Run from a clean checkout with the Forge environment. The first command
checks the workloads without timing. The second runs a release verification
binary, then a separate benchmark binary. It needs no database.

```sh
cargo test --locked -p marketforge-benchmarking --test book_traces
python -m workshop.benchmarking.verify_books
```

The [shared workload](books/mod.rs) applies synthetic D01 messages to BTree,
dense linear and bitmap traversal, and sorted vectors with linear and
binary lookup. Prices are integer ticks. The two sides hold 8 adjacent
or 64 spaced levels each in spans of 16 or 384 ticks. Financial coverage
is full. Dynamic tree capacity, dense address span and vector limits on
occupied levels are distinct contract settings.

Each iteration runs two phases that restore the initial state through
measured work. Snapshot replacement includes cases with emitted differences.
Absolute and signed relative updates change one or four levels. Lookup
consumes best and exact values. Traversal consumes ordered, top-three
and inclusive range views. Mixed cycles insert before deleting at full
vector capacity and run all five queries on both sides after each batch.
Inputs and independent expected levels are generated by position before
timing. Every mutation includes validation, atomic commit and consumption
of the result. A rejection aborts the run. Check expected levels and
reads outside the timed loop. The i64 cases also run the [D06 preflight](../conformance/src/books.rs)
with the same policy and capacity in a separate instance. The narrower
i32 quantity probes have workload checks only and cannot qualify as verified
repeats under the i64 suite.

The [timing driver](benches/books.rs) warms Criterion for 25 ms and targets
75 ms over ten samples per case. Use the mean and 95% confidence interval
in ns per cycle. Throughput counts completed batch applications and query
calls per second, including full consumption of traversal results. Three
additional closed-loop repetitions each time 512 cycles individually with
a monotonic clock. Separate histograms cover 512 fresh constructions plus
first snapshot per repetition, excluding teardown. The p50 and p99 include clock overhead, exclude histogram
recording, and use Shared's three-significant-digit HDR buckets with a
strict one-second ceiling. No queueing latency is modeled.

The [allocation probe](tests/book_traces.rs) instruments only the calling
thread in the verification binary. Constructor plus initial snapshot,
one warm validation cycle and one ordinary cycle have separate allocation
counts, requested/released bytes and peak extra live bytes. A successful
reallocation releases the old request and charges the new request.
Retained heap bytes include scratch capacity and are checked against
teardown. Inline size is separate. These counts exclude allocator overhead,
stack temporaries and process RSS. The timing binary has no counting allocator.

The [runner](verify_books.py) writes a UUID directory under the same external
root as the field experiments. Keep its manifest, Criterion JSON and
verification sidecars together. Each result binds scope, toolchain,
source and lock hashes, both builds, work per cycle, memory and latency
to the recorded revision. Recheck each measurement's artifact digests
after transfer. Only equivalent verified repeats pass `validate_repeat`.
This bounded sample provides no ranking or Registry promotion.

## Comparing book policies

The [D11 runner](evaluate_books.py) uses the D07 drivers and the same timing
boundaries. On the original Linux host, audit the [Batch 05 evidence](../../.agents/tasks/05-decoding-and-order-books/RESULT.md#local-measurement-evidence)
separately. The pinned manifest identifies both original executables and
the component archives. The audit checks the historical source, lockfile,
declaration mapping, host, compiler, all 75 configurations and all 375
referenced JSON files. It recomputes means from raw durations divided by
iteration counts, checks throughput and allocation accounting, and matches
intervals and HDR summaries to their files. Individual HDR timings and
Criterion bootstrap resamples are unavailable. The historical data never
enters a new comparison. All ten i32 probes lack matching D06 verification.

Use a clean checkout and the Forge environment. Choose an available CPU
and keep the same affinity and build environment for replay. Complete
compilation and stop other build, test and acquisition workloads before
the three serial trials. Select an external report path.

```sh
python -m workshop.benchmarking.evaluate_books --audit
MARKETFORGE_D11=1 cargo test --locked --release -p marketforge-benchmarking --test book_traces
cargo bench --locked -p marketforge-benchmarking --bench books --no-run
cpu=$(python -c 'import os; print(min(os.sched_getaffinity(0)))')
report=$(mktemp "$HOME/d11-XXXXXXXX.md")
taskset -c "$cpu" python -m workshop.benchmarking.evaluate_books --run > "$report"
sha256sum "$report"
```

Record the report hash separately. Each report lists three UUID:SHA256
pins for manifests under the default external root or `--artifacts DIR`.
On the tested revision, replace `--run` with `--replay PIN1 PIN2 PIN3` and
write to a fresh path. Replay checks Cargo output identities with
`--no-run`, rejects duplicate raw samples and requires the complete
inventory. It repeats no timings. File digests depend on trusted pins.

There are 61 profiles × five policies. All use exact i64 ticks, base
amounts at scale zero, unit ticks, no level metadata and D06's test
instrument. Every concrete configuration passes D06 preflight and atomic
rejection checks including overflow and context mismatches. Change-enabled
profiles verify effective snapshot and absolute edits. Each driver also
checks all levels and reads against independent expected states.

Within each profile the admissible domain is full financial coverage,
positive in-grid prices, and a final depth at most d per side. All prices
lie in a span of 2 × d × stride ticks starting at max(1, 101 − d × stride).
The tree is dynamic, dense arrays provide the entire span **per side**,
and vectors hold d occupied levels each. Mixed edits temporarily name
d + 1 prices on one side while the validated final depth remains d.
No comparison implies interchangeability outside this domain. Each pair
retains separate verification digests and physical capacities. Only the
implementation, traversal or lookup policy and that capacity may differ.
The original repeat check still requires identical policies.

The depth sweep samples 8 through 128 levels per side at stride 3, with
interior points at 16, 24, 32, 48, 64 and 96. Other slices vary stride at
depth 64, hold span at 384 ticks or vary absolute batch width from one
edit to all 64 bid levels. Compare pure reads, writes and mixed cycles
separately. Differences between classes also reflect operation type.
The report brackets reversals between separated observations. Overlap
and unsampled intermediate points limit resolution. These synthetic
trials support neither automated policy selection nor Registry promotion.

## Book analytics

The [analytics workload](analytics/mod.rs) uses D07 mixed phases over
BTreeBook with i64 units, full coverage and changes disabled. It compares
[direct and occupied-prefix valuation](../components/book-analytics/README.md)
on the same validated two-sided spot book. Both policies consume exact
base quantities and quote values. Independent expected totals use the
fixture rows before timing. D06 preflight checks the storage separately.

Each case name includes depth per side `d` and price stride `s`. The
pairs (8, 3), (64, 3) and (64, 12) cover spans of 48, 384 and 1,536 ticks.
The occupied fraction of the full two-sided span is 1/3 or 1/12.
Width `w` selects two or all occupied bids through inclusive price bounds.

| Boundary | One completed cycle |
|---|---|
| build | Construct book, commit first snapshot, bind units and prepare selected view. Excludes teardown. |
| rebuild | Replace the snapshot and prepare the view with reusable allocations. |
| query | Consume one range answer on the prepared view. |
| mixed1, mixed16 | Commit two batches restoring the initial state. Each inserts and removes a best bid, prepares the view and consumes one or sixteen range answers. |

Run verification separately from timing. Use a fresh directory for each
run and an isolated measurement window without competing compilation.

```sh
dir=$(mktemp -d)
cargo test --locked --release -p marketforge-benchmarking --test analytics -- --nocapture > "$dir/memory.log"
cargo bench --locked -p marketforge-benchmarking --bench analytics --no-run
CRITERION_HOME="$dir/raw" cargo bench --locked -p marketforge-benchmarking --bench analytics > "$dir/timing.log" 2>&1
```

The [allocation probe](tests/analytics.rs) uses the D07 meter. Build
reports retained heap bytes and inline state size. Other rows report
net added bytes after warm-up. Requested bytes include temporary traffic.
The [timing executable](benches/analytics.rs) uses the ordinary allocator.
Criterion warms each case for 50 ms and targets 150 ms over 20 samples
with 95% confidence intervals. Throughput counts complete cycles per
second. Three closed-loop repetitions of 1,024 samples use Shared HDR
in nanoseconds with clock overhead and no queueing. Keep Criterion JSON,
both logs, source revision, build identities and host settings together.
These measurements do not establish native support or a Registry promotion.

## Direct trade workload

The [trade topology example](../../engine/src/live/examples/trade_topology.rs)
runs the C04 Bitget JSON and SBE peers with a local turnover consumer.
The [E07 decision contract](../../.agents/tasks/10-market-state-topologies-and-orders/E07.md)
defines the offered load and interpretation. The test binary uses the
book workload's thread-local allocator meter around the client runtime.
The timing binary uses the ordinary allocator.

Build and test first. Then stop competing jobs and select two available
physical cores on Linux. Keep each independent process's six JSON lines,
UUID, executable digest and build settings together.

```sh
cargo test --locked --release -p marketforge-live --features live-trades --example trade_topology --test live_trades -- --nocapture
cargo build --locked --release -p marketforge-live --features live-trades --example trade_topology
dir=$(mktemp -d)
sha256sum target/release/examples/trade_topology
for i in 1 2 3; do
    taskset -c 10,11 target/release/examples/trade_topology > "$dir/$(cat /proc/sys/kernel/random/uuid).jsonl" || exit 1
done
sha256sum "$dir"/*.jsonl
```

Check all attempts against commits. Timing arrays contain nearest-rank
p50, p99, p99.9 and maximum nanoseconds. Compare like encodings and
rates only. The results are development evidence with no Registry
promotion.

## Matched public compositions

Follow the [E08 comparison protocol](composition/README.md) to build
independent handwritten and generated loopback consumers. Keep synthetic
plaintext comparisons separate from transport-only WSS controls. Use the
[matched audit](matched.py) for paired workloads. The existing
`comparable()` check remains specific to identical repeats. Archive only
verified results from a clean measured checkout with the testing database
guard and an immutable UUID directory. Append `--publish` to the audit
command for that local transaction. Duplicate campaigns are rejected.
