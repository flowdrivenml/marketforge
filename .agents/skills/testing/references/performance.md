# Performance Testing & Benchmarking

## 1. Execution Policy

Establish computational efficiency, latency, throughput, resource consumption, and performance stability through reproducible, representative, controlled measurements.

Define the engineering objective, primary metric, secondary metrics, and measurement scope before execution. Select the smallest investigation capable of answering the performance question.

Establish correctness before comparing performance:

~~~text
Authoritative contract → Reference implementation
    → Candidate implementation → Conformance
    → Differential verification → Performance comparison
~~~

Optimizations must preserve required financial semantics and behavioral guarantees. Configurations disabling validation, recovery, telemetry, or other functionality constitute distinct operational profiles, not equivalent implementations.

Distinguish measured improvements, theoretical expectations, correctness, and environmental variation.

### Verification Depth

| Scope | Application |
|---|---|
| Focused | Targeted measurement or allocation check |
| Standard | Relevant correctness and bounded performance checks |
| Full | Broad applicable portable verification |
| Extended | Explicit benchmarking, profiling, load, stress, soak, or optimization campaigns |

Full portable verification does not authorize extended performance workloads. Establish appropriate execution and resource budgets.

## 2. Benchmark Selection

| Category | Measurement objective |
|---|---|
| Microbenchmark | Individual operation or algorithm |
| Component | Complete component execution |
| Pipeline | Integrated processing path |
| Throughput | Completed processing capacity |
| Latency | Duration between defined boundaries |
| Allocation | Dynamic memory behavior |
| Load | Representative demand |
| Stress | Saturation and overload behavior |
| Burst | Concentrated arrivals and recovery |
| Soak | Sustained operational stability |
| Scalability | Response to increasing workload/resources |
| Profiling | Computational bottlenecks |

Do not require every category for every component.

### Microbenchmarks

Isolate operations such as parsing, tick indexing, order-book insertion/removal, best-price lookup, rolling statistics, event comparisons, serialization, buffer manipulation, and specialized decoding.

Prepare fixtures outside the measured region unless fixture construction is the objective. Prevent compiler elimination using appropriate optimization barriers.

Distinguish individual operation latency from average cost derived through batching. Batched timings do not establish individual latency distributions.

### Component Benchmarks

Exercise actual production interfaces with representative inputs, message sizes, configurations, state transitions, operating conditions, and relevant boundary cases.

Do not restrict measurements to unrepresentatively inexpensive inputs. Separate initialization from steady-state execution.

### Pipeline Benchmarks

Compare applicable synchronous calls, static single-threaded pipelines, worker groups, bounded asynchronous boundaries, dedicated inference workers, and batch configurations.

Require equivalent logical workloads and declared contracts. Measure end-to-end latency and throughput; add stage measurements when informative.

Do not introduce permanent production instrumentation solely for benchmarking.

## 3. Measurement Boundaries & Metrics

Define explicit start/end boundaries for every measurement.

Representative Live pipeline:

~~~text
Local reception → TLS/WebSocket → Native message
    → Parsing → Canonical observation → Order book
    → Features → Strategy → Decision
~~~

Applicable boundaries include individual stages, queue insertion-to-consumption, complete local receive-to-decision, and historical input-to-committed-publication.

Declare inclusion/exclusion of initialization, allocation, serialization, validation, logging, and I/O. Never compare different boundaries as equivalent measurements.

| Metric | Measurement |
|---|---|
| Latency | Elapsed duration |
| Throughput | Completed work per unit time |
| CPU utilization/time | Processor consumption |
| Allocation count/bytes | Dynamic allocation behavior |
| Peak memory | Maximum observed consumption |
| Queue occupancy | Pending workload |
| Dropped observations | Unprocessed observations under declared policy |
| Jitter | Timing variability |

Distinguish message, trade, logical-event, order-book-update, feature-observation, row, and byte throughput. Native exchange messages may contain multiple logical events.

### Latency

Report applicable minimum, p50, p90, p95, p99, p99.9, maximum, and sample count.

Select percentiles according to operational requirements and statistical support. Small samples cannot establish reliable extreme-tail behavior; 1,000 observations provide limited evidence for p99.9.

Avoid unsupported percentile precision and exclusive reliance on averages. Tail latency is particularly relevant to downstream market-state freshness.

### Throughput

~~~text
throughput = completed_operations / elapsed_seconds
~~~

Declare completed-work units and measurement interval. Distinguish offered demand from completed throughput. Account for queue growth, rejection, and data loss.

### Latency–Throughput Interaction

Throughput maximization and latency minimization are distinct objectives. Batching may improve throughput while increasing individual observation latency.

Measure both when affected, including unloaded latency, representative-load latency, near-capacity tails, queueing delay, and burst behavior.

## 4. Workloads & Arrival Models

Select workloads according to the measurement objective.

| Workload | Application |
|---|---|
| Small synthetic | Isolated operation cost |
| Representative synthetic | Controlled computational characteristics |
| Captured messages | Realistic native-message complexity |
| Recorded replay | Representative market-data processing |
| Generated extreme | Numerical/structural worst cases |
| Sustained workload | Long-running resource and timing behavior |

Record applicable observation count, message sizes, streams, instruments, order-book depth, update distribution, numerical representation, state size, arrival pattern, and invalid-input proportion.

Disclose material workload differences between comparisons.

### Arrival Models

| Model | Semantics | Application |
|---|---|---|
| Closed-loop | Generate work following completion | Isolated operations, sequential execution, processing capacity |
| Open-loop | Generate work according to independent arrival schedule | Market-data arrivals, queueing, bursts, sustained load, overload |

Closed-loop workloads may underrepresent delays because arrivals cease while processing stalls.

Account for coordinated omission when measuring independently arriving workloads. Record scheduled arrivals, actual injection times, and completion times where applicable.

Report injection delays and missed observations rather than silently excluding them.

### Initialization & Warm-Up

Separate cold initialization from steady-state execution.

Applicable initialization costs include allocation, runtime initialization, component construction, historical bootstrap, cache population, connection establishment, TLS handshake, and model loading.

Declare warm-up policy and measured interval. Do not discard unfavorable observations retrospectively as warm-up. Measure cold-start behavior separately when operationally relevant.

## 5. Experimental Control & Comparative Methodology

Establish a baseline before claiming improvements.

Record baseline/candidate revisions, correctness status, workload identity, component parameters, measurement boundaries, build configuration, hardware, and execution environment.

Use repeated comparable measurements. Interleave baseline and candidate runs when environmental variation may materially affect results.

### Comparative Metrics

~~~text
latency_reduction   = (baseline - candidate) / baseline
throughput_increase = (candidate - baseline) / baseline
speedup             = baseline_duration / candidate_duration
~~~

Report ratios and percentages accurately. A 2× speedup corresponds to a 50% execution-time reduction for equivalent work.

Do not calculate relative improvement against zero or unavailable baselines.

### Environment

Control or record applicable:

- CPU model, architecture, core count, affinity, frequency behavior.
- Power configuration, thermal conditions, OS, background workloads.
- Available memory, NUMA placement, storage, network conditions.

Increase environmental control when expected differences are small. Do not require exhaustive metadata for trivial benchmarks.

Host tuning, system-wide configuration, CPU governors, scheduling priorities, and resource-limit modifications require authorized scope.

### Build Configuration

Benchmark intended production configurations. Record applicable compiler version, optimization level, target architecture/CPU features, LTO, codegen units, feature flags, PGO, debug assertions, telemetry, and dependency versions.

Do not compare optimized candidates with unoptimized baselines unless this difference is intentional and explicitly investigated.

Debug measurements are not production performance evidence. Preserve build reproducibility.

### Instrumentation & Clocks

Account for measurement-induced overhead: clock reads, logging, histogram updates, allocation tracking, profiling, state extraction, synchronization, serialization, and hardware counters.

Keep instrumentation outside measured boundaries where practical. Measure or estimate overhead when material, particularly for very small operations.

Compare instrumented/non-instrumented configurations separately when necessary. Prefer compile-time instrumentation selection; avoid unconditional hot-path telemetry.

Use appropriate monotonic clocks for elapsed durations. Distinguish wall-clock timestamps, monotonic durations, CPU time, and hardware cycles.

Never derive elapsed processing time from unrelated or unsynchronized clocks. Account for clock resolution, read overhead, thread migration, processor behavior, and architecture-specific cycle interpretation.

Report measurement mechanisms when relevant.

## 6. Allocation & Resource Verification

Measure applicable allocations per observation, reallocations, allocated bytes, deallocations, peak live allocations, buffer-capacity growth, and steady-state allocation behavior.

Separate initialization allocations from ordinary execution. Require allocation-free steady-state operation only when explicitly declared by the component contract.

Isolate allocator measurements from unrelated threads and test activity. Measure allocation behavior separately when instrumentation distorts timing.

Investigate applicable:

- Peak resident memory, live allocated memory, reserved capacity.
- Buffer/queue capacities and retained state.
- File descriptors, worker threads, asynchronous tasks.
- Temporary storage and resource release.

Allocation volume, live allocations, reserved capacity, and RSS represent distinct properties. Increasing RSS alone does not establish a memory leak.

Verify resource growth against workload size and declared operating bounds.

## 7. Load, Stress, Burst, Soak & Scalability

### Load

Exercise representative arrival rates, instruments, streams, subscriptions, state sizes, and concurrent workloads.

Verify completed throughput, latency distributions, queue occupancy, CPU/memory consumption, data completeness, and error behavior against operating requirements.

### Stress

Investigate saturation, bounded queues, resource limits, overload policies, and recovery after demand decreases.

Successful overload handling does not necessarily require processing every observation under unlimited demand.

Do not introduce unbounded buffering to improve measured acceptance rates. Stressing real external services requires explicit authorization and resource budgets.

### Burst

Generate controlled concentrated arrivals:

~~~text
Ordinary load → High-intensity burst → Ordinary load
    → Verify queue, state-freshness, and latency recovery
~~~

Measure temporary queue accumulation, tail latency, processing delays, backpressure, and recovery.

Report burst magnitude, duration, and recovery behavior. Average throughput may conceal transient delays.

### Soak

Investigate sustained memory growth, resource leakage, numerical drift, state accumulation, connection stability, throughput, latency degradation, and repeated recovery.

Declare duration and resource budget. Collect relevant periodic measurements instead of unnecessary per-observation diagnostics.

Prolonged soak tests are not ordinary development verification.

### Scalability

Vary applicable worker count, instruments, streams, order-book depth, dataset size, feature count, queue capacity, and component state size.

For equivalent parallel work:

~~~text
speedup(n)             = duration(1) / duration(n)
parallel_efficiency(n) = speedup(n) / n
~~~

Here, `n` denotes comparable worker count.

Distinguish computational scaling from workload changes, caching, or reduced verification. Report saturation and diminishing returns.

## 8. Profiling & Statistical Interpretation

Profile actual bottlenecks before introducing substantial optimization complexity.

Investigate CPU hotspots, allocations, cache/branch behavior, synchronization, lock contention, scheduling, system calls, filesystem access, and network processing.

| Tool/Technique | Application |
|---|---|
| Linux `perf` | CPU profiling and hardware counters |
| Flamegraphs | Aggregated execution stacks |
| Heap profilers | Allocation/memory behavior |
| Runtime tracing | Scheduling and asynchronous execution |
| Compiler-generated assembly | Critical compiled instructions |

Inspect available tools and permissions. Do not install system-wide profiling infrastructure or modify host security settings without authorization.

Profiling identifies likely bottlenecks; it does not independently establish performance improvements.

### Statistical Interpretation

Use appropriate repeated measurements, sample counts, distributions, variability measures, confidence intervals, and paired comparisons.

Do not assume statistical independence between observations. Avoid strong conclusions from differences within ordinary measurement variability.

Do not discard outliers without documented justification: latency outliers may represent precisely the behavior under investigation.

Distinguish measured improvements from inconclusive comparisons.

## 9. Automated Parameter Optimization

Use automated search only when parameter dimensionality and interaction justify it.

Potential dimensions: runtime configuration, worker counts, batch sizes, queue/buffer capacities, socket settings, and component parameters.

Before optimization:

1. Define the allowed search space.
2. Establish correctness constraints.
3. Define primary/secondary performance objectives.
4. Establish representative workloads.
5. Define trial/resource budgets.
6. Establish a baseline configuration.

Exclude invalid and unsupported configurations.

Validate selected configurations using independent representative workloads or repeated measurements. Do not select solely on the best isolated trial.

Use tools such as Optuna selectively. Keep optimization infrastructure separate from ordinary component testing.

## 10. Performance Regression & Tooling Policy

Introduce automated performance regressions only when measurement variability is sufficiently controlled.

Prefer deterministic resource guarantees:

- No unexpected steady-state allocations.
- Bounded queue occupancy.
- No unnecessary buffer-capacity growth.
- Preserved algorithmic complexity.
- Required resource release.

Timing thresholds require representative hardware, stable workloads and justified tolerances. Never introduce arbitrary nanosecond thresholds into portable unit tests.

Keep expensive regression campaigns separate from ordinary correctness verification.

### 10.1 Reusable Benchmark Infrastructure

Reuse established measurement libraries rather than implementing benchmarking engines from scratch.

Workshop owns domain-specific benchmark definitions, workloads, orchestration, results and provenance.

External libraries provide reusable timing, statistical analysis, profiling, measurement aggregation and reporting mechanisms.

Define benchmark workloads independently of measurement backends where practical.

Prefer generic benchmark suites exercising concrete implementations through authoritative component interfaces.

Do not require production components to implement benchmark-specific interfaces or depend on measurement infrastructure.

### 10.2 Benchmarking Resources

| Resource | Purpose | Capabilities |
|---|---|---|
| [Criterion.rs](https://criterion-rs.github.io/book/) | Statistical microbenchmarking | Warm-up, adaptive sampling, confidence intervals, parameterized benchmarks, throughput, regression detection, comparative reports and visualization. |
| [Divan](https://docs.rs/divan/) | Lightweight microbenchmarking | Parameterized and generic benchmarks, statistical timing, throughput, optimization barriers and allocation profiling. |
| [Gungraun](https://docs.rs/gungraun/) | Computational profiling | Valgrind-based instruction counts, simulated cache/branch behaviour, heap profiling, computational regression analysis and supported Linux perf integration. |
| [Linux perf](https://perf.wiki.kernel.org/) | Native hardware and OS profiling | CPU cycles, retired instructions, hardware cache misses, branch mispredictions, context switches, CPU migrations, page faults and hardware-dependent counters. |
| [HdrHistogram](https://docs.rs/hdrhistogram/) | Measurement distributions | Configurable precision, percentile calculations, histogram aggregation and bounded storage when configured without automatic resizing. |
| [Metabench](https://docs.rs/metabench/) | Multi-backend integration | Criterion, Gungraun, allocation tracking, Linux perf, Intel VTune and consolidated JSON/Markdown reports. |

Additional resources:

| Resource | Purpose |
|---|---|
| `std::hint::black_box` | Best-effort compiler optimization barrier. |
| `time.perf_counter_ns` | Python monotonic elapsed-time measurement. |
| pyperf | Controlled Python benchmarking. |
| Optuna | Automated parameter optimization. |

### 10.3 Backend Selection

| Measurement objective | Candidate resources |
|---|---|
| Statistical execution timing | Criterion, Divan. |
| Statistical regression detection | Criterion. |
| Throughput | Criterion, Divan. |
| Allocation profiling | Divan, Metabench, Gungraun/DHAT. |
| Instruction-level profiling | Gungraun, Linux perf. |
| Simulated cache behaviour | Gungraun. |
| Hardware performance counters | Linux perf. |
| Scheduling characteristics | Linux perf. |
| Event-level latency distributions | HdrHistogram. |
| Tail latency | HdrHistogram. |
| Multi-backend integration | Metabench. |
| Consolidated reporting | Metabench. |

Select backends according to measurement objectives, required guarantees, environment and measurement boundaries.

Criterion and Divan have overlapping responsibilities. Avoid adopting redundant frameworks without concrete justification.

### 10.4 Backend Limitations

- Criterion and Divan microbenchmark results do not inherently establish individual event latency distributions.
- Divan allocation instrumentation affects timing and may exclude allocations performed by unmanaged threads.
- Valgrind-instrumented Gungraun execution does not represent native execution latency.
- Linux perf counter availability, accuracy and permissions depend on hardware and operating-system configuration.
- HdrHistogram does not acquire timestamps. Clock selection, measurement boundaries and instrumentation remain MarketForge responsibilities.
- HdrHistogram requires explicit range, precision, resizing and out-of-range policies. Never silently clamp or discard tail observations.
- Metabench introduces backend-specific registration, measurement-boundary and platform constraints.
- Metabench currently integrates Criterion rather than Divan. Verify registration requirements and supported backends against the selected version before adoption.

Do not compare metrics from different measurement mechanisms as equivalent without establishing compatible semantics.

Evaluate instrumentation overhead and distinguish native timing, simulated computational measurements and hardware-counter observations.

### 10.5 Abstraction Overhead Verification

Where static specialization is intended to eliminate component abstraction costs, compare against an equivalent direct-call or handwritten implementation.

Control:

- Contracts and observable behaviour.
- Input representations and workload.
- State representation.
- Compiler configuration and features.
- Measurement boundaries.
- Initialization and warm-up.

Measure applicable latency, throughput, instruction counts, allocations and cache behaviour.

Use compiled-code inspection where necessary to identify remaining indirection or unnecessary operations.

Do not infer zero abstraction overhead from static dispatch or successful compilation alone.

### 10.6 Dependency and Adoption Policy

Prefer existing project tools and standard facilities.

Evaluate candidate libraries against:

- Measurement coverage and correctness.
- Runtime and instrumentation overhead.
- Reusable workload support.
- Backend integration complexity.
- Machine-readable result availability.
- Dependency and toolchain compatibility.
- Maintenance and platform requirements.

Metabench warrants investigation because it may substantially reduce backend integration, orchestration and report-normalization work.

Specialized tools remain optional until concrete requirements justify adoption.

Keep measurement backends replaceable where practical. Separate development and benchmarking dependencies from production execution.

Do not implement universal benchmarking infrastructure before representative component experiments establish its requirements.

Final library selection and concrete integration remain TBD.

## 11. Evidence & Reporting

Retain sufficient evidence to reproduce material performance claims.

Report applicable:

- Objective and baseline/candidate revisions.
- Measurement boundaries and workload characteristics.
- Component parameters and correctness verification.
- Build configuration and execution environment.
- Measurement mechanism, warm-up policy, sample counts.
- Latency distributions, throughput, and resource measurements.
- Comparative improvements/regressions and statistical uncertainty.
- Reduced guarantees, missing prerequisites, and limitations.

Preserve relevant benchmark configurations, raw measurements, aggregates, profiling output, environment metadata, and correctness evidence.

Distinguish:

- Measured improvement.
- Theoretical improvement.
- Inconclusive comparison.
- Reduced functionality.
- Unverified performance claim.

Reuse existing task evidence directories and reports. Avoid permanent retention of every successful benchmark, extensive reporting for trivial investigations, or independent reporting infrastructure.

## Core Invariant

Measure the actual performance property under investigation.
Preserve correctness, compare equivalent workloads, control
material environmental factors, and introduce optimization
complexity only when supported by evidence.
