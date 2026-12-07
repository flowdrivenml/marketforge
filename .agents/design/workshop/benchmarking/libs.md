# Benchmarking Resources

Reuse established benchmarking and profiling tools rather than developing measurement infrastructure from scratch.

## Criterion.rs

- Resource: https://bheisler.github.io/criterion.rs/book/
- Purpose: Statistical microbenchmarking.
- Provides:
  - Warm-up and adaptive sampling.
  - Execution-time statistics.
  - Confidence intervals.
  - Statistical regression detection.
  - Parameterized benchmarks.
  - Throughput measurements.
  - Comparative reports and visualization.
- Application: Individual operations, algorithms, data structures and component implementations.
- Development benefit: Avoid implementing statistical benchmarking and regression analysis infrastructure.

## Divan

- Resource: https://docs.rs/divan/
- Purpose: Lightweight statistical microbenchmarking.
- Provides:
  - Benchmark execution and sampling.
  - Parameterized and generic benchmarks.
  - Execution-time statistics.
  - Throughput measurements.
  - Allocation profiling.
  - Compiler optimization barriers.
- Application: Individual operations, algorithms, data structures and component implementations.
- Development benefit: Avoid implementing custom microbenchmarking infrastructure.

## Gungraun

- Resource: https://docs.rs/gungraun/
- Purpose: Instrumented computational profiling using Valgrind.
- Provides:
  - Executed instruction counts.
  - Simulated cache measurements.
  - Computational regression detection.
  - Comparative profiling.
- Application: Algorithm selection, memory-layout optimization and compiler optimization.
- Development benefit: Avoid implementing Valgrind integration and computational profiling infrastructure.
- Limitation: Instrumented execution does not represent native execution latency.

## Linux perf

- Resource: https://perf.wiki.kernel.org/
- Purpose: Native hardware and operating-system performance profiling.
- Provides:
  - CPU cycles.
  - Retired instructions.
  - Hardware cache misses.
  - Branch mispredictions.
  - Context switches.
  - CPU migrations.
  - Page faults.
  - Hardware-dependent performance counters.
- Application: Components, complete pipelines, execution topologies, scheduling and hardware optimization.
- Development benefit: Access hardware performance counters without implementing custom Linux performance monitoring infrastructure.

## HdrHistogram

- Resource: https://docs.rs/hdrhistogram/
- Purpose: Efficient recording and analysis of measurement distributions.
- Provides:
  - Configurable numerical precision.
  - Bounded-size histogram storage with preconfigured ranges.
  - Percentile calculations.
  - Histogram aggregation.
  - Latency distribution analysis.
- Application: Component latency, network ingress, pipeline execution and end-to-end latency.
- Development benefit: Avoid implementing custom histogram storage, aggregation and percentile calculation.
- Limitation: Timestamp acquisition and measurement instrumentation remain MarketForge responsibilities.

## Metabench

- Resource: https://docs.rs/metabench/
- Purpose: Unified integration of multiple benchmarking and profiling backends.
- Provides:
  - Common benchmark registration.
  - Criterion integration.
  - Gungraun integration.
  - Linux perf integration.
  - Allocation tracking.
  - Intel VTune integration.
  - Consolidated JSON and Markdown reporting.
- Application: Multidimensional performance evaluation through shared benchmark definitions.
- Development benefit: Reduce backend integration, orchestration and report normalization code.
- Limitation: Backend support and measurement-boundary restrictions. The previously reviewed API requires Criterion registration and does not support Divan.

## Measurement Coverage

| Measurement                    | Resources               |
|--------------------------------|-------------------------|
| Statistical execution timing   | Criterion, Divan        |
| Statistical regression analysis| Criterion               |
| Throughput                     | Criterion, Divan        |
| Allocation profiling           | Divan, Metabench        |
| Instruction-level profiling    | Gungraun, Linux perf    |
| Simulated cache behaviour      | Gungraun                |
| Hardware performance counters  | Linux perf              |
| Scheduling characteristics     | Linux perf              |
| Latency distributions          | HdrHistogram            |
| Tail latency                   | HdrHistogram            |
| Multi-backend integration      | Metabench               |
| Consolidated reporting         | Metabench               |

## Architectural Considerations

- Workshop owns benchmark definitions, workloads, orchestration, results and provenance.
- External libraries provide reusable measurement infrastructure.
- Benchmark workloads should be reusable across compatible implementations.
- Measurement backends should remain replaceable.
- Measurement mechanisms should be selected according to benchmark objectives.
- Correctness verification must remain independent of performance evaluation.
- Instrumentation overhead must be evaluated.
- Criterion and Divan have overlapping responsibilities.
- Metabench may eliminate significant backend integration work but introduces dependency and measurement constraints.

Final library selection and concrete integration remain TBD.
