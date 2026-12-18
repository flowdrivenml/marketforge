# Metrics and Instrumentation

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Observability |
| Responsibility | Performance measurement, operational diagnostics and instance health. |
| Configuration | Independently selectable metrics at instance creation. |
| Implementation | Statically specialized instrumentation policies. |

Do not introduce Grafana, Prometheus, dedicated metrics servers or mandatory telemetry infrastructure.

Instrumentation must remain independent of financial processing semantics.

## 2. Metric Inventory

| Domain | Available metrics |
|---|---|
| Transport | Received/transmitted messages, bytes, connection latency, disconnects, reconnects. |
| Heartbeat | Round-trip latency, missed responses, liveness failures. |
| Classification | Processing latency, throughput, classification failures. |
| Decoding | Processing latency, throughput, decoding failures. |
| Normalization | Transformation latency, conversion failures. |
| Order book | Mutation latency, query latency, retained levels, memory consumption. |
| Integrity | Duplicates, regressions, discontinuities, rejected observations, coverage violations. |
| Recovery | Attempts, successes, failures, recovery duration, recovered observations. |
| Merge | Processing latency, buffered observations, waiting time, late observations. |
| Convert | Conversion latency, reference age, conversion failures. |
| Analytics / Spectra | Calculation latency, throughput, state size. |
| Decision | Decision latency, generated signals. |
| Execution | Submission latency, acknowledgment RTT, rejections, fills. |
| Communication | Queue occupancy, transfer latency, backpressure, dropped messages. |
| Bootstrap | Replay throughput, initialization duration, catch-up backlog. |
| Recording | Encoding latency, write throughput, commitment latency, storage consumption. |
| System | CPU utilization, RSS, thread utilization, context switches. |
| Health | Connectivity, readiness, financial state validity, processing progress. |

The inventory is extensible. Implement metrics alongside their corresponding components.

## 3. Metric Selection

Every metric must be independently configurable at instance creation.

Do not require enabling instrumentation for an entire component to measure one specific operation.

Support configuration by:

- Component instance.
- Metric identifier.
- Measurement frequency.
- Sampling policy.
- Aggregation policy.
- Reporting interval.
- Output destination.

Builder resolves enabled metrics before compilation.

Runtime metric toggling remains deferred.

## 4. Measurement Implementations

| Implementation | Responsibility |
|---|---|
| Disabled | Zero-sized policy without measurement state. |
| Counter | Event and failure frequencies. |
| Gauge | Current resource or state measurements. |
| Histogram | Bounded statistical distribution measurement. |
| Sampled timing | Measure selected observations. |
| Full timing | Measure every applicable observation. |

Support interchangeable measurement implementations through SDK contracts.

Use thread-local, non-atomic counters where ownership permits.

Preallocate histogram storage.

Do not retain unbounded individual measurement observations.

## 5. Latency Semantics

Support independently selectable component-level and end-to-end measurement points.

Distinguish:

- Exchange event timestamp.
- Local message reception.
- Processing start and completion.
- Inter-thread transfer.
- Decision generation.
- Order submission.
- Exchange acknowledgment.

Use monotonic clocks for local elapsed-time measurements.

Exchange timestamp comparisons require synchronized clocks and explicit timestamp semantics.

Do not interpret exchange-to-reception delay as pure network latency.

Support configurable statistical summaries, including observation count, minimum, maximum, mean, p50, p95, p99 and p99.9.

Preserve sampling configuration and measurement units in reported results.

## 6. Reporting and Logging

Separate metric collection from aggregation and reporting.

Support independently selectable:

- Periodic terminal summaries.
- Structured JSONL metrics files.
- Structured diagnostic logs.
- Instance health status files.
- Shutdown summaries.

Logging must be independently configurable by component, severity and event category.

Avoid synchronous filesystem operations, string formatting and reporting work within latency-sensitive processing.

System resource measurements should execute outside the financial hot path wherever possible.

The [offline C04 implementation](../../../../engine/src/live/operational.rs)
reports per-session frame and row counts with independently selectable
lifecycle diagnostics and status files. The [Live guide](../../../../engine/src/live/README.md#selecting-diagnostics)
defines its loss, shutdown and freshness semantics. This is a bounded
operational selection. Broader metric families still depend on their
owning components. Reporting tests establish behavior only.

## 7. Operational Health

Expose applicable instance health information:

- Process liveness.
- Connectivity status.
- Initialization readiness.
- Financial state validity.
- Processing progress.
- Degraded or failed capabilities.

Support external manual supervision without requiring dedicated monitoring infrastructure.

Distinguish an operational process from an instance holding valid financial state.

Disabling health instrumentation must not disable mandatory financial validity checks.

## 8. Static Specialization

Disabled metrics must introduce no additional:

- Storage.
- Clock reads.
- Counter increments.
- Runtime branches.
- Histogram updates.
- Allocations.
- Synchronization.
- Logging or reporting operations.

Use generic instrumentation policies and zero-sized disabled implementations.

Do not impose unconditional Send, Sync or synchronization requirements.

Builder resolves instrumentation ownership and execution topology.

## 9. Verification

Verify measurement correctness, sampling behavior, aggregation semantics and reporting consistency.

Benchmark instrumentation overhead independently for each measurement implementation.

Compare otherwise equivalent instances with instrumentation enabled and disabled.

Use compiled-code inspection to verify elimination of disabled instrumentation.

Measure enabled instrumentation costs explicitly, including their effects on tail latency and throughput.

Disabled instrumentation must preserve equivalent steady-state performance within measurement uncertainty.