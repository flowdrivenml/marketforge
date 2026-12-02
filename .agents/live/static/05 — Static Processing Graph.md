# 05 — Static Processing Graph

## 1. Status

Status: Architectural reference — deferred implementation.

This document defines the fixed processing graph and execution
architecture for MarketForge Static.

Implementation must begin only after the preceding Dynamic Live,
Resource Management, Bootstrap and unified Forge TUI milestones
have been completed and verified.

The following Static milestones establish the prerequisites for
this document:

- 00 — Architecture and Design Principles.
- 01 — Reusable Component Contracts.
- 02 — Pipeline Configuration and Compilation.
- 03 — Native Acquisition.
- 04 — Financial Processing Pipeline.

The processing graph represents the execution relationships between
the building blocks selected by the user.

Its purpose is to support sophisticated financial compositions
without requiring a dynamically managed execution graph.

Static must not instantiate the Dynamic Live StreamRouter.

All component relationships must be resolved during execution-plan
compilation.

The actual implementation must follow the completed MarketForge
architecture available when Static development begins.

All execution interfaces, configuration examples and scheduling
strategies in this document are illustrative.

---

## 2. Objective

The Static processing graph allows users to combine reusable
MarketForge components and registered custom components into
specialized execution environments.

The construction framework should accommodate:

- Linear financial processing.
- Multiple acquisition sources.
- Multiple financial channels.
- Multi-exchange processing.
- Multiple financial transformations.
- Shared financial state.
- Independent processing branches.
- Multiple input relationships.
- Multiple output relationships.
- Fixed fan-in.
- Fixed fan-out.
- Stateful computational components.
- Registered custom financial algorithms.
- Machine learning inference.
- Multiple publication and recording destinations.

The processing graph should function as the structural representation
of the user's financial construction.

The execution-plan compiler resolves this construction into an
immutable execution topology.

Continuous execution should not require repeatedly discovering
relationships that were already established during compilation.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| Graph construction | Declarative execution recipe |
| Interactive construction | Unified Forge TUI |
| Available building blocks | Authoritative component catalogue |
| Custom component development | Research and Development environment |
| Graph validation | Rust execution-plan compiler |
| Component relationships | Resolved during initialization |
| Graph topology | Immutable during execution |
| Dynamic StreamRouter | Not instantiated |
| Dynamic stream registry | Not required |
| Runtime destination discovery | Not required |
| Communication | Direct invocation or compiled communication relationships |
| Execution scheduling | Selected according to component requirements |
| Financial ordering | Explicit component contracts |
| Financial state ownership | Explicit |
| Failure propagation | Compiled dependency relationships |
| Resource ownership | Explicit or centrally granted |
| Historical initialization | Existing Bootstrap infrastructure |
| Optional functionality | Excluded when unnecessary |
| Performance specialization | Evidence-driven |
| Graph inspection | Available through Forge |

These decisions establish the intended architectural direction.

The exact graph representation, scheduling implementation and
communication primitives must be established through inspection
and measurement.

---

## 4. Processing Graph as a Lego Construction

The Static processing graph represents the construction assembled
by the user.

MarketForge provides the building blocks.

The user determines which building blocks are instantiated and
how their inputs and outputs are connected.

For example:

```text
Trades ────────────────┐
Depth ─────────────────┤
Open interest ─────────┼── Custom processor
Funding rates ─────────┤          │
Reference prices ──────┘          ▼
                           Feature transformation
                                  │
                                  ▼
                             ML inference
                                  │
                           ┌──────┴──────┐
                           ▼             ▼
                      Publication     Recording
```

The available component population must not restrict the user to
predefined financial strategies.

New components developed through Research and Development should
become available to the construction framework through the
authoritative component catalogue.

The graph compiler is responsible for determining whether the
selected construction is valid and executable.

The framework must not require every possible financial construction
to be implemented manually inside the MarketForge engine.

---

## 5. Relationship With the Pipeline Compiler

Milestone 02 establishes the declarative recipe and execution-plan
compilation architecture.

Milestone 05 establishes how the compiled relationships become
actual execution mechanisms.

```text
TOML recipe
        │
        ▼
Logical processing graph
        │
        ▼
Compatibility validation
        │
        ▼
Physical execution-plan compilation
        │
        ▼
Component construction
        │
        ▼
Fixed communication relationships
        │
        ▼
Continuous execution
```

The pipeline compiler determines:

- Which components are selected.
- Which component implementations are available.
- Which financial contracts apply.
- Which relationships are valid.
- Which dependencies are required.
- Which execution strategies are supported.

The processing graph implementation determines how those validated
relationships operate during continuous execution.

Do not create a second independent graph compiler inside the
processing runtime.

---

## 6. Logical Graph and Physical Execution Graph

Distinguish the logical financial construction from its physical
execution topology.

### Logical graph

The logical graph describes the selected financial relationships.

```text
Acquisition
    ↓
Normalization
    ↓
Integrity
    ↓
Feature processor
    ↓
Publisher
```

### Physical execution graph

The physical execution graph describes how those relationships are
executed.

```text
Acquisition context
        │
        ▼
Bounded native input channel
        │
        ▼
Processing context
├── Normalization
├── Integrity
└── Feature processor
        │
        ▼
Fixed publication context
```

Several logical building blocks may execute within the same physical
execution context.

Alternatively, one logical component may require several internal
execution contexts.

The framework must not assume a one-to-one relationship between:

- Logical components.
- Async tasks.
- Operating-system threads.
- Queues.
- Processing workers.
- Physical connections.

The physical execution topology should reflect the actual workload
rather than the visual arrangement of components in the TUI.

---

## 7. Elimination of Dynamic StreamRouter

Static must not instantiate the Dynamic Live StreamRouter.

The execution-plan compiler already establishes the complete
producer-consumer relationships.

For example:

```text
Dynamic Live

Producer
    ↓
StreamRouter
    ↓
Resolve applicable consumers
    ↓
Dispatch
    ├── Consumer A
    └── Consumer B
```

Static should instead construct:

```text
Static

Producer
    ├── Fixed output to Consumer A
    └── Fixed output to Consumer B
```

Static must not require:

- Runtime consumer discovery.
- Runtime consumer registration.
- Dynamic destination resolution.
- Dynamic stream subscription management.
- Arbitrary producer-consumer relationship mutation.
- General-purpose publication routing.
- Redundant routing tables.

Reusable delivery primitives originating from StreamRouter may
be used independently where beneficial.

Required financial ordering, backpressure, generation authority
and delivery guarantees must remain present.

Do not recreate the Dynamic Live StreamRouter under a different
name inside Static.

---

## 8. Graph Immutability

The processing graph remains structurally immutable throughout
the Static execution lifetime.

The following properties are established before execution:

- Component population.
- Component implementations.
- Component identities.
- Input relationships.
- Output relationships.
- Financial dependencies.
- Communication mechanisms.
- Native acquisition population.
- Required financial services.
- Failure propagation relationships.

Changes to these properties require a new compiled execution plan.

For example:

```text
Running graph:

    Acquisition → Normalizer → Processor A

Requested graph:

    Acquisition → Normalizer → Processor B
```

The second construction requires an explicit instance replacement.

Do not introduce arbitrary runtime graph mutation through the
management interface.

---

## 9. Immutable Topology and Mutable State

Graph immutability concerns execution relationships.

It does not imply immutable financial or computational state.

Components must remain capable of updating:

- Order-book state.
- Trade identity state.
- Rolling statistics.
- Reference prices.
- Open interest state.
- Funding rate state.
- Financial feature state.
- Inference state.
- Recovery state.
- Recording progress.
- Acquisition generations.
- Bootstrap progress.

For example:

```text
Fixed graph:

    Depth integrity → Liquidity estimator

Mutable state:

    Current order book
    Current liquidity observations
    Current financial generation
    Current estimator state
```

The component relationships remain unchanged while their financial
state evolves continuously.

Necessary runtime state transitions must not be mistaken for
dynamic graph mutation.

---

## 10. Component Nodes

A graph node represents one configured component instance.

A node should establish applicable:

- Component instance identity.
- Component implementation identity.
- Implementation version.
- Effective configuration.
- Required input contracts.
- Produced output contracts.
- State ownership.
- Resource requirements.
- Initialization requirements.
- Execution requirements.
- Lifecycle requirements.

The same reusable component implementation may appear in several
graph nodes.

For example:

```text
Node A:
    Rolling trade imbalance
    BTCUSDT
    Window: 10 seconds

Node B:
    Rolling trade imbalance
    BTCUSDT
    Window: 60 seconds

Node C:
    Rolling trade imbalance
    ETHUSDT
    Window: 60 seconds
```

These are separate configured instances.

Their mutable state must remain independently owned unless an
explicit compatible sharing contract exists.

---

## 11. Component Ports

Component relationships should be established through identifiable
input and output contracts.

For example:

```text
Component: Liquidity estimator

Inputs:

    trades
    depth
    open_interest

Outputs:

    liquidity_features
    diagnostics
```

A port may establish:

- Financial observation type.
- Financial representation.
- Financial units.
- Required integrity level.
- Instrument restrictions.
- Required state validity.
- Ordering requirements.
- Input multiplicity.
- Optionality.
- Delivery guarantees.

Ports are primarily construction-time abstractions.

They must not inherently require a general-purpose runtime port
registry or message bus.

Once the graph is compiled, the actual execution relationship may
be represented by a direct function call, fixed channel or another
efficient communication mechanism.

---

## 12. Graph Edges

A graph edge represents a validated relationship between an
upstream output and a downstream input.

Conceptually:

```text
Producer.output
        │
        ▼
Consumer.input
```

Each edge should establish applicable:

- Upstream component identity.
- Downstream component identity.
- Output contract.
- Input contract.
- Communication mechanism.
- Ordering guarantees.
- Buffering requirements.
- Backpressure policy.
- Generation authority.
- Failure propagation behavior.

A graph edge does not necessarily require an independently allocated
runtime object.

For a simple direct execution relationship, the edge may become a
previously constructed callable relationship.

The logical edge must remain inspectable even when its physical
implementation introduces no separate queue or routing component.

---

## 13. Linear Processing

Static must support straightforward linear financial pipelines.

For example:

```text
Native acquisition
        │
        ▼
Normalization
        │
        ▼
Integrity
        │
        ▼
Feature computation
        │
        ▼
Publication
```

Where component contracts permit, several consecutive operations
may execute within the same processing context.

Conceptually:

```rust
fn process_observation(
    observation: NativeObservation,
    normalizer: &mut Normalizer,
    integrity: &mut Integrity,
    processor: &mut Processor,
    output: &mut Output,
) -> Result<(), ProcessingError> {
    let normalized = normalizer.normalize(observation)?;
    let accepted = integrity.process(normalized)?;

    for event in accepted {
        let derived = processor.process(event)?;
        output.publish(derived)?;
    }

    Ok(())
}
```

This example illustrates direct composition rather than a final
Rust interface.

The actual implementation must preserve batch boundaries,
lifecycle information, recovery outcomes and component contracts.

Do not introduce an intermediate channel between every operation
merely because those operations appear as separate building blocks.

---

## 14. Fixed Fan-Out

A producer may provide observations to several consumers.

For example:

```text
Integrity-accepted trades
        │
        ├── Rolling imbalance
        ├── Trade arrival intensity
        ├── Absorption estimator
        └── Recorder
```

The consumer population is established during execution-plan
compilation.

Static should construct the required output relationships directly.

The implementation must determine whether fan-out requires:

- Sequential direct invocation.
- Shared immutable observations.
- Borrowed observation views.
- Independent bounded queues.
- Separate owned representations.
- Dedicated consumer execution contexts.

Do not allocate or copy the complete observation population for
each consumer unless the selected ownership contracts require it.

---

## 15. Fan-Out Delivery Semantics

Fixed fan-out must establish explicit delivery guarantees.

Consider:

```text
Accepted observation
        │
        ├── Required financial processor
        ├── Required recorder
        └── Optional diagnostic consumer
```

These consumers may have different delivery requirements.

The required financial processor may require every accepted
observation.

The recorder may require durable acknowledgment.

The diagnostic consumer may permit explicitly reported omissions.

The implementation must distinguish:

- Successful delivery to one consumer.
- Successful delivery to all required consumers.
- Optional consumer delivery failure.
- Durable recording completion.
- Partial delivery failure.

If one required consumer accepts an observation and another fails,
the resulting partial delivery must remain explicit.

Do not claim atomic delivery across independent consumers unless
the actual communication and state-transition mechanisms establish
that guarantee.

The graph compiler must validate the applicable delivery policies
before execution.

---

## 16. Fixed Fan-In

A processing component may receive several upstream inputs.

For example:

```text
Binance trades ───┐
Bybit trades ─────┼── Merge
OKX trades ───────┘
```

Alternatively:

```text
Trades ────────────┐
Depth ─────────────┼── Feature processor
Open interest ─────┤
Funding rates ─────┘
```

The compiler establishes the complete input population.

The processing component remains responsible for its declared
runtime interpretation of those inputs.

The framework must not assume that fan-in automatically means:

- Chronological sorting.
- Financial merging.
- Equal observation frequencies.
- Simultaneous input availability.
- Synchronized financial state.

The selected component contract determines how the inputs are
combined.

---

## 17. Independent Processing Branches

Static must support several independent execution branches within
one instance.

For example:

```text
Branch A

    Binance trades
        ↓
    Trade processing
        ↓
    Feature output

Branch B

    Bybit depth
        ↓
    Depth integrity
        ↓
    Liquidity analysis
        ↓
    Recording
```

The branches may have different:

- Acquisition requirements.
- Processing requirements.
- Execution contexts.
- Resource allocations.
- Instrumentation settings.
- Failure policies.
- Output destinations.

Failure in one branch must not necessarily terminate an unrelated
branch.

The compiled graph must establish their actual dependencies and
failure relationships.

However, independently configured branches inside the same process
still share the operating system's process resources and failure
boundary.

Stronger isolation may require separate Static instances.

---

## 18. Shared Intermediate Computation

Several downstream components may require the same intermediate
financial calculation.

For example:

```text
Authoritative depth state
        │
        ▼
Near-touch liquidity representation
        │
        ├── Churn estimator
        ├── Liquidity lifetime estimator
        └── Replenishment estimator
```

Where compatible, the intermediate representation should be
computed once and reused.

The framework should distinguish:

- Explicitly shared computations.
- Independently configured computations.
- Computationally equivalent operations.
- Financially different operations.

For example, two rolling estimators using different time windows
must not automatically share mutable computational state merely
because they use the same implementation.

Automatic computation sharing should be introduced only where
equivalence and state ownership can be established.

Do not introduce a sophisticated graph optimization system before
demonstrating its necessity.

Initially, explicitly selected shared building blocks may provide
a simpler and more maintainable mechanism.

---

## 19. Shared Acquisition

Several processing components may consume one compatible
acquisition source.

For example:

```text
Binance BTCUSDT trades
        │
        ├── Native custom processor
        │
        └── Trade normalizer
                │
                ├── Normalized recorder
                │
                └── Trade integrity
                        │
                        ├── Spectra
                        └── Custom processor
```

The user should not need to create several identical physical
WebSocket subscriptions merely because several components require
the same acquired observations.

Where the acquisition contracts are compatible, use fixed fan-out.

However, acquisition sharing must remain explicit.

Do not automatically consolidate acquisitions with different:

- Native feed variants.
- Financial observation semantics.
- Timestamp requirements.
- Depth coverage.
- Isolation requirements.
- Delivery requirements.

The user may intentionally select separate physical connections
for performance or operational isolation.

---

## 20. Shared Financial State

Several components may require access to the same reconstructed
financial state.

For example:

```text
Depth integrity
        │
        ▼
Authoritative order book
        │
        ├── Absorption processor
        ├── Liquidity estimator
        ├── Imbalance processor
        └── Custom financial component
```

Where compatible, use one authoritative state owner.

The compiled execution relationships must establish:

- Which component owns mutable state.
- Which consumers require state access.
- Which consumers require accepted incremental changes.
- Which consumers require snapshots.
- Which consumers may borrow state.
- Which consumers require independently owned representations.
- How state generations are propagated.

Avoid reconstructing identical order books independently for
every downstream component.

However, separately configured books or financial interpretations
may require independent state ownership.

---

## 21. Borrowed Financial State

For direct synchronous execution, a downstream component may
receive a borrowed view of an upstream financial state.

For example:

```text
Apply accepted depth update
        │
        ▼
Borrow current authoritative order-book state
        │
        ▼
Invoke compatible feature processor
        │
        ▼
Release borrowed state
        │
        ▼
Continue financial processing
```

This may avoid copying substantial financial state.

The implementation must preserve:

- Rust ownership guarantees.
- State consistency.
- Atomic financial update boundaries.
- Applicable financial generation.
- Valid state access lifetime.

A component must not retain an invalid borrowed state reference
after its permitted observation boundary.

Asynchronous consumers may require immutable snapshots,
versioned state representations or other compatible mechanisms.

Do not claim zero-copy state access unless the actual ownership
path establishes it.

---

## 22. Fixed Reference Relationships

A processing component may require additional reference
observations.

For example:

```text
Primary ETHBTC trades ──┐
                        ├── Convert
BTCUSDT reference ──────┘
                             │
                             ▼
                       USDT-valued observations
```

Another example:

```text
Trades ─────────────────┐
Depth ──────────────────┤
Latest open interest ───┼── Custom processor
Latest funding rate ────┘
```

The compiler establishes the reference relationships.

The reference values themselves remain mutable runtime state.

The reference consumer must define:

- Required reference initialization.
- Reference freshness requirements.
- Timestamp semantics.
- Missing reference behavior.
- Stale reference behavior.
- Reference invalidation.
- Acceptable validation level.

Do not automatically treat the most recently received reference
as compatible with every primary observation.

---

## 23. Registered Custom Graph Nodes

Registered custom components should participate in the processing
graph in the same general manner as built-in MarketForge components.

Architectural reference:

```text
.agents/research-and-development/README.md
```

Custom components are developed, tested, benchmarked, built and
registered outside Static.

The Static graph compiler consumes their registered identities,
available implementations and declared contracts.

A custom component may establish:

- One or several inputs.
- One or several outputs.
- Independent mutable state.
- Shared reference dependencies.
- Computational requirements.
- Historical initialization requirements.
- Custom financial semantics.

The graph must not restrict custom components to a predefined
linear transformation interface.

However, each component must declare enough information for its
execution relationships to be validated.

---

## 24. Composite Building Blocks

The framework should investigate reusable composite components.

A composite building block represents a previously defined
construction containing several smaller building blocks.

For example:

```text
Composite: Validated depth acquisition

    WebSocket acquisition
        ↓
    Depth normalization
        ↓
    Depth integrity
        ├── Required recovery
        └── Authoritative book state
```

The user could select this construction as one higher-level
building block instead of manually assembling it every time.

Another example:

```text
Composite: Order-flow feature preparation

    Trade integrity
        │
        ├── Trade imbalance
        ├── Arrival intensity
        └── Rolling volume
                │
                ▼
           Feature vector
```

Composite building blocks may improve usability without introducing
additional financial implementations.

The compiler should resolve the composite into its applicable
component relationships.

Do not introduce unnecessary runtime wrappers solely because a
group of components is presented as one building block in the TUI.

---

## 25. Reusable Subgraphs and Templates

Users may repeatedly construct similar financial pipelines.

The framework should consider reusable graph templates or
parameterized subgraphs.

For example:

```text
Template: Instrument feature pipeline

Parameters:

    Exchange
    Market
    Instrument
    Trade feed
    Depth feed
    Feature configuration
```

The template may resolve into:

```text
Acquisition
    ├── Trade normalization
    │       ↓
    │   Trade integrity
    │
    └── Depth normalization
            ↓
        Depth integrity
                │
                ▼
         Feature processor
```

Users could instantiate the same template for several instruments.

Templates should remain declarative and reproducible.

Distinguish:

- A reusable component implementation.
- A registered custom component.
- A reusable composite construction.
- A parameterized graph template.
- A complete Static execution recipe.

These concepts may require different persistence and versioning
contracts.

The exact template architecture remains deferred.

---

## 26. Execution Contexts

The processing graph should support several execution context
strategies.

Potential strategies include:

| Strategy | Intended use |
|---|---|
| Direct synchronous execution | Lightweight compatible processing |
| Shared async runtime | Network-oriented operations |
| Dedicated acquisition context | Acquisition isolation |
| Dedicated processing worker | Computationally expensive processing |
| Fixed worker group | Compatible parallel workloads |
| Independent publication context | Output isolation |
| External process | Bootstrap or other supported standalone capabilities |

A component's logical position in the graph does not independently
determine its execution context.

The compiler must account for:

- Computational requirements.
- Blocking behavior.
- State ownership.
- Communication requirements.
- Ordering requirements.
- Resource grants.
- Latency objectives.

The actual execution strategies must follow the completed
MarketForge runtime infrastructure.

---

## 27. Direct Execution Groups

Compatible consecutive components may execute within one
physical execution group.

For example:

```text
Execution group A

    Receive observation
        ↓
    Normalize
        ↓
    Validate
        ↓
    Update financial state
        ↓
    Calculate feature
```

The user may perceive these as five separate building blocks.

The physical execution implementation may perform them through
direct calls within one processing context.

This may reduce:

- Queue handoffs.
- Task scheduling.
- Synchronization.
- Ownership transfer.
- Temporary allocation.
- Runtime dispatch overhead.

Do not automatically create a separate task for every logical
component.

Execution grouping should follow actual component contracts and
measured performance requirements.

---

## 28. Execution Group Boundaries

Some component relationships require a separate execution context.

For example:

```text
Acquisition group
├── WebSocket reception
├── Native protocol handling
└── Native identity validation
        │
        ▼
Bounded communication
        │
        ▼
Processing group
├── Normalization
├── Integrity
├── Feature computation
└── Machine learning inference
```

This separation may protect acquisition from computationally
expensive downstream processing.

Potential reasons for an execution boundary include:

- Blocking operations.
- Computationally expensive processing.
- Independent acquisition scheduling.
- Burst absorption.
- State ownership.
- Multi-input coordination.
- Publication pressure.
- Recording pressure.

The compiler should establish the required execution boundaries
before continuous processing begins.

Do not eliminate a boundary solely because it introduces queue
or scheduling overhead.

Measure whether the boundary improves or harms the actual workload.

---

## 29. Scheduling Semantics

A fixed execution graph does not imply that all components execute
according to one global sequential schedule.

Independent financial observations may arrive asynchronously.

For example:

```text
Time 1:
    Binance trade arrives.

Time 2:
    Bybit depth update arrives.

Time 3:
    Binance trade arrives.

Time 4:
    Funding rate observation arrives.
```

The graph defines which components may consume these observations.

The runtime must still determine when applicable execution work
becomes ready.

Scheduling requirements may include:

- Immediate execution.
- Event-driven execution.
- Input readiness.
- Fixed worker scheduling.
- Bounded work per scheduling turn.
- Timer-driven execution.
- Financial window completion.

These requirements must follow the selected component contracts.

Do not introduce global graph traversal for every financial
observation when its affected downstream relationships are already
known.

---

## 30. Event-Driven Processing

Some components should execute when an applicable observation
arrives.

For example:

```text
Accepted trade
        │
        ▼
Trade imbalance state update
        │
        ▼
Optional feature emission
```

The arrival of an observation does not necessarily require every
downstream component to emit a result.

A stateful component may:

- Update internal state.
- Emit a result immediately.
- Emit several results.
- Emit no result.
- Complete a financial observation window.
- Establish readiness.
- Invalidate previously available state.

The execution interface must accommodate these different
computational outcomes.

Do not require every input event to produce exactly one output
event.

---

## 31. Timer-Driven Processing

Certain financial components may require time-driven execution.

Examples include:

- Time-based bars.
- Periodic feature emission.
- Rolling window expiration.
- Reference freshness checks.
- Periodic statistical summaries.
- Scheduled inference.

The graph compiler should establish applicable timer requirements.

Distinguish timers used for:

- Financial computation.
- Operational supervision.
- Performance instrumentation.
- Publication batching.
- Required protocol maintenance.

Where a selected component does not require timer-driven work,
avoid constructing unnecessary timer tasks.

Historical and continuous execution may require different clock
authorities.

A historical replay component must not automatically use the
current wall clock when its computation requires historical
observation time.

---

## 32. Multi-Input Scheduling

Components with several inputs require explicit scheduling
semantics.

Potential strategies include:

### Execute on any input

```text
Trade update ──────┐
Depth update ──────┼── Execute component
Funding update ───┘
```

### Execute on a designated primary input

```text
Trades
    Trigger computation

Depth
    Update reference state

Open interest
    Update reference state
```

### Execute after required inputs become available

```text
Wait for required financial state
        │
        ▼
Establish component readiness
        │
        ▼
Begin computation
```

### Execute according to a financial window

```text
Collect compatible observations
        │
        ▼
Window completion
        │
        ▼
Emit financial result
```

The component must define its required behavior.

The framework must not impose one universal scheduling policy on
all multi-input components.

---

## 33. Financial Time Domains

The processing graph must preserve the applicable financial
time domains.

Potential domains include:

- Exchange event time.
- Trade execution time.
- Native publication time.
- Local application receipt time.
- Processing admission time.
- Financial effective time.
- Output availability time.

For example, funding observations may describe a financial value
that becomes effective at a later settlement boundary.

A trade observation may describe an execution that occurred
before its native publication time.

The graph must not implicitly reinterpret these timestamps.

The selected component contract determines which time domain
governs its financial computation.

---

## 34. Ordering Across Independent Inputs

Independent acquisition sources do not necessarily deliver
observations in chronological event-time order.

For example:

```text
Arrival order:

    Exchange A event timestamp: 1002
    Exchange B event timestamp: 1000
    Exchange A event timestamp: 1003
```

Several ordering contracts may be appropriate:

- Preserve observed arrival order.
- Preserve ordering independently per acquisition.
- Apply bounded event-time reordering.
- Use the existing Merge ordering contract.
- Use explicitly defined reference-state semantics.

The execution graph must not automatically sort every financial
observation globally.

Global ordering may introduce substantial latency and buffering.

Exact chronological ordering may be impossible to establish for
independently arriving live observations without additional
assumptions about future arrivals.

The selected ordering contract must remain explicit.

---

## 35. Event-Time Progress and Watermarks

Some multi-input financial processors may require an explicit
representation of event-time progress.

Potential mechanisms include:

- Per-input progress tracking.
- Watermarks.
- Bounded lateness.
- Explicit observation completion boundaries.
- Existing MarketForge Merge coordination.

These mechanisms should be introduced only where the actual
financial component requires them.

For example:

```text
Input A progress:
    Event time 1005

Input B progress:
    Event time 1002

Processor:
    May only finalize observations according to its declared
    ordering and lateness contract.
```

The implementation must establish how it handles:

- Delayed observations.
- Idle acquisition sources.
- Disconnected sources.
- Late observations.
- Recovery observations.
- Input generation changes.

Silence from an acquisition source must not automatically be
interpreted as proof that no earlier observation will arrive.

Do not introduce watermark coordination into minimal native or
arrival-order processing pipelines that do not require it.

---

## 36. Reference Alignment and Temporal Causality

A component consuming multiple financial representations must
preserve applicable information availability boundaries.

For example:

```text
Trade observed at time T
        │
        ▼
Compute feature using reference information available
according to the selected financial time contract.
```

The most recent reference event timestamp does not necessarily
prove that the corresponding information was available when the
primary observation occurred.

The graph must support explicit reference alignment semantics.

Potential contracts include:

- Latest reference available at processing time.
- Latest reference available before a primary event.
- Event-time aligned reference state.
- Bounded freshness.
- Explicit delayed computation.

These contracts produce different financial results.

The selected behavior must remain explicit and reproducible.

Do not silently introduce future information during historical
verification or model feature preparation.

---

## 37. Atomic Observation and State Boundaries

The processing graph must preserve the financial atomicity
requirements of its components.

For example:

```text
Native depth message
├── Bid change A
├── Bid change B
└── Ask change C
```

If the applicable financial contract requires these changes to
be applied atomically, downstream components must not observe
an invalid intermediate state.

The correct relationship may be:

```text
Apply complete accepted depth update
        │
        ▼
Establish updated authoritative state
        │
        ▼
Invoke downstream processors
```

Direct execution must not expose intermediate financial states
that were previously protected by the completed integrity
implementation.

Likewise, graph communication must preserve applicable:

- Native batch boundaries.
- Normalized batch boundaries.
- Financial acceptance boundaries.
- Financial generation transitions.
- State invalidation boundaries.

---

## 38. Fixed Communication Mechanisms

The processing graph may use different communication mechanisms
depending on component requirements.

Potential mechanisms include:

- Direct function calls.
- Borrowed observations.
- Owned observations.
- Shared immutable observations.
- Bounded channels.
- Fixed fan-in.
- Fixed fan-out.
- Explicit state access.
- Compatible synchronization primitives.

The compiler should select or validate the applicable mechanism.

Do not force every building block to communicate through a
universal serialized message representation.

For in-process financial computation, serialization should
generally be unnecessary unless an actual component or
communication boundary requires it.

Reuse existing MarketForge communication primitives wherever
compatible.

---

## 39. Queue Configuration

Where an execution relationship requires a queue, meaningful
configuration should be available.

Potential controls include:

- Message capacity.
- Financial record capacity.
- Retained payload-byte capacity.
- Maximum batch size.
- Admission deadline.
- Backpressure behavior.
- Queue residence-time diagnostics.

The selected queue must have an explicit owner and resource
allocation.

A queue with a larger capacity may absorb greater bursts but
may also increase retained memory and processing delay.

The compiler should identify queue relationships in the
physical execution plan.

Do not interpret the absence of a general-purpose StreamRouter
as evidence that the processing graph contains no queues.

---

## 40. Queue Elimination

For compatible direct execution relationships, Static should
avoid unnecessary intermediate queues.

For example:

```text
Before:

Normalizer
    ↓
Queue
    ↓
Integrity
    ↓
Queue
    ↓
Feature processor

After:

Normalizer
    ↓
Integrity
    ↓
Feature processor
```

Potential benefits include:

- Reduced task wakeups.
- Reduced synchronization.
- Reduced allocation.
- Reduced ownership transfer.
- Reduced queue residence time.

However, queue elimination may increase coupling between
processing stages.

A slow downstream component may directly delay its upstream
component.

The implementation must evaluate the complete workload rather
than optimize only an isolated operation.

---

## 41. Backpressure Policies

Each applicable graph edge must have a defined backpressure
contract.

Potential policies include:

- Bounded waiting.
- Explicit admission failure.
- Consumer suspension.
- Consumer termination.
- Upstream execution suspension.
- Financial invalidation.
- Financial recovery.
- Instance failure.
- Explicitly loss-tolerant delivery.

The selected policy must remain compatible with the financial
requirements of both producer and consumer.

For example:

```text
Integrity-accepted observations
        │
        ▼
Required stateful feature processor
```

must not silently discard accepted observations if the processor
requires uninterrupted input continuity.

An optional diagnostic output may use a different policy.

The resulting omissions must remain explicit and must not
silently compromise required financial execution.

---

## 42. Backpressure Propagation

The compiler should establish how pressure propagates through
the fixed graph.

For example:

```text
Acquisition
        ↓
Normalization
        ↓
Integrity
        ↓
Feature processor
        ↓
Slow output
```

A slow output may affect:

- Its own publication queue.
- The upstream feature processor.
- Financial state progression.
- Native acquisition.

The exact propagation depends on the selected execution and
delivery contracts.

For a fixed fan-out:

```text
Feature processor
        ├── Required recorder
        └── Optional diagnostics
```

a slow diagnostic consumer should not necessarily block the
required recorder.

The implementation must establish the actual isolation and
backpressure guarantees.

Do not assume independent consumers remain isolated merely
because they appear as separate graph nodes.

---

## 43. Memory and Data Ownership

The physical execution graph must establish explicit data
ownership at its communication boundaries.

Potential ownership strategies include:

- Exclusive mutable ownership.
- Borrowed read-only access.
- Owned observation transfer.
- Shared immutable ownership.
- Reusable buffer ownership.
- Independently retained state.

Avoid unnecessary:

- Financial observation cloning.
- Complete order-book copying.
- Intermediate allocation.
- Temporary collection construction.
- Reference-counted cloning.
- Serialization.
- Repeated representation conversion.

Different component relationships may require different ownership
strategies.

Do not impose a universal shared-pointer representation merely
because some graph edges require shared ownership.

Use the least expensive correct ownership mechanism appropriate
to the selected relationship.

---

## 44. Preallocation and Reusable State

Where resource requirements can be established during initialization,
Static should investigate preallocation.

Potential preallocated resources include:

- Communication buffers.
- Temporary decoding buffers.
- Financial observation batches.
- Fixed fan-out populations.
- Feature vectors.
- Rolling state storage.
- Inference input buffers.

Preallocation may reduce allocation activity during continuous
execution.

However, excessive preallocation may waste resources and increase
memory pressure.

The compiler must distinguish:

- Fixed resource requirements.
- Configurable resource limits.
- Estimated state requirements.
- Workload-dependent state growth.

Do not claim that all runtime allocation can be eliminated merely
because the execution topology is fixed.

---

## 45. Resource Assignment

The processing graph should expose its applicable resource
requirements to the completed Resource Manager.

Potential assignments include:

- Async runtime workers.
- Dedicated processing workers.
- CPU affinity.
- CPU placement.
- Memory budgets.
- Queue resources.
- Financial state resources.
- Recording resources.
- Temporary initialization resources.

The compiled plan must establish which components share an
execution context and which require independent execution.

Resource assignment must remain separate from financial topology.

Changing an explicitly permitted CPU allocation does not
necessarily change the component graph.

However, operational resource changes must not silently alter
financial ordering, state ownership or delivery guarantees.

Detailed resource coordination belongs to milestone 08.

---

## 46. Parallel Execution

Static may execute independent graph branches concurrently.

For example:

```text
Acquisition A → Processing A → Output A

Acquisition B → Processing B → Output B
```

Where compatible, independent computations may use separate
processing resources.

A component may also support internal parallel processing.

However, parallel execution must account for:

- Financial ordering.
- Mutable state ownership.
- Determinism requirements.
- Communication costs.
- Synchronization costs.
- Memory consumption.
- Resource allocations.

Do not automatically parallelize stateful financial computation
across observations.

For example, sequential order-book updates may require exclusive
ordered access to the same mutable state.

Parallelism should follow the actual computational contract.

---

## 47. Deterministic Execution Requirements

Some components may require reproducible execution ordering.

This may be particularly important for:

- Historical replay.
- Research verification.
- Stateful financial calculations.
- Model feature generation.
- Regression testing.

The processing graph should support deterministic execution
where its input population and scheduling contract permit it.

However, continuous acquisition from independent exchanges
introduces nondeterministic observation arrival.

Distinguish:

```text
Deterministic component behavior

Deterministic replay ordering

Deterministic scheduling

Identical live observation arrival
```

These are not equivalent.

Static must not claim identical live execution results across
runs when the actual financial input ordering differs.

Where reproducibility is required, preserve the applicable
observation sequence, configuration and timing evidence.

---

## 48. Batch Processing

Some components may benefit from processing observations in
batches.

Potential examples include:

- Native trade batches.
- Normalization batches.
- Feature calculations.
- Machine learning inference.
- Recording.
- External publication.

Batching may reduce:

- Function invocation overhead.
- Allocation overhead.
- Scheduling overhead.
- Serialization overhead.
- External I/O overhead.

However, batching may also introduce additional latency.

The framework must distinguish:

- Original native financial batches.
- Integrity acceptance batches.
- Computational batches.
- Publication batches.
- Recording batches.

These boundaries are not interchangeable.

Do not silently change financial atomicity or information
availability merely to improve batching efficiency.

User-configurable batching must have explicit semantics and
inspectable performance implications.

---

## 49. Feedback Relationships

The initial processing graph should prioritize clearly
resolvable acyclic data-processing relationships.

Arbitrary cyclic graph dependencies must not be supported
without explicit semantics.

For example:

```text
Processor A → Processor B
     ▲             │
     └─────────────┘
```

Such a construction may represent:

- An accidental graph cycle.
- A delayed feedback relationship.
- An iterative algorithm.
- A state-dependent control mechanism.

These cases require different execution models.

The initial compiler should reject unsupported cyclic
relationships.

A component maintaining its own internal previous state does
not inherently introduce a graph cycle.

Future support for feedback must establish:

- State ownership.
- Feedback timing.
- Initialization.
- Scheduling.
- Resource limits.
- Termination behavior.
- Failure behavior.

The exact feedback architecture remains deferred.

---

## 50. Control Relationships Versus Financial Relationships

The processing graph must distinguish financial observations
from operational control information.

For example:

```text
Financial relationship:

    Normalizer → Integrity

Control relationship:

    Integrity → Recovery service
```

A recovery service may return an initialization result to the
integrity component.

This does not necessarily represent an unsupported financial
processing cycle.

Other control relationships may include:

- Shutdown requests.
- Resource grant updates.
- Recovery requests.
- Readiness notifications.
- Initialization completion.
- Publication acknowledgments.
- Bootstrap coordination.

The implementation must preserve distinct semantics for these
relationships.

Do not introduce a general-purpose financial message bus merely
to deliver operational control information.

Likewise, do not mix operational commands with ordinary
financial observations in a way that obscures their ordering
or authority requirements.

---

## 51. Generation Authority Across Graph Relationships

The compiled graph must preserve applicable financial and
operational generation authority.

For example:

```text
Acquisition generation 1
        │
        ▼
Financial generation 1
        │
        ▼
Feature processing state
```

After an interruption:

```text
Acquisition generation 1 revoked
        │
        ▼
Financial generation 1 invalidated
        │
        ▼
Recovery
        │
        ▼
Replacement financial generation established
```

Delayed observations from obsolete generations must not
silently modify replacement financial state.

This requirement applies to:

- Direct execution.
- Buffered communication.
- Fixed fan-in.
- Fixed fan-out.
- Shared state access.
- Recovery completions.
- Bootstrap catch-up.

The implementation must preserve the completed MarketForge
generation contracts without requiring Dynamic Live's
StreamRouter.

---

## 52. Readiness Propagation

The graph must establish component readiness dependencies.

For example:

```text
Trade acquisition:
    Ready

Trade integrity:
    Ready

Depth acquisition:
    Connected

Depth integrity:
    Synchronizing

Open interest:
    Waiting for initial observation

Feature processor:
    Waiting for required financial inputs
```

A component may be constructed without being computationally
ready.

Readiness may depend on:

- Native subscription confirmation.
- Financial state initialization.
- Required reference availability.
- Bootstrap completion.
- Minimum historical observation population.
- Resource admission.
- Output availability.

The compiled graph establishes which components depend on
these conditions.

Do not report an entire Static pipeline as financially ready
merely because all operating-system processes and tasks have
started.

---

## 53. Partial Graph Readiness

A Static execution graph may contain several independent branches.

One branch may become ready before another.

For example:

```text
Branch A:
    Trades → Normalization → Publication
    Status: Ready

Branch B:
    Depth → Integrity → Spectra
    Status: Waiting for snapshot
```

The execution environment should distinguish:

- Instance lifecycle.
- Acquisition readiness.
- Financial readiness.
- Component readiness.
- Branch readiness.
- Complete workload readiness.

Independent branches should not necessarily wait for unrelated
initialization work.

However, components requiring several inputs must not claim
readiness until their declared requirements have been satisfied.

The applicable startup policy must remain explicit.

---

## 54. Financial Discontinuity Propagation

A financial discontinuity must propagate to the affected graph
relationships.

For example:

```text
Depth integrity
        │
        ├── Liquidity estimator
        ├── Absorption estimator
        └── Custom depth processor
```

When authoritative depth state becomes invalid, the compiled
relationships identify the affected components.

Possible downstream responses include:

- Suspend output.
- Reset affected state.
- Report degraded readiness.
- Preserve independent state.
- Request reinitialization.
- Wait for replacement financial state.
- Terminate processing.

Each component must apply its own declared financial
discontinuity contract.

Do not automatically reset every component in the graph when
one acquisition reconnects.

Do not preserve state across a discontinuity when the component
requires verified uninterrupted financial history.

---

## 55. Failure Propagation

The graph compiler should establish the applicable failure
dependencies before execution.

Potential failure scopes include:

| Scope | Example |
|---|---|
| Operation | One rejected observation |
| Component | Custom processing failure |
| Acquisition | Native connection termination |
| Financial state | Order-book invalidation |
| Branch | Required processor unavailable |
| Instance | Unrecoverable execution failure |

Failure propagation must follow the actual dependency
relationships.

For example:

```text
Trades ──────────────┐
                     ├── Required combined processor
Depth ───────────────┘

Trades
    └── Independent trade-only processor
```

A depth failure may suspend the combined processor while the
independent trade-only processor continues operating.

Do not rediscover these relationships dynamically.

The execution plan already establishes the applicable
dependencies.

---

## 56. Custom Component Failure Isolation

Registered custom components may introduce computational
failures or excessive resource consumption.

Potential problems include:

- Invalid financial calculations.
- Unexpected processing errors.
- Excessive memory allocation.
- Blocking operations.
- Long-running computation.
- Rust panics.
- Resource exhaustion.

The framework must establish the applicable execution and
failure boundaries.

A custom component executing inside the Static process is not
automatically isolated from the rest of that process.

For stronger isolation, the future Research and Development
architecture may support separate process boundaries or other
explicit execution mechanisms.

Such isolation introduces additional communication costs.

The user must be able to understand the performance and
operational trade-offs.

Do not promise complete custom component isolation solely
because components have separate logical graph identities.

---

## 57. Graph Startup Ordering

The processing graph must establish a valid construction and
startup sequence.

Conceptually:

```text
Compiled execution plan
        │
        ▼
Acquire applicable resource ownership
        │
        ▼
Construct required operational services
        │
        ▼
Construct downstream components
        │
        ▼
Establish fixed communication relationships
        │
        ▼
Initialize financial state
        │
        ▼
Start required acquisition
        │
        ▼
Complete applicable Bootstrap preparation
        │
        ▼
Establish component and branch readiness
```
t.

The execution plan establishes this initialization requirement.

The applicable Bootstrap coordinator prepares the historical
observations and establishes the required catch-up relationship.

The graph must preserve:

- Initialization input compatibility.
- Component state ownership.
- Historical observation ordering.
- Continuous observation buffering.
- Financial continuity.
- Delivery continuity.
- Explicit handoff authorization.

Bootstrap should not require constructing an independent
processing graph with different financial algorithms.

The same compatible stateful component implementation should
be initialized and subsequently used for continuous execution.

Detailed Bootstrap integration belongs to milestone 09.

---

## 59. Historical Replay and Finite Execution

Where compatible with the completed MarketForge architecture,
the processing graph should support deterministic replay for
verification and benchmarking.

For example:

```text
Recorded observations
        │
        ▼
Existing financial components
        │
        ▼
Registered custom processor
        │
        ▼
Verification output
```

A replay source may produce a finite observation population.

The graph must distinguish:

- Temporary absence of observations.
- Source interruption.
- Source failure.
- Explicit finite replay completion.

A finite input completing does not necessarily mean every
downstream component has finished processing.

Applicable buffers, windows and output contracts must be
completed according to their declared semantics.

The exact integration with Historical pipelines belongs to
the future Research and Development architecture.

Do not build a second Historical execution engine inside Static.

---

## 60. Graph Shutdown

The processing graph must support controlled termination.

Shutdown should account for:

- Acquisition termination.
- Pending financial observations.
- Bounded queue contents.
- Stateful processing.
- Outstanding recovery operations.
- Bootstrap preparation.
- Required publication completion.
- Recording completion.
- Resource release.

Different components may have different shutdown contracts.

For example:

```text
Recorder:
    Complete applicable accepted durable writes.

Feature processor:
    Complete or explicitly discard unfinished state
    according to its declared shutdown policy.

Acquisition:
    Revoke applicable native authority and close connections.
```

The compiled relationships should determine the appropriate
shutdown coordination.

Do not assume every queue must always be drained regardless
of financial generation validity.

Do not report successful shutdown while owned execution tasks,
connections or resource reservations remain active.

Detailed instance lifecycle belongs to milestone 07.

---

## 61. Performance Instrumentation

The processing graph should support optional measurements at
meaningful component and communication boundaries.

Potential measurements include:

- Component execution latency.
- Queue residence time.
- Input waiting duration.
- Output admission duration.
- Financial state update latency.
- Fan-out delivery cost.
- Multi-input coordination latency.
- Scheduling delay.
- Throughput.
- Allocation behavior.
- Retained state size.
- Backpressure.
- CPU utilization.

Instrumentation should be configurable according to the
selected workload.

Where detailed measurements are disabled, avoid unnecessary:

- Clock observations.
- Histogram updates.
- Diagnostic allocations.
- Per-observation logging.
- Metric aggregation.
- Background sampling.

Required financial correctness evidence remains independent
of optional performance measurements.

---

## 62. Graph-Level Latency Measurement

Graph-level latency should reflect actual execution
relationships.

For example:

```text
T0
Native observation received
        │
        ▼
T1
Normalization complete
        │
        ▼
T2
Integrity complete
        │
        ▼
T3
Feature processing begins
        │
        ▼
T4
Feature processing complete
        │
        ▼
T5
Output admission complete
```

Applicable measurements may include:

| Measurement | Definition |
|---|---|
| Normalization duration | T1 - T0 |
| Integrity duration | T2 - T1 |
| Processing queue residence | T3 - T2 |
| Feature computation duration | T4 - T3 |
| Output admission duration | T5 - T4 |
| Complete observed path | T5 - T0 |

This representation assumes a simple causally related
linear observation path.

More sophisticated graphs may include:

- Multiple independent inputs.
- Stateful windows.
- Fan-out.
- Buffered financial processing.
- Aggregated outputs.
- Reference observations.
- Asynchronous publication.

The measurement architecture must establish meaningful
correlation for those relationships.

Do not subtract unrelated timestamps and describe the result
as end-to-end processing latency.

---

## 63. Critical Processing Paths

Where detailed instrumentation is enabled, the framework
should investigate identifying critical processing paths.

For example:

```text
Trades ──── Normalization ──── Integrity ────┐
                                           │
Depth ───── Normalization ──── Integrity ───┼── Feature
                                           │       │
Funding ─── Normalization ──────────────────┘       ▼
                                                Inference
                                                    │
                                                    ▼
                                                  Output
```

A performance bottleneck may arise from:

- One expensive component.
- Slow upstream acquisition.
- Input synchronization.
- Queue accumulation.
- Required reference state.
- Slow publication.
- Recording pressure.
- Resource contention.

The inspection infrastructure should make these causes
distinguishable.

For example, a feature processor waiting for a funding
observation is not necessarily computationally slow.

Do not attribute all waiting time to the component that
eventually produces the output.

---

## 64. Graph Inspection

Static should expose an inspectable representation of its
compiled processing graph.

For example:

```text
STATIC PROCESSING GRAPH

Instance:
    btc-microstructure

Logical components:
    12

Physical execution groups:
    4

Physical WebSocket connections:
    3

Direct component relationships:
    8

Bounded communication relationships:
    4

Dynamic StreamRouter:
    Not instantiated

Dynamic stream registry:
    Not instantiated

Registered custom components:
    2

Bootstrap:
    Completed

Detailed instrumentation:
    Enabled
```

Inspection should also expose applicable:

- Component identities.
- Component implementation versions.
- Input and output relationships.
- Execution group assignments.
- Resource grants.
- Communication mechanisms.
- Queue capacities.
- Financial readiness.
- Initialization state.
- Failure dependencies.
- Effective instrumentation.

The exact inspection representation belongs to the completed
Static control and Forge integration architecture.

---

## 65. Component-Level Performance Inspection

Where instrumentation is enabled, users should be able to
inspect individual graph components.

For example:

```text
COMPONENT INSPECTION

Component:
    custom_liquidity_estimator

Implementation:
    user.liquidity_estimator

Version:
    1.2.0

Execution group:
    processing-02

Inputs:
    Accepted trades
    Authoritative depth state

Output:
    Liquidity features

Execution strategy:
    Direct invocation

Input rate:
    Measured observations per second

Processing latency:
    p50 / p95 / p99 / p99.9

Queue residence:
    Not applicable

Retained state:
    Measured or accounted bytes

Instrumentation:
    Detailed

Financial readiness:
    Ready
```

The TUI should distinguish:

- Computational processing latency.
- Input waiting.
- Communication delay.
- Output backpressure.
- Financial recovery.
- Historical initialization.

Disabled and unavailable measurements must not be displayed
as zero latency.

Opening an inspection view must not introduce unnecessary
financial hot-path processing.

---

## 66. Logical and Physical TUI Views

The unified Forge TUI should eventually provide two
complementary graph representations.

### Logical construction view

Shows the financial building blocks and their relationships.

```text
Acquisition
    ├── Trade processing
    └── Depth processing
             │
             ▼
       Feature processor
             │
             ▼
          Inference
```

### Physical execution view

Shows how the compiled graph actually executes.

```text
Acquisition context A
        │
        ▼
Queue A ───────────────┐
                       │
Acquisition context B  │
        │              │
        ▼              ▼
Queue B ─────── Processing group
                       │
                       ▼
                Publication context
```

The logical view helps users understand their financial
construction.

The physical view helps users understand its performance
and resource implications.

The TUI must not assume that the logical graph directly
corresponds to physical threads or tasks.

---

## 67. Interactive Graph Construction

The unified Forge TUI should make complex graph construction
accessible.

Users should be able to:

- Select built-in components.
- Select registered custom components.
- Add multiple component instances.
- Configure component parameters.
- Connect compatible input and output ports.
- Create independent processing branches.
- Establish fixed fan-in.
- Establish fixed fan-out.
- Select shared financial state.
- Configure resource requirements.
- Configure communication boundaries.
- Validate the complete graph.
- Inspect the compiled physical execution plan.

The authoritative TOML recipe remains the persistent
representation of the construction.

The Rust compiler remains responsible for authoritative
compatibility validation.

The TUI should facilitate graph construction rather than
implement financial compatibility independently.

Detailed interface implementation belongs to milestone 11.

---

## 68. Reusable Construction Profiles

The framework may eventually expose reusable physical
execution profiles.

Potential examples include:

### Minimal latency

```text
Dedicated acquisition
Direct compatible processing
Minimal optional instrumentation
Explicitly selected output behavior
```

### Balanced

```text
Shared compatible acquisition
Bounded processing communication
Basic instrumentation
Independent publication context
```

### Computationally intensive

```text
Independent acquisition contexts
Dedicated processing workers
Bounded intermediate queues
Explicit computational resource allocation
```

These are conceptual profiles.

They must not replace fine-grained component configuration.

Applying a profile must not silently alter financial semantics.

The compiler should expose the actual effective settings
selected by a profile.

Do not claim that a profile universally produces the best
performance without workload-specific measurements.

---

## 69. Execution Specialization

Static should investigate specialization of compatible
physical execution paths.

Potential opportunities include:

- Direct linear component composition.
- Concrete component implementations.
- Generic composition.
- Fixed callable relationships.
- Specialized communication mechanisms.
- Initialization-time instrumentation selection.
- Preallocated processing state.

However, an arbitrary graph described through TOML does not
automatically become a newly specialized Ru
The exact ordering must follow the actual st function.

Distinguish:

```text
Rust compile-time specialization

Initialization-time graph compilation

Continuous execution through fixed relationships
```

All three may contribute to performance.

The implementation must avoid combinatorial growth in
specialized execution implementations.

Do not generate or compile new Rust source code for every
ordinary recipe unless a future explicitly designed
specialization mechanism demonstrates a real requirement.

---

## 70. Avoiding Framework Overhead

The modular construction framework must not introduce
unnecessary continuous execution overhead.

Potential undesirable behavior includes:

- Looking up component identities for every observation.
- Searching graph edges for every output.
- Repeatedly validating already compiled relationships.
- Repeatedly reading configuration.
- Allocating universal message envelopes unnecessarily.
- Serializing in-process financial observations.
- Scheduling a separate task for every building block.
- Broadcasting observations to components that do not
  consume them.
- Executing disabled instrumentation paths.

The compiler should convert the general construction model
into efficient fixed execution relationships.

The fact that the TUI exposes a flexible graph constructor
must not require a correspondingly expensive general-purpose
runtime graph interpreter.

---

## 71. Graph Optimization Methodology

Optimization should follow measured evidence.

```text
Construct correct financial graph
        │
        ▼
Establish reproducible workload
        │
        ▼
Measure current execution
        │
        ▼
Identify actual bottleneck
        │
        ▼
Modify physical execution strategy
        │
        ▼
Verify financial equivalence
        │
        ▼
Repeat benchmark
```

Potential optimization areas include:

- Execution group placement.
- Intermediate queue elimination.
- Communication ownership.
- Shared intermediate calculations.
- Financial state access.
- Allocation reduction.
- Worker assignment.
- Task scheduling.
- Batching.
- Instrumentation overhead.

Do not optimize the logical financial graph by silently
changing its financial behavior.

For example, sampling depth observations less frequently may
reduce computational load but changes the financial observation
population.

Such a change must remain explicit in the user's construction.

---

## 72. Resource and Performance Trade-Offs

The framework must expose meaningful execution trade-offs.

| Strategy | Potential benefit | Potential cost |
|---|---|---|
| Direct invocation | Minimal handoffs | Upstream blocked by slow processing |
| Dedicated workers | Execution isolation | Scheduling and communication overhead |
| Shared financial state | Reduced duplication | Ownership and synchronization requirements |
| Independent state | Stronger isolation | Additional memory and computation |
| Larger queues | Greater burst tolerance | Increased memory and tail latency |
| Small queues | Reduced retained backlog | Earlier backpressure |
| Batching | Improved throughput | Additional observation delay |
| Detailed metrics | Bottleneck visibility | Measurement overhead |

The correct strategy depends on the selected financial
workload.

Static should provide control without implying that one
configuration is universally optimal.

---

## 73. Verification of Graph Construction

The processing graph compiler and constructor must be
independently verifiable.

Representative construction scenarios include:

- Linear processing.
- Fixed fan-out.
- Fixed fan-in.
- Independent processing branches.
- Shared acquisition.
- Shared financial state.
- Explicitly shared intermediate computation.
- Multiple registered custom components.
- Compatible multi-input processing.
- Composite building blocks.
- Required initialization dependencies.
- Optional component elimination.

Verification must establish that:

- Selected components are constructed.
- Required dependencies are present.
- Excluded components are not constructed.
- Fixed communication relationships match the compiled plan.
- Required financial contracts are preserved.
- Dynamic Live StreamRouter is not instantiated.

The actual test matrix must follow the completed component
population.

---

## 74. Communication Verification

Communication verification must establish applicable:

- Correct direct delivery.
- Correct fixed fan-out.
- Correct fixed fan-in.
- Complete required consumer delivery.
- Explicit optional consumer omission behavior.
- Native observation ordering.
- Financial batch ordering.
- Generation authority.
- Backpressure.
- Queue resource enforcement.
- Shutdown behavior.

Where several consumers receive the same financial
observation, verify their actual delivery outcomes.

Do not establish correctness solely by measuring the number
of observations emitted by the producer.

The required consumer populations and accepted financial
results must also be verified.

---

## 75. Financial State Verification

Representative state verification scenarios include:

- Independent component state.
- Explicit shared financial state.
- Borrowed authoritative state.
- Immutable state snapshots.
- State generation replacement.
- Financial state invalidation.
- Concurrent state access.
- Discontinuity propagation.
- Component state reset.
- Historical initialization.

The verification must establish that downstream processors
cannot observe incompatible or obsolete authoritative state.

Where optimization eliminates copying or synchronization,
verify that the resulting ownership contract remains correct.

Do not replace existing financial state correctness tests
with graph-level throughput tests.

---

## 76. Multi-Input Verification

Multi-input verification should exercise:

- Different observation frequencies.
- Asynchronous arrival.
- Out-of-order event timestamps.
- Missing initial references.
- Stale reference observations.
- Idle inputs.
- Late observations.
- Disconnected inputs.
- Replacement financial generations.
- Recovery observations.
- Explicit finite replay completion.

For example:

```text
Trades:
    Continuous high-frequency observations

Depth:
    Periodic native updates

Open interest:
    Intermittent state observations

Funding:
    Differently timed financial observations
```

The selected processor must behave according to its declared
input synchronization and financial time contracts.

Do not infer correctness from successful processing of
artificially synchronized input fixtures alone.

---

## 77. Failure and Backpressure Verification

Representative operational scenarios include:

- One slow downstream consumer.
- One failed optional output.
- One failed required output.
- Acquisition interruption.
- Financial state invalidation.
- Queue exhaustion.
- Custom component failure.
- Worker saturation.
- Resource exhaustion.
- Bootstrap initialization failure.
- Instance shutdown during active processing.

Verification must establish that failures propagate according
to the compiled dependency relationships.

Independent branches should remain operational where their
contracts permit.

Required dependent components must not continue claiming
valid output after losing required financial state.

---

## 78. Negative Graph Verification

Representative invalid constructions include:

- Unknown component implementation.
- Missing required component input.
- Invalid input multiplicity.
- Incompatible financial representation.
- Incompatible shared financial state.
- Unsupported cyclic dependency.
- Invalid execution context.
- Unsupported communication mechanism.
- Incompatible ordering contract.
- Invalid backpressure policy.
- Missing required initialization.
- Invalid resource request.
- Incompatible registered component version.
- Missing required output relationship.

The compiler should reject incompatible constructions
before continuous execution wherever possible.

Runtime failures must remain explicit where the relevant
condition cannot be established during compilation.

---

## 79. Graph Performance Benchmarking

The processing graph must be benchmarked using equivalent
financial workloads.

Representative comparison scenarios include:

| Scenario | Purpose |
|---|---|
| Dynamic Live routed execution | Existing dynamic baseline |
| Static linear direct execution | Measure eliminated routing and handoffs |
| Static execution with bounded queues | Measure communication and isolation |
| Fixed fan-out | Measure multiple-consumer delivery |
| Fixed fan-in | Measure input coordination |
| Shared financial state | Measure reduced reconstruction and copying |
| Independent financial state | Measure isolation trade-offs |
| Shared intermediate computation | Measure computational reuse |
| Registered custom components | Measure extension overhead |
| Instrumentation enabled | Measure diagnostic overhead |
| Instrumentation disabled | Measure minimal optional overhead |

Benchmarks should preserve equivalent:

- Financial input populations.
- Financial validation requirements.
- Output semantics.
- Required consumer populations.
- Applicable ordering contracts.
- Resource limits.

Do not attribute performance differences caused by omitted
financial guarantees to graph optimization.

---

## 80. Benchmark Measurement Requirements

Applicable measurements include:

- Complete processing path latency.
- Component processing latency.
- Queue residence time.
- Scheduling delay.
- Input coordination delay.
- Fan-out cost.
- Output admission delay.
- Sustained throughput.
- Successfully delivered observations.
- Retained financial state.
- CPU consumption.
- Memory consumption.
- Allocation activity.
- Backpressure.
- Explicit observation omissions.

Latency statistics should include applicable:

- Median.
- p95.
- p99.
- p99.9.
- Maximum.
- Sample population.

Benchmarks should identify:

- Hardware configuration.
- Compiler version.
- Build profile.
- Execution strategy.
- Component population.
- Resource allocation.
- Offered input rate.
- Successfully processed input rate.
- Instrumentation configuration.

Performance results must remain reproducible and interpretable.

---

## 81. Implementation Tasks

When this milestone begins:

1. Inspect the completed component contracts and execution-plan compiler.
2. Establish the logical processing graph representation.
3. Establish the physical execution graph representation.
4. Establish fixed component instance relationships.
5. Establish compatible component input and output contracts.
6. Establish direct linear execution.
7. Establish fixed fan-out.
8. Establish fixed fan-in.
9. Establish independent processing branches.
10. Establish compatible shared acquisition.
11. Establish compatible shared financial state.
12. Establish explicit shared intermediate computation.
13. Establish reusable composite building block requirements.
14. Establish execution context representation.
15. Establish direct execution groups.
16. Establish required execution boundaries.
17. Establish event-driven processing contracts.
18. Establish timer-driven processing contracts where required.
19. Establish multi-input scheduling semantics.
20. Preserve applicable financial time domains.
21. Preserve financial ordering contracts.
22. Establish applicable reference alignment semantics.
23. Preserve atomic financial observation boundaries.
24. Establish efficient communication mechanisms.
25. Establish queue configuration and ownership.
26. Establish applicable backpressure policies.
27. Establish backpressure propagation.
28. Establish financial data ownership.
29. Establish applicable resource assignment.
30. Establish compatible parallel execution.
31. Establish deterministic replay requirements.
32. Establish compatible batching.
33. Reject unsupported feedback relationships.
34. Distinguish control relationships from financial relationships.
35. Preserve generation authority.
36. Establish readiness propagation.
37. Establish partial graph readiness.
38. Establish financial discontinuity propagation.
39. Establish compiled failure propagation relationships.
40. Establish custom component execution boundaries.
41. Establish graph startup coordination.
42. Establish Bootstrap requirement integration.
43. Establish finite replay completion semantics where applicable.
44. Establish controlled graph shutdown.
45. Integrate optional graph instrumentation.
46. Establish graph-level performance measurements.
47. Establish effective graph inspection.
48. Prepare logical and physical graph representations for Forge.
49. Establish deterministic graph construction tests.
50. Establish communication verification.
51. Establish financial state verification.
52. Establish multi-input verification.
53. Establish failure and backpressure verification.
54. Establish negative graph verification.
55. Benchmark equivalent Dynamic Live and Static workloads.
56. Document supported and deferred execution strategies.

Do not introduce a new Dynamic Live StreamRouter.

Do not implement the complete Research and Development framework
inside this milestone.

Do not introduce speculative graph optimization infrastructure
without measured justification.

Publication and recording integration belong to milestone 06.

Complete instance lifecycle belongs to milestone 07.

Resource coordination belongs to milestone 08.

Bootstrap integration belongs to milestone 09.

---

## 82. Acceptance Criteria

This milestone is complete when:

- Static can construct fixed processing graphs from compatible
  reusable components.
- The graph can include registered custom components when their
  implementations are available.
- Linear processing is supported.
- Fixed fan-in is supported.
- Fixed fan-out is supported.
- Independent processing branches are supported.
- Compatible shared acquisition is supported.
- Compatible shared financial state is supported.
- Required intermediate computations can be shared explicitly.
- Logical and physical execution relationships remain distinguishable.
- Component relationships remain structurally immutable.
- Dynamic Live StreamRouter is not instantiated.
- Dynamic stream registration is not required.
- Runtime destination discovery is not required.
- Direct execution is available where compatible.
- Unnecessary queues are avoided.
- Required communication boundaries remain explicit.
- Financial ordering requirements are preserved.
- Applicable financial time semantics are preserved.
- Multi-input synchronization requirements remain explicit.
- Financial observation atomicity is preserved.
- Financial state has explicit ownership.
- Generation authority remains enforced.
- Required delivery guarantees remain present.
- Backpressure behavior is explicit.
- Partial delivery failures remain observable.
- Component readiness follows compiled dependencies.
- Financial invalidation propagates correctly.
- Failure propagation follows fixed relationships.
- Independent branches remain isolated where their contracts permit.
- Optional components remain uninstantiated.
- Required graph resources remain bounded and accounted for.
- Bootstrap requirements can be represented.
- Graph execution can be started and stopped predictably.
- Optional instrumentation remains genuinely optional.
- Logical and physical graph inspection is available.
- Graph verification exercises actual execution relationships.
- Performance comparisons preserve equivalent financial contracts.
- Existing Dynamic Live behavior remains intact.

The final acceptance criteria must be adapted to the actual
completed MarketForge implementation.

---

## 83. Deferred Decisions

The following decisions remain intentionally unresolved:

- Exact logical graph representation.
- Exact physical execution graph representation.
- Component node representation.
- Component port representation.
- Fixed communication relationship representation.
- Direct callable representation.
- Generic composition strategy.
- Static and dynamic dispatch boundaries.
- Execution group representation.
- Scheduling implementation.
- Worker placement.
- Supported timer mechanisms.
- Financial event-time progress representation.
- Watermark support.
- Queue implementation.
- Financial data ownership strategy.
- Shared financial state representation.
- Shared intermediate computation mechanism.
- Composite component representation.
- Reusable graph template representation.
- Supported feedback mechanisms.
- Graph resource accounting.
- Custom component isolation.
- Historical replay integration.
- Graph instrumentation.
- Critical path measurement.
- Graph benchmark implementation.
- Logical and physical TUI visualization.
- Exact execution configuration schema.

These decisions must be established through inspection of the
completed MarketForge implementation and representative
performance measurements.

Do not introduce speculative abstractions solely to satisfy
the conceptual graph architecture.

---

## 84. Final Architectural Principle

The Static processing graph should provide unrestricted construction
within explicit component compatibility and execution contracts.

```text
Research and Development
        │
        ▼
Registered custom building blocks
        │
        ▼
MarketForge component catalogue
        │
        ▼
Unified Forge pipeline constructor
        │
        ▼
Declarative logical graph
        │
        ▼
Execution-plan compiler
        │
        ▼
Specialized physical execution graph
        │
        ▼
Continuous financial processing
```

The user determines which building blocks are required and how
they are connected.

The compiler establishes their compatible relationships.

The Static executable constructs the required physical execution
topology.

The reusable components perform the actual financial and
computational operations.

Construction must remain flexible.

Execution relationships must remain fixed.

The Dynamic Live StreamRouter must not be instantiated.

Communication should occur directly wherever the selected
contracts permit it.

Queues, synchronization and scheduling should exist only where
they serve an actual execution requirement.

Financial ordering, state ownership, generation authority and
delivery guarantees must remain preserved.

The framework must support increasingly sophisticated user-defined
financial systems without becoming an increasingly expensive
general-purpose runtime interpreter.

The TUI should make the construction intuitive.

The TOML recipe should make it reproducible.

The compiler should make it valid.

The physical execution graph should make it efficient.initialization and
financial dependencies.

Downstream communication relationships must be available before
upstream components begin ordinary financial delivery.

Startup failures must release partially constructed components
and owned resources.

Do not leave orphaned graph tasks or partially operational
acquisition relationships after failed construction.

---

## 58. Relationship With Bootstrap

The processing graph must support stateful components requiring
historical initialization.

For example:

```text
Acquisition
        │
        ▼
Financial integrity
        │
        ▼
Stateful liquidity estimator
        │
        ▼
Feature publication
```

The liquidity estimator may require several hours of historical
observations before producing meaningful outpu
