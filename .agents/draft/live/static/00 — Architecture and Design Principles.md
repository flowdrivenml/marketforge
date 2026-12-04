# 00 — Architecture and Design Principles

## 1. Status

Status: Architectural reference — deferred implementation.

MarketForge Static is a planned specialized execution environment within MarketForge Live.

Implementation must begin only after the preceding Live, Bootstrap, Resource Management and unified Forge TUI milestones have been completed and verified.

This document establishes architectural decisions, execution boundaries and permanent design principles.

It does not establish final implementation schemas or require immediate changes to the existing Live infrastructure.

The actual implementation must be based on the completed MarketForge architecture available when Static development begins.

---

## 2. Architectural Objective

MarketForge Static provides a configuration-driven financial execution environment designed to minimize unnecessary runtime overhead.

Its principal objective is to allow operators to exchange runtime flexibility for:

- Lower acquisition latency.
- Lower processing latency.
- More predictable execution.
- Higher sustained throughput.
- Reduced allocation overhead.
- Reduced synchronization overhead.
- Explicit execution topology.
- Explicit resource allocation.
- Fine-grained performance control.
- Independent process ownership.

Static should enable the construction of specialized execution pipelines without requiring the complete dynamically managed Live environment.

The objective is not to reproduce every Dynamic Live capability inside another executable.

The objective is to reuse the existing MarketForge components while eliminating infrastructure that is unnecessary for a particular execution topology.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| Project ownership | MarketForge Live |
| Executable | Standalone Rust binary |
| Proposed binary name | `marketforge-static` |
| Execution topology | Immutable after initialization |
| Configuration | Declarative execution recipes |
| Component construction | Initialization-time compilation |
| Financial algorithms | Reused from existing MarketForge components |
| Acquisition | Dedicated native instrument connections |
| Native delivery | Direct validated communication where possible |
| Financial routing | Fixed communication topology |
| Runtime flexibility | Deliberately restricted |
| Multiple instances | Independent operating-system processes |
| Resource ownership | Explicit or centrally granted |
| Exchange quotas | Shared or explicitly partitioned |
| Bootstrap | Existing standalone Bootstrap executable |
| Orchestration | Forge |
| User interface | Unified Python Forge TUI |
| Performance instrumentation | Optional and configurable |
| Financial correctness | Determined by explicit output contracts |
| Performance acceptance | Reproducible measurements |

These decisions establish the intended architectural direction.

Detailed implementation choices must remain consistent with the completed MarketForge infrastructure.

---

## 4. Position Within MarketForge

Static belongs to the Live execution environment.

It is not a new independent financial engine.

```text
MarketForge
│
├── Forge
│   │
│   ├── Workspace management
│   ├── Configuration management
│   ├── Historical orchestration
│   ├── Process supervision
│   ├── CLI
│   └── Unified Python TUI
│
└── Engine
    │
    ├── Historical
    │   ├── Normalize
    │   ├── Merge
    │   └── Convert
    │
    ├── Live
    │   │
    │   ├── Dynamic execution
    │   │   └── marketforge-live
    │   │
    │   ├── Static execution
    │   │   └── marketforge-static
    │   │
    │   ├── Bootstrap
    │   │   └── marketforge-bootstrap
    │   │
    │   └── Live infrastructure
    │       ├── Exchange acquisition
    │       ├── Financial normalization
    │       ├── Financial integrity
    │       ├── Recovery
    │       ├── Processing
    │       ├── Recording
    │       ├── Publication
    │       └── Operational instrumentation
    │
    └── Shared
        ├── Financial domain models
        ├── Financial algorithms
        └── Persistence infrastructure
```

The exact Rust module organization must be determined after inspecting the completed implementation.

Do not move functionality into new modules solely to reproduce this conceptual diagram.

---

## 5. Architectural Separation

MarketForge should distinguish reusable functionality from execution-environment ownership.

### Reusable functionality

Reusable functionality performs a particular infrastructure or financial operation.

Examples include:

```text
Establish a WebSocket connection.

Construct a native subscription command.

Normalize a native trade.

Apply an order-book update.

Validate a native sequence.

Convert financial quantities.

Update a financial feature.

Write a financial recording.
```

These operations should not inherently require the complete Dynamic Live environment.

### Execution-environment ownership

Execution-environment ownership determines:

- Which components are instantiated.
- Which inputs are required.
- How components communicate.
- When components start.
- How resources are assigned.
- How failures propagate.
- How processing terminates.

Dynamic Live and Static provide different answers to these questions.

They should not provide different implementations of the same underlying financial algorithm.

---

## 6. Dynamic Live Execution

Dynamic Live is designed around continuously managed financial execution.

A representative architecture is:

```text
Live Application
        │
        ▼
Stream Registry
        │
        ▼
Dependency and Demand Management
        │
        ▼
WebSocket Manager
        │
        ▼
Shared Physical Connections
        │
        ▼
Native Message Routing
        │
        ▼
Source Runtimes
        │
        ▼
Canonical StreamRouter
        │
        ▼
Downstream Processing
```

This architecture supports:

- Dynamic stream registration.
- Dynamic stream removal.
- Demand-based activation.
- Shared connection ownership.
- Dynamic subscription reconciliation.
- Runtime dependency management.
- General-purpose routing.
- Multiple consumers.
- Runtime configuration changes.
- Operational management.

The corresponding runtime infrastructure is valuable.

Static must not be interpreted as evidence that the Dynamic Live architecture is unnecessary.

Dynamic Live and Static serve different execution requirements.

---

## 7. Static Execution

Static establishes its component relationships before continuous execution begins.

A representative pipeline is:

```text
Validated execution recipe
        │
        ▼
Compiled execution plan
        │
        ▼
Dedicated WebSocket acquisition
        │
        ▼
Fixed native identity validation
        │
        ▼
Normalization
        │
        ▼
Financial integrity
        │
        ▼
Financial processing
        │
        ▼
Direct publication
```

The actual pipeline may contain fewer or more components.

The important architectural property is that the relationship between those components is already known when execution starts.

Static should not require runtime stream discovery, arbitrary graph mutation or general-purpose destination resolution when the execution plan already establishes the necessary relationships.

---

## 8. Composition Roots

Dynamic Live and Static should act as separate composition roots.

```text
                  Reusable Components
                          │
             ┌────────────┴────────────┐
             ▼                         ▼
    Dynamic Live                 Static
    Composition Root             Composition Root
             │                         │
    Dynamic execution            Immutable execution
```

A composition root is responsible for:

- Loading configuration.
- Validating execution requirements.
- Constructing components.
- Establishing dependencies.
- Assigning resources.
- Starting execution.
- Coordinating lifecycle.
- Performing shutdown.

A composition root should not independently implement the financial algorithms executed by its components.

For example, the Static composition root must not contain a second Binance normalizer merely because the existing Live normalizer is currently constructed through a Source runtime.

Instead, the reusable normalization boundary should be separated from Live-specific construction where necessary.

---

## 9. Standalone Process Architecture

Static should execute as an independent operating-system process.

Proposed executable:

```text
marketforge-static
```

A Static instance must not require:

- A running Dynamic Live daemon.
- The Dynamic Live management API.
- The Dynamic Live stream registry.
- The Dynamic Live dependency graph.
- A running Python TUI.
- A continuously executing Forge orchestration process.

It may require shared infrastructure according to its selected pipeline.

Examples include:

- PostgreSQL.
- An authorized exchange quota allocation.
- Historical dataset publications.
- Bootstrap preparation.
- An optional Resource Manager.
- External publication consumers.

These dependencies must be explicit.

A raw native acquisition instance should not require PostgreSQL merely because another supported Static pipeline uses financial recording.

---

## 10. Multiple Instance Ownership

Multiple Static processes may operate simultaneously.

```text
Host
│
├── Dynamic Live
│   └── marketforge-live
│
├── Static instance A
│   └── BTCUSDT native acquisition
│
├── Static instance B
│   └── ETHUSDT financial processing
│
├── Static instance C
│   └── Multi-exchange feature generation
│
└── Static instance D
    └── Custom financial processing
```

Each instance owns an independent:

- Process lifecycle.
- Execution plan.
- Configuration snapshot.
- Component population.
- Native acquisition population.
- Processing state.
- Output configuration.
- Local resource allocation.
- Failure state.

One instance must not acquire implicit authority over another instance's financial state.

Shared external infrastructure must be coordinated through explicit contracts.

Operating-system process isolation reduces direct failure propagation but does not independently prevent resource contention.

Several instances may still compete for CPU, memory, disk, network bandwidth and exchange quotas.

---

## 11. Instance Identity

Each Static instance should have an explicit logical identity.

Distinguish applicable identities:

| Identity | Responsibility |
|---|---|
| Recipe ID | Identifies the reusable configuration |
| Instance ID | Identifies one logical Static execution instance |
| Process ID | Identifies the operating-system process |
| Execution generation | Identifies one execution lifetime |
| Plan identity | Identifies the compiled topology |
| Configuration identity | Identifies the effective configuration |
| Acquisition identity | Identifies an acquired native stream |
| Connection generation | Identifies physical connection authority |
| Processing generation | Identifies applicable computational state |
| Recording identity | Identifies durable recorded observations |

These identities are not interchangeable.

Restarting an instance may preserve its logical instance identity while creating a new execution generation.

Reconnecting a physical WebSocket must not create an unrelated Static instance.

Durable recording identity must remain consistent with the completed financial recording architecture.

---

## 12. Initialization-Time Compilation

Static should establish an immutable execution plan before starting continuous execution.

```text
Execution recipe
        │
        ▼
Load referenced configuration
        │
        ▼
Resolve instrument metadata
        │
        ▼
Resolve native feed capabilities
        │
        ▼
Validate component compatibility
        │
        ▼
Resolve fixed dependencies
        │
        ▼
Validate resource requirements
        │
        ▼
Resolve communication topology
        │
        ▼
Compile execution plan
```

The execution plan should establish everything that is reasonably knowable before runtime.

Examples include:

- Native instrument identities.
- Native market classifications.
- Selected exchange endpoints.
- Subscription arguments.
- Financial format configurations.
- Required normalization operations.
- Integrity requirements.
- Financial recovery capabilities.
- Processing dependencies.
- Output destinations.
- Queue requirements.
- Resource limits.
- Optional instrumentation.
- Bootstrap requirements.

The resulting plan should be inspectable without executing the associated financial workload.

---

## 13. Compilation Boundaries

The term compilation has three distinct meanings within Static.

### Rust compilation

Rust compilation creates the executable and its supported component implementations.

Applicable mechanisms may include:

- Concrete types.
- Generics.
- Static dispatch.
- Monomorphization.
- Compiler inlining.
- Feature-gated dependencies.

### Execution-plan compilation

Execution-plan compilation transforms a declarative recipe into a validated runtime construction plan.

This occurs during initialization.

It should not require compiling Rust source code.

### Continuous execution

Continuous execution processes financial observations using the previously constructed component population.

The continuous path should avoid repeating configuration and topology resolution.

```text
Rust compilation
    Establish available execution implementations.

Execution-plan compilation
    Select and construct the required implementation.

Continuous execution
    Process observations through the selected topology.
```

Do not confuse initialization-time immutability with a requirement that every instrument or configuration value be a Rust compile-time constant.

---

## 14. Runtime Selection of Specialized Implementations

Static should select appropriate execution implementations during initialization.

Conceptually:

```rust
match compiled_plan.execution_strategy() {
    ExecutionStrategy::Native => {
        execute_native_pipeline(compiled_plan)
    }

    ExecutionStrategy::Normalized => {
        execute_normalized_pipeline(compiled_plan)
    }

    ExecutionStrategy::IntegrityValidated => {
        execute_validated_pipeline(compiled_plan)
    }
}
```

This example is illustrative.

The exact Rust implementation must be established through source inspection and performance measurements.

Where appropriate, different execution strategies can reuse generic components while providing distinct concrete execution paths.

Avoid unnecessary repeated runtime decisions such as:

```rust
if normalization_enabled {
    normalize(message);
}

if integrity_enabled {
    validate(message);
}

if detailed_metrics_enabled {
    record_metrics();
}
```

These decisions may be resolved during initialization when the selected topology is immutable.

However, do not introduce an excessive number of specialized implementations merely to eliminate inexpensive branches.

Specialization can increase binary size, compilation time and instruction-cache pressure.

Use measured performance evidence to establish the appropriate specialization boundaries.

---

## 15. Immutable Execution Plan

The compiled execution plan remains structurally immutable during an instance lifetime.

The plan should not permit arbitrary runtime mutation of:

- Acquisition population.
- Instrument identities.
- Feed selection.
- Component relationships.
- Financial processing dependencies.
- Financial interpretation.
- Output representation.
- Communication topology.

Changing these properties requires establishing a new validated execution plan.

The instance must be restarted or replaced through an explicit lifecycle transition.

This restriction is a deliberate architectural feature.

It allows the implementation to avoid infrastructure whose purpose is supporting arbitrary runtime topology changes.

---

## 16. Runtime State Is Not Immutable

An immutable execution plan does not imply immutable financial or operational state.

Static components must continue maintaining necessary runtime state.

Examples include:

- Physical connection state.
- Subscription acknowledgment state.
- Connection generation.
- Native sequence state.
- Trade identity state.
- Order-book state.
- Recovery attempts.
- Financial processing state.
- Recording progress.
- Publication progress.
- Bootstrap progress.
- Resource utilization.
- Failure state.

For example:

```text
Compiled acquisition:

    Binance BTCUSDT
    Diff-depth feed
    Selected publication interval
    Fixed destination

Connection generation 1 fails.

Connection generation 2 restores the same acquisition.
```

The topology remains unchanged.

The connection and financial integrity generations evolve according to their existing lifecycle contracts.

---

## 17. Dedicated Native Acquisition

Static should use dedicated native acquisition relationships.

The required financial instrument must be established before the physical connection begins.

```text
Physical connection
        │
        ▼
One authoritative native instrument
        │
        ▼
Fixed native identity contract
        │
        ▼
Fixed downstream destination
```

A connection may potentially support several compatible native channels for the same instrument.

For example:

```text
BTCUSDT
├── Trades
└── Depth
```

However, single-subscription connections should also be supported.

The simplest acquisition topology is:

```text
One connection
    One instrument
        One native subscription
            One direct destination
```

The selected arrangement must comply with exchange connection restrictions.

---

## 18. Fixed Acquisition Identity and Subscription Guardrails

Each Static market-data connection must be associated with an explicitly resolved native subscription population.

The subscription population is established during execution-plan compilation and remains immutable throughout the applicable acquisition lifetime.

A physical connection may acquire:

- A single instrument and channel.
- Multiple channels for the same instrument.
- Multiple compatible instruments.
- Multiple compatible native feed variants.
- Exchange-wide or market-wide observations where supported.

Potential financial channels include:

- Trades.
- Order book depth.
- Open interest.
- Funding rates.
- Liquidations.
- Mark prices.
- Index prices.
- Other supported native financial observations.

Only channels supported by the applicable exchange protocol and completed MarketForge infrastructure may be selected.

Do not assume that every financial observation is available through a public WebSocket feed.

### Acquisition identity

The expected acquisition identity may include:

- Exchange.
- Native market.
- Settlement.
- Instrument type.
- Native symbol.
- Selected channel.
- Feed variant.
- Native endpoint.
- Applicable subscription scope.

The execution-plan compiler must establish the expected native message population and its corresponding consumer relationships.

### Connection topology

Static must not enforce a universal single-instrument connection policy.

Operators should be able to select connection arrangements appropriate to their workload.

Potential arrangements include:

- Dedicated connection per subscription.
- Dedicated connection per instrument.
- Shared connection for a fixed instrument population.
- Shared connection for compatible financial channels.
- Direct delivery of an entire native connection population to a custom consumer.

The selected topology must comply with native exchange restrictions and message compatibility requirements.

### Fixed identity validation

The required behavior is:

```text
Native message received
        │
        ▼
Validate compiled acquisition contract
        │
        ├── Compatible
        │       Continue execution
        │
        └── Incompatible
                Explicit failure
```

The implementation must not silently attribute unexpected observations to an unrelated instrument, channel or financial feed.

For messages containing multiple financial records, the applicable identity validation must cover the complete message population.

Checking only the first record is insufficient when the native message format can contain several instruments.

### Fixed native delivery

Where the execution topology establishes a single destination, Static should deliver native observations directly without unnecessary general-purpose routing or payload partitioning.

Where several destinations are required, the execution-plan compiler should establish their relationships before continuous execution begins.

Use efficient fixed demultiplexing or precompiled routing where necessary.

Do not introduce dynamic destination discovery when the complete destination population is already known.

### Custom consumer logic

Static should facilitate custom financial processing implemented by its users.

A custom component may intentionally consume:

- The complete native message population of a connection.
- Observations from several instruments.
- Multiple financial channels.
- Original native message batches.
- Normalized financial observations.
- Integrity-accepted financial observations.
- Reconstructed financial state.
- Derived financial observations.

The framework must not unnecessarily partition native messages when the selected consumer requires the complete original population.

Custom consumers must declare their applicable input contracts and processing requirements.

The exact extension interfaces, component registration mechanisms and custom Rust integration framework will be established during subsequent architectural development.

Do not prematurely restrict Static to the currently implemented financial channels or processing components.

### Architectural principle

Static refers to the immutability of the execution topology, not the number of instruments, subscriptions or processing components.

A Static pipeline may be arbitrarily sophisticated while remaining structurally immutable during execution.

Resolve acquisition ownership, native identity contracts and consumer relationships before execution.

Retain only the runtime classification and coordination genuinely required by the selected workload.
---

## 19. Direct Native Delivery

Dynamic Live requires a general-purpose native routing mechanism for shared acquisition.

```text
Incoming native message
        │
        ▼
Resolve native identity
        │
        ▼
Search or index routing destinations
        │
        ▼
Select destination
```

Static should establish its destination during execution-plan compilation.

```text
Incoming native message
        │
        ▼
Validate expected identity
        │
        ▼
Previously established destination
```

The second architecture does not inherently require a general-purpose routing table.

Where a fixed acquisition contains multiple channels, the corresponding fixed channel relationships may still require lightweight demultiplexing.

Do not claim that every form of routing disappears merely because the instrument is fixed.

The objective is to eliminate unnecessary destination discovery and general-purpose multi-instrument processing.

---

## 20. Native Message Representation

The acquisition infrastructure should preserve the distinction between:

- Original exchange-native payload.
- Parsed native representation.
- Routed native representation.
- Partitioned native representation.
- Normalized financial representation.

Where practical, Static should preserve original native bytes without unnecessary copying.

For financial processing pipelines, the parsed native representation may be reused by subsequent components.

A representative optimization opportunity is:

```text
Existing path:

    Native bytes
        ↓
    Parse for protocol handling
        ↓
    Parse for routing
        ↓
    Parse for normalization
```

An alternative execution path may permit:

```text
Native bytes
        ↓
Parse once
        │
        ├── Protocol classification
        ├── Fixed identity validation
        └── Financial normalization
```

The actual representation and parsing strategy must be established through benchmarks.

Preserving a parsed representation may reduce repeated parsing but increase retained memory or ownership complexity.

Do not introduce a universal parsed-message representation without evaluating its cost across supported workloads.

---

## 21. Native Feed Semantics

Static must consume the authoritative native feed definitions established by Live.

An execution plan should resolve applicable:

- Native exchange endpoint.
- Protocol.
- Channel.
- Instrument identity.
- Feed variant.
- Publication frequency.
- Depth coverage.
- Snapshot semantics.
- Incremental update semantics.
- Native quantity representation.
- Native timestamp semantics.
- Sequence representation.
- Authentication requirements.

The selected feed must remain fixed throughout an acquisition lifetime.

Changing the feed may change the financial observation contract.

For example:

```text
Deep incremental order-book feed
```

and:

```text
Fast limited-depth snapshot feed
```

are not interchangeable merely because both represent order-book information.

Static must preserve feed provenance and make the effective observation contract inspectable.

---

## 22. Financial Observation Versus Market Activity

Static cannot recover information that the exchange never publishes.

Distinguish:

```text
Actual exchange activity

Native feed publication

Local message acquisition

Financial processing

Feature publication
```

A faster native feed may expose more intermediate changes.

It does not automatically expose every individual order placement, cancellation or amendment.

Likewise, reducing internal processing latency does not increase native exchange publication frequency.

Static must not describe a complete recording of native messages as a complete recording of exchange matching-engine activity.

This distinction is particularly important for future:

- Cancellation statistics.
- Flash liquidity detection.
- Liquidity lifetime measurements.
- Hidden liquidity estimation.
- Order-flow statistics.
- Cross-exchange research.
- Spectra feature generation.
- Machine learning datasets.

---

## 23. Pipeline Data Contracts

The execution-plan compiler must understand the applicable input and output contracts of reusable components.

Conceptually:

```text
Native observation
        │
        ▼
Normalized observation
        │
        ▼
Integrity-accepted observation
        │
        ▼
Financial state
        │
        ▼
Derived observation
```

These representations establish different guarantees.

| Representation | Guarantee |
|---|---|
| Native observation | Exchange-native payload received |
| Routed native observation | Native payload associated with an established identity |
| Normalized observation | Native payload interpreted into a financial representation |
| Integrity-accepted observation | Applicable financial validation completed |
| Reconstructed state | State established using the required financial continuity contract |
| Derived observation | Financial computation performed using compatible inputs |

A component must declare which representation it requires.

The compiler must reject relationships where the upstream output does not satisfy the downstream input contract.

---

## 24. Minimal Native Pipeline

A minimal native acquisition pipeline may consist of:

```text
WebSocket acquisition
        │
        ▼
Required protocol handling
        │
        ▼
Fixed identity validation
        │
        ▼
Native output
```

This pipeline does not require:

- Financial normalization.
- Canonical financial domain construction.
- Trade identity reconciliation.
- Order-book reconstruction.
- Financial recovery.
- Dynamic dependency management.
- Canonical StreamRouter.
- Derived financial processing.

The output remains native and financially unverified.

Users selecting this pipeline may perform financial interpretation independently.

Required transport correctness must remain enforced.

---

## 25. Normalized Pipeline

A normalized pipeline may consist of:

```text
Native acquisition
        │
        ▼
Financial normalization
        │
        ▼
Normalized output
```

The normalizer interprets native financial fields according to the selected financial format contract.

However, normalization alone does not establish:

- Complete trade continuity.
- Authoritative order-book state.
- Successful financial recovery.
- Complete delivery coverage.

Normalized-only output must remain distinguishable from integrity-accepted financial output.

Do not introduce a configuration option that removes integrity processing while retaining an output contract claiming integrity validation.

---

## 26. Integrity-Validated Pipeline

An integrity-validated pipeline includes the required financial validation components.

```text
Native acquisition
        │
        ▼
Normalization
        │
        ▼
Financial integrity
        │
        ├── Financial recovery when required
        │
        ▼
Accepted financial output
```

The specific financial validation requirements depend on the selected feed and instrument.

For example, depth processing may require:

- Initial snapshot acquisition.
- Buffered incremental observations.
- Native sequence validation.
- Snapshot bridging.
- Atomic order-book updates.
- Generation fencing.
- Explicit invalidation and recovery.

These guarantees must not be weakened to improve benchmark results.

Static should reduce unnecessary infrastructure surrounding the financial operation rather than change the meaning of financial acceptance.

---

## 27. Optional Components

Static must instantiate only the functionality required by the execution plan.

Potential optional components include:

| Component | Required when |
|---|---|
| Normalizer | Normalized or downstream financial representation is required |
| Integrity controller | Integrity-accepted output is required |
| Recovery executor | Applicable financial recovery is required |
| Merge | Several compatible financial inputs must be combined |
| Convert | Financial valuation or unit conversion is required |
| Spectra | Financial feature generation is required |
| Recorder | Durable financial recording is required |
| Publisher | External output is required |
| Bootstrap | Historical state initialization is required |
| Management interface | External runtime control or inspection is required |
| Detailed instrumentation | Performance diagnostics are requested |

The absence of an optional component should not require constructing inactive state solely to satisfy a general runtime interface.

---

## 28. Static Processing Relationships

Static must support fixed processing relationships beyond a single linear pipeline.

For example:

```text
Acquisition A ──┐
                ├── Merge
Acquisition B ──┘
                     │
                     ▼
                  Convert
                     │
                     ▼
                   Output
```

Other relationships may include:

```text
Acquisition
    │
    ├── Recorder
    │
    └── Financial processor
            │
            ├── Feature output
            └── External publication
```

The execution-plan compiler must resolve:

- Input relationships.
- Output relationships.
- Fixed dependencies.
- Fan-in.
- Fan-out.
- Ordering requirements.
- Synchronization requirements.
- Resource ownership.

A fixed execution graph may still require queues and scheduling boundaries.

Static should eliminate unnecessary dynamic graph management, not necessary computational coordination.

---

## 29. Direct Component Communication

Where component contracts permit, Static should favor direct communication.

Potential communication mechanisms include:

- Direct function calls.
- Mutable component ownership.
- Borrowed financial representations.
- Owned financial representations.
- Bounded channels.
- Shared immutable data.
- Fixed producer-consumer relationships.

For a linear pipeline, a direct call may be sufficient:

```text
Receive
    ↓
Normalize
    ↓
Validate
    ↓
Process
    ↓
Publish
```

However, other execution relationships may require asynchronous or concurrent communication.

For example:

```text
Acquisition thread A ──┐
                       ├── Fixed processing worker
Acquisition thread B ──┘
```

The correct communication strategy depends on workload characteristics and financial ordering requirements.

Do not assume that eliminating every queue improves latency or throughput.

A separate queue may improve execution isolation, absorb bursts or prevent expensive processing from blocking socket reception.

Measure the trade-off.

---

## 30. Elimination of Dynamic StreamRouter

Static must not instantiate the Dynamic Live StreamRouter.

All producer-consumer relationships must be resolved during
execution-plan compilation.

The compiled execution plan establishes:

- Component dependencies.
- Producer identities.
- Consumer identities.
- Input and output contracts.
- Communication mechanisms.
- Fan-in relationships.
- Fan-out relationships.
- Ordering requirements.
- Backpressure policies.
- Failure propagation relationships.

These relationships remain structurally immutable throughout
the Static execution lifetime.

### Direct execution

A simple linear pipeline may execute through direct component
invocation:

```text
Normalizer
    ↓
Integrity
    ↓
Feature processor
    ↓
Publisher
```

No intermediate general-purpose routing component is required.

### Fixed communication topology

More sophisticated pipelines may contain multiple producers
and consumers:

```text
Acquisition A ──┐
                ├── Merge ──┬── Custom processor
Acquisition B ──┘           │
                            └── Recorder
```

The execution-plan compiler establishes these communication
relationships before continuous execution begins.

Where required, components may communicate through:

- Direct function calls.
- Bounded channels.
- Fixed fan-out mechanisms.
- Shared immutable representations.
- Dedicated processing workers.
- Explicit synchronization boundaries.

The selected communication mechanisms must reflect the actual
execution requirements rather than the requirements of a
general-purpose dynamic routing environment.

### Reusable delivery primitives

Static may reuse individual delivery mechanisms, financial
contracts and synchronization primitives originating from
the Dynamic Live StreamRouter.

However, reusing these building blocks must not require
constructing the StreamRouter itself.

Static must not introduce:

- Runtime consumer discovery.
- Dynamic destination registration.
- Dynamic dependency resolution.
- Arbitrary subscription mutation.
- General-purpose publication routing.
- Redundant routing tables.

### Required correctness

Eliminating the Dynamic Live StreamRouter does not eliminate
applicable requirements for:

- Financial ordering.
- Delivery integrity.
- Backpressure.
- Publication acknowledgment.
- State initialization.
- Generation authority.
- Failure propagation.

These responsibilities must be established through the
compiled execution relationships and reusable components
where applicable.

Do not recreate the Dynamic Live StreamRouter under a
different name inside Static.

### Architectural principle

Dynamic Live resolves and manages producer-consumer
relationships during runtime.

Static establishes those relationships during initialization
and executes them directly.

The execution-plan compiler replaces the need for dynamic
financial routing.

---

## 31. Resource Ownership

Static must establish explicit resource ownership before continuous execution begins.

Applicable resources include:

- CPU threads.
- Async runtime workers.
- Dedicated processing workers.
- Memory.
- Queue capacity.
- Network connections.
- Exchange quotas.
- Disk bandwidth.
- Recording resources.
- Temporary Bootstrap storage.
- External publication capacity.

Distinguish:

```text
Configured resource limits

Authorized resource grants

Actual resource consumption
```

These are separate concepts.

Static must not claim to enforce an operating-system memory or CPU limit merely because a value appears in its configuration.

The implementation must distinguish application-level accounting from actual operating-system resource enforcement.

---

## 32. Standalone Resource Configuration

An independently operated Static instance may receive explicitly configured resource limits.

Illustrative configuration:

```toml
[resources]
cpu_workers = 4
memory_budget_bytes = 536870912

[resources.network]
maximum_connections = 4
```

This is not a finalized configuration schema.

The implementation must establish which resource controls are supported by the completed infrastructure and operating system.

Requested unsupported resource settings must be rejected or explicitly reported as unavailable.

Do not silently accept ineffective performance configuration.

---

## 33. Managed Resource Allocation

A centrally managed Static instance may receive resource grants from the completed MarketForge Resource Manager.

```text
MarketForge Resource Manager
        │
        ├── Dynamic Live
        ├── Static instance A
        ├── Static instance B
        ├── Bootstrap
        └── Historical workloads
```

The Resource Manager should coordinate aggregate workload resource ownership.

Static should enforce its applicable granted resource constraints.

The Resource Manager should not participate in every financial message-processing operation merely to reauthorize resources already granted to the instance.

Resource management should remain separate from steady-state financial computation.

The exact resource authority and communication contracts must be established using the completed Resource Manager implementation.

---

## 34. Exchange Quota Coordination

Independent processes must not independently assume ownership of shared exchange quotas.

For example:

```text
Public IP address
│
├── Dynamic Live
├── Static instance A
└── Static instance B
```

These processes may consume the same applicable exchange IP allowance.

Possible coordination mechanisms include:

- Explicitly partitioned quotas.
- Centrally granted connection capacity.
- Shared exchange admission coordination.
- Independently authorized egress routes.

The final implementation must use the authoritative MarketForge exchange quota model.

Quota ownership applies to operations such as:

- Physical connection attempts.
- Simultaneous physical connections.
- Subscription operations.
- Outbound protocol messages.
- REST recovery requests.

Exchange quota coordination should not introduce unnecessary processing into incoming financial message delivery.

Any centrally coordinated quota mechanism must preserve actual exchange cooldowns and restriction handling across the applicable ownership domain.

---

## 35. Backpressure

Static must retain explicit backpressure behavior.

A specialized execution path must not silently discard financial observations merely because downstream processing becomes slower than acquisition.

Possible controlled outcomes include:

- Bounded waiting.
- Explicit delivery failure.
- Consumer disconnection.
- Acquisition termination.
- Financial invalidation.
- Financial recovery.
- Instance failure.

The appropriate outcome depends on the selected component contracts.

For example, an integrity-validated financial pipeline cannot continue claiming uninterrupted authoritative state after silently losing required observations.

Raw native output may use a different explicit delivery contract, provided that omissions and discontinuities remain distinguishable.

Do not equate lossless local delivery with complete native exchange coverage.

---

## 36. Failure Isolation

Static should establish predictable failure propagation.

Failures may occur within:

- Native acquisition.
- Protocol handling.
- Native message validation.
- Normalization.
- Financial integrity.
- Financial recovery.
- Processing.
- Recording.
- Publication.
- Bootstrap.
- Resource admission.

The execution plan should establish which components depend on the failed component.

An independent acquisition or output should not necessarily terminate merely because another unrelated component fails.

However, dependent financial processing must not continue using invalidated or unavailable upstream financial state.

Failure isolation should follow the actual fixed dependency topology.

Do not introduce dynamic graph management solely to propagate failures through a graph that is already known during initialization.

---

## 37. Lifecycle Model

A Static instance should maintain an explicit lifecycle.

A conceptual lifecycle is:

```text
Created
   │
   ▼
Validating
   │
   ▼
Compiled
   │
   ▼
Initializing
   │
   ├── Bootstrap required
   │       │
   │       ▼
   │   Bootstrapping
   │       │
   └───────┘
   │
   ▼
Running
   │
   ├── Recovering
   │       │
   │       └── Running
   │
   ├── Failed
   │
   └── Stopping
           │
           ▼
        Stopped
```

This representation is illustrative.

The actual lifecycle should reuse existing MarketForge state models where appropriate.

Distinguish:

- Process started.
- Execution plan compiled.
- Acquisition connected.
- Subscription acknowledged.
- Financial state ready.
- Bootstrap complete.
- Processing ready.
- Output operational.

A running operating-system process does not independently establish a ready financial pipeline.

---

## 38. Bootstrap Relationship

Bootstrap remains a standalone finite preparation executable.

Static should reuse the completed Bootstrap infrastructure.

```text
Static composition root
        │
        ▼
Bootstrap coordination
        │
        ▼
marketforge-bootstrap
        │
        ├── Historical Pipeline
        ├── PostgreSQL export
        ├── Historical reconciliation
        └── Initialization publications
```

Static remains responsible for continuous execution ownership.

Bootstrap remains responsible for historical preparation.

The hosting Static instance must own applicable:

- Bootstrap process supervision.
- Live acquisition during preparation.
- Temporary catch-up storage.
- Processing state.
- Delivery continuity.
- Final initialization handoff.

The existing Bootstrap implementation must not be duplicated.

Any Live-specific coordination dependencies should be reviewed and separated where necessary.

---

## 39. Performance Instrumentation

Performance instrumentation should be established as a reusable component rather than an unavoidable execution requirement.

Static should support configurable measurement of:

- Acquisition arrival rate.
- Native protocol handling latency.
- Parsing latency.
- Native identity validation latency.
- Queue residence time.
- Financial normalization latency.
- Financial integrity latency.
- Processing latency.
- Publication latency.
- Recording latency.
- Throughput.
- Tail latency.
- Resource utilization.

Optional measurements must be genuinely optional.

When disabled, the execution implementation should avoid unnecessary:

- Clock observations.
- Histogram updates.
- Diagnostic allocations.
- Metric aggregation.
- Logging operations.
- Background sampling.

Financial timestamps and required integrity evidence must remain independent of optional performance instrumentation.

---

## 40. Effective Configuration Inspection

Static should expose an inspectable representation of its compiled execution plan.

The representation should identify applicable:

- Configured values.
- Resolved values.
- Inherited defaults.
- Instantiated components.
- Excluded components.
- Selected feed variants.
- Resource limits.
- Resource grants.
- Communication boundaries.
- Output contracts.
- Enabled diagnostics.
- Disabled diagnostics.

For example:

```text
Normalization:
    Not instantiated

Financial integrity:
    Not instantiated

Native identity validation:
    Enabled

Detailed instrumentation:
    Disabled

Native routing:
    Fixed destination

Exchange quota protection:
    Enabled
```

Disabled functionality must not be reported as operational functionality with zero activity.

Unavailable measurements must not be represented as zero latency.

Inspection must reflect actual constructed execution behavior.

---

## 41. Configuration Philosophy

Static should expose meaningful operational controls.

Examples include:

- Native feed selection.
- Connection topology.
- Runtime worker population.
- CPU placement.
- Queue capacities.
- Transport buffer sizes.
- Supported socket options.
- Operational deadlines.
- Processing limits.
- Optional diagnostics.
- Output batching.
- Recording configuration.

However, not every internal constant should automatically become a configuration field.

A meaningful configuration parameter must have:

- Defined semantics.
- An actual execution effect.
- Validation.
- A documented default.
- A known configuration scope.
- Explicit compatibility requirements.
- Observable effective behavior.

Avoid configuration fields that are successfully parsed but ignored by the actual execution path.

---

## 42. Configurability Versus Optimization

Distinguish two development categories.

### Configurable operational trade-offs

These may legitimately have several useful values.

Examples:

- Queue capacity.
- Worker population.
- Connection isolation.
- Native feed selection.
- Instrumentation detail.
- Publication batch size.

Different workloads may prefer different selections.

### Unnecessary implementation overhead

These should generally be corrected rather than made optional.

Examples:

- Redundant parsing.
- Unnecessary copying.
- Repeated invariant resolution.
- Avoidable allocations.
- Unnecessary serialization.
- Unused component construction.

Do not preserve an inefficient implementation merely to advertise a configurable fast alternative.

Prefer one efficient and correct implementation whenever possible.

---

## 43. Required Correctness Boundaries

Static performance controls must not make required infrastructure guarantees optional.

The following remain mandatory wherever applicable:

- Exchange quota enforcement.
- Required native handshake behavior.
- Subscription acknowledgment correlation.
- Native financial identity validation.
- Connection generation authority.
- Explicit transport failure handling.
- Explicit delivery failure handling.
- Valid financial quantity interpretation.
- Required financial sequence validation.
- Atomic financial state transitions.
- Accurate output contract identification.

An operator may intentionally select native or normalized-only output.

That is a different financial contract.

It is not permission to disable required validation while retaining claims associated with a stronger output contract.

---

## 44. Forge Relationship

Forge is responsible for workspace-level orchestration.

Potential responsibilities include:

- Recipe creation.
- Recipe validation.
- Execution-plan inspection.
- Binary discovery.
- Process launch.
- Instance discovery.
- Process supervision.
- Configuration management.
- Resource coordination.
- Log inspection.
- Operational diagnostics.
- Execution history.

Forge must not become responsible for continuous financial processing performed by Static.

```text
Forge
    Configuration and orchestration

Static
    Financial execution
```

The financial path should remain inside the Rust execution environment.

Static must remain independently launchable without Forge participating in every execution operation.

---

## 45. Unified TUI Relationship

The existing Python Forge TUI should provide the user-facing interface for Static.

Do not introduce a separate Static-specific TUI.

The TUI should inspect and control Static through explicitly supported instance interfaces.

It may present:

- Instance inventory.
- Execution plan.
- Feed configuration.
- Effective component configuration.
- Resource assignments.
- Processing state.
- Financial readiness.
- Bootstrap state.
- Throughput.
- Latency measurements.
- Operational failures.

Closing the TUI must not terminate independently executing Static instances.

Opening an inspection view must not introduce unnecessary financial hot-path processing.

The TUI is a control and observation interface, not a component of the financial execution pipeline.

---

## 46. Optional Control Interface

A Static instance may expose a minimal control interface.

Potential responsibilities include:

```text
Identify instance.

Inspect execution plan.

Inspect configuration.

Inspect operational state.

Retrieve performance snapshots.

Inspect resource ownership.

Inspect Bootstrap status.

Request graceful shutdown.
```

The control interface must not provide arbitrary mutation of the immutable execution topology.

Topology changes require recompilation and instance replacement.

Where the control interface is disabled, Static should not instantiate unnecessary management resources.

The exact control protocol must reuse the completed MarketForge management infrastructure wherever appropriate.

Do not introduce an additional protocol solely because Static is a separate executable.

---

## 47. Performance Verification Principles

Static must be compared against the completed Dynamic Live implementation using equivalent workloads.

A representative comparison may include:

```text
Dynamic Live
    Shared acquisition
    General-purpose native routing
    Source execution

Static
    Dedicated acquisition
    Fixed native identity validation
    Direct component execution
```

Additional comparisons should isolate individual architectural differences.

For example:

```text
Dynamic Live with a dedicated connection

Static with a dedicated connection
```

This avoids attributing every performance difference to Static when some improvements arise from connection isolation alone.

Measure applicable:

- Native messages per second.
- Financial records per second.
- Depth updates per second.
- Processing latency.
- Tail latency.
- CPU consumption.
- Memory consumption.
- Allocation behavior.
- Queue residence time.
- Backpressure.
- Financial output equivalence.

The actual performance benefit must be demonstrated.

---

## 48. Optimization Methodology

Static development should follow an evidence-driven optimization process.

```text
Establish correct execution
        │
        ▼
Establish reproducible workload
        │
        ▼
Measure baseline
        │
        ▼
Identify bottleneck
        │
        ▼
Implement targeted optimization
        │
        ▼
Verify correctness equivalence
        │
        ▼
Repeat benchmark
```

Do not remove synchronization, validation or buffering solely because these operations appear theoretically expensive.

Determine whether they are actual bottlenecks.

Use appropriate release-mode benchmarking and profiling tools.

Record the relevant hardware, software, workload and configuration conditions.

Avoid comparing different financial observation contracts as though they represented equivalent workloads.

---

## 49. Implementation Constraints

Static implementation must follow the established MarketForge development conventions.

Requirements include:

- Reuse existing financial algorithms.
- Reuse existing exchange protocol definitions.
- Reuse existing configuration infrastructure.
- Reuse existing financial domain models.
- Reuse existing Bootstrap functionality.
- Reuse existing recording contracts.
- Reuse existing quota ownership.
- Preserve exact financial representations.
- Preserve explicit failure semantics.
- Preserve reproducible verification.
- Support independent process execution.
- Keep orchestration outside the financial hot path.

Do not redesign completed infrastructure without a demonstrated compatibility, correctness or performance requirement.

Where reusable component extraction is necessary, verify that Dynamic Live behavior remains unchanged.

---

## 50. Development Prerequisites

Static development must remain deferred until the preceding infrastructure is complete.

Required prerequisites include:

- Completed Dynamic Live architecture.
- Completed exchange acquisition.
- Completed native feed capability definitions.
- Completed financial normalization.
- Completed trade and depth integrity.
- Completed financial recovery.
- Completed Source execution.
- Completed financial processing infrastructure.
- Completed recording infrastructure.
- Completed external streaming.
- Completed management infrastructure.
- Completed Resource Management.
- Completed Bootstrap.
- Completed unified Forge TUI integration.
- Actual financial verification.
- Reproducible performance verification.

The completed architecture must be inspected before implementation begins.

Do not implement Static against speculative future component interfaces.

---

## 51. Implementation Sequence

The subsequent Static documents establish the detailed implementation order.

```text
01 — Reusable Component Contracts

02 — Pipeline Configuration and Compilation

03 — Native Acquisition

04 — Financial Processing Pipeline

05 — Static Processing Graph

06 — Publication and Recording

07 — Instance Lifecycle and Process Isolation

08 — Resource and Exchange Quota Management

09 — Bootstrap Integration

10 — Performance and Observability

11 — Control API and Forge Integration

12 — Verification and Acceptance
```

Performance requirements apply throughout these milestones.

They must not be postponed entirely until the dedicated Performance and Observability assignment.

Likewise, resource ownership and lifecycle requirements should inform component construction from the beginning, even if their complete integration occurs later.

---

## 52. Acceptance Principles

The Static architecture is successfully established when:

- Static operates as an independent executable.
- Multiple instances can operate independently.
- Execution topology is validated before runtime.
- The selected topology remains immutable.
- Unused components are not instantiated.
- Native acquisition supports dedicated instrument ownership.
- General-purpose routing is avoided where unnecessary.
- Existing financial algorithms are reused.
- Output contracts remain explicit.
- Required financial correctness is preserved.
- Resource ownership is explicit.
- Shared exchange quota restrictions remain enforced.
- Bootstrap can initialize applicable Static pipelines.
- Forge can orchestrate Static instances.
- The unified TUI can inspect and control instances.
- Optional instrumentation has appropriately bounded overhead.
- Performance improvements are established through reproducible measurements.
- Dynamic Live functionality remains intact.

These principles establish the architecture's intended acceptance boundary.

The final verification requirements must be defined against the actual completed implementation.

---

## 53. Deferred Architectural Decisions

The following decisions remain intentionally unresolved:

- Exact Rust module organization.
- Exact component interface definitions.
- Recipe schema.
- Compiled plan representation.
- Specialization strategy.
- Fixed graph representation.
- Async runtime construction.
- Thread placement.
- CPU affinity.
- Communication implementation.
- Queue implementation.
- Shared quota coordination.
- Resource grant representation.
- Bootstrap coordination interfaces.
- Recording integration.
- Output protocol selection.
- Control protocol selection.
- Instance discovery.
- Performance histogram implementation.
- Workspace storage conventions.

These decisions must be established through inspection of the completed infrastructure and implementation evidence.

Do not prematurely introduce abstractions solely to satisfy speculative future requirements.

---

## 54. Final Architectural Principle

MarketForge Static is a specialized composition of the existing MarketForge Live infrastructure.

Its purpose is to reduce unnecessary runtime flexibility and execution overhead while retaining explicit financial and operational contracts.

```text
Dynamic Live
    Resolves and manages a changing financial execution environment.

Static
    Executes a previously resolved financial execution environment.

Reusable components
    Perform the actual infrastructure and financial operations.

Bootstrap
    Establishes required historical initialization.

Resource Manager
    Coordinates applicable workload resources.

Forge
    Orchestrates the execution environments.
```

The architecture must resolve everything that can reasonably be resolved before continuous execution.

It must instantiate only the components required by the selected workload.

It must retain runtime coordination only where genuinely necessary.

It must preserve financial correctness.

It must expose meaningful execution controls.

It must demonstrate performance improvements through actual measurements.

Static should be an alternative composition of MarketForge, not a second implementation of MarketForge.
