# Benchmarking Implementation

## 1. Source Organization

Indicative logical structure:

    engine/
        shared/
            measurement/

    workshop/
        benchmarking/
            core/
            backends/
            workloads/
            runner/
            evidence/

        components/
            <family>/
                <component>/
                    implementations/
                    conformance/
                    benchmarks/

These are logical module boundaries, not mandatory independent Cargo crates.

## 2. Shared Measurement Infrastructure

Implement reusable measurement primitives within `engine/src/shared/measurement/`.

| Capability | Responsibility |
|---|---|
| Clock | Monotonic timing and elapsed-time measurement. |
| Counter | Event and operation counts. |
| Gauge | Current numerical observations. |
| Histogram | Bounded latency and measurement distributions. |
| Sampling | Selective observation measurement. |
| Statistics | Aggregation and statistical summaries. |

Reuse these primitives across Workshop, testing, Lab, Live and Spectra.

Use existing libraries where suitable, particularly HdrHistogram.

Support thread-local measurement without mandatory atomic operations or synchronization.

Keep measurement dependencies independently selectable.

Do not introduce mandatory measurement state or overhead into uninstrumented components.

## 3. Workshop Benchmarking Infrastructure

| Module | Responsibility |
|---|---|
| `core` | Benchmark definitions, parameters, measurement boundaries and result types. |
| `backends` | Integration with external measurement libraries. |
| `workloads` | Reusable workloads, fixture preparation and state initialization. |
| `runner` | Experiment execution and comparative evaluation. |
| `evidence` | Result normalization, provenance and PostgreSQL persistence. |

Workshop owns financial experiments and orchestration. External libraries own measurement mechanisms.

Do not implement custom statistical timing or profiling engines.

## 4. Backend Integration

Reuse previously identified resources:

- Criterion.rs.
- Divan.
- Gungraun.
- Linux perf.
- HdrHistogram.
- Metabench.

Investigate Metabench before implementing independent backend adapters.

Select libraries according to concrete measurement requirements.

Avoid redundant backend adoption and premature universal backend abstractions.

Keep benchmarking-specific dependencies outside production execution.

## 5. Reusable Benchmark Definitions

Define generic workloads exercising authoritative SDK interfaces.

A workload must be reusable across compatible implementations, numerical representations and configurations.

For example, one L2 order book workload should evaluate BTreeBook, DenseBook and SortedVecBook without duplicating financial workload logic.

Parameterize applicable:

- Input fixtures.
- Initial state.
- Operation distributions.
- Numerical representations.
- Component configuration.
- Workload size.
- Measurement boundaries.
- Arrival patterns.

Separate workload preparation from measured execution.

Reuse applicable conformance fixtures without coupling benchmark execution to conformance runners.

## 6. Integration with Testing and Observability

| Consumer | Reused infrastructure |
|---|---|
| Component testing | Workloads and measurement primitives. |
| Performance regression testing | Benchmark definitions and selected backends. |
| Workshop | Complete benchmarking infrastructure. |
| Live and Lab | Enabled operational measurement primitives. |
| Spectra | Measurement primitives and reusable computational workloads. |

Operational instrumentation belongs to `workshop/components/observability/`.

Production instrumentation must not depend on benchmark runners, experimental workloads or evidence persistence.

Disabled instrumentation must remain statically eliminable.

## 7. Existing Implementation Reuse

Inspect and reuse applicable MarketForge historical benchmarking infrastructure.

Preserve existing historical benchmarking commands and consumers.

Gradually consolidate equivalent measurement mechanisms into shared infrastructure where justified.

Do not rewrite existing benchmarking implementations solely for architectural uniformity.

## 8. Evidence Persistence

Reuse existing PostgreSQL infrastructure and the `workshop_benchmarking` schema.

Associate measurements with registered implementation revisions, configurations, conformance evidence, workloads, measurement backends and execution environments.

Keep large profiling artifacts and raw measurement files external to PostgreSQL.

Database operations must remain outside measured execution boundaries.

## 9. Implementation Order

1. Inspect existing measurement and benchmarking implementations.
2. Establish reusable shared measurement primitives.
3. Investigate Metabench and select initial measurement backends.
4. Implement reusable workloads alongside representative components.
5. Establish benchmark execution and comparative reporting.
6. Integrate PostgreSQL evidence persistence.
7. Expose structured performance evidence to Builder.

Develop infrastructure incrementally alongside concrete component implementations.

Follow `DESIGN.md` and `.agents/skills/testing/references/performance.md`.

Concrete interfaces, crate decomposition and final backend selection must emerge from representative implementations.
