# Benchmarking Design

## 1. Purpose

Establish reproducible performance evidence for contract-compatible component implementations, configurations and compositions.

Reuse established benchmarking libraries rather than implementing custom measurement engines.

Follow `.agents/skills/testing/references/performance.md` for measurement methodology, experimental controls and statistical interpretation.

## 2. Responsibility Separation

| Domain | Responsibility |
|---|---|
| SDK | Reusable benchmark interfaces where justified. |
| Contracts | Standardized workloads and measurement semantics. |
| Components | Implementation-specific benchmark definitions. |
| External libraries | Timing, statistics, profiling and measurement aggregation. |
| Workshop Benchmarking | Workload execution, backend integration and evidence management. |
| Conformance | Correctness and contractual admissibility. |
| Registry | Implementation discovery and evidence association. |
| Builder | Evidence-backed implementation and configuration selection. |

Benchmarking does not own automated optimization or composition generation.

## 3. Measurement Backends

Reuse previously identified resources.

| Resource | Application |
|---|---|
| [Criterion.rs](https://criterion-rs.github.io/book/) | Statistical timing, throughput, confidence intervals and regression detection. |
| [Divan](https://docs.rs/divan/) | Lightweight generic benchmarks and allocation profiling. |
| [Gungraun](https://docs.rs/gungraun/) | Instruction counts, simulated cache behavior and computational profiling. |
| [Linux perf](https://perf.wiki.kernel.org/) | Hardware counters, CPU profiling and scheduling observations. |
| [HdrHistogram](https://docs.rs/hdrhistogram/) | Event-level latency distributions and tail latency. |
| [Metabench](https://docs.rs/metabench/) | Multi-backend integration and consolidated reports. |

Investigate Metabench before developing custom backend integration.

Criterion and Divan have overlapping responsibilities. Adopt both only where justified.

Select measurement backends according to the benchmark objective.

Verify library compatibility, supported capabilities and integration requirements before adoption.

## 4. Benchmark Organization

| Level | Scope |
|---|---|
| Microbenchmark | Individual operations and algorithms. |
| Component | Complete component behavior. |
| Integration | Interaction between compatible components. |
| Pipeline | Complete composed execution path. |

Support shared contract-specific workloads and supplementary implementation-specific workloads.

Place component-specific benchmark definitions alongside their implementations.

Workshop Benchmarking owns integration and pipeline workloads.

Prefer ordinary generic Rust functions exercising concrete implementations through SDK contracts.

Keep workloads independent of measurement backends wherever practical.

## 5. Workload Definition

Each benchmark declares applicable:

- Contract and capability under evaluation.
- Input fixtures and initial state.
- Operation sequence and workload distribution.
- Implementation parameters.
- Measurement boundaries.
- Arrival model.
- Warm-up and measurement duration.
- Required correctness guarantees.

Reuse authentic exchange fixtures, recorded observations and controlled synthetic workloads.

Support parameterized workloads covering numerical representations, book sizes, price density, message sizes, batch sizes, stream counts and execution topology.

Separate fixture preparation, component construction, initialization and state restoration from measured execution unless explicitly included.

## 6. Measurement Dimensions

| Dimension | Metrics |
|---|---|
| Latency | Minimum, mean, percentiles, maximum, sample count. |
| Throughput | Completed observations or operations per unit time. |
| CPU | Cycles, instructions and utilization. |
| Memory | Allocations, allocated bytes, retained memory and peak consumption. |
| Cache | Cache misses and memory-access characteristics. |
| Communication | Queue occupancy, transfer latency and backpressure. |
| Scalability | Performance variation with workload and resource capacity. |
| Stability | Sustained-load behavior, bursts and resource growth. |

Measure only dimensions relevant to the selected objective.

Distinguish cold initialization, steady-state execution, recovery and shutdown.

Measure both latency and throughput where their interaction is significant.

Use open-loop arrival models where queueing and externally generated market-data arrivals must be represented.

Account for coordinated omission.

## 7. Comparative Validity

Compare implementations under equivalent:

- Financial semantics and contractual guarantees.
- Logical workloads and retained coverage.
- Measurement boundaries.
- Build configurations.
- Execution environments.
- Enabled integrity and instrumentation capabilities.

Establish applicable conformance before admitting results as comparative performance evidence.

Do not compare reduced-functionality configurations as equivalent implementations.

Distinguish native timing, simulated computational profiling and hardware-counter measurements.

Account for measurement-induced overhead.

Use repeated measurements and report statistical uncertainty.

Do not interpret inconclusive differences as performance improvements.

## 8. Static Specialization Verification

Where static composition claims to eliminate abstraction overhead, compare against equivalent direct-call or handwritten implementations.

Verify applicable:

- Disabled metadata elimination.
- Disabled instrumentation elimination.
- Static dispatch.
- Allocation-free execution.
- Removal of unnecessary conversions.
- Bootstrap resource elimination.
- Absence of unnecessary synchronization.

Use compiled-code inspection and appropriate comparative measurements.

Follow existing static specialization and compiled-code inspection references.

Do not infer zero overhead solely from successful compilation or generic specialization.

## 9. Performance Evidence

Reuse existing PostgreSQL infrastructure.

Persist structured results within the `workshop_benchmarking` schema.

Each result identifies applicable:

- Implementation and contract revisions.
- Conformance evidence.
- Resolved configuration and specialization.
- Workload and fixture revisions.
- Measurement backend and version.
- Measurement boundaries.
- Compiler, dependency and build configuration.
- Hardware and execution environment.
- Warm-up policy and sample count.
- Observed metrics and statistical uncertainty.
- Execution timestamp and limitations.

Associate results with Registry implementation identities.

Store large raw measurements, profiling artifacts and detailed reports externally with reproducible references.

Preserve historical benchmark results.

Do not overwrite earlier measurements or generalize results beyond their verified applicability.

Expose structured, queryable performance profiles to Builder.

## 10. Production Isolation

Benchmarking dependencies must remain outside SDK Core and ordinary production execution.

Prefer external measurement where sufficient.

Use compile-time instrumentation only where internal measurement boundaries require it.

Do not impose mandatory timing hooks, benchmark contexts, measurement collectors or reporting infrastructure.

Production instances must not require access to benchmarking databases.

## 11. Implementation Strategy

1. Investigate Metabench and existing MarketForge benchmarking infrastructure.
2. Establish representative generic component workloads.
3. Integrate the selected statistical timing backend.
4. Introduce allocation, instruction and hardware-counter measurements where required.
5. Establish event-level latency and pipeline measurements.
6. Persist structured performance evidence in PostgreSQL.
7. Associate performance profiles with Registry and Conformance.
8. Expose queryable evidence to Builder.

Develop benchmarking capabilities alongside representative components.

Do not require every backend or measurement category for every component.

Do not introduce a universal benchmarking framework prematurely.
