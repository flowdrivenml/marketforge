# 10 — Performance and Observability

## 1. Status

Status: Architectural reference — deferred implementation.

Static performance infrastructure must reuse the completed MarketForge
metrics, resource accounting, benchmarking and operational inspection
mechanisms.

Performance instrumentation must be considered throughout preceding
Static milestones rather than introduced retrospectively.

This milestone consolidates instrumentation, profiling, benchmarking,
bottleneck identification and evidence-driven optimization across the
complete compiled execution topology.

Architectural references:

```text
.agents/live/resource-management.md
.agents/live/static/05 — Static Processing Graph.md
.agents/live/static/05.1 — Dedicated Static TUI.md
.agents/live/static/08 — Resource and Exchange Quota Management.md
.agents/research-and-development/README.md
```

Inspect the completed implementation before establishing additional
instrumentation interfaces.

No performance improvement is assumed until demonstrated through
representative measurements.

---

## 2. Objective

Static must provide maximum practical control over execution performance
while making the cost of individual building blocks and communication
relationships observable.

The instrumentation architecture should answer:

- Where does latency originate?
- Which components limit sustained throughput?
- Which queues accumulate observations?
- Which components consume the most computational resources?
- Which execution boundaries introduce unnecessary overhead?
- Which optional capabilities affect performance?
- Which configuration produces the best results for a particular workload?
- How does Static compare with equivalent Dynamic Live execution?

The architecture must support both detailed performance investigation
and minimal-overhead execution.

Users who do not require instrumentation should not continuously pay
for its computational cost.

---

## 3. Performance Dimensions

Performance must not be reduced to one aggregate latency measurement.

| Dimension | Responsibility |
|---|---|
| Acquisition latency | Native receipt and delivery |
| Processing latency | Computational execution duration |
| Queue residence | Time retained before downstream processing |
| Scheduling latency | Delay before execution becomes available |
| Synchronization latency | Waiting for required inputs or state |
| Publication latency | Output preparation and external delivery |
| Recording latency | Admission through applicable durable commitment |
| Throughput | Successfully processed observations per unit of time |
| Tail latency | Distribution of unusually slow operations |
| Resource consumption | CPU, memory, network, storage and accelerators |
| Initialization | Construction, recovery, Bootstrap and readiness |
| Stability | Sustained execution under representative workloads |

Low computational latency does not necessarily establish low
end-to-end latency.

High throughput does not independently establish financial correctness,
delivery completeness or acceptable tail latency.

---

## 4. Instrumentation Configuration

Instrumentation should be selected during execution-plan compilation
wherever practical.

Potential instrumentation levels include:

| Level | Intended behavior |
|---|---|
| Off | No optional performance instrumentation |
| Basic | Lightweight counters and operational measurements |
| Detailed | Component timing, queue measurements and latency distributions |
| Sampled | Detailed measurements for a configurable observation subset |
| Profiling | Explicit diagnostic execution intended for bottleneck investigation |

These categories are illustrative.

Users should be able to configure individual measurement domains
rather than rely exclusively on predefined instrumentation levels.

Potential controls include:

- Acquisition timing.
- Component execution timing.
- Communication timing.
- Queue residence measurements.
- Throughput counters.
- Latency histograms.
- Allocation diagnostics.
- Resource sampling.
- Native message tracing.
- Graph-level correlation.
- Metrics snapshot frequency.
- Metrics retention.
- External metrics publication.

The actual controls must reuse the completed MarketForge metrics
architecture.

---

## 5. Disabled Instrumentation

Disabled functionality must not introduce unnecessary:

- Clock observations.
- Histogram updates.
- Atomic counter operations.
- Diagnostic allocations.
- Reference-counting operations.
- Message correlation metadata.
- Diagnostic formatting.
- Background aggregation.
- Metrics publication tasks.
- Synchronization.

Where appropriate, use initialization-time implementation selection,
generic instrumentation interfaces or no-op implementations that can
be optimized by the Rust compiler.

Do not require every observation to evaluate numerous instrumentation
configuration switches.

However, avoid excessive specialization solely to eliminate
inexpensive branches.

Required financial timestamps, generation authority, lifecycle
notifications and correctness evidence must remain independent of
optional performance instrumentation.

Instrumentation disabled does not mean financial correctness disabled.

The actual cost of disabled instrumentation must be benchmarked.

---

## 6. Measurement Boundaries

Every measurable component should expose meaningful execution
boundaries corresponding to its actual responsibilities.

A representative linear path is:

```text
T0 — Application-level WebSocket receipt
        ↓
T1 — Protocol classification begins
        ↓
T2 — Native classification completes
        ↓
T3 — Financial normalization completes
        ↓
T4 — Financial integrity completes
        ↓
T5 — Downstream processing begins
        ↓
T6 — Financial computation completes
        ↓
T7 — Output admission completes
        ↓
T8 — External delivery or durable commitment
```

The actual boundaries depend on the compiled execution topology.

Potential measurements include:

```text
Protocol processing:        T2 - T1
Normalization:              T3 - T2
Integrity:                  T4 - T3
Downstream waiting:         T5 - T4
Financial computation:      T6 - T5
Output admission:           T7 - T6
Output completion:          T8 - T7
Complete observed path:     T8 - T0
```

These calculations are valid only when the timestamps describe
causally related operations and the indicated intervals contain
the corresponding work.

Where additional communication boundaries exist, measure their
residence and execution costs independently.

Do not report overlapping operations as independent additive
latency measurements.

---

## 7. Clock and Timestamp Semantics

Distinguish:

- Exchange event time.
- Exchange publication time.
- Local application receipt time.
- Local monotonic execution time.
- Operating-system receive time.
- Hardware network receive time.
- Financial effective time.
- Output availability time.

Use monotonic clocks for local elapsed-duration measurements.

Wall-clock comparisons with exchange timestamps may be affected by:

- Clock synchronization error.
- Exchange timestamp semantics.
- Network transmission.
- Exchange-side aggregation.
- Local transport buffering.
- Operating-system scheduling.

Exchange event time to application receipt time must not automatically
be described as pure network latency.

Application-level WebSocket receipt occurs after applicable network,
TLS and WebSocket processing.

It must not be presented as a hardware receive timestamp.

Preserve original receipt timestamps through applicable buffering and
component communication.

Do not replace receipt timestamps with downstream processing timestamps.

Cross-process measurements require an explicitly compatible clock
and correlation contract.

---

## 8. Component-Level Instrumentation

The component architecture should expose measurement boundaries for
both built-in and registered custom building blocks.

Potential component measurements include:

| Component | Measurements |
|---|---|
| WebSocket acquisition | Message rate, bytes, receipt and delivery latency |
| Native classification | Parsing, identity validation, demultiplexing |
| Normalization | Records processed, execution latency |
| Trade integrity | Identity validation, deduplication, accepted observations |
| Depth integrity | Sequence validation, state update latency |
| Recovery | Request, reconciliation and restoration duration |
| Merge | Input waiting, ordering and coordination latency |
| Convert | Reference access and conversion latency |
| Spectra | Feature computation and retained financial state |
| Custom component | Declared computational boundaries and resource consumption |
| Inference | Input preparation, execution and output transformation |
| Publisher | Serialization, admission and transport delivery |
| Recorder | Batch waiting, database operations and commitment |

Component timing must distinguish:

- Active computation.
- Waiting for input.
- Scheduling delay.
- Waiting for resources.
- Waiting for external services.
- Downstream backpressure.

Elapsed wall-clock duration must not automatically be interpreted
as CPU execution time.

A component waiting for a required funding observation is not
necessarily computationally slow.

---

## 9. Communication and Queue Measurements

The physical execution graph should expose applicable communication
costs.

Measure:

- Queue capacity.
- Current occupancy.
- High-water mark.
- Retained payload bytes.
- Admission duration.
- Queue residence time.
- Consumer processing rate.
- Producer delivery rate.
- Backpressure occurrences.
- Rejected or omitted observations.

Direct component relationships may not contain queues.

Inapplicable measurements must remain distinguishable from measured
zero-duration operations.

Queue measurements should identify where pressure originates and
how it propagates through the compiled graph.

Increasing queue capacity is not necessarily a performance improvement.

It may postpone resource exhaustion while increasing latency and
retained memory.

---

## 10. Latency Distributions

Latency measurements should support bounded statistical aggregation.

Applicable statistics include:

- Last observation.
- Minimum.
- Mean.
- Median.
- p90.
- p95.
- p99.
- p99.9.
- Maximum.
- Sample count.
- Observation count.
- Measurement interval.

Avoid retaining every individual latency observation indefinitely.

Investigate compatible bounded histogram implementations with
appropriate precision, range and aggregation cost.

Histogram configuration should account for:

- Measurement resolution.
- Expected latency range.
- Memory consumption.
- Concurrent updates.
- Snapshot overhead.
- Overflow behavior.

Percentiles must remain associated with their measurement population.

Do not average component percentiles to calculate graph-level
percentiles.

Do not add p99 measurements together and describe the result as
the complete execution path's p99 latency.

Graph-level latency distributions require measurements of actual
correlated execution paths.

Small sample populations and aggressive sampling must remain
visible when interpreting extreme percentiles.

---

## 11. Sampling and Aggregation

Detailed instrumentation may introduce significant overhead under
high-frequency financial workloads.

Support meaningful sampling policies where appropriate.

Potential approaches include:

- Measure every observation.
- Measure every Nth observation.
- Probabilistic sampling.
- Periodic detailed measurement windows.
- Explicit diagnostic sessions.

The sampling strategy must remain visible in measurement metadata.

Evaluate sampling bias, particularly for bursty financial workloads.

Avoid sampling policies that systematically exclude slow operations
or overload conditions.

Where practical, use component-local or execution-context-local
aggregation instead of unnecessary global synchronization.

Metrics snapshot collection should occur outside the ordinary
financial processing path wherever possible.

The implementation must measure the overhead of instrumentation
itself rather than assume that measurement is negligible.

---

## 12. Graph-Level Performance Correlation

A sophisticated Static graph may contain:

- Multiple independent acquisition sources.
- Fixed fan-in.
- Fixed fan-out.
- Stateful computational windows.
- Reference observations.
- Buffered communication.
- Aggregated outputs.
- Asynchronous publication.

Consequently, a universal linear end-to-end latency calculation
is insufficient.

For example:

```text
Trades ─── Normalization ─── Integrity ───┐
                                        │
Depth ──── Normalization ─── Integrity ──┼── Feature processor
                                        │          │
Funding ── Normalization ────────────────┘          ▼
                                               Inference
                                                   │
                                                   ▼
                                                 Output
```

An output may depend on several observations with different
availability times.

The measurement contract should distinguish:

- Triggering observation latency.
- Oldest contributing observation age.
- Latest contributing observation availability.
- Reference-state freshness.
- Input synchronization delay.
- Computational execution duration.
- Output delivery duration.

Do not subtract unrelated timestamps to manufacture a graph-level
latency measurement.

Correlation metadata should remain bounded.

Do not maintain unbounded per-observation lineage solely to provide
performance inspection.

Detailed correlation should remain optional.

---

## 13. Bottleneck Identification

The observability infrastructure should facilitate identification of
actual execution constraints.

| Observation | Potential investigation |
|---|---|
| Growing queue occupancy | Downstream service rate insufficient |
| High queue residence | Scheduling or processing backlog |
| High component execution latency | Computational bottleneck |
| Low throughput with low CPU usage | External waiting or synchronization |
| High CPU with low throughput | Parsing, allocation, contention or inefficient computation |
| Increasing resident memory | Retained state growth or allocation behavior |
| High tail latency | Bursts, scheduling, contention or resource interference |
| Slow recording completion | Database or storage bottleneck |
| Slow initialization | Historical preparation, replay or catch-up bottleneck |

These are investigative indicators, not automatic diagnoses.

The implementation should provide sufficient evidence to distinguish
possible causes.

Performance inspection should identify both:

- Individual expensive components.
- Critical execution paths across several components.

Optimize the actual limiting relationship rather than merely the
component with the highest isolated execution duration.

---

## 14. Resource Observability

Reuse the completed Resource Manager and operating-system resource
inspection infrastructure.

Expose applicable:

- CPU utilization.
- Per-thread utilization.
- Worker saturation.
- Context switches.
- CPU migrations.
- CPU affinity.
- Process resident memory.
- Accounted component state.
- Queue memory.
- Allocation activity.
- Network throughput.
- Socket pressure.
- Database connection usage.
- Storage throughput.
- GPU utilization and device memory where supported.

Distinguish requested, authorized, applied and consumed resources.

Component-level memory attribution may be approximate when
representations and allocation pools are shared.

Do not double-count shared retained resources.

Hardware performance counters, allocation tracing and detailed
profiling should remain explicit diagnostic capabilities rather
than mandatory production overhead.

Resource observation must remain separate from resource enforcement.

---

## 15. Native Feed Performance

Separate exchange observation resolution from local execution
performance.

```text
Exchange financial activity
        ↓
Native feed aggregation
        ↓
Exchange publication
        ↓
Network and transport
        ↓
Application receipt
        ↓
Static processing
        ↓
Output
```

Measure applicable:

- Configured nominal publication cadence.
- Observed message arrival distribution.
- Native batch size distribution.
- Financial record rate.
- Native message rate.
- Observed delivery delay.
- Internal processing latency.

A faster local implementation cannot recover observations that
the exchange never publishes.

Likewise, a faster limited-depth feed may provide a different
financial representation from a slower deeper feed.

Performance comparisons across native feed variants must preserve
these distinctions.

---

## 16. Throughput and Completeness

Throughput measurements must identify their observation units.

Distinguish:

```text
Native messages per second

Financial records per second

Accepted observations per second

Financial state updates per second

Derived observations per second

Published observations per second

Durably recorded observations per second
```

A native message may contain several hundred financial records.

A derived observation may summarize thousands of input observations.

Track applicable:

- Offered input population.
- Received population.
- Accepted population.
- Duplicate population.
- Rejected population.
- Processed population.
- Delivered population.
- Recorded population.
- Explicitly omitted population.

The relevant counters must be reconcilable according to the
selected financial and delivery contracts.

Throughput improvements obtained through silent observation loss
must be rejected.

---

## 17. Dedicated Static Ratatui Performance Inspection

The dedicated Static Ratatui interface is a mandatory subsystem
interface, as established in milestone 05.1.

It should expose performance information at several levels.

### Instance overview

```text
STATIC PERFORMANCE

Instance:       btc-microstructure
Execution:      Running
Instrumentation: Detailed

Input rate:     82,000 records/s
Processed:      82,000 records/s
CPU:            42%
Resident memory: 380 MiB

Backpressure:   None observed
Financial state: Ready
```

### Component inspection

```text
COMPONENT PERFORMANCE

Component               p50       p99       p99.9
─────────────────────────────────────────────────
Native classification    2 µs      8 µs      15 µs
Normalization            4 µs     12 µs      25 µs
Depth integrity          6 µs     20 µs      43 µs
Liquidity estimator     12 µs     35 µs      80 µs
Inference               24 µs     60 µs     140 µs
```

### Communication inspection

```text
COMMUNICATION

Relationship          Capacity   Occupancy   High-water
───────────────────────────────────────────────────────
Acquisition → Process     1024          12          180
Process → Recorder        4096         840         1200
Process → Publisher        512           0           40
```

All displayed values above are illustrative.

The interface should support:

- Logical graph inspection.
- Physical execution graph inspection.
- Component-level latency distributions.
- Communication boundary inspection.
- Resource consumption inspection.
- Effective performance configuration.
- Bottleneck investigation.
- Benchmark result comparison.
- Disabled capability inspection.

Disabled, unavailable and inapplicable measurements must remain
distinguishable.

Opening the TUI must not silently activate expensive instrumentation.

The central Python Forge TUI should launch the dedicated Static
Ratatui rather than duplicate its performance inspection functionality.

---

## 18. Metrics Snapshot Architecture

Performance inspection should consume bounded snapshots rather than
participate directly in financial processing.

```text
Financial execution
        │
        ▼
Enabled local instrumentation
        │
        ▼
Bounded metrics aggregation
        │
        ▼
Metrics snapshot
        │
        ├── Optional control API
        ├── Dedicated Ratatui
        └── Optional external metrics publication
```

Reuse existing MarketForge metrics and management interfaces
wherever compatible.

Snapshot frequency must be configurable independently from
financial observation frequency.

Avoid:

- Per-observation management API calls.
- TUI-driven financial hot-path queries.
- Unbounded metrics histories.
- Unnecessary serialization.
- High-cardinality metric populations.
- Contention between snapshot collection and financial execution.

External metrics publication should remain optional.

---

## 19. Benchmarking Architecture

Static requires a dedicated reproducible benchmark suite.

Distinguish:

| Benchmark category | Objective |
|---|---|
| Component | Isolated computational cost |
| Communication | Queue, ownership and delivery overhead |
| Acquisition | Native receipt-to-consumer latency |
| Graph | Complete compiled processing relationships |
| Output | Publication and recording completion |
| Saturation | Maximum sustainable workload |
| Burst | Temporary load spikes and backlog behavior |
| Sustained | Long-running stability |
| Initialization | Construction, recovery and Bootstrap |
| Multi-instance | Shared resource interference |

Reuse existing native fixtures, normalized financial datasets and
deterministic replay infrastructure.

Benchmarks must exercise production execution paths wherever
practical.

Do not establish Static performance exclusively through isolated
microbenchmarks that omit actual execution relationships.

Ordinary correctness tests should remain separate from
hardware-dependent performance acceptance measurements.

---

## 20. Benchmark Workload Design

Representative workload characteristics include:

- Native message size distribution.
- Trade batch size distribution.
- Depth update size distribution.
- Observation arrival rate.
- Bursty acquisition.
- Multiple financial inputs.
- Different publication frequencies.
- Shared and dedicated connections.
- Computationally expensive components.
- Slow downstream consumers.
- Recording pressure.
- Multiple independent Static instances.

Support controlled replay at different offered input rates.

For latency-sensitive benchmarks, investigate open-loop input
generation that does not simply slow down when the system under
test becomes overloaded.

Otherwise, backpressure and scheduling delays may be hidden by
the benchmark itself through coordinated omission.

Distinguish:

- Offered rate.
- Admitted rate.
- Sustained processed rate.
- Successfully delivered rate.
- Resource saturation.
- Explicit omissions and failures.

The objective is to identify the maximum sustainable workload
under the selected financial and delivery guarantees.

---

## 21. Dynamic Live Versus Static Comparison

Performance verification must isolate the effects of architectural
differences.

Representative comparison matrix:

| Configuration | Purpose |
|---|---|
| Dynamic Live shared acquisition | Existing baseline |
| Dynamic Live dedicated acquisition | Isolate connection topology |
| Static dedicated acquisition | Measure fixed native delivery |
| Static fixed shared acquisition | Measure compiled demultiplexing |
| Static direct processing | Measure removed routing and handoffs |
| Static bounded communication | Measure execution isolation trade-offs |
| Static shared financial state | Measure reduced state duplication |
| Static instrumentation enabled | Measure diagnostic overhead |
| Static instrumentation disabled | Measure minimal optional overhead |
| Static control API enabled and disabled | Measure management overhead |

Comparisons must preserve equivalent:

- Financial observation populations.
- Native feed semantics.
- Financial validation requirements.
- Computational algorithms.
- Output contracts.
- Delivery guarantees.
- Resource allocations.

Comparing native-only Static execution with integrity-validated
Dynamic Live execution does not establish an equivalent-operation
speedup.

Such measurements may describe different workload capabilities,
but must be reported accordingly.

---

## 22. Reproducibility

Every meaningful benchmark result should preserve applicable:

- Executable identity.
- Engine source revision.
- Registered component versions.
- Compiler version.
- Build profile and optimization settings.
- Hardware configuration.
- Operating-system and kernel configuration.
- CPU frequency and affinity settings.
- Resource allocations.
- Input dataset or fixture identity.
- Replay configuration.
- Compiled execution topology.
- Effective configuration.
- Instrumentation settings.
- Warm-up duration.
- Measurement duration.
- Sample population.
- Output completeness evidence.

Separate cold-start measurements from steady-state measurements.

Account for environmental variability, thermal behavior and shared
resource contention.

Repeat measurements where necessary.

Do not treat one favorable benchmark result as a stable performance
characteristic.

Benchmark artifacts should remain inspectable and comparable through
the future Research and Development environment.

---

## 23. Profiling and Optimization Methodology

Static development should follow an evidence-driven optimization
process.

```text
Establish correct execution
        ↓
Establish reproducible workload
        ↓
Measure baseline
        ↓
Profile limiting execution paths
        ↓
Identify actual bottleneck
        ↓
Implement targeted optimization
        ↓
Verify financial equivalence
        ↓
Repeat benchmark
```

Potential investigation areas include:

- Repeated native parsing.
- Unnecessary serialization.
- Excessive allocations.
- Redundant financial metadata resolution.
- Unnecessary financial state copying.
- Reference-counting overhead.
- Runtime dispatch.
- Queue synchronization.
- Task wakeups.
- Lock contention.
- Cache locality.
- CPU migration.
- Memory bandwidth.
- Computationally expensive custom components.

Prefer correcting demonstrated inefficiencies in shared implementations
where appropriate.

Do not maintain separate slow and fast financial algorithms when
one efficient implementation satisfies the required contracts.

Unsafe optimizations must require explicit justification, narrowly
defined safety invariants and appropriate verification.

---

## 24. Performance Configuration Principles

Distinguish configurable operational trade-offs from unnecessary
implementation overhead.

### Configurable trade-offs

- Connection grouping.
- Native feed selection.
- Worker population.
- CPU placement.
- Queue capacity.
- Communication isolation.
- Processing parallelism.
- Publication batching.
- Recording batching.
- Instrumentation detail.

### Implementation inefficiencies

- Redundant parsing.
- Unnecessary copying.
- Repeated invariant resolution.
- Avoidable allocations.
- Unnecessary runtime routing.
- Unused component construction.

The former should generally remain configurable.

The latter should generally be corrected.

Every exposed performance setting must have an actual execution
effect, defined semantics, validation and inspectable effective
behavior.

Avoid configuration options that merely give the appearance of
fine-grained optimization.

Performance presets may assist users but must not silently alter
financial semantics or conceal the underlying settings.

---

## 25. Performance Regression Management

Maintain reproducible performance baselines for representative
Static workloads.

Regression verification should distinguish:

- Financial correctness regression.
- Throughput regression.
- Tail latency regression.
- Allocation regression.
- Resource consumption regression.
- Initialization regression.
- Instrumentation overhead regression.

Performance thresholds must account for benchmark hardware and
environmental variability.

Ordinary CI should prioritize deterministic correctness checks.

Controlled benchmark environments should establish stronger
performance regression evidence.

Do not introduce universally enforced nanosecond or microsecond
thresholds that become unreliable across different machines.

Store enough baseline metadata to explain meaningful performance
changes between implementation revisions.

---

## 26. Verification and Acceptance

This milestone must establish:

- Reusable instrumentation across compatible building blocks.
- Configurable component-level performance measurements.
- Graph and communication boundary observability.
- Correct clock and timestamp semantics.
- Meaningful latency distributions.
- Explicit sampling and aggregation behavior.
- Bounded metrics resource consumption.
- Minimal disabled instrumentation overhead.
- Accurate throughput and delivery accounting.
- Resource consumption inspection.
- Dedicated Ratatui performance inspection.
- Reproducible component and graph benchmarks.
- Saturation and burst verification.
- Sustained execution verification.
- Multi-instance resource interference verification.
- Equivalent Dynamic Live and Static comparisons.
- Explicit identification of actual bottlenecks.
- Preservation of financial correctness during optimization.
- Preservation of existing Dynamic Live behavior.

No performance claim should exceed the available measurement
evidence.

---

## 27. Deferred Decisions

Establish the following using the completed implementation and
representative profiling evidence:

- Exact instrumentation interfaces.
- Clock observation strategy.
- Histogram implementation.
- Sampling policy representation.
- Component-local aggregation.
- Graph-level correlation.
- Critical path inspection.
- Allocation profiling.
- Hardware counter integration.
- Benchmark harness architecture.
- Controlled replay scheduling.
- Performance regression infrastructure.
- Benchmark artifact registration.
- Metrics snapshot protocol.
- Dedicated Ratatui visualization.
- Specialization and compiler optimization boundaries.

Do not introduce speculative performance infrastructure merely
because it may eventually become useful.

---

## 28. Final Architectural Principle

Static should provide an execution environment whose performance
characteristics are both controllable and explainable.

```text
Declarative configuration
        ↓
Compiled execution topology
        ↓
Specialized financial execution
        ↓
Optional instrumentation
        ↓
Bottleneck identification
        ↓
Evidence-driven optimization
```

Measure individual components.

Measure communication boundaries.

Measure complete execution paths where causal relationships permit.

Distinguish computation from waiting.

Distinguish financial correctness from operational throughput.

Keep instrumentation genuinely optional.

Expose meaningful controls.

Remove demonstrated implementation inefficiencies.

Preserve financial guarantees.

Do not assume performance improvements.

Demonstrate them.

Static should allow users to construct sophisticated financial
execution environments and understand precisely where their
computational resources and execution time are consumed.
