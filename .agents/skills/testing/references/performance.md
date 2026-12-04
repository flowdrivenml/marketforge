# Performance Testing & Benchmarking

## 1. Purpose

Establish computational efficiency, latency, throughput, resource
consumption, and performance stability through controlled measurements.

Distinguish measured improvements from theoretical expectations,
implementation correctness, and environmental variation.

Performance verification must be reproducible, representative,
and proportional to the optimization objective.

## 2. Performance Testing Categories

| Category | Responsibility |
|---|---|
| Microbenchmark | Individual operation or algorithm |
| Component benchmark | Complete component execution |
| Pipeline benchmark | Integrated processing path |
| Throughput test | Processing capacity |
| Latency test | Time between defined execution boundaries |
| Allocation test | Memory allocation behavior |
| Load test | Behavior under representative demand |
| Stress test | Behavior beyond expected capacity |
| Burst test | Response to concentrated observation arrivals |
| Soak test | Stability during sustained operation |
| Profiling | Identification of computational bottlenecks |
| Scalability test | Behavior as workload or resources increase |

Select the smallest measurement scope capable of answering
the performance question.

Do not require every benchmark category for every component.

## 3. Correctness Before Performance

Establish applicable behavioral correctness before comparing
implementation performance.

~~~text
Authoritative contract
          |
Reference implementation
          |
Candidate implementation
          |
Conformance verification
          |
Differential verification
          |
Performance comparison
~~~

Do not claim an optimization is successful when it changes
required financial semantics or violates behavioral guarantees.

Disabling validation, recovery, telemetry, or other functionality
may improve performance while weakening guarantees.

Compare such configurations explicitly as different operational
profiles rather than equivalent implementations.

## 4. Measurement Objectives

Define the performance question before constructing a benchmark.

Examples:

- Does byte-oriented parsing reduce message decoding latency?
- Does dense order-book storage improve update throughput?
- Does preallocation eliminate steady-state heap allocations?
- Does incremental variance reduce per-observation cost?
- Does a single-threaded pipeline reduce tail latency?
- Does parallel normalization improve throughput?
- Does a different Tokio configuration reduce scheduling delays?

Identify the primary metric and relevant secondary metrics.

Avoid collecting extensive measurements without a defined
engineering objective.

## 5. Measurement Boundaries

Every measurement must identify its starting and ending boundary.

Illustrative Live pipeline:

~~~text
Local network reception
          |
          v
TLS / WebSocket processing
          |
          v
Native message available
          |
          v
Parser
          |
          v
Canonical observation
          |
          v
Order book
          |
          v
Financial features
          |
          v
Strategy
          |
          v
Decision available
~~~

Possible measurements include:

- Native message to canonical observation.
- Canonical observation to reconstructed state.
- Order-book update to feature output.
- Feature observation to inference result.
- Complete local receive-to-decision processing.
- Queue insertion to downstream processing.
- Historical input to committed publication.

Do not compare measurements representing different boundaries
as though they were equivalent.

Explicitly identify whether measurements include initialization,
allocation, serialization, validation, logging, or I/O.

## 6. Performance Metrics

| Metric | Meaning |
|---|---|
| Latency | Time required for a defined operation |
| Throughput | Completed observations or operations per unit time |
| CPU utilization | Processor resources consumed |
| CPU time | Processor execution time |
| Allocation count | Number of dynamic allocations |
| Allocated bytes | Total requested allocation volume |
| Peak memory | Maximum observed memory consumption |
| Queue occupancy | Pending workload at an execution boundary |
| Dropped observations | Observations not processed under the declared policy |
| Jitter | Variation in timing behavior |

Select metrics according to the benchmark objective.

Distinguish message throughput, event throughput, row throughput,
and byte throughput.

A native exchange message may contain multiple logical events.

## 7. Latency Distributions

Do not rely exclusively on average latency.

Report applicable:

- Minimum.
- Median (`p50`).
- `p90`.
- `p95`.
- `p99`.
- `p99.9`.
- Maximum.
- Sample count.

Select percentiles appropriate to the available observations
and required operational guarantees.

A small sample cannot establish reliable extreme-tail behavior.

For example, a thousand observations provide very limited
evidence about the 99.9th percentile.

Do not present unsupported percentile precision.

Tail latency is particularly important for time-sensitive
market-data processing, where occasional slow observations
may affect downstream state freshness.

## 8. Throughput Measurement

Measure completed work over an explicitly defined interval.

~~~text
throughput = completed_operations / elapsed_seconds
~~~

Report the unit of completed work.

Examples:

- Messages per second.
- Trades per second.
- Logical events per second.
- Order-book updates per second.
- Feature observations per second.
- Rows per second.
- MiB per second.

Distinguish offered workload from successfully completed workload.

A system receiving one million observations per second but
processing only half of them does not have a throughput of
one million completed observations per second.

Include relevant queue growth, rejection, and data-loss accounting.

## 9. Latency & Throughput Relationship

Maximum throughput and minimum latency are different objectives.

A configuration may improve throughput through batching
while increasing individual observation latency.

Measure both when the optimization may affect their relationship.

For Live components, establish applicable:

- Unloaded processing latency.
- Latency under representative load.
- Tail latency near capacity.
- Queueing delay.
- Behavior during bursts.

Do not claim that a throughput improvement independently
establishes lower latency.

## 10. Microbenchmarks

Use microbenchmarks to isolate individual computational
operations.

Suitable candidates include:

- Decimal parsing.
- Tick-to-index conversion.
- Order-book insertion.
- Level removal.
- Best-price lookup.
- Rolling statistic updates.
- Event-key comparison.
- Buffer manipulation.
- Serialization.
- Specialized message decoding.

Prepare fixtures outside the measured region unless fixture
construction is part of the intended operation.

Prevent the compiler from eliminating the measured work.

Use existing benchmarking facilities and optimization barriers
where appropriate.

Distinguish per-operation timing from batched measurements
of average operation cost.

A batched measurement does not independently establish
the distribution of individual operation latencies.

## 11. Component Benchmarks

Measure complete component execution through its actual
production interface.

Illustrative example:

~~~text
Native message
      |
      v
Parser component
      |
      v
Canonical observation
~~~

Include representative:

- Valid inputs.
- Message sizes.
- Supported configurations.
- State transitions.
- Ordinary operating conditions.
- Relevant boundary conditions.

Do not benchmark only the easiest input if it is
unrepresentative of normal component operation.

Distinguish cold initialization from steady-state processing.

## 12. Pipeline Benchmarks

Measure integrated execution through representative
component configurations.

Compare applicable execution strategies:

- Direct synchronous calls.
- Single-threaded static pipelines.
- Statically connected worker groups.
- Bounded asynchronous boundaries.
- Dedicated inference workers.
- Different supported batch sizes.

Verify that compared configurations process equivalent
logical workloads and satisfy their declared contracts.

Measure complete processing latency and throughput.

When useful, additionally measure selected stage boundaries.

Do not introduce permanent production instrumentation solely
to obtain benchmark measurements.

## 13. Benchmark Workloads

Select workloads according to the performance objective.

| Workload | Purpose |
|---|---|
| Small synthetic | Isolated operation cost |
| Representative synthetic | Controlled computational characteristics |
| Captured messages | Realistic native message complexity |
| Recorded replay | Representative market-data processing |
| Generated extreme | Numerical or structural worst cases |
| Sustained workload | Long-running resource and timing behavior |

Record relevant workload characteristics:

- Observation count.
- Message sizes.
- Number of streams.
- Number of instruments.
- Order-book depth.
- Update distribution.
- Input numerical representation.
- State size.
- Arrival pattern.
- Invalid-input proportion, where applicable.

Do not compare implementations using materially different
workloads without identifying the difference.

## 14. Workload Arrival Models

Distinguish open-loop and closed-loop workload generation.

### Closed-Loop

Generate new work in response to completed work.

Useful for:

- Isolated operation benchmarking.
- Maximum processing capacity.
- Controlled sequential execution.

### Open-Loop

Generate observations according to an independent arrival
schedule.

Useful for:

- Representative market-data arrivals.
- Queueing behavior.
- Burst response.
- Latency under sustained load.
- Capacity and overload investigation.

Closed-loop workloads may underrepresent delays because
new work stops arriving while the system is slow.

Account for coordinated omission when measuring latency
under independently arriving workloads.

Record scheduled arrival times, actual injection times,
and completion times where applicable.

Report delays or missed observations rather than silently
excluding them from latency results.

## 15. Warm-Up & Initialization

Distinguish initialization performance from steady-state
performance.

Potential initialization costs include:

- Memory allocation.
- Runtime initialization.
- Component construction.
- Historical bootstrap.
- Cache population.
- Connection establishment.
- TLS handshake.
- Model loading.

Use an appropriate warm-up phase before steady-state
measurements when necessary.

Do not discard unfavorable observations merely by
classifying them as warm-up.

Record the warm-up policy and measured execution interval.

Cold-start behavior should be measured separately when
it is operationally relevant.

## 16. Baseline & Candidate Comparison

Establish a baseline before claiming an improvement.

Record:

- Baseline implementation revision.
- Candidate implementation revision.
- Build configuration.
- Workload identity.
- Hardware and execution environment.
- Component parameters.
- Measurement boundaries.
- Verification status.

Prefer repeated comparable measurements.

Interleave baseline and candidate measurements when
environmental variation may materially affect results.

For latency:

~~~text
latency_reduction = (baseline - candidate) / baseline
~~~

For throughput:

~~~text
throughput_increase = (candidate - baseline) / baseline
~~~

For speedup of equivalent work:

~~~text
speedup = baseline_duration / candidate_duration
~~~

Report ratios and percentages accurately.

A twofold speedup corresponds to a 50% reduction in
execution time for equivalent work.

Do not calculate relative improvement against a zero
or unavailable baseline.

## 17. Execution Environment

Control or record relevant environmental factors.

Potential factors include:

- Processor model.
- CPU architecture.
- Core count.
- CPU affinity.
- CPU frequency behavior.
- Power configuration.
- Thermal conditions.
- Operating system.
- Background workloads.
- Available memory.
- NUMA placement.
- Storage configuration.
- Network conditions.

Do not require every environmental property for every
ordinary benchmark.

Increase environmental control when expected performance
differences are small.

Do not silently change system-wide configuration, CPU
governors, scheduling priorities, or resource limits.

Host tuning requires an appropriate authorized scope.

## 18. Build Configuration

Benchmark the intended production build configuration.

Record applicable:

- Compiler version.
- Optimization level.
- Target architecture.
- Target CPU features.
- Link-time optimization.
- Code generation units.
- Feature flags.
- Profile-guided optimization.
- Debug assertions.
- Telemetry configuration.
- Dependency versions.

Do not compare an optimized candidate against an
unoptimized baseline unless that difference is intentional
and explicitly part of the investigation.

Debug-build measurements must not be presented as
production performance evidence.

Keep benchmark builds reproducible.

## 19. Measurement Instrumentation

Measurement itself may affect performance.

Potential overhead includes:

- Clock reads.
- Logging.
- Histogram updates.
- Allocation tracking.
- Profiling.
- State extraction.
- Synchronization.
- Diagnostic serialization.
- Performance counters.

Keep instrumentation outside the measured boundary
where practical.

For extremely small operations, measure or estimate
instrumentation overhead when it is material.

Compare instrumented and non-instrumented configurations
separately where necessary.

Use compile-time instrumentation selection when supported
by the architecture.

Do not introduce unconditional telemetry into production
hot paths merely to support benchmarks.

## 20. Time Measurement

Use appropriate monotonic clocks for elapsed durations.

Distinguish:

- Wall-clock timestamps.
- Monotonic elapsed time.
- CPU execution time.
- Hardware cycle measurements.

Do not derive elapsed processing time from unrelated
or unsynchronized clocks.

Hardware cycle measurements require appropriate
architecture-specific interpretation.

Account for applicable clock resolution, measurement
overhead, thread migration, and processor behavior.

Report the measurement mechanism when relevant to
the interpretation of results.

## 21. Allocation Testing

Verify allocation behavior when memory management is
part of the performance objective.

Relevant measurements include:

- Allocations per observation.
- Reallocations.
- Allocated bytes.
- Deallocations.
- Peak live allocations.
- Buffer-capacity growth.
- Steady-state allocation behavior.

Distinguish initialization allocations from allocations
during ordinary execution.

Illustrative guarantee:

~~~text
Initialize component
Allocate required buffers
Complete warm-up
Process representative observations

Expected:
    No heap allocations within the declared steady-state boundary
~~~

Apply this requirement only to components explicitly
claiming allocation-free operation.

Do not impose allocation-free requirements universally.

Use isolated measurements when allocator counters
could include unrelated threads or test activity.

Allocation instrumentation may distort timing measurements.
Measure allocation behavior separately when necessary.

## 22. Memory & Resource Verification

Investigate relevant resource behavior:

- Peak resident memory.
- Live allocated memory.
- Buffer capacities.
- Queue capacities.
- File descriptor usage.
- Worker-thread count.
- Async task count.
- Temporary storage.
- Retained state.

Distinguish allocation volume, live allocations, reserved
capacity, and process resident memory.

They represent different resource properties.

Increasing resident memory does not independently prove
a memory leak.

Verify resource growth against workload size and
declared operating bounds.

## 23. Load Testing

Measure behavior under representative expected demand.

Select applicable:

- Observation arrival rate.
- Number of instruments.
- Number of streams.
- Subscription count.
- Component state size.
- Concurrent workloads.

Verify:

- Completed throughput.
- Latency distribution.
- Queue occupancy.
- CPU consumption.
- Memory consumption.
- Data completeness.
- Error behavior.

Use load testing to identify whether the implementation
satisfies its intended operating requirements.

## 24. Stress Testing

Investigate behavior beyond expected operating capacity.

Potential objectives include:

- Identify processing saturation.
- Verify bounded queues.
- Verify resource limits.
- Observe overload behavior.
- Verify recovery after demand decreases.

The objective is not necessarily to process every
observation successfully under unlimited demand.

Verify that overload follows the declared policy.

Do not introduce unbounded buffering merely to obtain
higher measured acceptance rates.

Do not stress real external services without explicit
authorization and an appropriate resource budget.

## 25. Burst Testing

Market-data observations may arrive in concentrated bursts.

Use controlled arrival patterns to investigate:

- Temporary queue accumulation.
- Tail latency.
- Processing delays.
- Backpressure.
- State freshness.
- Recovery after bursts.

Illustrative workload:

~~~text
Ordinary load
     |
Short high-intensity burst
     |
Return to ordinary load
     |
Verify queue and latency recovery
~~~

Report burst magnitude, duration, and recovery behavior.

Average throughput alone may conceal significant
short-duration processing delays.

## 26. Soak Testing

Use sustained execution to investigate long-running behavior.

Potential objectives include:

- Memory growth.
- Resource leakage.
- Numerical drift.
- State accumulation.
- Connection stability.
- Long-running throughput.
- Latency degradation.
- Repeated recovery behavior.

Establish an explicit execution duration and resource budget.

Collect relevant measurements periodically rather than
retaining unnecessary per-observation diagnostics.

Do not make prolonged soak tests part of ordinary
development verification.

## 27. Scalability Testing

Measure behavior as workload size or computational resources
increase.

Potential dimensions include:

- Worker count.
- Instrument count.
- Stream count.
- Order-book depth.
- Dataset size.
- Feature count.
- Queue capacity.
- Component state size.

For parallel processing of equivalent work:

~~~text
speedup(n) = duration(1) / duration(n)

parallel_efficiency(n) = speedup(n) / n
~~~

Where `n` is the comparable number of workers.

Distinguish computational scaling from improvements caused
by different workloads, caching, or reduced verification.

Report where additional resources cease producing
meaningful improvements.

## 28. Profiling

Use profiling to identify actual bottlenecks before
introducing substantial optimization complexity.

Applicable investigation categories include:

- CPU execution hotspots.
- Memory allocation.
- Cache behavior.
- Branch behavior.
- Synchronization.
- Lock contention.
- Thread scheduling.
- System calls.
- Filesystem access.
- Network processing.

Potential tools include:

| Tool | Purpose |
|---|---|
| Linux `perf` | CPU profiling and hardware counters |
| Flamegraphs | Aggregated execution-stack visualization |
| Heap profilers | Allocation and memory investigation |
| Runtime tracing | Scheduling and asynchronous behavior |
| Compiler-generated assembly | Inspection of critical compiled code |

Use existing tools where sufficient.

Inspect tool availability and applicable permissions.

Do not install system-wide profiling infrastructure or
modify host security settings without authorization.

Profiling results identify likely bottlenecks.
They do not independently establish performance improvements.

## 29. Statistical Interpretation

Performance measurements contain variation.

Use appropriate:

- Repeated measurements.
- Sample counts.
- Distribution summaries.
- Measures of variability.
- Confidence intervals where justified.
- Paired comparisons where applicable.

Do not assume that every recorded observation is statistically
independent.

Avoid drawing strong conclusions from small differences
within ordinary measurement variability.

Do not discard outliers without a documented reason.

For latency-sensitive systems, outliers may represent
precisely the behavior under investigation.

Distinguish measured improvement from an inconclusive
comparison.

## 30. Automated Parameter Optimization

Automated parameter search may be useful when several
configurations interact.

Potential dimensions include:

- Runtime configuration.
- Worker counts.
- Batch sizes.
- Queue capacities.
- Buffer capacities.
- Socket settings.
- Component parameters.

Before optimization:

1. Define the allowed search space.
2. Establish correctness constraints.
3. Define primary and secondary performance objectives.
4. Establish representative workloads.
5. Define trial and resource budgets.
6. Establish a baseline configuration.

Exclude invalid or unsupported configurations.

Validate selected configurations using independent
representative workloads or repeated measurements.

Do not select a configuration solely because it produced
the best isolated trial.

Use tools such as Optuna only when the size and interaction
of the search space justify automated optimization.

Keep parameter-optimization infrastructure separate from
ordinary component testing.

## 31. Performance Regression Testing

Introduce automated performance regression checks only
when measurement variability is sufficiently controlled.

Prefer deterministic resource guarantees where applicable.

Examples:

- No unexpected heap allocations after initialization.
- Bounded queue occupancy.
- No unnecessary buffer-capacity growth.
- Preserved algorithmic complexity.
- Required resource release.

Timing-based regression thresholds require representative
hardware, stable workloads, and justified tolerances.

Do not introduce arbitrary nanosecond thresholds into
ordinary portable unit tests.

Keep expensive performance regression campaigns separate
from ordinary correctness verification.

## 32. Dependency & Infrastructure Policy

Prefer existing project benchmarking tools and standard
language facilities.

Potential specialized tools include:

| Environment | Tool | Purpose |
|---|---|---|
| Rust | Criterion | Statistical microbenchmarking |
| Rust | `std::hint::black_box` | Optimization barrier |
| Python | `time.perf_counter_ns` | Elapsed-time measurements |
| Python | pyperf | Controlled Python benchmarking |
| Linux | `perf` | Profiling and hardware counters |
| Python | Optuna | Automated parameter optimization |

These tools are optional.

Do not introduce multiple benchmarking frameworks providing
equivalent functionality without justification.

Keep benchmarking dependencies separate from production
dependencies where supported.

Do not build a universal performance-testing platform
before actual repeated requirements justify it.

## 33. Benchmark Evidence

Retain sufficient evidence to reproduce important
performance comparisons.

Depending on the investigation, preserve:

- Benchmark configuration.
- Baseline and candidate revisions.
- Workload identity.
- Environment metadata.
- Raw measurements.
- Aggregated results.
- Profiling output.
- Correctness verification.
- Measurement limitations.

Use existing task evidence directories and result reports.

Do not permanently retain every successful benchmark
or generate extensive reports for trivial investigations.

Preserve detailed evidence when a performance claim
depends on it.

## 34. Verification Depth

| Scope | Appropriate Verification |
|---|---|
| Focused | Small targeted measurement or allocation check |
| Standard | Relevant correctness and bounded performance checks |
| Full | Broad applicable portable verification |
| Extended | Explicit benchmarks, profiling, load, stress, soak, or optimization campaigns |

Full portable verification does not independently authorize
extended performance workloads.

Select performance investigation depth according to the
optimization objective and expected execution cost.

## 35. Reporting

Report the relevant:

- Performance objective.
- Baseline and candidate implementations.
- Measurement boundaries.
- Workload characteristics.
- Build configuration.
- Execution environment.
- Sample counts.
- Latency and throughput distributions.
- Resource measurements.
- Observed improvements or regressions.
- Correctness verification.
- Measurement uncertainty.
- Remaining limitations.

Distinguish:

- Measured improvement.
- Theoretical improvement.
- Inconclusive result.
- Reduced functionality.
- Unverified performance claim.

Reuse existing task reports instead of introducing a
separate performance-reporting system.

## Core Principle

Measure the actual performance property under investigation.

Preserve correctness, compare equivalent workloads,
control meaningful environmental factors, and introduce
optimization complexity only when supported by evidence.
