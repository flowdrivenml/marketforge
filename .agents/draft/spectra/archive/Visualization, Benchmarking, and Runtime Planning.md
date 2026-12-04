
## Purpose

This document defines how `mlfindgen` measures performance, plans resource usage, visualizes processing, and detects performance regressions.

Benchmarking should answer:

- Which calculation is slow?
- Which input stream is the bottleneck?
- How many workers improve performance?
- How much memory will the run require?
- How well do parameter sweeps scale?
- Does a code change make processing faster or slower?

Correctness tests must pass before performance results are trusted.

---

## Contents

- [1. Benchmark Scope](#1-benchmark-scope)
- [2. Core Performance Metrics](#2-core-performance-metrics)
- [3. Input-View Benchmarks](#3-input-view-benchmarks)
- [4. Stage Timing](#4-stage-timing)
- [5. Feature-Family Benchmarks](#5-feature-family-benchmarks)
- [6. Parameter Sweep Scaling](#6-parameter-sweep-scaling)
- [7. Shard Planning and Parallel Scaling](#7-shard-planning-and-parallel-scaling)
- [8. Batch and Memory Benchmarks](#8-batch-and-memory-benchmarks)
- [9. Dataset and Bar Scaling](#9-dataset-and-bar-scaling)
- [10. Runtime Dashboard](#10-runtime-dashboard)
- [11. Profiling Visualizations](#11-profiling-visualizations)
- [12. Pre-Run Resource Plan](#12-pre-run-resource-plan)
- [13. Benchmark History](#13-benchmark-history)
- [14. Required Implementation](#14-required-implementation)
- [15. Benchmark Rules](#15-benchmark-rules)

---

## 1. Benchmark Scope

The prepared input bundle contains three deterministic stream views:

```text
Prepared Bundle
│
├── trades/
├── depth/
└── merged/
```

Calculations use the narrowest required stream:

```text
Trade-only calculations
    ↓
Trades view

Depth-only calculations
    ↓
Depth view

Trade + depth calculations
    ↓
Merged view
```

The benchmark system must therefore measure the three processing groups separately.

```text
Trade Group
Depth Group
Cross-Stream Group
```

This prevents a fast trade calculation from appearing slow only because it was forced to scan millions of irrelevant depth events.

---

## 2. Core Performance Metrics

Track whole-run performance:

```text
total runtime
events processed
bars produced
events per second
bars per second
peak memory
average CPU usage
Parquet output size
```

Track processing cost:

```text
nanoseconds or microseconds per event
time per completed bar
time per parameter state
time per input batch
```

Track each stream view separately:

```text
trade events per second
depth events per second
merged events per second
input bytes per second
decoded bytes per second
```

Track parallel execution:

```text
worker utilization
events processed by each shard
slowest shard
batch queue depth
output queue depth
time waiting for input
time waiting because of memory limits
```

---

## 3. Input-View Benchmarks

Benchmark decoding without feature calculations.

### Trades View

Measure:

```text
rows per second
bytes per second
decode time per trade
peak decoder memory
```

### Depth View

Measure:

```text
rows per second
bytes per second
decode time per depth event
order-book update cost
```

### Merged View

Measure:

```text
rows per second
bytes per second
event-type dispatch cost
trade/depth ratio
```

Example:

```text
Trades decode:   6.8M events/s
Depth decode:    4.1M events/s
Merged decode:   4.0M events/s
```

Input decoding should be measured separately from feature computation.

Otherwise, it will be unclear whether a slow run is caused by:

```text
file decoding
or
feature mathematics
```

---

## 4. Stage Timing

Measure the major stages separately.

```text
Pass 1 — Bar Boundaries
        ↓
Input Decode
        ↓
Derived Structural Streams
        ↓
Continuous Feature Updates
        ↓
Bar-Window Reducers
        ↓
Snapshot / Finalization
        ↓
Output Assembly
        ↓
Parquet Writing
```

Example:

```text
Pass 1 bar construction:     14.2 s
Input decoding:              31.8 s
Structural derivation:       42.6 s
Continuous transforms:       78.1 s
Window reducers:             11.5 s
Snapshot/finalization:        0.8 s
Output assembly:              2.4 s
Parquet writing:              9.7 s
```

This immediately shows where optimization should begin.

---

## 5. Feature-Family Benchmarks

Every feature family should be benchmarkable independently.

Examples:

```text
trade_entropy
trade_burstiness
depth_entropy
withdrawal_intensity
provision_burstiness
absorption
trade_footprint
```

Measure:

```text
time per update
updates per second
persistent memory
temporary memory
cost per bucket
cost per parameter state
cost per rolling-window size
```

Example:

```text
trade_entropy

1 parameter state:       18 ns/update
10 parameter states:     71 ns/update
100 parameter states:   530 ns/update
1,000 parameter states: 4.9 µs/update
```

For derived streams, benchmark both parts:

```text
Withdrawal construction
Withdrawal statistical transforms
```

This is important because several features may reuse the same derived observation.

Example:

```text
Withdrawal construction:          220 ns/event
One burstiness state:                7 ns/update
100 burstiness states:             410 ns/update
```

The benchmark should show whether shared calculations are working as intended.

---

## 6. Parameter Sweep Scaling

Benchmark feature families with increasing parameter counts:

```text
1 instance
10 instances
100 instances
1,000 instances
```

Measure:

```text
runtime
events per second
memory
time per additional state
```

The main comparison is:

```text
Shared feature family
        versus
Independent complete pipelines
```

Example:

| Variations | Shared Family | Independent Pipelines | Speedup |
|---:|---:|---:|---:|
| 1 | 8.1 s | 8.1 s | 1.0× |
| 10 | 12.7 s | 79.4 s | 6.3× |
| 100 | 48.2 s | 791.0 s | 16.4× |
| 1,000 | 401.0 s | 7,920.0 s | 19.8× |

The exact numbers are illustrative.

The goal is to verify that:

```text
shared structural calculations
+
compact parameter-state arrays
```

scale much better than repeated full processing.

---

## 7. Shard Planning and Parallel Scaling

Feature families should be grouped into compute shards according to measured cost.

Do not balance shards by feature count.

Bad:

```text
Shard A = 10 features
Shard B = 10 features
Shard C = 10 features
```

Better:

```text
Shard A ≈ 18 cost units
Shard B ≈ 17 cost units
Shard C ≈ 19 cost units
```

Example measured costs:

```text
trade EW family            1 unit
trade entropy              3 units
withdrawal transforms      6 units
absorption                 8 units
depth rolling windows     14 units
```

A simple planner can:

```text
1. Sort work groups from most expensive to cheapest.
2. Assign each group to the currently lightest shard.
3. Keep shared derived-stream consumers together where possible.
4. Print the predicted cost of every shard.
```

---

### Parallel Scaling

Benchmark:

```text
1 worker
2 workers
4 workers
8 workers
10 workers
```

Measure:

```text
total runtime
events per second
CPU usage
peak memory
slowest-shard time
```

Speedup is:

$$
S_n
=
\frac{T_1}{T_n}.
$$

Parallel efficiency is:

$$
E_n
=
\frac{S_n}{n}.
$$

Example:

| Workers | Runtime | Speedup | Efficiency |
|---:|---:|---:|---:|
| 1 | 400 s | 1.00× | 100% |
| 2 | 214 s | 1.87× | 93.5% |
| 4 | 116 s | 3.45× | 86.2% |
| 8 | 72 s | 5.56× | 69.5% |
| 10 | 68 s | 5.88× | 58.8% |

More workers should not be assumed to be faster.

The benchmark determines the useful worker count.

---

## 8. Batch and Memory Benchmarks

A batch is an input and memory unit.

It is not a bar or statistical window.

Benchmark several batch sizes:

```text
4,096 events
16,384 events
65,536 events
262,144 events
```

Measure:

```text
decode throughput
feature throughput
queue overhead
peak memory
CPU cache behavior
```

Also benchmark the maximum number of buffered batches:

```text
1
2
4
8
16
```

Memory usage is approximately:

$$
M_{\text{peak}}
\approx
M_{\text{feature state}}
+
M_{\text{input batches}}
+
M_{\text{output buffers}}
+
M_{\text{temporary work}}.
$$

Input buffering is approximately:

$$
M_{\text{input batches}}
=
M_{\text{batch}}
\times
N_{\text{outstanding batches}}.
$$

Because immutable batches are shared between shards, the event data should not be copied once per worker.

---

### Slow-Shard Behavior

The benchmark should deliberately include one slow shard.

Measure:

```text
how quickly its queue fills
when the decoder pauses
how much faster shards can run ahead
peak retained batch memory
```

This validates that bounded buffering protects the machine.

The dashboard should clearly show:

```text
slowest shard
retained batches
decoder backpressure
```

---

## 9. Dataset and Bar Scaling

### Dataset Scaling

Run the same configuration over:

```text
100k events
1M events
10M events
100M events
```

Measure:

```text
runtime
throughput
peak memory
output size
```

Expected behavior:

```text
runtime grows approximately linearly
memory remains bounded
```

---

### Trade/Depth Ratio Scaling

Benchmark different stream ratios:

```text
1 trade : 1 depth
1 trade : 10 depth
1 trade : 100 depth
1 trade : 1,000 depth
```

This is important because depth-heavy datasets may dominate the total workload.

Compare:

```text
all calculations reading merged view
        versus
trade/depth/cross calculations using separate views
```

This benchmark should demonstrate the value of the three-view input bundle.

---

### Bar Size Scaling

Benchmark bars containing approximately:

```text
1k events
10k events
100k events
200k+ events
```

Measure:

```text
updates during bar formation
bar finalization time
window-reducer memory
output size per bar
```

The desired behavior is:

```text
larger bar
    ↓
more incremental event updates
    ↓
approximately constant or output-size-dependent finalization
```

Bar close must not replay all events belonging to the bar.

---

## 10. Runtime Dashboard

The Rust program should provide a terminal dashboard during long runs.

Example:

```text
mlfindgen — BTCUSDT

Pass:                    2 / 2
Events processed:        128,451,229
Bars produced:           18,421
Overall throughput:      4.8M events/s
RAM:                     6.8 / 12.0 GB
CPU:                     760%
Buffered batches:        5 / 8
Parquet throughput:      320k rows/s

Trades group:
  1,000,000 / 1,000,000       complete

Depth group:
  74,200,000 / 100,000,000    74.2%

Cross-stream group:
  61,400,000 / 101,000,000    60.8%

Shard 1  ████████████████████  complete
Shard 2  ███████████████       74%
Shard 3  ████████████          61%

Current bottleneck:
  Shard 3 — absorption and depth windows
```

Useful runtime values:

```text
events per second
progress per input view
progress per shard
RAM usage
CPU usage
input queue depth
output queue depth
current bottleneck
estimated remaining work
```

Do not make the dashboard itself expensive.

Metrics should be sampled periodically rather than updated for every event.

---

## 11. Profiling Visualizations

Performance numbers show that something is slow.

Profiles show why it is slow.

Useful visualizations include:

### CPU Flame Graph

Shows which functions consume CPU time.

Example questions:

```text
Is time spent decoding input?
Is order-book updating expensive?
Is entropy calculation expensive?
Is memory allocation dominating?
Is Parquet compression dominating?
```

### Allocation Profile

Shows:

```text
number of allocations
bytes allocated
largest allocation sources
temporary buffer growth
```

The hot event path should ideally perform no new heap allocation after initialization.

### Shard Timeline

Shows each worker over time:

```text
Shard A  █████████████████████████████
Shard B  ██████████████████████
Shard C  ███████████
```

This makes load imbalance immediately visible.

### Throughput Over Time

Plot:

```text
events per second
CPU usage
RAM usage
queue depth
```

This can reveal:

```text
slow input files
memory pressure
writer backpressure
one feature changing cost across regimes
```

Python/Jupyter can create these charts from the benchmark Parquet output.

---

## 12. Pre-Run Resource Plan

Before processing begins, `mlfindgen` should resolve the configuration and print an execution plan.

Example:

```text
mlfindgen execution plan

Symbol:
  BTCUSDT

Input:
  trades: 1,000,000 events
  depth: 100,000,000 events
  merged: 101,000,000 events

Bar:
  tick_imbalance_bar

Feature instances:
  1,284

Workers:
  8

Batch size:
  65,536 events

Maximum buffered batches:
  6

Estimated persistent state:
  640 MB

Estimated input buffering:
  1.1 GB

Estimated output buffering:
  180 MB

Estimated peak memory:
  2.3 GB
```

Show the planned input view for each work group:

```text
Shard 1 — Trades View
  trade entropy
  trade burstiness
  trade footprint

Shard 2 — Depth View
  depth entropy
  withdrawal intensity
  provision intensity

Shard 3 — Merged View
  absorption
  cross-stream impact
```

If estimated memory exceeds the configured limit, the planner should:

```text
reduce buffering
reduce worker count
split parameter states into waves
or reject the run before processing
```

The program should never unexpectedly consume all available RAM.

---

### Resource Controls

Illustrative command:

```bash
mlfindgen run \
  --workers 8 \
  --batch-events 65536 \
  --max-buffered-batches 6 \
  --memory-limit-gb 12 \
  --execution-mode bounded
```

Useful options:

| Option | Meaning |
|---|---|
| `--workers` | Maximum compute workers |
| `--batch-events` | Events decoded in one batch |
| `--max-buffered-batches` | Maximum outstanding batches |
| `--memory-limit-gb` | Approximate memory limit |
| `--execution-mode` | Sequential, bounded, or eager |
| `--plan` | Print the plan without running |
| `--metrics` | Enable benchmark metrics |
| `--dashboard` | Show terminal monitoring |

The final CLI names may change.

---

## 13. Benchmark History

Historical benchmark results should be kept so architectural changes can be compared.

Example:

| Version | Events/s | Peak Memory | Notes |
|---|---:|---:|---|
| Old bar replay | 250k | 6.2 GB | DataFrame processing |
| Incremental single worker | 2.8M | 1.1 GB | No bar replay |
| Four compute shards | 7.4M | 1.5 GB | Parallel feature families |
| Shared parameter families | 9.1M | 1.4 GB | Reused calculations |
| Three input views | 12.6M | 1.6 GB | Narrow stream per calculation |

Store benchmark runs in a small Parquet dataset.

Suggested columns:

```text
run_id
timestamp
git_commit
rust_version
cpu_model
physical_cores
ram_bytes
dataset_id
trade_events
depth_events
merged_events
feature_config_hash
workers
batch_events
buffered_batches
runtime_seconds
events_per_second
peak_memory_bytes
output_bytes
```

Python/Jupyter can then produce comparison charts.

---

### Regression Limits

Important benchmarks may define allowed regression limits.

Example:

```text
trade_entropy throughput:
    fail if more than 10% slower

peak memory:
    fail if more than 15% higher

bar finalization:
    fail if p95 cost doubles
```

Small variations are normal.

Only stable benchmark environments should enforce strict limits.

---

## 14. Required Implementation

### Metrics Types

Implement shared metric records for:

```text
run metrics
stage metrics
input-view metrics
shard metrics
feature-family metrics
memory metrics
output metrics
```

---

### Timers and Counters

Add timing around:

```text
Pass 1
input decoding
derived-stream calculation
feature updates
window reducers
snapshot/finalization
output assembly
Parquet writing
```

Counters should be lightweight and disabled when metrics are not requested.

---

### Feature Benchmark Harness

Each feature family needs an independent benchmark entry.

The harness should accept:

```text
fixture
parameter grid
event count
bucket count
worker count
```

It should report:

```text
updates per second
time per update
memory per state
scaling by parameter count
```

---

### Standard Benchmark Fixtures

Create fixed fixtures for:

```text
trade-heavy data
depth-heavy data
balanced trade/depth data
flat prices
trending prices
volatile prices
very large bars
many small bars
```

The same fixtures must be reused when comparing versions.

---

### Cost Registry

Store measured estimates for each work group:

```text
base cost per event
cost per parameter state
cost per bucket
persistent memory per state
temporary memory
required input view
```

The shard planner uses these values.

---

### Shard Planner

Implement:

```text
dependency grouping
shared-derived-stream grouping
cost estimation
memory estimation
greedy shard balancing
parameter-wave planning
```

The planner must print the final assignment before processing.

---

### Memory Planner

Estimate:

```text
persistent feature memory
rolling buffers
bucket arrays
input batches
output batches
temporary calculations
```

Refuse or modify plans that exceed the configured limit.

---

### Runtime Dashboard

Implement periodic display of:

```text
progress
throughput
CPU
RAM
queue depth
shard position
current bottleneck
```

The update interval should be configurable and relatively slow, such as once per second.

---

### Benchmark Report Writer

At the end of a benchmark run:

```text
collect all metrics
write one benchmark row or table to Parquet
print a short terminal summary
```

---

### Python Visualization Notebook

Create a reusable notebook or Python module that reads benchmark Parquet and plots:

```text
throughput by version
memory by version
worker scaling
parameter scaling
batch-size scaling
dataset scaling
shard utilization
stage-time breakdown
```

Reusable plotting functions should live in the Python package rather than only inside the notebook.

---

## 15. Benchmark Rules

Always compare runs using:

```text
release builds
same hardware
same dataset
same configuration
same output requirements
same worker count
same batch settings
```

Record:

```text
CPU model
physical and logical core count
RAM
operating system
Rust version
build profile
Git commit
dataset identifier
feature configuration hash
worker count
batch size
buffer limit
```

Do not compare benchmark numbers produced under materially different conditions.

Run benchmarks more than once.

Report at least:

```text
median runtime
minimum runtime
maximum runtime
variation between runs
```

---

## Core Rule

```text
Measure input views separately.

Measure each feature family independently.

Use benchmarks to balance compute shards.

Estimate memory before processing.

Use bounded buffering to protect the machine.

Visualize shard progress and queue pressure.

Store benchmark history in Parquet.

Optimize measured bottlenecks rather than assumed bottlenecks.
```