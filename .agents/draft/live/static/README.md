# MarketForge Static — Architecture and Development Roadmap

## 1. Status

Status: Planned — deferred implementation.

Location:

```text
.agents/live/static/
```

MarketForge Static is a specialized execution environment within MarketForge Live, designed for workloads requiring maximum performance, minimal runtime overhead, explicit resource control and immutable execution topology.

Static will be implemented only after the following development areas have been completed and verified:

- Live financial acquisition infrastructure.
- Live configuration infrastructure.
- WebSocket infrastructure.
- REST and rate-limiting infrastructure.
- Financial normalization.
- Trade and depth integrity.
- Financial recovery.
- Source execution.
- Stream registry and dependencies.
- StreamRouter.
- Processing runtime.
- Merge and Convert.
- Financial recording.
- External streaming.
- Management infrastructure.
- Metrics and Resource Management.
- Bootstrap.
- Unified Forge TUI integration.

The documents in this directory establish architectural principles, implementation milestones and future development requirements.

They are architectural references, not immediate implementation assignments.

The actual implementation must be based on the completed MarketForge infrastructure available when Static development begins.

---

## 2. Objective

MarketForge Static provides a specialized, configuration-driven execution environment built around the concept of modular financial building blocks.

Static should function as a construction framework through which users assemble their own financial execution pipelines, selecting only the components required by their particular workload.

Conceptually, MarketForge provides the building blocks, while the user determines how they are combined.

Available building blocks may include:

- Native WebSocket acquisition.
- Financial normalization.
- Trade and depth integrity.
- Financial recovery.
- Open interest and funding rate acquisition.
- Merge and Convert.
- Order-book reconstruction.
- Spectra feature generation.
- Historical initialization through Bootstrap.
- Machine learning inference.
- User-defined financial processing.
- Recording and external publication.
- Performance instrumentation.

Users should be able to construct anything from a minimal native acquisition pipeline to a sophisticated multi-exchange financial processing system containing custom computational logic.

The framework must not restrict users to predefined financial pipelines or the existing MarketForge processing components.

### Performance objectives

Static prioritizes:

- Low acquisition latency.
- Low processing latency.
- High sustained throughput.
- Predictable execution behavior.
- Minimal runtime indirection.
- Minimal unnecessary allocation.
- Explicit resource ownership.
- Fine-grained performance configuration.
- Independent process execution.
- Reusable and extensible financial components.
- Optional functionality without unnecessary execution overhead.

Unlike the dynamically managed Live environment, Static resolves its execution topology before continuous execution begins.

The resulting pipeline remains structurally immutable throughout the instance lifetime.

### Interactive pipeline construction

The flexibility of Static will inevitably introduce considerable configuration complexity.

Manually constructing sophisticated pipelines through TOML files and CLI commands may become cumbersome, particularly when configuring multiple acquisition sources, processing dependencies, resource allocations and performance settings.

The unified Forge TUI should therefore serve as the primary interactive construction interface for Static.

The intended experience is comparable to assembling a system from Lego blocks:

```text
Select acquisition sources
        ↓
Select financial building blocks
        ↓
Connect component inputs and outputs
        ↓
Configure individual components
        ↓
Configure resources and performance
        ↓
Validate component compatibility
        ↓
Compile the execution plan
        ↓
Launch the Static instance
```

The TUI should make this process intuitive without sacrificing the underlying configuration flexibility.

Users should be able to discover available components, inspect their capabilities, establish compatible relationships and configure execution parameters without manually understanding the complete TOML schema.

Advanced configuration must remain accessible to users who require precise control.

### Declarative configuration

TOML remains the authoritative declarative representation of the requested execution topology.

The TUI should generate, validate and modify the corresponding configuration rather than introduce an independent configuration mechanism.

This preserves:

- Reproducibility.
- Portability.
- Version control.
- CLI automation.
- Manual configuration.
- Independent executable launch.
- Repeatable experimentation.

A pipeline constructed through the TUI must remain executable without the TUI.

### Extensibility

Static should eventually provide a development framework through which users can introduce their own processing components and integrate them with existing MarketForge building blocks.

Custom components should be able to consume compatible native, normalized, integrity-validated or derived financial observations.

The exact extension mechanisms and Rust interfaces will be established during subsequent architectural development.

### Architectural principle

Static should combine the flexibility of a financial development framework with the usability of an interactive pipeline constructor and the performance characteristics of a specialized Rust execution environment.

Complexity should remain within the implementation and configuration infrastructure rather than becoming an unnecessary burden on the operator.

The TUI makes construction intuitive.

TOML makes construction reproducible.

The execution-plan compiler makes construction valid.

The Rust executable makes execution efficient.

---

## 3. Relationship With MarketForge Live

Static belongs to MarketForge Live.

It is not a replacement for the existing Live daemon and must not become an independent implementation of MarketForge financial infrastructure.

The existing Live environment provides dynamic execution:

- Runtime stream creation and removal.
- Shared acquisition connections.
- Dynamic subscription reconciliation.
- Stream dependency management.
- Demand-based activation.
- General-purpose financial routing.
- Runtime administration.
- Dynamic resource allocation.

Static provides a specialized alternative:

- Fixed acquisition topology.
- Fixed component relationships.
- Dedicated native subscriptions.
- Direct component communication.
- Initialization-time execution planning.
- Optional management capabilities.
- Reduced runtime overhead.
- Explicit performance-oriented configuration.

Both environments must reuse the same underlying financial and infrastructure components wherever appropriate.

### Architectural overview

```text
MarketForge
│
├── Forge
│   ├── Python orchestration
│   ├── Workspace management
│   ├── CLI
│   └── Unified TUI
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
    │   └── Reusable infrastructure
    │       ├── Acquisition
    │       ├── Normalization
    │       ├── Integrity
    │       ├── Recovery
    │       ├── Processing
    │       ├── Recording
    │       └── Publication
    │
    └── Shared financial components
```

The precise source organization and module boundaries must be established during implementation.

Do not duplicate existing components merely to create a separate executable.

---

## 4. Dynamic and Static Execution

| Capability | Dynamic Live | Static |
|---|---|---|
| Execution topology | Dynamically managed | Immutable after initialization |
| Stream creation | Runtime | Initialization |
| Stream removal | Runtime | Instance restart |
| Connection sharing | Supported | Deliberately restricted |
| Subscription reconciliation | Dynamic | Fixed subscription restoration |
| Native routing | General-purpose | Direct validated delivery where possible |
| Financial routing | StreamRouter | Direct communication where possible |
| Dependency resolution | Runtime graph | Initialization-time plan |
| Resource allocation | Dynamic | Explicit, managed or independently assigned |
| Management interface | Integrated | Optional |
| Performance instrumentation | Configurable | Configurable and specialization-oriented |
| Financial correctness | Required | Required for validated financial output |
| Process ownership | Live daemon | Independent Static instance |

Static sacrifices selected runtime flexibility in exchange for simpler and potentially faster execution.

The actual performance advantage must be established through reproducible benchmarks.

---

## 5. Standalone Executable

Static should be implemented as a standalone Rust executable.

Proposed executable:

```text
marketforge-static
```

The executable acts as an alternative composition root for existing MarketForge components.

Its responsibilities include:

- Loading an execution recipe.
- Resolving workspace configuration.
- Validating component compatibility.
- Resolving native exchange capabilities.
- Establishing resource ownership.
- Compiling the execution plan.
- Constructing required components.
- Starting continuous execution.
- Coordinating optional Bootstrap preparation.
- Managing instance lifecycle.
- Performing orderly shutdown.

Static must not require a running Dynamic Live daemon.

It must remain independently executable when its required resources and configuration have been supplied.

Forge may launch and supervise Static, but Forge must not participate in its financial execution path.

---

## 6. Multiple Independent Instances

Multiple Static instances may execute simultaneously.

Each invocation represents an independently owned execution environment.

For example:

```text
marketforge-static
    Instance: btc-native
    Binance BTCUSDT depth
    Native publication

marketforge-static
    Instance: eth-financial
    Bybit ETHUSDT trades
    Normalization and integrity

marketforge-static
    Instance: btc-spectra
    Binance BTCUSDT trades and depth
    Financial processing and feature generation

marketforge-static
    Instance: cross-exchange
    Multiple dedicated exchange connections
    Fixed Merge and Convert pipeline
```

Each instance must maintain its own applicable:

- Instance identity.
- Process identity.
- Execution recipe.
- Compiled execution plan.
- Configuration generation.
- Resource allocation.
- Connection ownership.
- Output destinations.
- Lifecycle state.
- Optional diagnostics.
- Optional control endpoint.

A failure within one instance must not directly terminate unrelated Static instances or the Dynamic Live daemon.

Shared external infrastructure, including exchange quotas, PostgreSQL and operating-system resources, requires explicit coordination.

---

## 7. Initialization-Time Compilation

Static should resolve all execution decisions that can reasonably be established before continuous processing begins.

```text
Execution recipe
        │
        ▼
Configuration validation
        │
        ▼
Native capability resolution
        │
        ▼
Component compatibility validation
        │
        ▼
Resource validation
        │
        ▼
Execution plan compilation
        │
        ▼
Component construction
        │
        ▼
Continuous execution
```

The compiled execution plan establishes:

- Required native subscriptions.
- Selected feed variants.
- Physical connection topology.
- Component relationships.
- Input and output contracts.
- Communication boundaries.
- Resource limits.
- Financial validation requirements.
- Recovery capabilities.
- Publication destinations.
- Instrumentation capabilities.
- Bootstrap requirements.

The continuous financial path should avoid repeatedly resolving information already established during initialization.

### Rust compilation and runtime initialization

Distinguish between:

- Rust compile-time specialization.
- Initialization-time execution-plan compilation.
- Continuous runtime execution.

Static should use Rust's available specialization mechanisms where appropriate, including concrete types, generics and static dispatch.

However, operators should not need to recompile MarketForge whenever they change an instrument, feed selection or ordinary execution parameter.

Supported execution strategies should be compiled into the executable and selected during initialization.

Do not introduce a custom programming language or code-generation framework without a demonstrated requirement.

---

## 8. Immutable Execution Topology

Once a Static instance begins execution, its topology remains fixed.

The following properties must not change dynamically:

- Acquisition instruments.
- Selected native feeds.
- Component population.
- Component dependencies.
- Communication topology.
- Required financial interpretation.
- Output contracts.

Changing these properties requires compiling a new execution plan and restarting the instance.

However, immutable topology does not imply immutable operational state.

Static must still support applicable:

- Physical reconnection.
- Subscription restoration.
- Generation replacement.
- Financial recovery.
- Order-book resynchronization.
- Processing state progression.
- Bootstrap catch-up.
- Resource pressure handling.
- Graceful shutdown.

Reconnection restores the existing compiled acquisition plan rather than constructing a new dynamic subscription population.

---

## 9. Reusable Components

Static must reuse the existing MarketForge building blocks.

The implementation should favor independently constructible components with explicit input, output and lifecycle contracts.

Potential reusable components include:

```text
WebSocket transport
Subscription protocol
Native identity validation
Exchange rate limiter
REST client
Trade normalizer
Depth normalizer
Trade integrity controller
Depth integrity controller
Financial recovery executor
Merge processor
Convert processor
Spectra processor
Recording writer
Streaming publisher
Performance instrumentation
Bootstrap coordination
```

Live and Static should differ primarily in how these components are assembled and executed.

Do not create separate Static implementations of:

- Exchange protocols.
- Financial normalization.
- Financial quantity interpretation.
- Trade integrity.
- Order-book reconstruction.
- Financial recovery.
- Merge algorithms.
- Conversion algorithms.
- Recording formats.

Where an existing component cannot be reused independently, inspect whether its runtime dependencies can be separated from its actual functional responsibilities.

Refactor only where necessary to establish a maintainable reusable boundary.

---

## 10. Native Acquisition

Static acquisition should prioritize direct, dedicated financial delivery.

The preferred acquisition topology is:

```text
Physical WebSocket
        │
        ▼
Required protocol handling
        │
        ▼
Fixed native identity validation
        │
        ▼
Direct consumer
```

### Single-instrument connection ownership

Each Static market-data connection must be associated with one authoritative native financial instrument.

Multiple compatible channels for that instrument may be considered where their identity and delivery contracts remain unambiguous.

A dedicated physical connection per native subscription should also be supported where exchange restrictions permit.

Static must not require general-purpose multi-instrument payload partitioning.

If an unexpected instrument, product classification or native channel is received, the acquisition must reject the incompatible message and report the failure explicitly.

Unexpected multi-instrument messages must not be silently accepted or attributed to the configured instrument.

### Required transport guarantees

Optimization must preserve:

- Exchange connection limits.
- Subscription rate limits.
- Required handshake parameters.
- Native acknowledgment correlation.
- Heartbeat execution.
- Connection generation fencing.
- Explicit backpressure handling.
- Reconnection.
- Fixed subscription restoration.

Static must not duplicate the completed WebSocket transport architecture.

---

## 11. Native Feed Selection

Static must consume the authoritative native feed capability definitions established by Live.

Users should be able to select supported native feeds according to:

- Exchange.
- Native market.
- Instrument.
- Publication frequency.
- Depth coverage.
- Native protocol.
- Timestamp precision.
- Snapshot and incremental semantics.

Selected feed combinations must be validated before acquisition begins.

Faster feeds must not automatically be interpreted as financially equivalent to slower feeds.

For example:

```text
20 ms limited-depth snapshots
```

and:

```text
100 ms deeper incremental updates
```

represent different financial observation mechanisms.

Documented but unsupported capabilities should remain explicitly identified.

This includes applicable feeds deferred because of:

- Authentication requirements.
- Account permissions.
- Binary protocol requirements.
- Unsupported financial interpretation.
- Unsupported synchronization contracts.

Do not silently substitute another feed when the requested capability is unavailable.

---

## 12. Configurable Pipeline Composition

Static must allow users to construct pipelines containing only the components required by their workload.

### Native acquisition

```text
WebSocket
    ↓
Native identity validation
    ↓
Native output
```

### Normalized acquisition

```text
WebSocket
    ↓
Native identity validation
    ↓
Normalization
    ↓
Normalized output
```

### Integrity-validated acquisition

```text
WebSocket
    ↓
Native identity validation
    ↓
Normalization
    ↓
Financial integrity
    ↓
Validated financial output
```

### Stateful financial processing

```text
Acquisition
    ↓
Normalization
    ↓
Financial integrity
    ↓
Spectra
    ↓
Feature output
```

### Fixed multi-input processing

```text
Dedicated acquisition A ──┐
                          ├── Merge
Dedicated acquisition B ──┘
                                │
                                ▼
                             Convert
                                │
                                ▼
                             Spectra
                                │
                                ▼
                              Output
```

These are illustrative compositions.

The actual available component population must depend on the completed MarketForge implementation.

Do not restrict Static to one predefined financial pipeline.

---

## 13. Component Compatibility

Pipeline composition must be governed by explicit data contracts.

Distinguish at least:

- Exchange-native observations.
- Instrument-routed native observations.
- Normalized financial observations.
- Integrity-accepted financial observations.
- Reconstructed financial state.
- Derived financial observations.
- Initialization artifacts.
- Published observations.

The execution-plan compiler must reject incompatible component relationships.

For example, a processor requiring an authoritative reconstructed order book cannot receive arbitrary native depth messages unless the necessary interpretation and state-establishment mechanisms are present.

Users may intentionally select a minimal or unvalidated execution path.

However, the resulting output must accurately describe its validation level.

Normalized observations without integrity processing must not be advertised as integrity-accepted financial observations.

---

## 14. Raw Native Consumption

Static should support minimal native market-data acquisition without requiring financial normalization, integrity reconstruction or REST-based financial recovery.

Raw consumers may implement their own:

- Financial decoding.
- Trade processing.
- Order-book reconstruction.
- Statistical calculations.
- Recording.
- Feature engineering.
- Custom algorithms.

The native acquisition contract should preserve applicable:

- Original native payload.
- Native message boundaries.
- Instrument identity.
- Feed identity.
- Native timestamps.
- Local receipt timestamps.
- Acquisition generation.
- Connection lifecycle evidence.
- Explicit delivery failure information.

Where original native bytes are provided, they must remain distinguishable from reconstructed or partitioned native messages.

Raw acquisition does not establish financial continuity or canonical correctness.

The absence of financial validation must be explicit in the output contract.

---

## 15. Static Processing Graph

Static may contain multiple acquisition and processing components.

Consequently, Static must not be restricted to a strictly linear pipeline.

It should support fixed execution relationships such as:

- Linear processing.
- Fan-in.
- Fan-out.
- Multiple independent inputs.
- Shared reference streams.
- Fixed processing dependencies.
- Multiple publication destinations.

The execution graph is resolved during initialization.

Where possible, use direct component communication instead of the general-purpose Dynamic Live StreamRouter.

However, ordering, synchronization, fan-out and backpressure remain necessary wherever the actual execution topology requires them.

Do not remove required coordination merely to eliminate the Router abstraction.

The objective is to avoid unnecessary dynamic routing, not to ignore fundamental data-delivery requirements.

---

## 16. Performance Philosophy

Performance must be a fundamental architectural requirement throughout Static development.

The objective is not merely to introduce a separate executable.

The objective is to establish an execution environment in which unnecessary functionality does not impose unnecessary processing costs.

### Resolve before execution

Resolve during initialization wherever practical:

- Native identity.
- Subscription parameters.
- Feed capabilities.
- Component compatibility.
- Financial format interpretation.
- Processing topology.
- Output destinations.
- Optional instrumentation.
- Applicable resource limits.

### Minimize hot-path overhead

Investigate and reduce:

- Repeated JSON parsing.
- Unnecessary JSON serialization.
- Unnecessary copying.
- Repeated configuration lookups.
- Dynamic destination resolution.
- Unnecessary allocations.
- Unnecessary intermediate queues.
- Synchronization contention.
- Excessive task scheduling.
- Unnecessary clock observations.
- Diagnostic formatting.
- Redundant financial transformations.

Actual optimization decisions must be supported by profiling and benchmark evidence.

Do not maintain multiple implementations of the same operation solely to offer a supposedly faster mode.

Prefer one efficient and correct implementation wherever possible.

---

## 17. Optional Functionality

Users should not continuously pay for capabilities they do not use.

Potential optional components include:

- Financial normalization.
- Financial integrity.
- Financial recovery.
- Derived processing.
- Recording.
- External publication.
- Management API.
- Detailed performance instrumentation.
- Latency histograms.
- Diagnostic logging.
- Native message tracing.
- Bootstrap.

Disabled functionality should not instantiate unnecessary component state, background tasks or processing stages.

Where appropriate, select specialized execution implementations during initialization instead of evaluating configuration switches repeatedly for every received message.

The implementation must distinguish:

- Optional processing.
- Optional diagnostics.
- Required transport correctness.
- Required financial correctness for the selected output contract.

Exchange restrictions and required protocol guarantees must not become optional performance switches.

---

## 18. Resource Ownership

Static must support both independently operated and centrally managed instances.

### Independent execution

An independently operated instance receives explicit configuration defining its applicable resource constraints.

These may include:

- CPU allocation.
- Runtime worker population.
- Processing worker population.
- Memory limits.
- Queue capacities.
- Network configuration.
- Connection capacity.
- Recording resources.
- Exchange quota allocations.

### Managed execution

A managed instance may receive authorized resource allocations from the completed MarketForge Resource Manager.

Static must respect its granted resources.

The immutable execution topology must remain distinct from actual operating-system resource usage and permitted operational adjustments.

The Resource Manager should not participate in the steady-state financial message path merely to enforce previously granted resources.

The exact resource ownership and adjustment contracts must be established after the existing Resource Manager has been implemented.

---

## 19. Shared Exchange Quota Ownership

Independent processes do not automatically share exchange rate-limit accounting.

For example:

```text
Dynamic Live daemon
Static instance A
Static instance B
Static instance C
```

may all use the same public network egress.

An IP-scoped exchange quota applies to their combined applicable activity rather than independently to each process.

Static must not assume that every instance owns the entire exchange quota.

Potential deployment strategies include:

- Explicitly partitioned exchange quotas.
- Centrally granted connection capacity.
- Shared quota coordination.
- Independently authorized network egress identities.

The final implementation must reuse the completed MarketForge exchange quota model.

Quota coordination should affect applicable connection attempts, subscription operations and REST requests.

It must not introduce unnecessary inter-process communication for every incoming financial message.

Distributed quota coordination is not required unless justified by the actual deployment architecture.

---

## 20. Bootstrap Integration

Static must support historical initialization of stateful financial processing components.

The existing standalone Bootstrap executable should be reused.

```text
Dynamic Live
    │
    ├── Bootstrap coordination
    │
    ▼
marketforge-bootstrap
    ▲
    │
    ├── Bootstrap coordination
    │
Static
```

Bootstrap remains responsible for finite historical preparation.

The hosting execution environment remains responsible for:

- Bootstrap session ownership.
- Process supervision.
- Live acquisition during preparation.
- Temporary catch-up storage.
- Processing state ownership.
- Financial and delivery continuity.
- Final handoff authorization.
- Continuous execution.

A representative Static startup could be:

```text
Compile execution plan
        │
        ▼
Start required acquisition
        │
        ▼
Buffer newly arriving observations
        │
        ▼
Launch Bootstrap
        │
        ▼
Prepare historical observations
        │
        ▼
Initialize processing state
        │
        ▼
Incremental catch-up
        │
        ▼
Explicit handoff barrier
        │
        ▼
Continuous Static execution
```

The existing Bootstrap architecture currently assigns several coordination responsibilities specifically to Dynamic Live.

These responsibilities must be reviewed and generalized during Static integration.

Do not implement a separate Bootstrap executable for Static.

Do not weaken the completed historical reconciliation, recording continuity or live handoff contracts.

---

## 21. Publication and Recording

Static should reuse the existing MarketForge publication and recording infrastructure wherever compatible.

Potential output destinations include:

- Native data consumers.
- Normalized data consumers.
- Integrity-validated financial consumers.
- Derived financial consumers.
- Unix socket publication.
- PostgreSQL recording.
- File-based recording.
- Custom Rust processing components.

The selected output mechanism must match the execution pipeline's actual data contract.

Publication should not require the complete Dynamic Live management architecture when a direct publication contract is sufficient.

Recording must preserve the applicable financial, delivery and durability guarantees established by the completed recorder.

Raw recording and canonical financial recording must remain distinguishable.

Do not claim durable recording or complete financial coverage merely because an observation was delivered to an output component.

---

## 22. Performance and Observability

Static must provide configurable performance instrumentation.

The instrumentation architecture should reuse the completed MarketForge metrics infrastructure.

Potential measurements include:

- Native message arrival rate.
- Native financial observation rate.
- Application-level receipt timestamps.
- Internal queue residence time.
- Protocol handling latency.
- Native identity validation latency.
- Parsing latency.
- Normalization latency.
- Integrity processing latency.
- Recovery duration.
- Derived processing latency.
- Publication latency.
- Recording latency.
- CPU utilization.
- Memory utilization.
- Allocation behavior.
- Queue occupancy.
- Backpressure.
- Throughput.
- Tail latency.

Where supported, latency measurements should include:

- Last observation.
- Mean.
- Median.
- p95.
- p99.
- p99.9.
- Maximum.
- Sample count.

Instrumentation must distinguish exchange publication frequency, observed delivery delay and internal processing latency.

Optional instrumentation should have minimal overhead when disabled.

Disabled or unavailable measurements must not be represented as zero latency.

The actual performance benefit of Static must be established through reproducible comparison against the completed Dynamic Live implementation.

---

## 23. Forge Integration

Static should integrate with the existing Forge workspace and orchestration architecture.

Forge should eventually provide applicable:

- Recipe creation.
- Recipe validation.
- Execution-plan inspection.
- Instance launch.
- Instance discovery.
- Instance inspection.
- Lifecycle control.
- Log inspection.
- Resource inspection.
- Performance inspection.
- Bootstrap progress inspection.
- Execution history.

Possible command organization:

```text
mf static new
mf static validate
mf static inspect
mf static run
mf static list
mf static stop
```

These commands are illustrative.

The exact CLI and workspace conventions must be established using the completed Forge implementation.

Forge must remain an orchestration layer.

It must not become an intermediary through which continuous financial observations are unnecessarily processed or transferred.

---

## 24. Unified TUI Integration

Static should be integrated into the unified Python Forge TUI.

Do not create a separate Static-specific TUI.

The existing orchestration interface should provide centralized access to:

```text
Historical
Live
Static
Bootstrap
Resources
Performance
Runs
```

The exact workspace organization remains subject to the completed TUI architecture.

The TUI should communicate with independently executing binaries through their supported control interfaces.

It should display applicable:

- Running Static instances.
- Compiled execution topology.
- Selected native feeds.
- Effective configuration.
- Enabled and disabled components.
- Resource allocations.
- Actual resource consumption.
- Transport connectivity.
- Financial readiness.
- Bootstrap status.
- Processing throughput.
- Latency measurements.
- Operational failures.

Closing the TUI must not terminate independently executing Static instances.

Opening an inspection view must not introduce unnecessary processing into the financial hot path.

Static should remain independently executable without the TUI.

---

## 25. Control Interfaces

Static may expose an optional control interface for orchestration and inspection.

Unlike Dynamic Live management, Static control must not provide arbitrary runtime mutation of the compiled execution graph.

Potential supported operations include:

- Instance identification.
- Status inspection.
- Effective configuration inspection.
- Compiled execution-plan inspection.
- Performance snapshot retrieval.
- Resource inspection.
- Bootstrap status inspection.
- Graceful shutdown.

Changes requiring a different execution topology must be handled through a new validated execution plan and instance restart.

The control interface must remain separate from financial publication.

Do not introduce unnecessary management overhead when the control interface is disabled.

The exact transport, authentication and message contracts must be established using the completed MarketForge management infrastructure.

---

## 26. Implementation Roadmap

The Static development references are organized into the following milestones.

| Document | Responsibility |
|---|---|
| `00 — Architecture and Design Principles.md` | Architectural boundaries, design principles and relationship with Dynamic Live |
| `01 — Reusable Component Contracts.md` | Independent construction and reusable component interfaces |
| `02 — Pipeline Configuration and Compilation.md` | Recipe representation, compatibility validation and immutable execution plans |
| `03 — Native Acquisition.md` | Dedicated connections, fixed subscriptions and direct native delivery |
| `04 — Financial Processing Pipeline.md` | Configurable normalization, integrity and recovery composition |
| `05 — Static Processing Graph.md` | Fixed multi-input processing, direct communication and execution ordering |
| `06 — Publication and Recording.md` | Output contracts, streaming and optional financial recording |
| `07 — Instance Lifecycle and Process Isolation.md` | Independent execution instances, lifecycle and failure handling |
| `08 — Resource and Exchange Quota Management.md` | Resource grants, operating-system constraints and shared exchange ownership |
| `09 — Bootstrap Integration.md` | Historical initialization, catch-up and continuous execution handoff |
| `10 — Performance and Observability.md` | Instrumentation, profiling, benchmarking and performance controls |
| `11 — Control API and Forge Integration.md` | Optional control interfaces, CLI, workspace and unified TUI integration |
| `12 — Verification and Acceptance.md` | Financial correctness, performance and production readiness verification |

These milestones describe the intended development order.

Their detailed implementation requirements must be adapted to the actual completed Live, Bootstrap and Forge infrastructure.

---

## 27. Documentation Organization

```text
.agents/live/static/
│
├── README.md
│
├── 00 — Architecture and Design Principles.md
├── 01 — Reusable Component Contracts.md
├── 02 — Pipeline Configuration and Compilation.md
├── 03 — Native Acquisition.md
├── 04 — Financial Processing Pipeline.md
├── 05 — Static Processing Graph.md
├── 06 — Publication and Recording.md
├── 07 — Instance Lifecycle and Process Isolation.md
├── 08 — Resource and Exchange Quota Management.md
├── 09 — Bootstrap Integration.md
├── 10 — Performance and Observability.md
├── 11 — Control API and Forge Integration.md
└── 12 — Verification and Acceptance.md
```

Each milestone should establish:

- Objective.
- Prerequisites.
- Existing reusable infrastructure.
- Architectural decisions.
- Component responsibilities.
- Configuration requirements.
- Execution flow.
- Performance requirements.
- Financial correctness requirements.
- Failure handling.
- Implementation tasks.
- Verification requirements.
- Acceptance criteria.
- Deferred capabilities.

These documents should be sufficiently detailed to guide future implementation agents without requiring them to reconstruct previous architectural discussions.

---

## 28. Verification Principles

Static must be verified independently and in comparison with Dynamic Live.

Verification should include applicable:

- Configuration validation.
- Component compatibility.
- Native subscription correctness.
- Direct native identity validation.
- Dedicated connection enforcement.
- Unexpected native message rejection.
- Connection generation fencing.
- Subscription restoration.
- Financial normalization equivalence.
- Financial integrity equivalence.
- Recovery correctness.
- Processing output equivalence.
- Publication correctness.
- Recording correctness.
- Multiple-instance isolation.
- Shared exchange quota enforcement.
- Bootstrap continuity.
- Resource ownership.
- Cancellation and shutdown.
- Optional capability elimination.

Performance verification should compare equivalent workloads and financial contracts.

For example:

```text
Dynamic Live:
    Shared connection
    Native routing
    Source execution

Static:
    Dedicated connection
    Fixed native identity
    Direct execution
```

Measure the actual difference in:

- Processing latency.
- Tail latency.
- Throughput.
- CPU consumption.
- Memory consumption.
- Allocation behavior.
- Queue residence time.
- Operational stability.

Do not interpret higher throughput achieved by silently losing observations as a successful optimization.

Do not claim that Static is faster until measurements establish the improvement.

---

## 29. Deferred Design Decisions

The following decisions must be established during implementation rather than prematurely finalized:

- Exact Rust module organization.
- Exact component interface definitions.
- Execution recipe schema.
- Execution-plan representation.
- Static dispatch and specialization strategy.
- Fixed processing graph representation.
- Thread placement and CPU affinity.
- Communication and queue implementation.
- Resource grant representation.
- Shared quota coordination mechanism.
- Optional control interface transport.
- Instance registration and discovery.
- Bootstrap coordination interfaces.
- Output protocol compatibility.
- Performance histogram implementation.
- Workspace directory organization.
- CLI and TUI integration details.

The implementation must favor existing MarketForge conventions and completed infrastructure.

Do not introduce speculative abstractions solely because they might become useful during Static development.

---

## 30. Instructions for Future Development

Before beginning Static implementation:

1. Verify that the prerequisite Live milestones are complete.
2. Verify that Bootstrap is complete and operational.
3. Verify that financial recording and historical initialization have been exercised with actual financial data.
4. Verify that unified Forge TUI integration is complete.
5. Inspect the actual completed Rust implementation.
6. Identify reusable component boundaries.
7. Identify dependencies specific to Dynamic Live composition.
8. Establish the smallest necessary refactoring plan.
9. Establish a reproducible performance baseline.
10. Implement Static incrementally according to the milestone documents.

Do not assume that the infrastructure available when Static development begins will exactly match the architecture described in these planning documents.

Preserve established financial correctness guarantees.

Correct demonstrated architectural limitations.

Avoid duplicating implementations.

Do not begin Static development prematurely during the completion of the preceding Live milestones.

---

## 31. Final Architectural Principle

MarketForge Static is a specialized execution environment built from the same financial and infrastructure components used by MarketForge Live.

Its purpose is to allow operators to exchange runtime flexibility for greater execution control, lower overhead and potentially improved performance.

The fundamental separation is:

```text
Forge
    Orchestrates.

Dynamic Live
    Manages dynamic financial execution.

Static
    Executes specialized immutable pipelines.

Bootstrap
    Prepares historical initialization.

Reusable Rust components
    Perform acquisition, interpretation and financial computation.
```

Resolve everything that can be resolved before execution.

Instantiate only what the selected workload requires.

Avoid unnecessary runtime indirection.

Expose meaningful performance controls.

Preserve explicit financial and operational contracts.

Measure actual performance.

Maintain one authoritative implementation of each reusable financial component.
