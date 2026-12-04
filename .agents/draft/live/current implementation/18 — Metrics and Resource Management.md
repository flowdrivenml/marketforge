# 18 — Metrics and Resource Management

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document examines the existing operational
measurement and resource-management infrastructure
of MarketForge Live.

The review covers:

- Metrics ownership.
- Metrics collection.
- Immutable observation snapshots.
- Source throughput.
- Derived throughput.
- Financial event accounting.
- Processing latency.
- Source delay.
- Recovery measurements.
- Runtime lifecycle measurements.
- Router occupancy.
- Financial publication measurements.
- Recording measurements.
- CPU utilization.
- Resident memory.
- Processing worker statistics.
- Processing buffer budgets.
- Exchange resource enforcement.
- Prometheus exposition.
- Management observation integration.
- Resource accounting limitations.
- Missing global Resource Manager.
- Future workload allocation architecture.
- Bootstrap resource integration.
- Existing verification.

The findings are based on source inspection.

No fresh compilation, executable verification,
performance benchmarking or production resource
measurement was performed.

---

## 2. Architectural Purpose

The metrics subsystem provides operational
observations of the existing financial runtime.

It answers questions such as:

```text
How much financial data is being acquired?

How much financial data is being processed?

How much work is retained in queues?

How many streams are operational?

How many workers are active?

How much CPU is the process consuming?

How much resident memory is the process using?

Are external consumers keeping up?

Are recording operations being committed?

Is runtime execution experiencing failures?
```

Metrics describe observed execution.

They do not independently determine how runtime
resources must be allocated.

That distinction is central to the future
Resource Manager architecture.

---

## 3. Source Organization

The principal metrics implementation resides within:

```text
engine/src/live/metrics/
├── mod.rs
├── latency.rs
├── source.rs
├── derived.rs
├── publication.rs
├── recording.rs
├── runtime.rs
├── snapshot.rs
├── process.rs
└── prometheus.rs
```

Related measurement and resource owners include:

```text
engine/src/live/application/

engine/src/live/infrastructure/processing/

engine/src/live/infrastructure/limiter/

engine/src/live/infrastructure/websocket/

engine/src/live/infrastructure/rest/

engine/src/live/recovery/

engine/src/live/stream/source/

engine/src/live/stream/processing/

engine/src/live/stream/router/

engine/src/live/streaming/

engine/src/live/recording/

engine/src/live/management/
```

The metrics subsystem obtains observations from
these existing authorities.

It does not replace their resource ownership.

---

## 4. Existing Metrics Architecture

The current architecture establishes:

```text
Financial runtime components
          │
          ├── SourceMetrics
          ├── DerivedMetrics
          ├── RuntimeMetrics
          ├── PublicationMetrics
          └── RecordingMetrics
                   │
                   ▼
          MetricsSnapshotCollector
                   │
                   ▼
          Immutable MetricsSnapshot
                   │
                   ├── Management API
                   ├── Management TUI
                   └── Prometheus
```

The Live application owns the periodic collection
process.

Individual runtime components record measurements
at their applicable execution boundaries.

The collector constructs a completed observation.

External administrative consumers read that
observation.

This is a useful existing separation between:

```text
Measurement production

Measurement collection

Measurement presentation
```

---

## 5. Metrics Versus Resource Management

There are three distinct concepts.

### Observation

Measurement of actual runtime behavior.

For example:

```text
Resident memory:
    2.4 GiB

Processing workers:
    8

Retained processing bytes:
    32 MiB
```

### Enforcement

A subsystem prevents work from exceeding an
applicable local limit.

For example:

```text
Processing mailbox rejects admission because
its byte budget is exhausted.
```

### Allocation

An authority determines which workloads are
permitted to consume particular resources.

For example:

```text
Live processing receives a CPU allocation.

Bootstrap receives a separate CPU and memory
allocation.

Historical execution is temporarily deferred.
```

MarketForge currently implements substantial
observation and local enforcement.

It does not yet implement complete cross-workload
resource allocation.

---

## 6. Existing Metrics Families

The principal metrics families are:

| Family | Responsibility |
|---|---|
| SourceMetrics | Operational measurements of individual Sources |
| DerivedMetrics | Operational measurements of individual Derived streams |
| RuntimeMetrics | Application-wide counters and gauges |
| PublicationMetrics | External financial publication observations |
| RecordingMetrics | Recording work and commit observations |
| LatencyTracker | Interval latency statistics |
| MetricsSnapshotCollector | Completed immutable observations |
| ProcessSampler | Operating-system process resource observations |
| PrometheusServer | Read-only metrics exposition |

The management API additionally reads existing
processing-pool statistics and resource-budget
observations.

Not every resource observation is currently part
of `MetricsSnapshot`.

---

## 7. Metrics Ownership

The metrics objects are generally shared using:

```rust
Arc<T>
```

Cumulative counters and current gauges commonly
use atomic values.

Latency observations use synchronized
accumulators.

The collector receives references to the existing
metrics objects.

It does not create replacement Source or Derived
execution contexts.

For example:

```text
Source executor
      │
      └── SourceMetrics

Router producer binding
      │
      └── Shared SourceMetrics

Application collector
      │
      └── Borrowed SourceMetrics reference
```

This allows the actual financial publication
boundary to contribute measurements to the same
Source metrics owner.

---

## 8. Counter And Gauge Semantics

The metrics implementation distinguishes
cumulative counters from current gauges.

### Cumulative counters

Examples:

```text
Accepted Source events

Accepted Derived events

Normalization errors

Lifecycle starts

Recovery requests

Completed socket writes
```

These generally accumulate during their applicable
owner lifetime.

### Gauges

Examples:

```text
Active connections

Current processing queue occupancy

Running streams

Resident memory

CPU usage
```

These represent observations of current runtime
conditions.

### Interval statistics

Examples:

```text
Mean processing latency

Maximum processing latency

Latency sample count

Events per second
```

These describe an applicable measurement interval.

The three categories should not be interpreted
as interchangeable.

---

## 9. Financial Integrity Is A Separate Authority

The metrics snapshot explicitly excludes financial
gap-integrity evidence.

This is intentional.

For example:

```text
Source events accepted:
    1,000,000

Normalization failures:
    0
```

does not establish:

```text
Complete historical coverage.

No missing exchange trades.

Valid continuous order-book state.
```

Financial continuity remains the responsibility
of the integrity controllers and their propagated
Router evidence.

The corresponding management interface exposes
financial integrity separately.

The future monitoring architecture must preserve
this distinction.

Do not reconstruct financial coverage guarantees
from operational throughput counters.

---

## 10. LatencyTracker

The reusable latency measurement component is:

```rust
LatencyTracker
```

Its snapshot representation is:

```rust
pub struct LatencySnapshot {
    pub last_ns: Option<u64>,
    pub mean_ns: Option<u64>,
    pub max_ns: Option<u64>,
    pub samples: u64,
}
```

All latency values are expressed in nanoseconds.

The tracker maintains:

- Latest observed duration.
- Current interval sample count.
- Current interval duration sum.
- Current interval maximum.

The accumulated duration sum uses a wider integer
representation than an individual duration.

This reduces overflow risk when accumulating
large measurement populations.

---

## 11. Latency Collection Semantics

Taking a latency snapshot resets applicable
interval measurements.

Conceptually:

```text
Before collection:

    Last = 120 ns
    Mean = 100 ns
    Max = 180 ns
    Samples = 50

After collection:

    Last = 120 ns
    Mean = unavailable
    Max = unavailable
    Samples = 0
```

The last observation is preserved across
measurement intervals.

This allows an operator to distinguish:

```text
No latency observation has ever been recorded.
```

from:

```text
No new latency samples were recorded during
the latest collection interval.
```

A zero-duration observation remains valid.

---

## 12. Latency Measurement Concurrency

The latency accumulator is protected by a mutex.

Recording and interval collection participate
in the same synchronization boundary.

Consequently, an individual observation cannot
normally contribute its sample count to one
interval and its duration sum to another.

This is an important existing correctness
property.

However, the tracker does not provide:

- Histograms.
- Percentile estimation.
- Quantile sketches.
- Historical latency storage.
- End-to-end event tracing.

The existing last, mean, maximum and sample
count measurements are useful but limited.

---

## 13. MetricsSnapshot Representation

The central completed observation is:

```rust
pub struct MetricsSnapshot {
    pub revision: u64,
    pub collected_at_unix_ns: Option<u64>,
    pub collection_duration_ns: u64,
    pub interval_seconds: Option<f64>,

    pub runtime: RuntimeMetricsSnapshot,
    pub throughput: GlobalThroughputSnapshot,

    pub sources: BTreeMap<String, SourceStreamMetricsSnapshot>,
    pub derived: BTreeMap<String, DerivedStreamMetricsSnapshot>,

    pub publication: PublicationMetricsSnapshot,
    pub recording: RecordingMetricsSnapshot,
}
```

The snapshot includes several observation
families within one completed representation.

It does not directly contain:

- Financial integrity history.
- Complete processing-pool statistics.
- Per-connection publication statistics.
- Detailed recovery scheduler state.
- Complete exchange quota utilization.
- Global resource allocations.

Those omissions are relevant to future
resource administration.

---

## 14. MetricsSnapshotCollector

The collector retains:

```text
Current collection revision

Previous monotonic collection time

Previous global event counters

Previous per-stream counters

Previous per-stream generations

Latest completed snapshot
```

The collector does not own its own periodic
background task.

The surrounding Live application invokes it.

Conceptually:

```text
Live application sampling tick
          ↓
Collect current runtime observations
          ↓
Validate stream identities
          ↓
Collect interval measurements
          ↓
Calculate applicable rates
          ↓
Construct immutable snapshot
          ↓
Publish completed snapshot
```

This is already a centralized collection
architecture.

---

## 15. Immutable Snapshot Publication

The latest completed snapshot is retained as:

```rust
Arc<MetricsSnapshot>
```

A reader obtains the latest snapshot through:

```rust
collector.latest()
```

Reading the latest snapshot does not reset
the underlying latency intervals.

Previously published snapshots remain unchanged.

For example:

```text
Collector publishes revision 10.

Management API reads revision 10.

Prometheus reads revision 10.

Another management client reads revision 10.
```

All consumers observe the same completed
metrics representation.

None of those readers independently consumes
or resets the measurement interval.

This is one of the strongest properties of
the existing metrics architecture.

---

## 16. Snapshot Consistency Boundary

The metrics snapshot is immutable after
publication.

However, its construction does not establish
a globally atomic observation across every
runtime component.

Individual atomic counters can change while
other fields are being collected.

For example:

```text
Global Source counter collected.

Source accepts another publication.

Individual Source counter collected.
```

The resulting fields may describe slightly
different observation boundaries.

The correct interpretation is:

```text
Completed, independently sampled operational
observation.
```

It is not:

```text
Globally synchronized transaction containing
every runtime measurement.
```

This distinction is already documented in
several metrics implementations.

---

## 17. Periodic Application Collection

The Live application performs collection
according to:

```toml
[metrics]
enabled = true
snapshot_interval_ms = 1000
```

The values above illustrate the configuration
contract.

The actual interval is obtained from the
loaded general configuration.

The application uses a Tokio interval with
missed-tick behavior set to:

```text
Skip
```

The periodic sampling path includes:

1. Process CPU and memory observation.
2. WebSocket manager observation.
3. Router status observation.
4. Shared limiter observation.
5. Processing association observation.
6. Source and Derived metrics references.
7. Completed snapshot collection.

The application then publishes the completed
snapshot through the collector.

---

## 18. Metrics Disabled Behavior

The application supports disabling periodic
metrics collection.

When disabled:

```text
latest_metrics()

    None
```

can remain the expected outcome.

Prometheus cannot be enabled while metrics
collection is disabled.

However, disabling collection does not remove
every metrics object or instrumentation call
from the runtime.

Source, Router, processing and publication
components still construct applicable metrics
objects and execute existing recording paths.

Consequently:

```text
metrics.enabled = false
```

means that ordinary periodic observation
collection is disabled.

It does not establish a completely
instrumentation-free financial runtime.

This distinction matters when benchmarking
metrics overhead.

---

## 19. SourceMetrics

The Source metrics representation contains:

```rust
pub struct SourceMetricsSnapshot {
    pub recovery_requests_total: u64,

    pub trades_accepted_total: u64,
    pub depth_events_accepted_total: u64,
    pub depth_levels_accepted_total: u64,

    pub messages_received_total: u64,
    pub events_produced_total: u64,
    pub normalization_errors_total: u64,
    pub reconnections_total: u64,

    pub last_message_at_ns: Option<i64>,
    pub last_event_at_ns: Option<i64>,
    pub source_delay_ns: Option<i64>,

    pub processing_latency: LatencySnapshot,
}
```

These measurements describe an individual
Source runtime generation.

They are not the complete Source financial
integrity representation.

---

## 20. Native Message Accounting

Native message accounting is implemented
inside the Source executor.

Applicable WebSocket Text and Binary data
messages reaching Source processing increment
the native message counter.

Control frames are excluded from ordinary
canonical market-data processing.

For example:

```text
One native trade message

Contains:
    100 trade records
```

can produce:

```text
messages_received_total += 1

events_produced_total += 100
```

provided the records are accepted by the
applicable financial and publication
authorities.

The native message counter is not:

- A TCP packet count.
- A physical WebSocket connection count.
- A canonical trade count.
- A complete exchange network byte count.

It describes the Source processing-entry
message boundary.

---

## 21. Normalization Error Accounting

The Source executor records normalization
errors for applicable:

- Native JSON decoding failures.
- Financial normalization failures.

A native message can legitimately contain
no resulting financial events without
necessarily representing a normalization
failure.

For example:

```text
Native message received.

Financial filtering produces no accepted
market events.
```

does not automatically imply an error.

The existing counter does not represent
every possible Source failure.

Transport failures, integrity failures
and runtime lifecycle failures remain
distinct observations.

---

## 22. Source Accepted Event Accounting

The actual Source output counter is updated
at Router publication admission.

The Router obtains:

```rust
publication.market_event_count()
```

and:

```rust
publication.market_shape()
```

It updates the Source's applicable metrics
after successful capacity and publication
authority checks.

Conceptually:

```text
Native Source data
          ↓
Normalization
          ↓
Financial integrity
          ↓
Router admission
          ↓
Accepted Source event counter
```

This is important.

A record is not counted as accepted Source
output merely because normalization
constructed a canonical value.

The financial publication boundary must
accept it.

---

## 23. Financial Event Shape

The Router distinguishes:

```text
Trade records

Depth events

Depth levels
```

A trade record contributes one market event.

A complete native depth operation contributes
one depth event, regardless of the number
of included levels.

For example:

```text
One depth update containing 80 levels
```

contributes:

```text
Depth events:
    1

Depth levels:
    80
```

The Router excludes applicable:

- Invalidation controls.
- Finite completion controls.
- CurrentBookHandoff snapshots.

from ordinary market-event accounting.

A current-book handoff initializes a consumer
baseline.

It is not another native exchange acquisition.

This distinction prevents artificially
inflating market throughput during late
internal consumer initialization.

---

## 24. Process-Wide Source Throughput

Accepted Source output contributes to the
application-wide:

```text
source_events_total
```

counter.

This counter is updated at the Source's
authorized Router publication boundary.

It is not incremented again merely because
the same event is delivered to:

- Multiple external subscribers.
- A Merge processor.
- A Convert processor.
- Another internal consumer.

This establishes a useful measurement of
accepted Source market-event throughput.

Recovered financial observations can also
contribute when they enter the accepted
Source publication path.

The counter therefore does not represent
only newly received WebSocket records.

---

## 25. Source Reacquisition Accounting

The Source metrics contain:

```text
reconnections_total
```

The production executor records this measurement
when an applicable subsequent acquisition is
confirmed.

The initial acquisition is not classified
as a reacquisition.

The counter does not directly represent:

```text
Physical socket connection attempts

Failed connection attempts

All transport reconnect attempts

All exchange subscription requests
```

It describes confirmed Source reacquisition
events.

The WebSocket infrastructure owns physical
connection behavior.

This measurement should remain separate from
connection-attempt and transport-failure
statistics.

---

## 26. Recovery Request Accounting

The Source builder attaches its metrics handle
to the existing:

```rust
StreamRecoveryHandle
```

The recovery facade increments the applicable
recovery request counter after obtaining a
successful recovery ticket from the shared
manager.

Conceptually:

```text
Source identifies recovery requirement
          ↓
Register recovery request
          ↓
Recovery manager accepts request
          ↓
Recovery request counter increments
```

This counter measures accepted recovery
requests.

It does not independently measure:

- HTTP request attempts.
- Unique shared recovery jobs.
- Successful REST responses.
- Successfully recovered financial records.
- Complete financial gap reconciliation.

Several Source requests can share one
underlying recovery acquisition.

The financial recovery result remains a
separate authority.

---

## 27. Recovery Observability Limitations

The recovery request counter is implemented.

However, the main operational snapshot does
not currently expose a complete recovery
scheduler metrics family.

Missing or incomplete observations include:

```text
Pending recovery requests

Queued recovery jobs

Currently executing recovery jobs

Shared-request deduplication

Recovery acquisition duration

Cancelled recovery jobs

Successful recovery responses

Failed recovery responses

Per-exchange recovery contention
```

Financial recovery coverage and integrity
remain available through their existing
domain-specific representations.

A future Resource Manager will benefit from
authoritative recovery scheduler occupancy
and execution measurements.

Do not infer recovery scheduler utilization
from cumulative Source request counts.

---

## 28. Source Timestamps

Source metrics contain:

```text
last_message_at_ns

last_event_at_ns
```

These describe local observation boundaries.

The native-message timestamp is captured
at Source processing entry.

The accepted-output timestamp is obtained
at the applicable Router admission boundary.

They are not automatically the original
exchange event timestamps.

Clock observations can be unavailable.

The implementation preserves event counts
even when the corresponding local timestamp
cannot be obtained.

This avoids losing operational accounting
because of an unavailable wall clock.

---

## 29. Source Delay Measurement

The Source delay measurement uses:

```text
Source processing receipt timestamp
    -
Exchange event timestamp
```

The result is represented as a signed
nanosecond duration.

Negative observations remain valid.

For example:

```text
Local Source processing timestamp:
    1000 ns

Exchange event timestamp:
    1100 ns

Observed delay:
    -100 ns
```

This can reflect clock differences.

The implementation does not automatically
force every observation to be nonnegative.

The Source delay is not a pure network
latency measurement.

It can include:

- Exchange-side event preparation.
- Network transmission.
- WebSocket dispatch.
- Local queue waiting.
- Clock synchronization differences.

---

## 30. Confirmed Limitation: Source Delay Attribution

The inspected production Source executor
records Source delay through its accepted
trade-publication callback.

It obtains the exchange timestamp from the
last applicable trade in the accepted batch.

The ordinary depth-publication path does
not establish an equivalent Source delay
measurement in the inspected executor.

Consequently, the current Source delay
metric should not be interpreted as a
uniformly available measurement for every
financial channel.

### Recommended remaining work

Define channel-specific delay semantics.

Distinguish applicable:

```text
Trade Source processing delay

Depth Source processing delay

REST snapshot acquisition duration

Native WebSocket receipt delay

Recovered historical event age
```

Do not combine recovered historical event
timestamps and ordinary live delivery
timestamps into one misleading network
latency measurement.

---

## 31. Source Processing Latency

The Source executor measures elapsed time
using a monotonic clock.

The inspected measurement begins at
`process_message(...)` entry.

It includes applicable:

- Native payload parsing.
- Financial normalization.
- Integrity handling.
- Source processing.
- Publication callbacks.

The processing latency is therefore broader
than a pure financial arithmetic benchmark.

It can include applicable publication
admission work.

It does not independently measure the
complete duration from original network
receipt through external client processing.

The measurement name and documentation
should preserve this actual execution
boundary.

---

## 32. DerivedMetrics

The Derived metrics representation contains
applicable:

```text
Trades accepted

Depth events accepted

Depth levels accepted

Retained events

Retained bytes

Calculated events

Output mailbox admissions

Input dependency count

Healthy input count

Received input events

Accepted output events

Input queue depth

Input queue capacity

Input overflows

Late events

Conversion failures

Last output timestamp

Processing latency

Optional buffer-wait latency
```

This provides a useful foundation for
observing Derived execution independently
from Source acquisition.

The different event counters represent
different financial processing stages.

---

## 33. Derived Input Accounting

Derived input accounting occurs when the
processor takes applicable input work.

The inspected implementation calls:

```rust
record_events_received(
    publication.market_event_count()
)
```

This includes applicable financial reference
events.

For example:

```text
Convert input:

    100 financial data events

    50 reference trade events
```

can contribute:

```text
Derived input events:
    150
```

The reference events are not necessarily
emitted as converted market output.

Consequently:

```text
Derived input events

Derived output events
```

must remain separate measurements.

---

## 34. Derived Computation Accounting

The current processing implementation
distinguishes several output boundaries.

```text
Input events taken into processing
          ↓
Financial calculation
          ↓
Calculated output events
          ↓
Output mailbox admission
          ↓
Router publication acceptance
```

Relevant counters include:

```text
events_received_total

events_calculated_total

output_events_admitted_total

events_produced_total
```

These distinctions are valuable.

For example:

```text
Derived events calculated:
    100

Output mailbox events admitted:
    95

Router events accepted:
    90
```

would describe different observed custody
boundaries.

The exact reason for any difference must be
determined from the actual runtime state
and failure information.

Do not automatically classify every counter
difference as permanent financial data loss.

---

## 35. Derived Output Accounting

Accepted Derived output contributes to:

```text
derived_events_total
```

at the applicable Router admission boundary.

This is distinct from:

```text
source_events_total
```

For example:

```text
Source publishes 100 events.

Merge publishes 100 corresponding events.

Convert publishes 100 converted events.
```

The resulting applicable measurements can be:

```text
Source output:
    100 events

Derived output:
    200 events
```

The application did not acquire 300 distinct
exchange events.

It acquired 100 Source events and performed
additional Derived publication work.

This distinction is already preserved by
the existing global throughput architecture.

---

## 36. Derived Retained State

The application periodically reads processing
association observations.

It updates applicable Derived metrics with:

```text
Retained events

Retained bytes

Healthy input count

Input queue depth
```

These measurements originate from the
processing service's current observations.

The metrics subsystem does not independently
allocate or release retained processing
resources.

The actual processing ownership remains with:

```text
ProcessingService

ProcessingPool

ProcessorMailbox

Retained processing state

BufferBudget
```

This separation should remain intact.

---

## 37. Derived Processing Latency

The Derived processor records elapsed
processing duration around its applicable
processing turn.

This can include:

- Input admission.
- Ordering selection.
- Reference processing.
- Financial conversion.
- Output preparation.
- Output mailbox admission.
- Retained-state refresh.

A processing turn can operate on multiple
financial events.

Consequently:

```text
Derived processing latency
```

should not automatically be interpreted
as latency per individual market event.

The sample represents the applicable
instrumented processing turn.

Future performance analysis should distinguish:

```text
Turn duration

Events processed per turn

CPU time per event

Queue waiting time

Event-time ordering delay
```

---

## 38. Ordering And Conversion Failure Metrics

The Derived processor records applicable
conversion failures during financial
valuation attempts.

It also increments an ordering-related
counter when the processing error identifies
an event-time emission-frontier regression.

These counters describe particular
instrumented failure paths.

They are not universal counts of:

- Every rejected conversion configuration.
- Every missing reference.
- Every stalled watermark.
- Every failed Derived initialization.
- Every possible late financial event.

For example, conversion diagnostics generated
while explaining a stalled frontier do not
necessarily follow the same counter path
as an ordinary valuation failure.

The metrics must remain tied to their actual
instrumented boundaries.

---

## 39. Incomplete Derived Metric Wiring

The Derived metrics representation includes:

```text
input_overflows_total

buffer_wait_latency
```

The corresponding measurement methods
exist.

However, the inspected ordinary processing
implementation does not establish complete
production recording of those measurements.

In particular:

- The active processing-turn path records
  processing latency.
- The output path records calculated events
  and mailbox admissions.
- Input capacity and observed queue depth
  are configured and sampled.
- Complete event-time buffer-wait measurement
  was not found in the inspected Derived
  execution path.
- Complete per-Derived input-overflow
  measurement was not established from
  the inspected service and mailbox paths.

### Recommended remaining work

Trace each declared metrics field to its
actual production update boundary.

For unsupported measurements, distinguish:

```text
Measurement unavailable

Measurement implemented but not wired

Measured zero
```

Do not display an uninstrumented zero
counter as proof that the corresponding
condition never occurred.

---

## 40. Global Throughput Calculation

The collector calculates throughput from
cumulative event counters and actual
monotonic elapsed time.

Conceptually:

```text
Events per second
    =
(Current counter - Previous counter)
    /
Actual elapsed seconds
```

For example:

```text
Previous Source events:
    100,000

Current Source events:
    112,000

Elapsed:
    2 seconds

Observed rate:
    6,000 events/second
```

The calculation does not assume the
configured collection interval was
executed at its exact nominal cadence.

This is important under scheduling delays.

---

## 41. Generation-Aware Throughput

Per-stream throughput baselines retain:

```text
Stream identity

Runtime generation

Previous event counter
```

If the runtime generation changes, the
collector does not calculate throughput
using the previous generation's counter.

For example:

```text
Generation 1:

    Previous counter = 50,000

Generation 2:

    Current counter = 500
```

The collector reports an unavailable
per-stream rate for the new baseline.

It does not calculate a negative throughput.

This is an important existing correctness
property.

The same stream identity can refer to
successive independent runtime generations.

---

## 42. Unavailable Throughput

The collector represents an unavailable
rate using:

```rust
Option<f64>
```

An unavailable rate can occur when:

- No previous collection exists.
- A new stream first appears.
- A runtime generation changes.
- An event counter decreases.
- No positive elapsed interval exists.

An unavailable rate is different from:

```text
0 events/second
```

A measured zero means that an applicable
counter did not advance during a valid
measurement interval.

Unavailable means that a reliable
comparison could not be established.

The existing TUI preserves this distinction
for its aggregate throughput display.

---

## 43. Retired Stream Metrics

The collector obtains Source and Derived
metrics handles from the Router's current
producer binding population.

When a binding no longer exists, its
individual metrics are no longer included
in the ordinary current snapshot.

The collector replaces its baseline maps
with the current supplied stream population.

Consequently, retired streams do not retain
an indefinitely growing per-generation
metrics history inside the collector.

This provides bounded current-observation
behavior.

However, a short-lived failed runtime may
retire before its final individual metrics
are collected.

Global counters can retain some of the
corresponding accumulated activity.

Detailed per-generation forensic retention
is not currently provided by the main
collector.

---

## 44. RuntimeMetrics

The global runtime representation includes
applicable:

```text
Application uptime

Running Sources

Running Derived streams

Degraded streams

Failed streams

Source events

Derived events

Native Source messages

Normalization errors

Source reacquisitions

Recovery requests

Lifecycle starts

Lifecycle stops

Lifecycle failures

Reconciliation observations

Incomplete shutdown waits

Router accepted publications

Router ingress occupancy

Router consumer occupancy

Internal queue capacity failures

WebSocket slots

WebSocket logical streams

Limiter pending requests

Limiter budget count

Process resident memory

Process CPU usage
```

These measurements provide a useful
application-wide operational overview.

They are not a complete global resource
allocation representation.

---

## 45. Lifecycle Counter Semantics

The runtime registry records applicable
lifecycle metrics.

Starting a new runtime generation contributes
to:

```text
lifecycle_starts_total
```

Beginning retirement contributes to:

```text
lifecycle_stops_total
```

A new current-generation transition into
Failed contributes to:

```text
lifecycle_failures_total
```

These counters describe registry lifecycle
boundaries.

They are not necessarily equal to:

```text
Successful financial startups

Completed task retirement

Failed administrative operation count
```

For example, an admitted startup can
subsequently fail.

The lifecycle start counter still records
that generation admission.

---

## 46. Application Lifecycle Failure Distinction

The application also exposes a separate
`LiveStatus.lifecycle_failures` observation.

That status counter is updated by the
application lifecycle-operation completion
path.

The `RuntimeMetrics.lifecycle_failures_total`
counter originates from registry transitions
into Failed.

The two measurements have different
boundaries.

For example:

```text
Administrative graph transition rejected
```

does not necessarily correspond to a new
financial runtime generation entering Failed.

The current interfaces should not present
these counters as interchangeable.

Explicit metric names and documentation
should describe their respective authority.

---

## 47. Running Stream Counts

The application periodically inspects the
runtime registry.

It counts applicable ready Source and
Derived streams separately.

It also observes streams retaining
Degraded or Failed lifecycle states.

These measurements describe runtime
readiness and lifecycle observations.

They do not independently describe:

- Configured definition count.
- Current demand-owner count.
- Physical exchange connections.
- Financial coverage completeness.

A runtime can exist without being
financially ready.

A financially ready runtime can also
carry qualified integrity evidence.

The management view must continue
distinguishing these concepts.

---

## 48. Router Observations

The runtime metrics obtain applicable
Router measurements from:

```rust
RouterStatus
```

The current observations include:

```text
Accepted publications

Ingress publications

Ingress retained bytes

Consumer publications

Consumer retained bytes

Internal queue capacity failures
```

The accepted-publication count includes
applicable controls as well as ordinary
market publications.

Consequently:

```text
Router accepted publications
```

does not necessarily equal:

```text
Accepted financial market events
```

For example, one publication can contain
many trade records.

An invalidation control can also constitute
a Router publication without contributing
an ordinary financial market event.

---

## 49. Router Resource Accounting

The Router maintains separate queue limits
for:

```text
Ingress

Individual consumer queues
```

Admission checks both publication count
and retained byte charges.

The retained byte calculation includes
applicable publication and admission
representation charges.

The metrics subsystem observes these
charges.

The Router remains the actual admission
authority.

### Important qualification

Router retained-byte accounting is not an
exact measurement of operating-system
resident memory.

It describes the applicable retained
financial representations according to
the Router's accounting contract.

Shared `Arc` payloads, temporary allocations,
allocator behavior and duplicated charges
must be considered when comparing Router
accounting with process RSS.

---

## 50. Router Default Resource Limits

The inspected `RouterConfig` defaults
include:

| Resource | Default |
|---|---:|
| Ingress publications | 1024 |
| Ingress bytes | 64 MiB |
| Consumer publications | 1024 |
| Consumer bytes | 64 MiB |
| Source admission lock timeout | 50 ms |

The consumer limits apply to individual
consumer queues.

The application overrides the producer
capacity using its configured maximum
definition population.

The application also establishes the
Router subscription ceiling at:

```text
16384
```

after its aggregate subscription
compatibility preflight.

These values are local capacity limits.

They do not establish a single global
64 MiB Router memory budget.

---

## 51. PublicationMetrics

The external publication metrics contain:

```text
Active connections

Active subscriptions

Queued frames

Queued payload bytes

Event delivery admissions

Completed socket frames

Completed socket bytes

Frame capacity failures

Queue overflows

Socket write failures

Closed connections

Publication latency
```

These measurements belong to the external
financial streaming boundary.

The Unix streaming server shares the
applicable publication metrics owner
with the Router.

The application collector obtains the
global publication observation from this
owner.

---

## 52. External Fanout Accounting

The publication event counter measures
successful event-to-subscription delivery
admissions.

For example:

```text
One Source publication contains:

    10 accepted trades

Three external subscribers receive it.
```

Applicable counters become:

```text
Source events accepted:
    10

External event delivery admissions:
    30
```

This does not represent 30 unique
exchange trades.

The current application integration
suite explicitly tests this distinction.

This is an important existing operational
measurement boundary.

---

## 53. External Depth Accounting

The inspected external streaming session
counts applicable:

```text
Trade records

Depth delta records
```

as external market-event delivery
admissions.

Snapshot-omitted controls and invalidation
controls do not contribute in the same
way.

This is consistent with the current
external protocol limitation established
in document 14.

The external interface does not transmit
the complete authoritative initial order
book.

Consequently, Source depth-event counts
and external depth-delivery counts do not
necessarily match even for an otherwise
healthy subscriber.

The actual projected financial protocol
must be considered.

---

## 54. Publication Queue Accounting

The Unix session uses a per-connection
encoded-byte admission budget.

Applicable queued frames retain an owned
semaphore permit.

The frame representation also owns
publication queue accounting.

When the frame is dropped, its queued-byte
and queued-frame observations are released.

Conceptually:

```text
Encode publication
          ↓
Acquire applicable connection budget
          ↓
Retain frame
          ↓
Queue frame for writer
          ↓
Write or discard frame
          ↓
Release frame accounting
```

The queue measurements include applicable
encoded frames awaiting writer progress.

They do not independently include:

- Kernel socket buffer memory.
- Every temporary serialization allocation.
- All decoded client-side allocations.
- All financial Router-retained payloads.

---

## 55. Socket Write Accounting

The external session records completed
socket writes separately from delivery
queue admissions.

The write counter includes applicable:

- Financial stream frames.
- Control frames.
- Length-prefix bytes.

For example:

```text
Frame payload:
    1000 bytes

Frame prefix:
    4 bytes
```

contributes:

```text
Completed socket bytes:
    1004
```

after the complete write succeeds.

A failed or timed-out write increments
the corresponding failure observation.

Successful socket write completion does
not establish that the downstream
application processed the financial event.

The protocol does not currently provide
durable consumer acknowledgment.

---

## 56. Confirmed Issue: Publication Latency Semantics

The documentation of:

```rust
PublicationMetrics::record_publication_latency(...)
```

describes a measurement from successful queue
admission through socket write completion.

However, the inspected production session
records the measurement inside its
subscription delivery worker.

The actual sequence is:

```text
Receive Router subscription message
          ↓
Start timer
          ↓
Project protocol message
          ↓
Encode message
          ↓
Acquire encoded-byte budget
          ↓
Send frame into writer channel
          ↓
Record publication latency
```

The socket writer completes the actual
write separately.

Consequently, the existing production
latency measurement does not include
the complete subsequent socket write.

It primarily measures:

```text
Router delivery projection and frame
admission duration
```

rather than the documented complete
publication-write duration.

### Recommended correction

Define separate measurements for:

```text
Protocol projection duration

Encoding duration

Writer queue waiting

Socket write duration

Complete server-side delivery duration
```

Alternatively, rename the existing metric
to accurately describe its current boundary.

Do not interpret the existing publication
latency as verified end-to-end external
consumer latency.

---

## 57. Publication Capacity Failure Classification

The external session increments its frame
capacity failure counter when encoding
the projected publication returns an error.

The corresponding terminal result can
identify the publication as too large.

However, an encoding failure can potentially
originate from more than simple encoded
byte-size exhaustion.

This is related to the protocol-validation
finding identified in document 14.

### Recommended remaining work

Distinguish applicable:

```text
Encoded frame too large

Protocol schema invalid

Unsupported financial representation

Serialization failure

Queue capacity exhausted

Socket write failure
```

The actual failure category matters when
diagnosing overload versus invalid
financial protocol construction.

---

## 58. Per-Connection Publication Metrics

The metrics subsystem defines:

```rust
PublicationConnectionMetrics

PublicationConnectionSnapshot
```

These representations can describe:

```text
Connection identity

Subscribed streams

Queued bytes

Queue byte limit

Event delivery admissions

Queue overflows

Publication latency
```

However, the central `MetricsSnapshot`
contains only the global:

```rust
PublicationMetricsSnapshot
```

The inspected production Unix session
primarily records through the shared
global publication metrics owner.

A complete per-connection metrics population
is not established in the ordinary
application snapshot.

### Recommended remaining work

Determine whether detailed consumer diagnostics
should be exposed through:

- Management connection inspection.
- A separate bounded publication observation.
- Optional per-connection metrics collection.

Avoid unrestricted Prometheus labels for
short-lived client identities.

The representation should remain bounded
and suitable for actual consumer
diagnostics.

---

## 59. WebSocket Infrastructure Observations

The application periodically obtains:

```text
WebSocket manager slot count

WebSocket manager logical stream count
```

These are separate measurements.

For example:

```text
One physical WebSocket slot

Contains:
    20 logical stream attachments
```

The manager observation is bounded by a
50-millisecond asynchronous timeout.

If that observation does not complete,
the corresponding metrics become
unavailable.

This is preferable to reporting an
invented zero connection population.

However, slot count does not independently
establish the number of currently healthy
physical network connections.

---

## 60. Network Metrics Limitations

The current metrics system does not provide
a complete transport network accounting
architecture.

The external Unix publication interface
records written bytes.

The Source metrics record native message
counts.

However, the inspected application snapshot
does not establish complete:

```text
Exchange WebSocket bytes received

Exchange WebSocket bytes transmitted

REST request bytes

REST response bytes

HTTP latency distributions

Connection attempt counts

Per-exchange transport utilization

Network throughput by interface

WebSocket heartbeat round-trip latency
```

These observations can be useful for
future operational analysis.

They should originate from the actual
transport owners.

Do not derive network byte throughput
from canonical market event counts.

---

## 61. Limiter Observations

The application currently samples the
shared exchange limiter manager for:

```text
Pending request count

Compiled budget count
```

These values are exposed through
RuntimeMetrics.

The existing limiter manager remains the
actual exchange quota enforcement
authority.

The metrics snapshot does not expose a
complete per-budget utilization view.

For example:

```text
Configured Binance REST weight capacity

Currently consumed weight

Next available admission time

Rate-limit cooldown

Pending requests by budget

Rejected or cancelled requests
```

are not represented by the two aggregate
limiter gauges alone.

A future global Resource Manager must
preserve exchange quota authority.

A CPU or memory grant cannot override
exchange rate limits.

---

## 62. RecordingMetrics

The recording metrics representation is:

```rust
pub struct RecordingMetricsSnapshot {
    pub available: bool,
    pub records_written_total: u64,
    pub write_failures_total: u64,
    pub pending_records: u64,
    pub last_successful_write_at_ns: Option<i64>,
}
```

The recording availability flag is
particularly important.

The representation distinguishes:

```text
Recording owner unavailable.
```

from:

```text
Recording owner exists.

No records have been committed yet.
```

These are different operational states.

---

## 63. Recording Admission And Pending Work

The existing recorder control path records
pending work when a recording event is
admitted.

A retained reservation object releases
the corresponding pending measurement
when its ownership ends.

Conceptually:

```text
Recording event admitted
          ↓
Pending records increases
          ↓
Event retained in recording queue
          ↓
Event becomes part of an in-flight batch
          ↓
Terminal recording disposition
          ↓
Pending records decreases
```

Pending records include applicable queued
and in-flight recording work.

They are not simply the instantaneous
recording command-channel length.

---

## 64. Confirmed Recording Commit Accounting

The recorder worker distinguishes a
confirmed complete write from a failed
or incomplete write result.

A successful recording batch contributes
to the committed-record counter only
when the writer confirms the complete
expected batch population.

Conceptually:

```text
Record submitted
    No committed-record increment.

Batch queued
    No committed-record increment.

Database operation started
    No committed-record increment.

Complete commit confirmed
    Increment committed-record count.
```

A failed attempt increments the applicable
failure counter.

The current integration test explicitly
verifies the pending and committed
measurements at the writer boundary.

This is an important existing persistence
accounting property.

---

## 65. Recording Metrics In LiveApplication

The Live application constructs:

```rust
RecordingMetrics::new()
```

for its current metrics collection.

However, automatic market recording is
not integrated into the application.

The recording worker's normal activation
path is not part of ordinary Live
application startup.

Consequently, the application's recording
availability remains false.

The correct interpretation is:

```text
Recording metrics representation:
    Implemented.

Recorder writer instrumentation:
    Implemented.

Automatic Live recorder ownership:
    Not integrated.

Production automatic recording observations:
    Unavailable.
```

The future recording integration should
connect the actual recorder's metrics
owner to the existing collector.

Do not create disconnected duplicate
recording metrics objects.

---

## 66. Recording Availability Versus Recording Health

The existing recorder metrics availability
flag is activated when the recorder worker
is constructed.

It is not a complete recorder lifecycle
state machine.

The inspected activation path does not
establish a corresponding complete
health-state representation covering
every worker exit.

Consequently, the existence of a recording
measurement owner should not automatically
be interpreted as proof that the recorder
is currently healthy.

Future recording administration should
distinguish:

```text
Unavailable

Starting

Active

Degraded

Failed

Draining

Stopped
```

alongside applicable:

```text
Pending work

Confirmed commits

Durable coverage

Last failure
```

This should originate from the actual
recording owner.

---

## 67. ProcessSampler

The current operating-system process
measurement implementation resides within:

```text
engine/src/live/metrics/process.rs
```

The principal component is:

```rust
ProcessSampler
```

It supplies applicable observations to
RuntimeMetrics.

The inspected platform-specific implementation
uses Linux `/proc` information.

The sampler currently provides:

```text
Resident memory

Process CPU usage
```

It does not provide complete operating-system
resource management.

---

## 68. Linux Resident Memory Measurement

The Linux process sampler reads:

```text
/proc/self/status
```

It obtains the applicable:

```text
VmRSS
```

value and converts it to bytes.

The resulting observation becomes:

```text
memory_rss_bytes
```

RSS describes resident process memory.

It does not independently identify:

- Which subsystem owns each allocation.
- Which financial workload caused memory use.
- Which allocations can be reclaimed immediately.
- Total virtual address-space size.
- Total system memory usage.
- Complete allocator fragmentation.
- Memory consumed by external processes.

RSS is useful as a process-level operational
observation.

It is not a subsystem allocation budget.

---

## 69. Linux CPU Measurement

The Linux sampler reads:

```text
/proc/self/stat
```

It obtains accumulated process user and
system CPU ticks.

It uses:

```text
_SC_CLK_TCK
```

to determine the relevant clock-tick
conversion.

CPU usage is calculated over the actual
elapsed monotonic interval.

Conceptually:

```text
CPU usage percent
    =
Delta process CPU seconds
    /
Elapsed wall-clock seconds
    × 100
```

The first valid sample establishes a
baseline.

A reliable CPU rate requires a subsequent
applicable sample.

---

## 70. CPU Usage Interpretation

The current process CPU representation
uses the convention:

```text
100% = One fully utilized logical CPU
```

For example:

| Process CPU usage | Approximate occupied logical CPU capacity |
|---:|---:|
| 50% | 0.5 cores |
| 100% | 1 core |
| 400% | 4 cores |
| 800% | 8 cores |

The metric is not normalized to the total
available machine CPU capacity.

Values above 100% are valid.

The Prometheus exposition converts this
measurement into:

```text
marketforge_process_cpu_cores
```

This is useful for observing multi-threaded
financial workloads.

However, it does not represent a CPU
allocation grant.

---

## 71. CPU Observation Limitations

The current CPU measurement describes the
complete MarketForge Live process.

It includes applicable:

- Tokio threads.
- Source execution.
- WebSocket infrastructure.
- REST recovery.
- Router dispatch.
- Dedicated processing workers.
- Management HTTP.
- Metrics collection.
- Other work occurring inside the process.

It does not independently attribute CPU
consumption to those individual workloads.

For example:

```text
Process CPU:
    600%
```

does not establish:

```text
Derived processing:
    500%

Acquisition:
    100%
```

The current implementation lacks the
required subsystem CPU attribution for
that conclusion.

Future resource allocation may require
additional CPU accounting at appropriate
worker and workload boundaries.

---

## 72. Platform-Specific Availability

The inspected process sampler implements
its actual CPU and RSS collection inside:

```rust
#[cfg(target_os = "linux")]
```

The sampler clears the applicable
availability flags before collecting.

On an unsupported platform, the metrics
can remain unavailable.

Consequently:

```text
MarketForge Live supported on macOS
```

does not currently imply:

```text
Equivalent native macOS process resource
observations implemented.
```

### Recommended remaining work

Implement a macOS process sampler if
resource-aware runtime management must
operate consistently on both supported
platforms.

Maintain explicit availability semantics.

Do not fabricate zero CPU or memory
usage when platform observations are
unavailable.

---

## 73. Missing Host Resource Observations

The current process sampler does not
provide a complete host resource inventory.

Missing or incomplete observations include:

```text
Total system memory

Available system memory

System-wide CPU utilization

CPU affinity availability

Container CPU quota

Container memory limit

Memory pressure

Swap pressure

Disk capacity

Disk free space

Disk I/O throughput

File descriptor utilization

Process thread count

Child process resource consumption
```

Some capabilities may be available through
other operating-system interfaces.

They are not established by the current
ProcessSampler.

These observations become relevant when
the future Resource Manager coordinates
multiple workloads.

---

## 74. ProcessingPool Resource Observations

The existing dedicated processing runtime
exposes:

```rust
PoolStats
```

Its observations include applicable:

```text
Requested workers

Configured workers

Starting workers

Running workers

Retiring workers

Exited workers

Active workers

Executing processors

Registered processors

Ready processors

Retained processor failures

Completed turns

Processor errors

Processor panics

Destructor panics

Unexpected worker exits

Resize revision

Resize pending

Shutdown state

Joined state
```

This is already a substantial resource
and lifecycle observation surface.

The management API reads the existing
pool authority.

It does not independently count or
construct processing workers.

---

## 75. Dynamic Worker Allocation Mechanism

The dedicated processing pool supports
dynamic worker resizing.

The existing control interface accepts
an absolute worker target and expected
resize revision.

The management API exposes this through
a reviewed administrative operation.

Conceptually:

```text
Requested workers:
    4

Resize target:
    8

Workers start.

Actual live workers:
    8
```

The current processing pool can adjust
its worker population while preserving
applicable processor registrations,
financial state and runtime generations.

This is one of the principal existing
mechanisms that the future Resource
Manager should reuse.

---

## 76. Worker Count Versus CPU Consumption

The dedicated processing worker count
does not establish actual CPU consumption.

For example:

```text
8 dedicated workers

3 currently executing processors
```

can describe a workload using much less
than eight complete logical CPUs.

Other non-processing runtime components
can also consume CPU.

The future Resource Manager must
distinguish:

```text
Granted worker count

Actual running workers

Available processor work

Executing turns

Observed CPU utilization

Configured CPU allocation
```

These are different quantities.

Worker resizing is a useful enforcement
mechanism.

It is not a complete hard CPU limit.

---

## 77. Processing BufferBudget

The existing processing infrastructure
implements:

```rust
BufferBudget
```

This is an actual resource enforcement
mechanism.

It constrains aggregate applicable
processing mailbox charges.

The retained accounting distinguishes:

```text
Queued events and bytes

In-flight events and bytes

Retained terminal events and bytes
```

The budget checks applicable event and
byte limits before admitting additional
work.

It transfers charges between ownership
states rather than repeatedly creating
independent reservations for the same
mailbox ownership transition.

---

## 78. Processing Buffer Ownership

The processing budget follows the
applicable payload ownership lifecycle.

```text
Mailbox admission
          ↓
Queued charge
          ↓
Worker takes work
          ↓
In-flight charge
          ↓
Possible terminal retention
          ↓
Completed / abandoned /
indeterminate disposition
          ↓
Charge released
```

The buffer status also retains applicable:

```text
Completed events

Completed bytes

Abandoned events

Abandoned bytes

Indeterminate events

Indeterminate bytes

Rejected events
```

These distinctions are important when
financial processing fails or is
cancelled.

They provide a foundation for truthful
resource accounting.

---

## 79. Processing BufferBudget Limitations

The existing BufferBudget documentation
explicitly states that its charges do not
bound arbitrary processor heap allocations
or total process RSS.

This is a critical distinction.

For example:

```text
Processing buffer budget:
    64 MiB
```

does not guarantee:

```text
Total process memory:
    <= 64 MiB
```

The process can additionally retain:

- Processor-owned state.
- Conversion path structures.
- Order books.
- Financial integrity history.
- Exchange connection state.
- Router payloads.
- Protocol serialization buffers.
- Thread stacks.
- Allocator overhead.
- Management observations.

The existing buffer accounting is a local
payload enforcement mechanism.

Do not replace it with RSS-based estimates.

Instead, incorporate its actual resource
contract into future global allocation.

---

## 80. Processing Configuration Defaults

The inspected Rust defaults include:

```toml
[runtime.processing]
workers = 1

ready_queue_capacity = 1024

max_events_per_turn = 512

buffered_events = 65536

buffered_bytes = 67108864
```

The applicable Derived defaults include:

```toml
[runtime.processing.derived]
max_inputs = 128

state_events = 4096

state_bytes = 16777216

startup_timeout_ms = 5000

stall_timeout_ms = 5000

retry_delay_ms = 1

planning_steps = 100000
```

These are defaults from the inspected
configuration implementation.

They are not a verified copy of the
user's current local configuration.

The values constrain different processing
responsibilities.

They should not be combined into an
unqualified total process-memory limit.

---

## 81. Source Resource Limits

The Source builder constructs applicable:

```rust
SourceInitializationLimits
```

The inspected default limits include:

| Resource | Default |
|---|---:|
| Source input capacity | 256 |
| Trade buffer batches | 1024 |
| Trade buffer records | 8192 |
| Trade buffer bytes | 16 MiB |
| Retained trade identities | 16384 |
| Maximum trade identity bytes | 128 |
| Maximum trade batch records | 3000 |
| Depth buffered messages | 1024 |
| Depth buffer bytes | 16 MiB |

The builder also supplies applicable
normalization and depth resource limits.

These are important existing protections
against uncontrolled Source state
retention.

However, the ordinary application currently
constructs the Source builder using its
default initialization limits.

A future Resource Manager does not yet
control these budgets dynamically.

---

## 82. Recovery Resource Limits

The application constructs the recovery
infrastructure with fixed applicable
limits.

| Resource | Current value |
|---|---:|
| Recovery command capacity | 128 |
| Recovery requests | 128 |
| Recovery jobs | 64 |
| Concurrent recovery jobs | 8 |
| Concurrent REST requests | 8 |
| REST response body | 4 MiB |
| Shared limiter pending capacity | 1024 |

These limits constrain the existing
recovery and REST authorities.

They are not currently allocations
granted by a global Resource Manager.

Future resource coordination should
reuse the existing recovery scheduler
and REST admission mechanisms.

Do not create a second independent
recovery scheduler solely to enforce
global resources.

---

## 83. WebSocket Resource Limits

The existing WebSocket infrastructure
enforces applicable local resource
boundaries.

These include:

- Exchange-specific connection quotas.
- Subscription capacity.
- Pending bootstrap population.
- Session command capacity.
- Inbound message capacity.
- Outbound message capacity.
- Event queue capacity.
- Early-frame capacity.
- Acknowledgment deadlines.
- Dispatch deadlines.
- Shutdown deadlines.

The production application compiles
applicable infrastructure limits before
establishing ordinary acquisition.

These are existing transport enforcement
mechanisms.

They must remain subordinate to their
exchange-specific correctness and
resource contracts.

---

## 84. External Streaming Resource Limits

The Unix streaming service uses applicable:

```text
Maximum connections

Maximum subscriptions per connection

Maximum encoded frame size

Queued payload bytes per connection

Pending command capacity

Handshake deadline

Read deadline

Write deadline

Shutdown deadline
```

The inspected default streaming limits
include:

| Resource | Default |
|---|---:|
| Subscriptions per connection | 64 |
| Maximum frame size | 1 MiB |
| Pending commands | 32 |
| Handshake timeout | 5000 ms |
| Read timeout | 300000 ms |
| Write timeout | 5000 ms |
| Shutdown timeout | 3000 ms |

Connection population and subscriber
queue bytes are explicitly configured
in the publication section.

The server uses these actual local
admission boundaries.

---

## 85. Administrative Resource Limits

As established in document 16, the
management subsystem also maintains
local resource controls.

Representative defaults include:

| Resource | Default |
|---|---:|
| Administrative commands | 32 |
| Active operations | 16 |
| Retained operation history | 256 |
| Reviewed plans | 128 |
| Active leases | 128 |
| Notification history | 256 |
| HTTP connections | 128 |
| Concurrent HTTP requests | 64 |
| SSE observers | 16 |
| Request body | 64 KiB |
| Response body | 4 MiB |

These limits protect the administrative
control plane.

They do not establish the total memory
consumed by every management view,
operation and network allocation.

The future Resource Manager should
account for this existing control-plane
workload without disabling necessary
administrative access under financial
resource pressure.

---

## 86. Local Resource Limits Are Not Global Allocation

MarketForge already contains substantial
resource enforcement.

For example:

```text
Processing
    Aggregate mailbox budget

Router
    Ingress and consumer budgets

Source
    Financial state and buffer limits

REST
    Concurrent request and response limits

Recovery
    Request and job limits

WebSocket
    Connection and subscription limits

Unix publication
    Per-connection encoded-byte budget

Management
    Request, operation and response limits
```

However, these budgets are configured and
enforced independently.

The application does not currently
establish a complete shared allocation
covering all of them.

A set of individually bounded subsystems
does not automatically establish a
globally bounded process.

---

## 87. Aggregate Resource Exposure

Consider the following hypothetical
configuration:

```text
Several active Sources.

Each Source has its own bounded
financial state.

Several Derived processors.

A shared processing mailbox budget.

Multiple Router consumers.

Multiple Unix streaming connections.

Concurrent management requests.
```

Every subsystem may remain inside its
local configured limits.

Nevertheless, the sum of retained
resources can be unsuitable for the
available machine.

Per-owner capacities can multiply with
the active owner population.

For example:

```text
Per-connection queue budget
    ×
Active connection population
```

defines a potentially much larger
aggregate exposure than the individual
connection budget.

The actual physical memory usage may
also differ from the sum of logical
accounting charges.

This is precisely the coordination problem
that a future global Resource Manager
must address.

---

## 88. Prometheus Integration

The existing metrics subsystem includes:

```rust
PrometheusServer
```

Relevant implementation:

```text
engine/src/live/metrics/prometheus.rs
```

The server provides a bounded read-only
HTTP exposition of completed metrics
snapshots.

It does not independently trigger a
new application metrics collection on
every scrape.

Conceptually:

```text
Live application
          ↓
Completed MetricsSnapshot
          ↓
Prometheus text encoder
          ↓
Metrics HTTP endpoint
          ↓
External monitoring system
```

This preserves the existing centralized
collection architecture.

---

## 89. Prometheus Configuration

The configuration representation includes:

```toml
[metrics.prometheus]
enabled = true

listen_address = "127.0.0.1:9091"

path = "/metrics"

max_concurrent_requests = 8

max_response_bytes = 4194304

cache_interval_ms = 1000
```

The values above illustrate a valid
configuration shape.

The actual values are supplied by the
loaded general configuration.

Prometheus requires application metrics
collection to be enabled.

The exporter does not independently
provide financial administration.

---

## 90. Prometheus HTTP Architecture

The current exporter uses Hyper HTTP/1
infrastructure.

It constructs an owned TCP listener.

Applicable request restrictions include:

```text
GET only

Configured path only

No query parameters

No request bodies

Connection close after response
```

The implementation applies applicable:

```text
Header count limit:
    32

HTTP buffer size:
    8192 bytes

Header read timeout:
    2 seconds

Connection execution timeout:
    5 seconds
```

Concurrent connection ownership is
bounded through a retained task
population.

The exporter does not retain an
unlimited population of slow HTTP
scrapers.

---

## 91. Prometheus Response Limits

The general configuration validation
enforces applicable:

```text
Maximum concurrent requests:
    128

Maximum response bytes:
    16 MiB

Maximum configured request/response product:
    64 MiB

Maximum cache interval:
    60000 milliseconds
```

The response encoder rejects additional
output when its configured byte limit
would be exceeded.

The exporter can respond with:

```text
503 Service Unavailable
```

when:

- No completed metrics snapshot exists.
- The encoded response exceeds its
  configured limit.

The normal exporter bind method also
performs its own resource checks.

However, its standalone checks are
less restrictive than the complete
general-configuration validation.

Direct embedding must not assume that
calling `PrometheusServer::bind` alone
establishes every application-level
configuration constraint.

---

## 92. Prometheus Metric Naming

The existing exporter uses the prefix:

```text
marketforge_
```

Representative metric families include:

```text
marketforge_uptime_seconds

marketforge_source_events_total

marketforge_derived_events_total

marketforge_native_messages_total

marketforge_normalization_errors_total

marketforge_lifecycle_starts_total

marketforge_lifecycle_stops_total

marketforge_lifecycle_failures_total

marketforge_reconciliations_total

marketforge_router_ingress_bytes

marketforge_router_consumer_bytes

marketforge_limiter_pending

marketforge_websocket_slots

marketforge_publication_connections_active

marketforge_publication_queued_bytes

marketforge_publication_frames_written_total

marketforge_process_resident_memory_bytes

marketforge_process_cpu_cores

marketforge_recording_available
```

The encoder provides applicable HELP
and TYPE declarations.

Stream identifiers are escaped before
being inserted into metric labels.

---

## 93. Prometheus Per-Stream Observations

The exporter exposes applicable
Source and Derived metrics with labels
such as:

```text
stream

kind
```

The generation is exposed through:

```text
marketforge_stream_generation
```

The current per-stream accepted-event
counter representation uses the
corresponding stream identity and kind.

The counter can reset when the stream
enters a new runtime generation.

The generation is not itself included
as a label on every counter series.

### Operational requirement

Monitoring queries should account for
runtime generation changes and counter
resets.

A rate query must not assume that the
same stream label always represents the
same uninterrupted execution instance.

Adding generation labels indiscriminately
would introduce its own metric-cardinality
tradeoffs.

---

## 94. Prometheus Coverage Gaps

The current exporter does not expose
every field available in the internal
metrics and management representations.

For example, the inspected exporter
does not provide complete exposition
of:

- Global collector-computed throughput.
- Dedicated processing worker statistics.
- Aggregate processing BufferBudget status.
- Per-connection publication metrics.
- Derived event-time buffer-wait statistics.
- Complete recovery scheduler occupancy.
- Complete exchange quota observations.
- All recording timestamp information.
- Complete financial integrity evidence.

This does not mean those underlying
components necessarily lack every
corresponding observation.

It means the current Prometheus
exposition is a selected operational
projection.

Future exporter extensions should reuse
actual authoritative measurements.

---

## 95. Prometheus Latency Exposition

The exporter exposes applicable:

```text
Processing last duration

Processing interval mean

Processing interval maximum

Processing interval sample count
```

Nanosecond measurements are converted
to seconds for Prometheus exposition.

The current exporter does not construct
a complete latency histogram population.

Consequently, standard percentile
queries cannot automatically reconstruct
a reliable p95 or p99 distribution from:

```text
Last

Mean

Maximum

Samples
```

alone.

If percentile observations are required,
add an appropriate bounded histogram
or distribution measurement at the
actual instrumentation boundary.

---

## 96. Prometheus Availability Semantics

The exporter distinguishes unavailable
observations from measured zero.

For example, it exposes:

```text
marketforge_process_cpu_available

marketforge_process_rss_available

marketforge_websocket_observations_available

marketforge_recording_available
```

When applicable CPU or RSS observations
are unavailable, the corresponding
numeric metric can be omitted.

Recording commit observations are
exported when the recording measurement
owner is available.

This is a valuable existing property.

Operational monitoring must not interpret
an omitted unavailable metric as
automatically equivalent to zero.

---

## 97. Sampling Observation Metrics

The exporter exposes applicable collection
and sampling measurements.

These include:

```text
Snapshot revision

Snapshot timestamp

Collector assembly duration

Sampling duration

Collection failures

Snapshot age
```

The collector assembly duration describes
the applicable snapshot construction
work.

The application sampling duration also
includes the surrounding observation
collection path.

These measurements are useful for
determining whether monitoring itself
contributes significant runtime overhead.

---

## 98. Prometheus Response Caching

The exporter retains a cached encoded
metrics response.

The cache is reused while its configured
cache interval remains valid.

This avoids repeatedly encoding the same
operational snapshot for multiple scrapers.

Conceptually:

```text
First scrape
    Obtain completed snapshot.
    Encode response.
    Retain cached response.

Subsequent scrape
    Reuse cached encoded response.
```

This is a useful optimization.

However, cached exposition has its own
freshness boundary.

---

## 99. Confirmed Freshness Qualification

The encoded Prometheus response includes
applicable snapshot-age and sampling
observations.

The complete encoded response is cached.

Consequently, the snapshot-age value
inside the cached response represents
its encoding-time observation.

It does not necessarily advance during
every subsequent scrape that reuses the
same cached response.

The cache can also continue serving
an earlier completed snapshot briefly
after the collector publishes a new
revision.

### Recommended remaining work

Document the relationship between:

```text
Metrics collection interval

Encoded response cache interval

Prometheus scrape interval

Snapshot age
```

If exact scrape-time snapshot age is
required, expose it through an appropriate
noncached observation path.

---

## 100. Stale Snapshot Behavior

Once a completed metrics snapshot exists,
the exporter can continue serving that
snapshot until another successful
collection replaces it.

The current exporter does not establish
a separate maximum acceptable snapshot
age that automatically changes its
ordinary response to unavailable.

Consequently:

```text
HTTP scrape succeeds
```

does not independently establish:

```text
The Live application has recently
completed a metrics collection.
```

Monitoring should evaluate:

- Snapshot age.
- Snapshot timestamp.
- Snapshot revision.
- Collection failures.
- Actual process availability.

A successful metrics HTTP response is
not proof that every financial subsystem
is healthy.

---

## 101. Prometheus Security Boundary

The Prometheus exporter is separate
from the authenticated management API.

The management HTTP server enforces
loopback-only access.

The metrics configuration permits
non-loopback listener addresses.

For example:

```text
0.0.0.0:9091
```

is an accepted deployment configuration
in the inspected validation tests.

The exporter does not implement the
management Bearer-token authentication
contract.

It does not independently provide TLS.

Consequently, deployment must control
access to the metrics endpoint
appropriately.

The exported metrics can reveal:

- Financial stream identities.
- Runtime activity.
- Processing throughput.
- Resource consumption.
- Operational failure information.

Keep exporter exposure separate from
administrative authorization.

---

## 102. Grafana Integration Status

The existing Prometheus-compatible
exporter provides a foundation for
Grafana integration.

Conceptually:

```text
MarketForge Live
          ↓
Prometheus exposition
          ↓
Prometheus server
          ↓
Grafana dashboards
```

However, a Prometheus exposition
implementation does not independently
establish:

- Installed Prometheus infrastructure.
- Configured scraping.
- Persistent metrics storage.
- Provisioned Grafana dashboards.
- Alerting rules.
- Metrics retention policies.
- Production monitoring deployment.

No complete tracked Grafana dashboard
deployment was established during the
inspected metrics review.

The current implemented capability is
the Prometheus-compatible metrics
interface.

---

## 103. Management API Metrics Integration

The management overview obtains the
application's latest completed
metrics snapshot.

The management service does not
independently reset measurement
intervals.

Applicable large integer observations
are converted to exact decimal string
representations for the management
JSON interface.

The management service separately
obtains processing-pool statistics
through the existing pool handle.

Consequently, the management interface
can expose information that is not
currently part of the main metrics
snapshot.

This existing distinction should be
preserved or deliberately unified
through a clear observation contract.

---

## 104. Management TUI Resource Observations

As established in document 17, the
current TUI exposes:

```text
Source throughput

Derived throughput

Requested processing workers

Actual live workers

Starting workers

Retiring workers

Executing processor turns

Registered processors

Retained processing payload

Available global metrics
```

The current presentation is largely
text-oriented.

The Runtime screen does not yet provide
a dedicated comprehensive resource
visualization system.

The future Resource Manager interface
should consume actual allocation and
enforcement observations.

Do not present a fabricated total
resource utilization percentage derived
from unrelated local metrics.

---

## 105. Metrics Collection Overhead

The application currently performs
periodic sampling inside its central
orchestration loop.

The sampling work includes:

- Reading process resource information.
- Observing WebSocket manager state.
- Observing Router state.
- Observing limiter state.
- Inspecting processing associations.
- Collecting individual metrics.
- Constructing immutable snapshot maps.

The WebSocket observation can take up
to its applicable 50-millisecond
deadline.

The application reconciliation interval
defaults to 25 milliseconds.

Consequently, one metrics sampling
operation can occupy the central
orchestration loop longer than one
nominal reconciliation interval.

This is a source-derived operational
consideration.

No representative production bottleneck
was demonstrated during this review.

---

## 106. Instrumentation Overhead

The actual financial execution paths
update applicable metrics using:

```text
Atomic counters

Atomic gauges

Synchronized latency accumulators
```

These operations introduce some
instrumentation work.

For example, recording a latency
observation requires access to the
corresponding latency accumulator.

Router admission also computes
applicable market shape and updates
accepted event measurements.

The existing implementation has
measurement foundations for assessing
this overhead.

However, no current production
performance guarantee can be inferred
from the presence of those structures.

---

## 107. Metrics Collection Scalability

The collector constructs per-stream
snapshot maps for the supplied active
Source and Derived population.

The application also associates
Derived metrics with processing
association observations.

The current code searches the
processing association population
for each applicable Derived metrics
entry.

Consequently, observation collection
cost can grow with the number of
active financial runtimes.

### Recommended verification

Measure collection behavior under
representative:

```text
10 streams

100 streams

Several hundred streams

Maximum supported definition population

Large Derived dependency graphs

Multiple simultaneous external consumers
```

Measure both:

```text
Metrics collection cost

Financial execution impact
```

Optimize the demonstrated expensive
paths rather than redesigning the
collector without evidence.

---

## 108. Metrics Configuration Lower Bound

The inspected general configuration
validation requires:

```text
snapshot_interval_ms > 0
```

The corresponding tests explicitly
permit a value of one millisecond.

Such a value can cause extremely
frequent sampling.

The current validation does not
establish a workload-aware safe
minimum collection cadence.

This is not independently a correctness
failure.

However, the permitted configuration
can create substantial observation
overhead depending on workload and
machine capacity.

### Recommended remaining work

Define operationally appropriate
sampling limits.

Distinguish:

```text
Financial event instrumentation

Runtime resource observation cadence

Administrative refresh cadence

External Prometheus scrape cadence
```

There is no requirement that all four
operate at the same frequency.

---

## 109. Final Shutdown Metrics

The Live application performs an
additional metrics collection during
its coordinated shutdown path.

The final collection occurs after
applicable:

- Unix streaming shutdown.
- Processing shutdown.
- Source retirement.
- Router shutdown.
- WebSocket manager shutdown.
- Recovery shutdown.

This provides an opportunity to observe
final runtime counters and queue
occupancy.

The application retains the completed
snapshot for subsequent handle access.

Prometheus is subsequently shut down.

This is an important existing foundation
for final operational observations.

---

## 110. Final Shutdown Observation Limitations

The final collection does not perform
the same complete process-sampling
sequence as the ordinary periodic
collection.

For example:

- CPU and RSS can retain the preceding
  periodic process observations.
- Ready-stream counts are explicitly
  set to zero.
- Final recording availability remains
  governed by the existing application
  integration limitation.
- Some retained processing reports are
  disposed after the final metrics
  snapshot is collected.
- Final degraded and failed observations
  are not comprehensively resampled
  through the ordinary reconciliation
  path.

Consequently, the retained final
snapshot is not necessarily an
exact post-disposal process resource
observation.

### Recommended remaining work

Define the intended final metrics cut.

Distinguish:

```text
Final financial counters

Final queue accounting

Final resource ownership

Final process resource observation

Final shutdown report
```

The shutdown report and resource
observations should remain mutually
consistent where their contracts overlap.

---

# Part II — Global Resource Management

## 111. Current Resource Management Status

The existing application already
contains substantial resource
enforcement.

However, there is no complete central
Resource Manager coordinating all
runtime workloads.

The current architecture is approximately:

```text
LiveApplication
│
├── WebSocket resource limits
├── REST resource limits
├── Recovery resource limits
├── Source resource limits
├── Router resource limits
├── Processing resource limits
├── Publication resource limits
├── Management resource limits
└── Metrics observations
```

Each subsystem owns its applicable
limits and execution responsibilities.

The application coordinates lifecycle
but does not currently maintain a
complete shared CPU and memory
allocation model.

---

## 112. Why A Global Resource Manager Is Needed

Future MarketForge Live workloads may
include:

```text
Continuous acquisition

Financial recovery

Merge and Convert

Automatic recording

Bootstrap preparation

Historical normalization

Historical merge

Historical conversion

Spectra

Financial feature engineering

Model inference
```

These workloads can compete for:

- CPU execution capacity.
- Memory.
- File descriptors.
- Network resources.
- Database resources.
- Disk I/O.
- Temporary storage.
- Persistent storage.

Independent local resource limits
cannot determine the appropriate
allocation between all these workloads.

The future Resource Manager should
provide that coordination authority.

---

## 113. Proposed Resource Manager Responsibility

The proposed Resource Manager should
own resource allocation policy.

Its responsibility would be to determine:

```text
Which workload may execute?

Which resources may it consume?

How long does its grant remain valid?

What resources remain reserved?

When can another workload begin?

When should an existing workload reduce
its resource consumption?

What happens when system resource
pressure becomes excessive?
```

This is a proposed future architecture.

It is not an existing implemented
component at the inspected revision.

---

## 114. Resource Manager Placement

The recommended placement is within
the central Live application ownership
hierarchy.

Conceptually:

```text
LiveApplication
│
├── Resource Manager
│
├── Acquisition infrastructure
├── Source execution
├── Recovery
├── StreamRouter
├── ProcessingService
├── Publication
├── Recording
├── Management
└── Future managed workloads
```

The Resource Manager should not become
an independent financial execution
authority.

It should coordinate allocations across
the existing owners.

The financial algorithms remain inside
their existing execution components.

---

## 115. Resource Manager Versus Existing Enforcement

The future Resource Manager should
not replace:

```text
ProcessingPool

BufferBudget

ProcessorMailbox

ExchangeLimiter

WebSocketManager

RecoveryScheduler

StreamRouter

Unix streaming queue budget
```

These components already provide
important local enforcement and
ownership guarantees.

Instead:

```text
Resource Manager
    Determines permitted allocation.

Existing subsystem
    Enforces its applicable granted limit.
```

For example:

```text
Resource Manager grants a processing
worker target of 6.

ProcessingPool performs the actual
resize to 6.
```

The Resource Manager should not
independently create six replacement
processing threads.

---

## 116. Resource Inventory

A future global resource authority
will require an explicit resource
inventory.

Conceptually:

```text
ResourceInventory
├── CPU capacity
├── Available execution capacity
├── Process memory budget
├── Host memory availability
├── Temporary storage capacity
├── Persistent storage capacity
├── File descriptor capacity
├── Database workload capacity
└── Applicable platform constraints
```

The current process sampler supplies
only part of this information.

Additional observations must originate
from appropriate authoritative system
or subsystem sources.

Resource inventory should distinguish:

```text
Configured limit

Discovered capacity

Currently available capacity

Observed utilization

Unavailable observation
```

---

## 117. Resource Budgets

A useful future budget architecture may
distinguish several levels.

```text
Application resource budget
          │
          ├── Critical Live infrastructure reserve
          ├── Continuous financial processing budget
          ├── Recording budget
          ├── Recovery budget
          ├── External publication budget
          └── Managed historical workload budget
```

The actual budget categories should
be chosen according to supported
workloads.

The current implementation does not
establish these global budget categories.

They represent a proposed development
direction.

Local subsystem capacities should remain
explicit beneath the global allocation.

---

## 118. Resource Reservation Versus Observation

A future Resource Manager must
distinguish resource reservations from
actual resource usage.

For example:

```text
Bootstrap memory grant:
    2 GiB

Observed Bootstrap resident memory:
    600 MiB
```

The workload may still be permitted to
consume additional granted resources.

The currently observed 600 MiB does
not automatically mean the remaining
1.4 GiB can safely be allocated
elsewhere.

Conceptually:

```text
Total allocatable resource

Reserved resource

Actual observed usage

Available unreserved resource
```

are separate quantities.

Do not allocate resources solely from
the most recent CPU or RSS observation.

---

## 119. Resource Grant Representation

A possible future grant could contain:

```rust
pub struct ResourceGrant {
    pub grant_id: GrantId,
    pub workload_id: WorkloadId,

    pub cpu_workers: usize,

    pub memory_bytes: u64,

    pub max_open_files: usize,

    pub temporary_storage_bytes: Option<u64>,
}
```

This is illustrative pseudocode.

It is not an existing repository type
or an approved final interface.

The eventual grant representation
should identify:

- Its authoritative workload owner.
- Applicable limits.
- Reservation lifecycle.
- Effective enforcement mechanism.
- Revocation and resize behavior.
- Cleanup completion requirements.

Do not include resource fields that
the workload cannot actually enforce
or meaningfully observe.

---

## 120. Resource Enforcement Classes

Not every resource can be enforced
through the same mechanism.

A future Resource Manager should
distinguish:

### Hard local accounting limits

For example:

```text
Mailbox byte reservations.
```

Additional work can be rejected before
admission.

### Cooperative execution limits

For example:

```text
Processing worker target.

Maximum events per processing turn.
```

The subsystem cooperates with the
assigned execution budget.

### Operating-system limits

For example:

```text
Process memory limits.

CPU quotas.

File descriptor limits.
```

These may require platform-specific
mechanisms.

### Observation-only thresholds

For example:

```text
Resident memory warning threshold.
```

An observation threshold does not
independently enforce a hard limit.

These enforcement classes should
remain explicit.

---

## 121. CPU Allocation Policy

The future resource authority may
need to allocate CPU capacity among
several workload families.

Conceptually:

```text
Machine execution capacity

    Critical acquisition and runtime reserve

    Dedicated Live processing workers

    Managed historical processing

    Bootstrap workload

    Future analytical execution
```

The existing dedicated processing pool
provides a useful dynamic adjustment
mechanism.

Historical engines already expose
applicable worker configuration.

The future Resource Manager should
coordinate these existing controls.

It must not assume that assigning N
workers guarantees exactly N logical
CPUs of actual usage.

CPU utilization, worker populations
and operating-system scheduling remain
distinct.

---

## 122. Memory Allocation Policy

A future Resource Manager must coordinate
both logical memory reservations and
actual process observations.

Existing useful enforcement mechanisms
include:

```text
Processing BufferBudget

Router retained-byte limits

Source financial state limits

REST response bounds

External publication byte budgets

Management response limits
```

These existing charges have different
accounting semantics.

Some can refer to shared underlying
payload allocations.

A global allocation implementation
must therefore define its accounting
model before aggregating those values.

Do not simply sum every observed
queue byte counter and call the
result exact physical memory use.

---

## 123. Resource Pressure Handling

A future global authority may need to
respond to resource pressure.

Potential actions include:

```text
Defer a new historical workload.

Reject a new Bootstrap request.

Reduce optional processing allocation.

Restrict new external subscriptions.

Delay a noncritical managed workload.

Reduce administrative sampling frequency.
```

The exact policy remains to be defined.

However, financial correctness must
remain protected.

For example:

```text
Memory pressure detected
```

must not automatically cause the
runtime to silently discard required
order-book updates while continuing
to advertise verified book continuity.

Applicable integrity invalidation and
consumer termination policies must
remain authoritative.

---

## 124. Critical Runtime Reservation

Continuous financial acquisition and
integrity maintenance have different
availability requirements from
optional historical workloads.

A useful future policy may reserve
capacity for:

```text
Exchange connection maintenance

Source processing

Financial integrity

Recovery coordination

Router progress

Required publication

Administrative shutdown
```

This is a proposed policy direction.

The exact reservation must be
established through representative
workload measurements.

Do not assume that every Live task
always deserves unlimited resource
priority.

Recovery, recording and downstream
processing also have applicable
financial correctness responsibilities.

---

## 125. Dynamic Resource Reallocation

The future Resource Manager may need
to modify allocations while the
application remains active.

Conceptually:

```text
Initial allocation:

    Live processing:
        8 workers

Bootstrap:
    Not running

Bootstrap workload admitted.

New allocation:

    Live processing:
        6 workers

    Bootstrap:
        Applicable granted workers
```

The existing processing resize
mechanism can support the applicable
Live worker transition.

However, a reduction request does not
independently establish that all
previously allocated workers have
already retired.

The Resource Manager must distinguish:

```text
Requested allocation

Transition in progress

Effective allocation

Retained previous resources

Completed release
```

---

## 126. Resource Revocation Limitations

Resource revocation is not equivalent
to forcibly terminating arbitrary
executing Rust code.

The existing processing pool uses
cooperative worker retirement.

A current computation must reach its
applicable execution boundary before
retirement completes.

For example:

```text
Resource grant reduced.

Worker still executes previous turn.

Worker returns retained state.

Execution ownership released.

Worker retires.
```

The future Resource Manager must not
immediately reallocate a resource
that remains owned by unfinished
work.

Preserve explicit ownership until the
actual cleanup or transfer boundary
has completed.

---

## 127. Admission Control

The future Resource Manager should
participate in admission of applicable
expensive workloads.

Conceptually:

```text
Workload request
          ↓
Validate workload requirements
          ↓
Inspect current allocations
          ↓
Determine available resources
          ↓
Reserve resources
          ↓
Admit or defer workload
          ↓
Start actual workload owner
```

Admission should occur before expensive
execution begins.

It should not depend exclusively on
reacting after the process has already
exhausted its memory.

The current application has several
local admission controls.

The future Resource Manager should
coordinate these where workloads
share global capacity.

---

## 128. Resource Release

The resource grant lifecycle must
include explicit release ownership.

For example:

```text
Workload admitted.

Resources reserved.

Workload starts.

Workload completes or fails.

Cleanup remains in progress.

Cleanup completes.

Resource grant released.
```

The resource reservation should not
disappear solely because:

- A requesting management client
  disconnected.
- A waiting future was cancelled.
- An operation timeout occurred.
- A process requested termination.

This follows the existing application
principle of owned accepted work.

The future resource architecture must
preserve that property.

---

## 129. Resource Manager Observability

A future Resource Manager should expose
its own authoritative observations.

Potential observations include:

```text
Configured global CPU budget

Configured global memory budget

Current resource grants

Pending workload requests

Reserved resources

Effective allocations

Resource release in progress

Rejected admissions

Deferred workloads

Resource pressure

Allocation failures
```

These should be distinct from ordinary
runtime utilization metrics.

For example:

```text
Observed process CPU:
    400%

CPU allocation:
    8 worker slots

Executing processor turns:
    4
```

Each describes a different part of the
runtime.

The existing MetricsSnapshotCollector
provides a useful integration point
for applicable completed resource
observations.

---

## 130. Management Integration

The future management API should expose
actual Resource Manager state and
supported operations.

Potential management capabilities
include:

```text
Inspect resource inventory.

Inspect current allocations.

Inspect managed workload reservations.

Change supported allocation policy.

Inspect resource pressure.

Request workload admission.

Inspect resource release progress.
```

The management service should not
independently allocate resources
behind the Resource Manager.

The existing reviewed-plan architecture
can support disruptive allocation
changes.

The actual resource authority must
remain within LiveApplication.

---

## 131. Existing Worker Resize Authority

The current management API already
allows an operator to change the
dedicated processing worker target.

Once a central Resource Manager is
introduced, this existing control
requires an explicit authority
relationship.

For example:

```text
Operator requests 16 processing workers.

Resource Manager determines that
only 8 can currently be granted.

ProcessingPool receives the
authoritatively permitted target.
```

The exact operator override policy
remains to be designed.

The application must not establish
two competing independent authorities:

```text
Management worker allocation

Resource Manager worker allocation
```

The existing worker resize mechanism
should remain the enforcement path.

The future Resource Manager should
own applicable allocation policy.

---

## 132. Bootstrap Resource Integration

Bootstrap is a future managed workload
of the Live application.

The intended responsibility separation
is:

```text
Live
    Decides whether Bootstrap can run.

Resource Manager
    Determines and reserves available
    resources.

Bootstrap
    Executes the granted historical
    preparation workload.

Historical engines
    Enforce their applicable job
    execution options.
```

Bootstrap should not independently
decide how much of the available
machine belongs to it.

It should operate under the
resource contract granted by Live.

This is planned future behavior.

The current Live application does not
yet implement this workload integration.

---

## 133. Bootstrap Resource Contract

A future Bootstrap request may receive
applicable:

```text
Worker allocation

Memory limit

Maximum open files

Temporary storage allocation

Applicable execution deadlines
```

These values should originate from
the Live resource authority.

The Bootstrap coordinator can pass
the applicable execution options to
the existing historical engines.

Conceptually:

```text
Live Resource Manager
          ↓
Granted Bootstrap resources
          ↓
Bootstrap coordinator
          ↓
Historical normalize job
          ↓
Historical merge job
          ↓
Historical convert job
          ↓
Completed preparation output
```

The actual historical execution
contracts must be inspected when
designing this integration.

Do not assume that every historical
memory-limit option independently
enforces complete process RSS.

---

## 134. Bootstrap Resource Accounting

Bootstrap can require resources outside
the main Live process.

For example:

```text
Standalone Bootstrap executable

Historical engine child processes

Database export operations

Parquet output

Temporary reconciliation files
```

The current Live ProcessSampler reads
its own process resource information.

It does not independently account
for every external Bootstrap or
historical child process.

Consequently, future Bootstrap resource
management requires an appropriate
cross-process observation and ownership
contract.

Possible implementation mechanisms
must be evaluated according to Linux
and macOS support.

No particular operating-system
containment mechanism is established
by the current implementation.

---

## 135. Bootstrap Resource Release And Handoff

Completing the historical preparation
stage does not necessarily establish
that every Bootstrap resource can
immediately be released.

For example:

```text
Historical execution completed.

Output files retained.

Manifest validation pending.

Live handoff in progress.

Temporary resources still owned.
```

The resource architecture must
distinguish:

```text
Execution resources

Temporary storage resources

Retained output ownership

Handoff resources

Cleanup resources
```

The Resource Manager should release
the applicable reservations only
after the corresponding ownership
boundary has completed.

This is particularly important for
large historical initialization
workloads.

---

## 136. Recording Resource Integration

Automatic recording will introduce
additional production resource
requirements.

Applicable resources include:

```text
Recording queue capacity

In-flight database batches

Database connections

Recording payload memory

Disk consumption

Database write throughput

Export operations
```

The existing recording metrics provide
useful commit and pending-work
observations.

The future recorder integration must
also expose applicable enforcement
and resource availability.

Recording resource pressure cannot
be treated solely as a CPU allocation
problem.

Financial durability and coverage
must remain explicitly represented.

---

## 137. Future Spectra Resource Integration

Future financial feature processing
can introduce additional retained
financial state and CPU work.

For example:

```text
Order-book feature extraction

Trade-flow analysis

Financial event aggregation

Rolling feature windows

Cross-market feature computation
```

These future workloads should reuse
the existing authorized financial
publication and processing architecture
where appropriate.

The Resource Manager should coordinate
their allocations.

The exact resource requirements must
be derived from the implemented
financial algorithms.

Do not preallocate arbitrary resources
for speculative future processors
without defining their actual
execution contracts.

---

# Part III — Verification and Remaining Work

## 138. Existing Metrics Verification

The repository declares:

```text
live_metrics
```

as an integration test target.

Its required feature is:

```text
live
```

The principal integration tests reside
within:

```text
engine/tests/live/integration/metrics/
├── main.rs
└── collection.rs
```

The metrics modules also contain
individual verification.

The current implementation therefore
has substantial metrics test
infrastructure.

The presence of these tests does not
establish fresh successful execution
at the inspected revision.

---

## 139. Snapshot Verification

Representative existing collector tests
include:

```text
first_collection_has_no_throughput_baseline

calculates_source_and_derived_throughput

generation_change_resets_stream_rate_baseline

decreasing_counter_produces_unavailable_rate

removing_stream_removes_its_rate_baseline

previously_published_snapshots_remain_unchanged

latest_reads_do_not_reset_latency_statistics

duplicate_stream_ids_are_rejected
```

These exercise important existing
measurement contracts.

In particular:

```text
Generation replacement

Counter reset

Unavailable rates

Immutable historical observations

Read-only snapshot access
```

must remain correct as monitoring
capabilities expand.

---

## 140. Latency Verification

The existing latency tests exercise:

- Empty measurement state.
- Recorded duration statistics.
- Interval reset.
- Preservation of latest observation.
- Zero-duration acceptance.
- Concurrent recording.
- Concurrent collection boundaries.

Representative tests include:

```text
concurrent_recording_preserves_all_samples

concurrent_snapshots_do_not_split_observations
```

These are useful correctness
properties for a concurrent financial
runtime.

Future histograms or percentile
measurements should maintain equally
explicit concurrency semantics.

---

## 141. Application Financial Accounting Verification

The application integration suite
contains:

```text
one_native_batch_counts_ten_source_events_and_thirty_delivery_admissions
```

The test constructs a local Source
and three external subscribers.

It sends one native message containing
ten trade records.

The test expects:

```text
Native messages:
    1

Accepted Source events:
    10

External delivery admissions:
    30
```

The test also checks completed
socket-write observations.

After shutdown, it expects applicable
connection, subscription and queue
observations to return to zero.

This is a particularly valuable
financial accounting regression test.

---

## 142. Recording Verification

The application integration suite
contains:

```text
recorder_counts_confirmed_commit_and_failed_attempt_at_writer_boundary
```

The controlled writer allows the test
to observe pending recording work
before confirming its result.

The test distinguishes:

```text
Pending record

Successfully committed record

Failed or ambiguous write attempt
```

This preserves the existing recording
custody contract.

However, this test does not independently
establish complete automatic Live
recording integration.

It exercises the existing recorder
writer boundary.

---

## 143. Prometheus Verification

The existing exporter verification
includes:

```text
exposition_has_one_type_per_family_and_explicit_limits

exporter_bounds_http_and_reads_only_completed_snapshots
```

These exercise applicable:

- Metric family declaration consistency.
- Explicit exporter response bounds.
- Recording availability.
- Missing CPU observation behavior.
- Unavailable initial snapshot.
- Oversized metrics response handling.
- Read-only scrape behavior.
- Unsupported HTTP methods.

Additional verification should cover:

```text
Cached snapshot-age semantics

Stale snapshot handling

Per-stream generation replacement

Large active stream populations

Independent exporter bind validation

Slow scraper shutdown
```

---

## 144. Multiple Reader Verification

The management integration suite
contains:

```text
multiple_api_metric_readers_do_not_consume_or_reset_sampling_windows
```

The test obtains a completed metrics
snapshot and reads it through multiple
management clients.

It verifies that the observations
remain associated with the same
completed snapshot revision.

This is an important existing
architectural test.

Adding another metrics consumer
must not independently reset or
consume the measurement interval.

---

## 145. Existing Resource Verification

Existing tests across the Source,
processing, Router and streaming
subsystems exercise applicable local
resource boundaries.

Representative scenarios include:

```text
Configured WebSocket subscription
quota enforcement.

Shared REST budget enforcement.

Cancellation of waiting recovery
requests.

Processing mailbox budget admission.

Processor work ownership.

Router contention.

Bounded external streaming.

Slow consumer isolation.

Dynamic worker resizing.

Shutdown ownership.
```

These local enforcement tests provide
valuable foundations for the future
Resource Manager.

A future global resource test should
verify coordination across these
existing owners.

It should not duplicate every existing
local resource test unnecessarily.

---

## 146. Existing Performance Measurements

The repository contains opt-in
performance measurement scenarios.

Representative examples include:

```text
application_sampling_measurement

local_streaming_measurement

unix_delivery_and_slow_reader_measurement
```

The application sampling measurement
compares a small controlled local
financial workload with collection
enabled and disabled.

It reports applicable:

```text
Publication throughput

Record throughput

Median latency

p95 latency

p99 latency
```

These measurements are useful
investigation tools.

They are not universal production
performance guarantees.

No fresh benchmark results were
obtained during this review.

---

## 147. Required Future Measurement Programme

Before implementing a production
global Resource Manager, representative
workload characteristics should be
established.

Useful measurement categories include:

| Workload | Required observations |
|---|---|
| Idle application | Baseline RSS, CPU and thread count |
| Source acquisition | CPU, event rate, retained financial state |
| Order-book processing | State memory, update rate, synchronization cost |
| Recovery | Concurrent jobs, retained responses, acquisition cost |
| Merge | Processing throughput, buffer occupancy, ordering delays |
| Convert | Valuation cost, reference state, retained payload |
| External streaming | Encoding cost, queue occupancy, delivery throughput |
| Recording | Pending records, commit rate, database workload |
| Management | Request cost, overview size, observation overhead |
| Bootstrap | Child-process resources, storage, workload duration |

The measurements should distinguish:

```text
Actual observation

Configured capacity

Allocated resource

Peak usage

Sustained usage
```

This evidence should drive the
future resource policy.

---

## 148. Current Implementation Status

The following classifications describe
the inspected source implementation.

| Capability | Current status |
|---|---|
| Source metrics | Implemented |
| Derived metrics | Implemented |
| Runtime metrics | Implemented |
| Publication metrics | Implemented |
| Recording metrics representation | Implemented |
| Recorder writer instrumentation | Implemented |
| Immutable metrics snapshots | Implemented |
| Central metrics collector | Implemented |
| Periodic application sampling | Implemented |
| Generation-aware throughput | Implemented |
| Separate Source and Derived throughput | Implemented |
| Native message accounting | Implemented |
| Financial event shape accounting | Implemented |
| Recovery request accounting | Implemented |
| Complete recovery scheduler metrics | Incomplete |
| Source processing latency | Implemented |
| Source delay | Implemented for applicable trade path |
| Uniform channel-specific Source delay | Incomplete |
| Derived processing latency | Implemented |
| Complete Derived buffer-wait instrumentation | Not established |
| Complete Derived input-overflow instrumentation | Not established |
| Conversion failure observations | Partial instrumentation |
| Lifecycle counters | Implemented |
| Router occupancy | Implemented |
| External publication fanout accounting | Implemented |
| Complete socket write accounting | Implemented |
| Publication latency semantics | Requires correction |
| Per-connection publication metrics types | Implemented |
| Production per-connection metrics collection | Incomplete |
| Linux process RSS | Implemented |
| Linux process CPU usage | Implemented |
| macOS process resource sampler | Not implemented |
| Complete host resource inventory | Not implemented |
| Dedicated processing worker observations | Implemented |
| Dynamic processing worker resizing | Implemented |
| Processing BufferBudget | Implemented |
| Source resource limits | Implemented |
| Router queue limits | Implemented |
| REST resource limits | Implemented |
| Recovery resource limits | Implemented |
| WebSocket resource limits | Implemented |
| Unix streaming resource limits | Implemented |
| Administrative resource limits | Implemented |
| Prometheus exporter | Implemented |
| Complete Prometheus metric coverage | Incomplete |
| Grafana-compatible exposition | Implemented |
| Production Grafana deployment | Not established |
| Metrics histograms and percentiles | Not implemented in core collector |
| Detailed historical metrics retention | Not implemented |
| Global resource allocation authority | Not implemented |
| Global resource reservations | Not implemented |
| Cross-workload resource coordination | Not implemented |
| Bootstrap resource grants | Not implemented |
| Cross-process workload resource accounting | Not implemented |
| Automatic recording resource integration | Not implemented |

---

## 149. Principal Confirmed Findings

The principal implementation findings are:

### Measurement correctness

1. Publication latency is recorded at
   frame admission rather than the
   documented socket-write completion
   boundary.

2. Source delay recording is not
   uniformly established across
   trade and depth channels.

3. Some declared Derived metrics do
   not have complete production
   instrumentation established in
   the inspected execution paths.

4. Several lifecycle and financial
   counters require careful
   distinction between their
   measurement boundaries.

### Resource observation

5. Process CPU and RSS collection
   is Linux-specific.

6. Process resource observations do
   not establish subsystem resource
   attribution.

7. The current collector does not
   contain every available runtime
   resource observation.

8. Per-connection publication metrics
   are not fully integrated into
   ordinary application collection.

### Operational exposition

9. Prometheus exposes only a subset
   of the available observations.

10. Cached snapshot-age values retain
    their encoding-time observation.

11. A successful scrape does not
    independently establish recent
    successful metrics collection.

12. Final shutdown observations do
    not fully resample every applicable
    post-cleanup resource boundary.

### Global resource management

13. Existing resource enforcement is
    substantial but distributed among
    subsystem owners.

14. No complete global resource
    allocation authority is implemented.

15. Future managed Bootstrap and
    historical workloads do not yet
    participate in a shared Live
    resource reservation contract.

---

## 150. Recommended Development Sequence

The existing implementation should
be preserved.

The proposed development sequence is:

### Priority 1 — Measurement semantics

Correct or clarify:

```text
Publication latency

Source delay

Derived buffer waiting

Derived overflow accounting

Conversion failure accounting

Final shutdown observations
```

Every operational measurement should
describe its actual instrumented
boundary.

### Priority 2 — Resource observation coverage

Complete applicable:

```text
Processing pool observations

Processing budget observations

Recovery scheduler observations

Exchange quota observations

External connection observations

Linux and macOS process observations
```

Expose authoritative existing
measurements before inventing new
resource estimates.

### Priority 3 — Representative benchmarking

Measure realistic financial workloads.

Establish baseline and peak resource
requirements.

Determine which local limits are
appropriate for production deployment.

### Priority 4 — Central Resource Manager

Implement the shared allocation
authority inside LiveApplication.

Establish applicable:

```text
Resource inventory

Resource budgets

Workload grants

Admission

Resource reservation

Resource release

Allocation transitions

Resource pressure handling
```

Reuse the existing enforcement
mechanisms.

### Priority 5 — Recording resource integration

Integrate the actual automatic
recording owner and its resource
requirements.

Preserve confirmed commit and
financial coverage semantics.

### Priority 6 — Management integration

Expose resource allocations and
resource ownership through the
existing management API and TUI.

Resolve the authority relationship
between management worker controls
and the central Resource Manager.

### Priority 7 — Bootstrap integration

Introduce managed Bootstrap execution
under Live-owned resource grants.

Complete applicable cross-process
observations and workload cleanup
ownership.

---

## 151. Architectural Decisions To Preserve

The existing implementation already
establishes several valuable decisions.

### Single completed metrics snapshot

External readers reuse immutable
completed observations.

### Generation-specific stream metrics

Replacement runtime generations do
not inherit incorrect throughput
baselines.

### Separate financial accounting boundaries

Native messages, accepted financial
events, Derived computation and
external delivery remain distinct.

### Explicit unavailable observations

An unavailable measurement is not
silently represented as zero.

### Separate financial integrity authority

Operational metrics do not establish
financial coverage.

### Local resource enforcement

Subsystem owners enforce their actual
queue, worker and admission limits.

### Cooperative processing retirement

Resource ownership remains retained
until execution and cleanup actually
settle.

### Confirmed recording accounting

Recording counters reflect confirmed
commit outcomes.

### Independent administrative observation

Management and Prometheus read
existing observations without becoming
financial execution owners.

These properties must remain intact
when introducing global resource
coordination.

---

## 152. Inspection Limitations

This document was produced against the
specified GitHub repository revision.

The following were not performed:

- Fresh Rust compilation.
- Metrics unit test execution.
- Metrics integration test execution.
- Real Prometheus scraping.
- Grafana deployment.
- Actual CPU measurement.
- Actual RSS measurement.
- Long-running resource pressure testing.
- Linux versus macOS execution testing.
- Processing throughput benchmarking.
- Financial acquisition benchmarking.
- Recording database performance testing.
- Cross-workload resource allocation testing.

The existing resource-management proposals
are architectural recommendations.

They do not represent completed repository
implementation.

The identified measurement inconsistencies
originate from the inspected source
paths.

Their complete operational significance
requires targeted executable verification.

---

## 153. Architectural Conclusion

MarketForge already contains a substantial
operational measurement architecture.

The existing system provides:

```text
Financial execution
          ↓
Authoritative measurement boundaries
          ↓
Local counters and resource observations
          ↓
Periodic metrics collection
          ↓
Immutable completed snapshot
          ↓
Management API / TUI / Prometheus
```

It also contains substantial resource
enforcement infrastructure.

The following components already exist:

```text
Dedicated processing worker pool

Dynamic worker resizing

Aggregate processing buffer accounting

Source financial state limits

Router queue limits

REST concurrency limits

Recovery scheduling limits

Exchange quota enforcement

WebSocket resource limits

External publication limits

Administrative resource limits
```

The principal missing architectural
component is a central authority that
coordinates those resources across the
complete Live workload.

The intended future relationship is:

```text
LiveApplication
│
├── Metrics infrastructure
│       Observe actual execution
│
├── Resource Manager
│       Allocate and reserve resources
│
├── Existing subsystem owners
│       Enforce applicable limits
│
├── Recording
│       Preserve durable financial data
│
└── Managed workloads
        Bootstrap
        Historical preparation
        Financial feature processing
```

The future Resource Manager should
coordinate existing authorities.

It should not replace the current
worker pool, Router, recovery scheduler,
exchange limiter or financial integrity
infrastructure.

Correct existing measurement semantics.

Complete authoritative resource observations.

Measure actual workload requirements.

Introduce explicit global allocation.

Integrate recording and Bootstrap through
the established Live ownership architecture.
