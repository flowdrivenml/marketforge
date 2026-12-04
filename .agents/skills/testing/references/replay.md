# Replay & Recorded Workload Testing

## 1. Purpose

Verify market-data components and execution pipelines by replaying
controlled, captured, or historical observations.

Establish reproducible behavioral, temporal, numerical, and stateful
guarantees under representative market conditions.

Replay testing must distinguish historical data fidelity from
actual live observation availability.

## 2. Replay Categories

| Category | Purpose | Typical Cost |
|---|---|---|
| Synthetic | Precisely controlled scenarios with known expectations | Low |
| Captured | Realistic native exchange messages | Low–moderate |
| Recorded prefix | Bounded portion of a historical workload | Moderate |
| Recorded full | Complete historical workload verification | High |
| Timed | Reproduce declared observation arrival behavior | Variable |
| Accelerated | Process observations without original waiting intervals | Variable |

Prefer synthetic and small captured sequences during ordinary
development.

Use larger recorded workloads when smaller fixtures cannot establish
the required guarantee.

## 3. Replay Boundaries

Replay observations through the smallest relevant execution boundary.

~~~text
Raw exchange messages
         |
         v
       Parser
         |
         v
   Canonical events
         |
         v
      Order book
         |
         v
       Features
         |
         v
       Strategy
~~~

Replay may begin at different boundaries.

| Starting Point | Verification |
|---|---|
| Raw bytes | Native decoding and downstream interpretation |
| Native messages | Protocol-specific message processing |
| Canonical events | Market-data and financial semantics |
| Reconstructed state | Stateful component initialization |
| Feature observations | Inference and strategy behavior |

Do not replay through unrelated components when the intended
guarantee can be established at a smaller boundary.

Starting from canonical events does not verify native decoding.

Starting from feature observations does not verify feature
construction.

## 4. Synthetic Replay

Construct small deterministic observation sequences with
independently established expected behavior.

Illustrative order-book replay:

~~~text
Event 1: Snapshot
    Bid: 100 @ 5
    Ask: 101 @ 8

Event 2: Replace bid quantity
    Bid: 100 @ 12

Event 3: Insert bid
    Bid: 99 @ 4

Event 4: Remove bid
    Bid: 100 @ 0

Expected best-bid sequence:
    100, 100, 100, 99
~~~

This example assumes absolute update semantics and zero-quantity
level removal.

Verify relevant intermediate outputs and state transitions.

Synthetic replay is particularly useful for:

- Exact financial expectations.
- Order-book reconstruction.
- Window boundaries.
- Feature initialization.
- Sequence gaps.
- Recovery behavior.
- Causal correctness.
- Numerical boundary conditions.

Do not make synthetic sequences unnecessarily large.

## 5. Captured Message Replay

Use captured native exchange messages to verify realistic
protocol and data interpretation.

Representative captures may contain:

- Trade messages.
- Initial order-book snapshots.
- Incremental depth updates.
- Subscription acknowledgments.
- Heartbeats.
- Sequence discontinuities.
- Error responses.
- Exchange-specific message variations.

Preserve original message content and relevant boundaries.

Do not deserialize and reserialize captured bytes when verifying
byte-oriented parsing, framing, or original message representation.

Remove credentials and unrelated sensitive information.

Identify captures that have been sanitized or transformed.

Captured messages establish behavior against the captured protocol
representation, not necessarily the exchange's current protocol.

## 6. Recorded Historical Workloads

Use maintained historical workloads for verification requiring
realistic market-data diversity or broader execution coverage.

Applicable workloads include:

- Native historical trade archives.
- Native historical depth archives.
- Normalized publications.
- Merged publications.
- Converted publications.
- Recorded live market-data sessions.
- Previously observed regression datasets.

Reuse existing MarketForge fixtures and workload definitions.

Treat authoritative source archives and committed publications
as read-only.

Do not create independent large dataset copies unless necessary.

Preserve the distinction between source data and generated
test output.

## 7. Recorded Prefix Testing

Prefer bounded representative prefixes over complete datasets
when they establish the required guarantee.

A valid prefix must preserve the state required to interpret
its observations.

For order-book replay, this may require:

- An authoritative initial snapshot.
- Relevant preceding updates.
- Sequence continuity.
- Reconstruction metadata.

For mathematical features, this may require:

- Bootstrap observations.
- Complete warm-up history.
- Relevant preceding window contents.

For currency conversion, this may require:

- Earlier reference-price observations.
- Reference-data freshness information.
- Applicable conversion routes.

Do not select arbitrary event ranges that omit required prehistory.

Do not truncate logical events or transactions merely to satisfy
an observation-count limit.

Report the selected range and any unavailable initialization
context.

## 8. Full Recorded Workloads

Execute complete historical workloads when required to establish:

- Long-range continuity.
- Large-scale processing correctness.
- Cross-archive behavior.
- Partition consistency.
- Resource limits.
- Publication integrity.
- Long-running numerical stability.
- Representative throughput.

Full workload verification requires explicit authorization
or an assignment clearly requiring it.

Before execution, establish:

- Available input datasets.
- Required storage capacity.
- Expected resource requirements.
- Relevant execution configuration.
- Required verification evidence.

Do not run full recorded workloads for every ordinary
implementation change.

## 9. Replay Time Semantics

Distinguish available timestamp categories.

| Timestamp | Meaning |
|---|---|
| Exchange event time | Time associated with the market event |
| Exchange publication time | Time the exchange reports publishing an update |
| Local receive time | Time the observation reaches the local capture boundary |
| Processing time | Time the component processes the observation |
| Output time | Time the resulting observation becomes available |

Exact meanings depend on the source protocol and data contract.

Do not assume these timestamps are interchangeable.

A historical event timestamp does not independently establish
when the event would have become available to a live strategy.

Timestamp precision does not establish feed update frequency
or network latency.

Preserve available timing information and explicitly identify
unavailable timing information.

## 10. Replay Execution Modes

Select replay execution behavior according to the intended
verification.

### Logical Replay

Process observations in their authoritative order without
waiting for original arrival intervals.

Use for:

- Functional correctness.
- Order-book reconstruction.
- Mathematical verification.
- Component conformance.
- Differential comparison.

Logical replay does not reproduce original network behavior.

### Virtual-Time Replay

Advance a controlled logical clock according to the selected
observation timing.

Use for:

- Time-based windows.
- Feature expiration.
- Heartbeat behavior where applicable.
- Reference-data freshness.
- Time-dependent triggering.

Do not assume virtual time controls operating-system I/O or
external services.

### Arrival-Time Replay

Reproduce recorded or explicitly modeled arrival intervals.

Use for:

- Arrival-intensity features.
- Event burst behavior.
- Queue and backpressure verification.
- Timing-sensitive execution.
- Representative live workload simulation.

Account for replay scheduler accuracy and timing overhead.

### Accelerated Timed Replay

Scale observation arrival intervals according to an explicitly
defined acceleration factor.

Verify which timing semantics are preserved.

Accelerating observations while retaining original expiration
or timeout behavior may change the system's logical results.

## 11. Ordering Semantics

Preserve the authoritative observation ordering.

Potential ordering dimensions include:

- Source message order.
- Exchange sequence identifiers.
- Event timestamps.
- Local receive ordering.
- Stream priorities.
- Logical event boundaries.
- Declared deterministic tie-breaking rules.

Do not automatically sort observations by event timestamp.

Reordering observations may alter:

- Order-book reconstruction.
- Feature values.
- Sequence continuity.
- Information availability.
- Strategy decisions.
- Recovery behavior.

Sort only when required by the authoritative processing
contract.

For multiple streams, establish the applicable interleaving
and synchronization semantics.

Do not claim to reproduce original cross-stream arrival ordering
when the source data does not contain sufficient evidence.

## 12. Replay Fidelity

Establish which properties of the original market observations
the replay can reproduce.

| Property | Required Evidence |
|---|---|
| Numerical values | Original or validated canonical records |
| Source ordering | Preserved message order or sequence information |
| Event timing | Meaningful source timestamps |
| Arrival timing | Recorded receive timestamps or intervals |
| Message grouping | Preserved native message boundaries |
| Feed granularity | Documented or independently established source behavior |
| Recovery behavior | Relevant snapshots, gaps, and lifecycle observations |

Do not fabricate missing timing, sequencing, or provenance data.

Synthetic timing models may be useful for controlled experiments,
but must be identified as modeled rather than observed.

A replay cannot recover market updates that were never captured.

## 13. Feed Granularity

Historical and live sources may expose different observation
granularity.

Relevant differences include:

- Exchange publication intervals.
- Aggregated versus individual trades.
- Batched depth updates.
- Snapshot frequency.
- Depth coverage.
- Exchange-specific filtering.
- Local capture losses.
- Network-induced batching.

Record known differences when comparing workloads.

Do not infer that a historical feed contains every underlying
market event merely because its timestamps have high precision.

Financial features sensitive to cancellations, replenishment,
arrival intensity, or short-lived liquidity may behave differently
across feeds with different observation granularity.

Distinguish implementation divergence from differences in
the available market information.

## 14. Replay Assertions

Verify meaningful observations rather than merely successful
completion.

Applicable assertions include:

- Expected event counts.
- Exact financial values.
- Correct event identities.
- Preserved ordering.
- Correct reconstructed state.
- Validity transitions.
- Expected feature outputs.
- Correct numerical behavior.
- Preserved publication provenance.
- Correct error and recovery behavior.

Processing one million observations without crashing does not
establish that those observations were interpreted correctly.

Use independent expected values, authoritative invariants,
or validated reference implementations.

## 15. Stateful Replay

Stateful components require verification across relevant
observation boundaries.

Examples:

- Order-book initialization.
- Incremental state updates.
- Window population.
- Feature warm-up.
- State invalidation.
- Reset and recovery.
- Historical bootstrap.

Compare meaningful intermediate states for small workloads.

For larger workloads, combine continuous inexpensive assertions
with representative complete-state comparisons.

Do not rely exclusively on final-state equality.

Two implementations can reach the same final state while producing
different intermediate observations.

## 16. Historical-to-Live Equivalence

When historical and streaming implementations claim equivalent
behavior, replay equivalent observations through both.

~~~text
                  Common observations
                          |
              +-----------+-----------+
              |                       |
              v                       v
      Historical processing    Streaming processing
              |                       |
              +-----------+-----------+
                          |
                   Compare outputs
~~~

Control:

- Initial state.
- Input ordering.
- Information availability.
- Component parameters.
- Window boundaries.
- Numerical representation.
- Output triggering.
- Missing-value behavior.
- Warm-up and reset semantics.

Align outputs using authoritative event identities and
publication boundaries.

Do not silently align observations using future information.

Equivalence established under identical replay inputs does
not independently establish equivalence under real live
network conditions.

## 17. Bootstrap & Continuation

Verify that a component initialized using historical data
continues processing according to its declared contract.

Illustrative comparison:

~~~text
Reference:
    A -> B -> C -> D -> E -> F

Bootstrap:
    A -> B -> C
              |
              v
       Initialized state
              |
              v
              D -> E -> F
~~~

Compare outputs after the continuation boundary.

Verify applicable:

- Restored state.
- Warm-up completeness.
- Historical-to-live ordering.
- Duplicate prevention.
- Missing-observation behavior.
- Timestamp continuity.
- Numerical equivalence.

Do not assume bootstrap equivalence when required historical
state or observations are unavailable.

## 18. Replay-Based Causality Testing

Use replay to detect prohibited future-information usage.

Applicable methods include:

- Prefix invariance.
- Delayed observation introduction.
- Controlled reference-price availability.
- Explicit observation arrival ordering.
- Historical versus streaming comparison.

For deterministic causal outputs, future observations must not
alter previously finalized results unless the contract explicitly
permits retrospective correction.

Distinguish event time from the time at which an observation
becomes available to the component.

A delayed observation may carry an earlier event timestamp.

Do not allow historical replay to consume such observations
before their declared availability boundary.

## 19. Failure Replay

Preserve representative sequences that previously exposed
incorrect behavior.

Examples:

- Missing sequence updates.
- Overlapping snapshots.
- Duplicate observations.
- Timestamp regressions.
- Truncated archives.
- Malformed native messages.
- Interrupted historical publications.
- Delayed reference observations.

Reduce recorded failures to smaller representative sequences
where practical.

Preserve the original failure condition and relevant state
initialization.

Prefer permanent focused regression cases over repeatedly
executing the entire original workload.

## 20. Multi-Stream Replay

When replay involves multiple instruments or exchanges,
establish the inter-stream ordering assumptions.

Verify applicable:

- Stream identity preservation.
- Causal reference availability.
- Deterministic tie-breaking.
- Independent state ownership.
- Cross-instrument feature synchronization.
- Missing or delayed stream behavior.

Different valid interleavings may produce different results
for order-sensitive components.

Do not treat every interleaving difference as an implementation
defect.

For controlled experiments, explicitly define the replay
interleaving policy.

## 21. Workload Selection

Select representative workloads according to the affected
behavior.

| Behavior | Preferred Workload |
|---|---|
| Numerical transformation | Small synthetic sequence |
| Native exchange parser | Captured native messages |
| Order-book reconstruction | Synthetic and captured depth sequences |
| Financial feature | Controlled observations with known expectations |
| Cross-stream ordering | Small multi-stream fixture |
| Partition continuity | Bounded recorded workload |
| Historical publication | Representative complete input |
| Numerical drift | Long deterministic sequence |
| Resource behavior | Representative large recorded workload |

Avoid selecting workloads solely because they are large
or readily available.

## 22. Reproducibility

Preserve sufficient information to reproduce meaningful
replay results.

Record applicable:

- Source identity.
- Dataset or capture version.
- Source checksum.
- Selected observation range.
- Implementation revision.
- Component configuration.
- Initial state and prehistory.
- Replay execution mode.
- Ordering policy.
- Timing assumptions.
- Generated input seed.

Use immutable or explicitly versioned fixtures where practical.

Do not silently replace recorded inputs while preserving
old verification claims.

## 23. Fixture & Artifact Retention

Prefer small committed fixtures where appropriate.

Keep large recorded datasets outside Git.

Ordinary replay output should use automatically cleaned
temporary resources.

Retain:

- Minimal regression sequences.
- Important failing observations.
- Required verification evidence.
- Explicitly requested output publications.
- Relevant benchmark artifacts.

Do not permanently retain every successful replay output.

Use existing task artifacts for reporting rather than introducing
a separate replay execution-management system.

## 24. Performance Relationship

Functional replay and performance replay serve different purposes.

Functional replay may include expensive:

- Assertions.
- State extraction.
- Reference calculations.
- Diagnostic output.
- Detailed event comparisons.

These operations may substantially affect measured execution cost.

For performance verification, isolate the intended processing
boundary and use controlled measurement conditions.

Distinguish:

- Maximum processing throughput.
- Processing latency.
- Queueing latency.
- Simulated arrival latency.
- Actual live network latency.

Replay-derived processing measurements must not be presented
as measured exchange-to-strategy live latency.

## 25. Existing MarketForge Workloads

Inspect the current repository before selecting historical
workload commands.

Reuse applicable existing:

- Historical normalization fixtures.
- Historical merge fixtures.
- Historical conversion fixtures.
- Captured exchange messages.
- Shared fixture constructors.
- Recorded regression tests.
- Feature-gated historical verification targets.

Use native Cargo and pytest execution by default.

Use existing bounded verification tooling when per-case deadlines,
process isolation, or retained diagnostics are genuinely needed.

Do not introduce a new replay framework merely because
an existing test requires a representative input sequence.

## 26. Verification Depth

| Profile | Appropriate Verification |
|---|---|
| Focused | Small synthetic or captured regression sequence |
| Standard | Relevant bounded replay and component interactions |
| Full | Broad applicable portable replay verification |
| Extended | Explicit recorded workloads, timed replay, or sustained execution |

Recorded datasets, network observations, and resource-intensive
workloads require appropriate authorization.

Do not treat full portable verification as authorization to
execute every available historical dataset.

## 27. Reporting

Report relevant:

- Replay category and execution mode.
- Source identity and observation range.
- Tested implementation revision.
- Component configurations.
- Timing and ordering assumptions.
- Available and unavailable source metadata.
- Verification guarantees.
- Detected divergences.
- Retained failure evidence.
- Fidelity limitations.

Distinguish observed market behavior from synthetic or
modeled behavior.

Reuse existing task reports instead of introducing a separate
replay-testing reporting system.

## Core Principle

Replay the smallest representative observation sequence capable
of establishing the required guarantee.

Preserve financial semantics, state dependencies, ordering,
causality, and available timing information.

Never claim greater market-data fidelity than the underlying
observations support.
