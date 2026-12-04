## Purpose

This document defines how the Rust calculation engine processes offline market data efficiently.

`mlfindgen` processes **one symbol per run**.

Input is already preprocessed and globally ordered before Rust receives it.

Rust performs the expensive event-by-event calculations.

Python works later on the much smaller completed-bar dataset.

---

## Contents

- [1. Core Execution Model](#1-core-execution-model)
- [2. Input Contract](#2-input-contract)
- [3. Pass 1 — Bar Boundaries](#3-pass-1--bar-boundaries)
- [4. Pass 2 — Feature Calculation](#4-pass-2--feature-calculation)
- [5. Event Batches](#5-event-batches)
- [6. Compute Shards](#6-compute-shards)
- [7. Derived Structural Streams](#7-derived-structural-streams)
- [8. Continuous Statistical Transforms](#8-continuous-statistical-transforms)
- [9. Bar-Window Reducers](#9-bar-window-reducers)
- [10. Parameter Variations](#10-parameter-variations)
- [11. Benchmark-Based Shard Planning](#11-benchmark-based-shard-planning)
- [12. Memory and Buffering](#12-memory-and-buffering)
- [13. Execution Modes](#13-execution-modes)
- [14. Resource Planning](#14-resource-planning)
- [15. Runtime Monitoring](#15-runtime-monitoring)
- [16. Output Assembly](#16-output-assembly)
- [17. Rust and Python Boundary](#17-rust-and-python-boundary)
- [18. Performance Rules](#18-performance-rules)
- [19. Final Processing Flow](#19-final-processing-flow)

---

## 1. Core Execution Model

Rust processing is split into two passes.

```text
                    PASS 1 — BAR BOUNDARIES

                Ordered Event Stream
                         │
                         ▼
                     Bar Builder
                         │
                         ▼
                  Bar Boundary Table

              bar_id | start_seq | close_seq


                    PASS 2 — FEATURES

                Ordered Event Stream
                         │
                         ▼
                 Input Decoder
                         │
                  Immutable Batches
                         │
          ┌──────────────┼──────────────┐
          │              │              │
          ▼              ▼              ▼
       Shard A         Shard B        Shard C
          │              │              │
    continuous       continuous      bar-window
    transforms       transforms       reducers
          │              │              │
          └──────────────┼──────────────┘
                         ▼
                  Merge by bar_id
                         │
                         ▼
                      Parquet
                         │
                         ▼
                Python / Jupyter
                         │
                         ▼
              Post-Bar Calculations
              Research / Optimization
```

The main rule is:

> Pass 1 determines where bars close. Pass 2 calculates all event-level features using those known boundaries.

---

## 2. Input Contract

Python preprocessing creates one canonical ordered event stream.

The stream may be physically split across several files:

```text
part_0001
part_0002
part_0003
...
```

The files are consumed in deterministic order and treated as one continuous sequence:

```text
event 1
event 2
event 3
...
event N
```

Every event has a deterministic sequence position:

```text
event_seq
```

File and batch boundaries must not reset:

```text
market state
continuous feature state
bar-window state
rolling buffers
derived stream state
```

---

## 3. Pass 1 — Bar Boundaries

Pass 1 runs only the selected bar algorithm.

Example:

```text
event 1
event 2
...
event 1004  → bar 1 closes
event 1005
...
event 1801  → bar 2 closes
...
```

The result is an immutable boundary table:

```text
bar_id    start_seq    close_seq
1         1            1004
2         1005         1801
3         1802         4712
...
```

Feature calculations do not run during this pass.

Once this table exists, every feature worker knows exactly when to:

```text
snapshot
finalize
reset
```

For example:

```text
bar 17 closes at event_seq = 8,391,244
```

Every shard independently knows:

```text
after processing event 8,391,244
→ produce values for bar 17
```

The shards do not need to communicate with the bar builder during Pass 2.

---

## 4. Pass 2 — Feature Calculation

The ordered event stream is processed again.

Each compute shard:

1. Processes events in exact chronological order.
2. Owns its own mutable feature state.
3. Reads the same immutable bar boundary table.
4. Produces feature values keyed by `bar_id`.
5. May progress faster or slower than other shards.

Conceptually:

```text
Shard A:
event 1 → event 2 → ... → event N

Shard B:
event 1 → event 2 → ... → event N

Shard C:
event 1 → event 2 → ... → event N
```

Each shard is sequential internally.

The shards are parallel with respect to one another.

No shard may reorder events.

---

## 5. Event Batches

A batch is only a memory and input-processing unit.

For example:

```text
Batch 1 = events 1–65,536
Batch 2 = events 65,537–131,072
Batch 3 = events 131,073–196,608
...
```

A batch is **not**:

```text
a bar
a mathematical window
a feature window
a reset point
a required synchronization point
```

Feature state continues normally between batches:

```text
Batch 1
    ↓
state remains active
    ↓
Batch 2
    ↓
state remains active
```

A bar may begin in one batch and close in another.

Several bars may close inside one batch.

---

### Why Use Batches?

Batches provide three main benefits:

```text
1. The entire dataset does not need to fit in RAM.
2. Input is decoded once and shared across compute shards.
3. Thousands of events are transferred between threads together.
```

Instead of performing:

```text
50 million individual queue operations
```

the program may perform:

```text
50 million events
÷
65,536 events per batch
≈
763 batch transfers
```

The exact batch size should be measured.

Reasonable benchmark candidates include:

```text
4,096 events
16,384 events
65,536 events
262,144 events
```

---

### Batches Do Not Force Shards to Wait

Shard A does not need to wait for Shard B to finish the same batch.

Example:

```text
Shard A: processing batch 30
Shard B: processing batch 26
Shard C: processing batch 18
```

This is valid.

Every shard processes events in order, but the shards may be at different positions.

Waiting occurs only when the configured memory limit prevents the decoder from producing more batches.

---

## 6. Compute Shards

A compute shard owns several related feature families.

Do not use:

```text
1 feature = 1 thread
```

Prefer:

```text
1 shard = several feature families
```

Example:

```text
Shard A
├── trade entropy
├── trade burstiness
├── trade volatility
└── trade rolling statistics

Shard B
├── depth statistics
├── withdrawal statistics
└── provision statistics

Shard C
├── absorption statistics
└── spatial bar reducers
```

A shard processes every relevant event sequentially:

```rust
while let Some(batch) = input.next_batch()? {
    for event in batch.events() {
        transforms.update(event)?;

        if event.seq == next_bar.close_seq {
            transforms.snapshot(next_bar.bar_id)?;
            next_bar.advance();
        }
    }
}
```

The exact grouping should not be permanently chosen by feature count.

It should be based on measured computational cost and shared dependencies.

---

## 7. Derived Structural Streams

Source events may produce reusable structural observations.

Examples:

```text
Trades
Depth
  │
  ▼
Visible Depth
Withdrawal
Provision
Absorption
Spread
...
```

A derived stream should be calculated once and reused by its consumers.

Example:

```text
Withdrawal
    │
    ├── burstiness
    ├── intensity
    ├── exhaustion
    └── bar-window accumulation
```

Do not independently reconstruct withdrawal inside every feature.

---

### Keep Shared Dependencies Together

Features that use the same expensive derived stream should normally remain in the same work group.

Example:

```text
Withdrawal Work Group

├── withdrawal construction
├── withdrawal burstiness
├── withdrawal intensity
├── withdrawal exhaustion
└── withdrawal bar reducer
```

This prevents duplicate withdrawal calculation.

Shard planning should first preserve shared upstream work and then balance those work groups across cores.

---

### Splitting a Very Large Feature Family

A feature family may contain hundreds or thousands of parameter variations.

If one family becomes too large for one shard, its derived observations may be calculated once and shared as immutable batches:

```text
Depth + Trades
      ↓
Withdrawal Observation Batch
      │
      ├── Parameter Shard A
      ├── Parameter Shard B
      └── Parameter Shard C
```

This should be used only when the feature family is large enough to justify the additional communication.

---

## 8. Continuous Statistical Transforms

Continuous transforms maintain persistent state across the complete stream.

Examples:

```text
EWMA
rolling mean
rolling variance
entropy
burstiness
intensity
exhaustion
```

Lifecycle:

```text
event
  ↓
update state
  ↓
event
  ↓
update state
  ↓
known bar boundary reached
  ↓
snapshot state
  ↓
continue same state
```

Continuous state is not reset at bar close.

Example:

```rust
for event in events {
    feature.update(&event)?;

    if event.seq == next_bar.close_seq {
        feature.snapshot(next_bar.bar_id)?;
        next_bar.advance();
    }
}
```

A continuous feature must never replay all events inside a completed bar.

Its value is already current when the known boundary is reached.

---

## 9. Bar-Window Reducers

Bar-window reducers summarize only observations belonging to the current bar.

Examples:

```text
trade activity
trade footprint
bar volume
bar imbalance
withdrawal accumulation
provision accumulation
absorption accumulation
```

Lifecycle:

```text
bar begins
    ↓
events update reducer
    ↓
known close_seq reached
    ↓
finalize
    ↓
reset
```

Example:

```rust
for event in events {
    reducer.update(&event)?;

    if event.seq == next_bar.close_seq {
        reducer.finalize(next_bar.bar_id)?;
        reducer.reset();

        next_bar.advance();
    }
}
```

Finalization should be cheap.

It may include:

```text
normalization
division
copying accumulated values
calculating final differences
```

It must not normally include:

```text
replaying all trades
replaying all depth updates
reconstructing temporary DataFrames
```

---

## 10. Parameter Variations

Many parameter variations do not mean many complete pipelines or threads.

Example:

```yaml
features:
  - withdrawal_burstiness:
      sweep:
        h: [100, 500, 1000, 5000]
```

Runtime:

```text
one Withdrawal observation
           │
           ▼
WithdrawalBurstiness family
       ├── state h=100
       ├── state h=500
       ├── state h=1000
       └── state h=5000
```

The states should be stored compactly:

```rust
for state in &mut horizons {
    state.update(observation);
}
```

---

### One Thousand Variations

One thousand variations should not create one thousand threads or shards.

With ten compute cores, the planner may create approximately:

```text
Shard 1   → variations 1–125
Shard 2   → variations 126–250
...
Shard 8   → variations 876–1000
```

The exact split depends on:

```text
number of workers
feature cost
state memory
shared calculations
memory limit
```

The total arithmetic still exists.

One thousand states still require one thousand state updates per relevant observation.

Parallelism reduces wall-clock time by distributing those updates across cores.

---

### When Multiple Passes Are Required

Ideally, compatible parameter variations are processed in one feature pass.

Additional passes may be required when:

```text
all states do not fit in the configured memory limit
bar boundaries differ between experiments
the feature dependency graph differs materially
```

In that case, the planner may divide experiments into waves.

Example:

```text
1,000 independent experiments
10 experiments per wave
100 waves
```

This is different from one thousand compatible states sharing the same stream and boundaries.

---

## 11. Benchmark-Based Shard Planning

Feature families should be benchmarked independently.

Measure at least:

```text
time per event
events per second
memory per state
cost per additional parameter variation
cost per bucket
cost per rolling-window size
```

Example benchmark profile:

```text
trade EW family            1 cost unit
trade entropy              3 cost units
absorption                 8 cost units
withdrawal statistics      6 cost units
depth rolling windows     14 cost units
```

Do not distribute work by feature count:

```text
Shard A = 10 features
Shard B = 10 features
Shard C = 10 features
```

Ten cheap features may cost less than one large depth calculation.

Instead, aim for balanced estimated work:

```text
Shard A ≈ 18 cost units
Shard B ≈ 17 cost units
Shard C ≈ 19 cost units
```

---

### Suggested Planning Process

At startup:

```text
1. Resolve the configuration.
2. Count parameter variations.
3. Build dependency work groups.
4. Read benchmark cost estimates.
5. Estimate state memory.
6. Sort work groups by estimated cost.
7. Assign each group to the currently lightest shard.
8. Print the resulting plan.
```

A simple greedy planner is sufficient initially.

Conceptually:

```text
most expensive work group
    ↓
currently lightest shard
```

Repeat until all work is assigned.

---

### Benchmark Results Are Estimates

The planner should also record actual runtime results.

After the run:

```text
predicted cost
actual processing time
actual events per second
actual memory use
```

These measurements can improve future planning.

The combined workload should still be benchmarked because cache behavior and shared calculations may change the real cost.

---

## 12. Memory and Buffering

The decoder produces immutable event batches.

Each active shard receives a reference to the same batch.

Conceptually:

```text
                  Immutable Batch
                        │
          ┌─────────────┼─────────────┐
          ▼             ▼             ▼
       Shard A        Shard B       Shard C
```

The events are not copied for every shard.

A batch remains in memory until all shards that need it have finished reading it.

---

### Slow Shards

Suppose:

```text
Shard A: batch 100
Shard B: batch 91
Shard C: batch 12
```

Shard C causes older batches to remain in memory.

If the decoder continues without a limit, memory usage can grow indefinitely.

Therefore the number of batches waiting for each shard must be bounded.

Example:

```text
maximum buffered batches per shard = 6
```

When a slow shard fills its queue:

```text
decoder pauses
```

This is called backpressure.

It protects memory.

Faster shards may continue through batches already available to them.

They wait only after their available input is exhausted and the decoder is paused.

---

### Memory Estimate

Before the run, estimate:

$$
M_{\text{peak}}
\approx
M_{\text{persistent state}}
+
M_{\text{input batches}}
+
M_{\text{output buffers}}
+
M_{\text{temporary calculations}}.
$$

Input batch memory is approximately:

$$
M_{\text{input batches}}
=
\text{batch bytes}
\times
\text{maximum outstanding batches}.
$$

Because one immutable batch is shared, it should not be multiplied by the number of shards unless a shard creates its own copy.

---

## 13. Execution Modes

The feature mathematics remains identical in every execution mode.

Only worker count and buffering policy change.

---

### Sequential Mode

```text
workers = 1
```

Flow:

```text
input batches
      ↓
one compute shard
      ↓
output
```

Advantages:

```text
lowest memory
simplest execution
no cross-shard input sharing
useful as a correctness reference
```

This mode may still use batches for input efficiency.

---

### Parallel Bounded Mode

This should be the default parallel mode.

```text
several compute shards
bounded batch queues
strict memory limit
```

Advantages:

```text
parallel feature calculation
predictable memory
safe on very large datasets
```

A slow shard may eventually slow the decoder, but the system remains within its resource limits.

---

### Parallel Eager Mode

This mode allows more decoded data to remain ahead of slow shards.

```text
several compute shards
larger batch queues
higher memory allowance
```

Advantages:

```text
faster shards can run farther ahead
less frequent input waiting
potentially higher throughput
```

Tradeoff:

```text
higher memory use
```

The difference between bounded and eager mode is:

> How much decoded input may exist ahead of the slowest consumer?

Internally, both modes may still use batches.

---

## 14. Resource Planning

The user should be able to control resource usage before starting a run.

Illustrative command:

```bash
mlfindgen run \
  --workers 8 \
  --batch-events 65536 \
  --max-buffered-batches 6 \
  --memory-limit-gb 12
```

The exact CLI names may change.

Useful controls include:

| Option | Meaning |
|---|---|
| `--workers` | Maximum compute shards |
| `--batch-events` | Number of events decoded in one batch |
| `--max-buffered-batches` | Maximum outstanding input batches |
| `--memory-limit-gb` | Approximate total memory limit |
| `--execution-mode` | Sequential, bounded parallel, or eager parallel |
| `--plan` | Print the execution plan without processing |

---

### Pre-Run Plan

Before processing begins, `mlfindgen` should be able to print:

```text
mlfindgen execution plan

Symbol:
  BTCUSDT

Events:
  412,000,000

Bar type:
  tick_imbalance_bar

Workers:
  8

Feature instances:
  1,284

Batch size:
  65,536 events

Maximum buffered batches:
  6

Estimated persistent feature state:
  640 MB

Estimated input buffering:
  1.1 GB

Estimated output buffering:
  180 MB

Estimated peak memory:
  2.3 GB
```

The plan should also show shard assignments:

```text
Shard 1
  depth rolling windows
  trade EW family

Shard 2
  absorption
  trade entropy

Shard 3
  withdrawal transforms
  provision transforms

...
```

If the estimated memory exceeds the configured limit, the run should either:

```text
reduce buffering
reduce worker count
divide parameter variations into waves
or fail before processing
```

It should not unexpectedly exhaust system memory.

---

## 15. Runtime Monitoring

Runtime monitoring should help protect the machine and identify bottlenecks.

A terminal display may show:

```text
mlfindgen — BTCUSDT

Events processed:       128,451,229 / 412,000,000
Input throughput:       4.1M events/s
Output bars:            18,421
RAM:                    6.8 / 12.0 GB
CPU:                    760%
Buffered batches:       5 / 6

Shard 1  ████████████████████  82M events
Shard 2  ██████████████████    76M events
Shard 3  ███████████           45M events

Current bottleneck:
  Shard 3 — depth rolling windows
```

Useful metrics include:

```text
events processed per second
events processed by each shard
bar count
RAM usage
CPU usage
batch queue depth
output queue depth
time spent per feature family
Parquet write throughput
```

---

### After-Run Report

The final report may contain:

```text
total runtime
average throughput
peak memory
time per shard
slowest feature family
Parquet write time
input decode time
actual versus estimated cost
```

Example:

```text
Shard 1:
  predicted share: 24%
  actual share:    22%

Shard 2:
  predicted share: 25%
  actual share:    27%

Shard 3:
  predicted share: 26%
  actual share:    39%
```

This shows that Shard 3 was underestimated and should be grouped differently in future runs.

---

## 16. Output Assembly

Each shard produces feature values keyed by:

```text
bar_id
```

Example:

```text
Shard A output:
bar_id | trade_entropy | trade_volatility

Shard B output:
bar_id | withdrawal_intensity | provision_intensity

Shard C output:
bar_id | trade_footprint | absorption_sum
```

The outputs are merged by `bar_id`:

```text
Shard A output ─┐
Shard B output ─┼──► final bar-level table
Shard C output ─┘
```

Only the final user-visible dataset is written as Parquet.

The output system should not keep the entire result in memory.

Shard values should be accumulated in bounded columnar buffers or internal temporary fragments and merged in order.

Parquet compression should not occur inside individual feature updates.

---

## 17. Rust and Python Boundary

Rust stops after producing the completed bar-level feature dataset.

```text
Ordered Event Stream
        ↓
Rust
        ↓
Bars + Event-Level Feature Snapshots
        ↓
Parquet
```

Python then handles calculations over completed bars:

```text
Parquet
   ↓
Python / Polars / NumPy
   ↓
post-bar features
rolling calculations across bars
EWMA across bars
CUSUM for research or training
labels
validation
plots
Optuna
ML experiments
```

Rust does not need a post-bar feature system.

Python is not used for millions of small event-by-event loops.

Rust reduces the raw event stream into a much smaller bar-level dataset first.

---

## 18. Performance Rules

The event-processing path should avoid:

```text
per-event heap allocation
DataFrames
string lookups
dynamic feature discovery
locks inside feature state
one thread per feature
one queue message per event
reconstructing derived streams repeatedly
replaying completed bars
unbounded input buffering
```

Prefer:

```text
preallocated buffers
contiguous state arrays
direct typed calls
incremental updates
precomputed constants
shared immutable event batches
shared derived observations
benchmark-based shard grouping
bounded memory
```

Parallelism should be coarse-grained.

Do not spawn a new task for every event or every small feature update.

---

## 19. Final Processing Flow

```text
                PREPROCESSED ORDERED DATA
                         │
                         ▼

                ┌──────────────────┐
                │      PASS 1      │
                │                  │
                │   Bar Builder    │
                └────────┬─────────┘
                         │
                         ▼
                  Bar Boundaries
                         │
                         ▼

                ┌──────────────────┐
                │      PASS 2      │
                └────────┬─────────┘
                         │
                         ▼
                   Input Decoder
                         │
                  Immutable Batches
                         │
          ┌──────────────┼──────────────┐
          │              │              │
          ▼              ▼              ▼
       Shard A         Shard B        Shard C
          │              │              │
    continuous       continuous      bar-window
    transforms       transforms       reducers
          │              │              │
          └──────────────┼──────────────┘
                         ▼
                   Merge by bar_id
                         │
                         ▼
                      Parquet
                         │
                         ▼
                     PYTHON
                         │
            ┌────────────┼─────────────┐
            ▼            ▼             ▼
        Post-Bar      Validation      Optuna /
        Features       Research          ML
```

---

## Core Rule

```text
Pass 1 determines bar boundaries.

Pass 2 calculates event-level features.

Batches are memory and input chunks only.

Feature shards process events independently in chronological order.

Shards do not synchronize with one another during feature calculation.

Slow shards are controlled through bounded buffering and memory limits.

Shared structural calculations should not be duplicated.

Parameter variations are compact states, not separate threads.

Benchmark results determine shard grouping.

The execution plan must respect the user's CPU and memory limits.

Rust produces the bar-level dataset.

Python performs post-bar research and statistical processing.
```