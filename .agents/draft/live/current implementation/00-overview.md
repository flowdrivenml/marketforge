# 00 — MarketForge Live: Current Implementation Overview

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
fdee58560a4370de1293ba1b4030f9c1fa1911a2
```

This document describes the existing MarketForge Live implementation
at the inspected repository revision.

It distinguishes implemented functionality from partial implementation,
intentional restrictions and missing capabilities.

Source inspection does not independently establish successful
compilation, financial correctness or production readiness.

---

## 2. What MarketForge Live Is

MarketForge Live is a continuous financial data acquisition,
processing and publication environment implemented in Rust.

Its existing architecture is substantially broader than a traditional
exchange WebSocket collector.

It provides infrastructure for:

- Acquiring financial observations from exchanges.
- Normalizing native exchange representations.
- Establishing financial integrity.
- Recovering supported financial discontinuities.
- Managing financial stream definitions.
- Activating streams according to dependency demand.
- Executing financial processing operations.
- Routing financial publications.
- Delivering financial observations to external consumers.
- Managing runtime operations.
- Observing runtime behavior.

The architecture is designed to support a continuously running
financial application independently of the Historical Pipeline.

The existing implementation already establishes the foundation
for future financial analytics and stateful processing components.

---

## 3. Position Within MarketForge

MarketForge currently separates Historical and Live execution.

```text
MarketForge
│
├── Forge
│   ├── Historical orchestration
│   ├── Catalogue management
│   ├── Acquisition
│   ├── Dataset management
│   └── Historical Pipeline
│
└── Engine
    ├── Historical
    │   ├── Normalization
    │   ├── Merge
    │   └── Convert
    │
    ├── Live
    │   ├── Exchange infrastructure
    │   ├── Financial integrity
    │   ├── Stream execution
    │   ├── Financial processing
    │   ├── Streaming
    │   └── Runtime management
    │
    └── Shared
        ├── Financial domain models
        ├── Merge primitives
        ├── Conversion algorithms
        └── Persistence infrastructure
```

Historical processing operates on finite financial datasets.

Live processing operates on continuously arriving financial
observations.

Both execution environments reuse appropriate shared financial
representations and algorithms.

However, their execution contracts are not universally identical.

For example, finite Historical causal timelines and strict Live
event-time processing have different ordering considerations.

---

## 4. Current Implementation Size

The inspected Live source directory contains:

```text
311 Rust source files
```

The tracked Live configuration contains:

```text
15 exchange profiles
30 financial format profiles
```

These represent:

```text
5 exchanges
×
3 market categories
×
2 financial data channels
```

The existence of a configuration profile does not independently
establish that all its financial capabilities have been verified
against an actual exchange.

---

## 5. Source Organization

The current implementation resides primarily within:

```text
engine/src/live/
├── application/
├── config/
├── infrastructure/
│   ├── limiter/
│   ├── normalization/
│   ├── processing/
│   ├── rest/
│   ├── websocket/
│   └── backoff.rs
├── integrity/
│   ├── depth/
│   ├── trades/
│   ├── facade/
│   └── incidents/
├── management/
│   ├── client/
│   ├── http/
│   ├── protocol/
│   ├── service/
│   └── tui/
├── metrics/
├── recording/
├── recovery/
├── stream/
│   ├── persistence/
│   ├── processing/
│   ├── registry/
│   ├── request/
│   ├── router/
│   └── source/
├── streaming/
│   ├── client/
│   ├── protocol/
│   └── transport/
└── mod.rs
```

Supporting shared infrastructure resides within:

```text
engine/src/shared/
```

Historical financial processing resides within:

```text
engine/src/historical/
```

Live executable entrypoints reside within:

```text
engine/src/bin/
```

The current organization separates exchange infrastructure,
financial correctness, stream execution, external interfaces
and runtime ownership.

---

## 6. Complete Financial Data Flow

The principal financial execution path is:

```text
External exchanges
        │
        ├── WebSocket market observations
        └── REST requests
                   │
                   ▼
        Exchange infrastructure
                   │
                   ▼
            Normalization
                   │
                   ▼
         Financial integrity
                   │
                   ├── Recovery when required
                   │
                   ▼
            Source runtime
                   │
                   ▼
             StreamRouter
                   │
         ┌─────────┼──────────┐
         ▼         ▼          ▼
       Merge     Convert    Direct consumers
         │         │
         └────┬────┘
              ▼
         StreamRouter
              │
              ▼
       External streaming
              │
              ▼
        Consumer application
```

MarketForge separates acquisition, normalization, integrity,
financial processing and publication.

An exchange message does not automatically become an accepted
financial observation.

Each applicable stage establishes its own portion of the
financial and operational contract.

---

## 7. Major Architectural Layers

The current Live implementation can be understood through six
conceptual layers.

### Layer 1 — Exchange Infrastructure

Responsible for communication with external exchanges.

Includes:

- Exchange configuration.
- WebSocket connections.
- Native subscriptions.
- REST requests.
- Shared rate limiting.
- Connection recovery.
- Heartbeat handling.

### Layer 2 — Financial Interpretation

Responsible for converting native exchange observations into
financially meaningful canonical representations.

Includes:

- Native message decoding.
- Trade normalization.
- Depth normalization.
- Quantity interpretation.
- Financial timestamps.
- Trade identity.
- Financial integrity.
- Order-book synchronization.
- Supported recovery mechanisms.

### Layer 3 — Stream Execution

Responsible for managing financial streams as runtime entities.

Includes:

- Stream definitions.
- Dependency graphs.
- Demand ownership.
- Runtime generations.
- Source supervision.
- Stream routing.
- Processing workers.
- Derived operations.

### Layer 4 — Persistence

Responsible for persistent stream definitions and financial
recording infrastructure.

Includes:

- PostgreSQL connection management.
- Database migrations.
- Stream definition persistence.
- Dependency persistence.
- Recording workers.
- Recording writes.

Automatic financial recording is not yet integrated into the
running Live application.

### Layer 5 — External Interfaces

Responsible for communication with consumers and operators.

Includes:

- Unix streaming.
- Portable financial protocol.
- Rust streaming client.
- Management HTTP API.
- Rust management client.
- Ratatui management application.

### Layer 6 — Application Ownership

Responsible for coordinating the running application.

Includes:

- Startup.
- Preflight validation.
- Runtime reconciliation.
- Lifecycle coordination.
- Metrics collection.
- Administrative operation ownership.
- Shutdown.

These are conceptual architectural layers.

They do not represent separate standalone processes.

---

## 8. Exchange Coverage

The current configuration contains five exchange families.

| Exchange | Spot | Linear | Inverse |
|---|---|---|---|
| Binance | Configured | Configured | Configured |
| Bybit | Configured | Configured | Configured |
| Bitget | Configured | Configured | Configured |
| OKX | Configured | Configured | Configured |
| Gate.io | Configured | Configured | Configured |

Exchange configurations reside within:

```text
data/.config/live/exchanges/
```

Financial format profiles reside within:

```text
data/.config/live/formats/
```

The current Source channel model supports:

```text
Trades
Depth
```

The configuration architecture distinguishes exchange-native
transport behavior from financial message interpretation.

For example, an exchange configuration defines applicable
connection, subscription and REST behavior.

A financial format profile defines how the corresponding native
financial observations are interpreted.

### Coverage qualification

Configured support must not be confused with:

- Verified connectivity.
- Verified native quantity semantics.
- Verified support for every instrument.
- Verified financial recovery.
- Verified production operation.

Linear and inverse categories may contain different instrument
types and native settlement-market variants.

Their actual supported coverage requires individual verification.

---

## 9. WebSocket and REST Infrastructure

MarketForge already contains a substantial exchange communication
infrastructure.

### WebSocket

The WebSocket subsystem manages:

- Exchange connection establishment.
- Connection slots.
- Subscription requests.
- Shared connection ownership.
- Subscription acknowledgments.
- Message routing.
- Heartbeats.
- Connection retirement.
- Reconnection.
- Subscription restoration.

Multiple compatible Source streams can share an underlying
exchange connection.

This avoids creating an independent WebSocket connection for
every individual financial stream.

### REST

The REST subsystem manages:

- Native endpoint resolution.
- Financial request construction.
- Historical trade requests.
- Depth snapshot requests.
- Request execution.
- Response handling.
- Request deadlines.
- Rate-limit feedback.

REST is particularly important for financial initialization
and recovery.

### Shared rate limiting

WebSocket and REST execution use shared exchange rate-limit
infrastructure.

Rate limits are not intended to be independently allocated
to every financial Source.

Weighted exchange profiles require applicable operator-supplied
quota information.

The implementation rejects missing required quota information
rather than inventing exchange capacity.

---

## 10. Canonical Financial Representation

Exchange-native observations must be converted into canonical
financial representations before entering the applicable
financial execution path.

Conceptually:

```text
Binance native trade ──────┐
                          │
Bybit native trade ────────┼── Canonical trade
                          │
OKX native trade ──────────┘
```

Normalization establishes applicable:

- Exchange identity.
- Instrument identity.
- Event timestamp.
- System timestamp.
- Native trade identity.
- Aggressor side.
- Price.
- Base quantity.
- Quote quantity.
- Contract quantity.
- Native sequence metadata.

Depth normalization similarly converts native order-book
observations into supported financial representations.

The implementation uses exact decimal representations rather
than ordinary floating-point prices and quantities.

Instrument contract specifications remain important when
normalizing derivative quantities.

Canonical representation does not mean that every exchange
provides equivalent financial evidence.

Unavailable native information must remain distinguishable
from available information.

---

## 11. Financial Integrity

Financial integrity is an independent architectural responsibility.

Successfully decoding a native financial message does not prove
that the observation is financially continuous or suitable for
publication.

The implementation contains separate trade and depth integrity
mechanisms.

### Trade integrity

Trade integrity tracks applicable:

- Native trade identities.
- Duplicate observations.
- Conflicting observations.
- Sequence progression.
- Coverage discontinuities.
- Retained identity history.
- Unverified financial coverage.
- Recovery requirements.

Native trade identity semantics differ between exchanges.

Not every exchange provides a contiguous numerical trade
sequence.

### Depth integrity

Depth integrity establishes and maintains authoritative internal
order-book state.

It handles applicable:

- Initial snapshots.
- Buffered incremental observations.
- Snapshot reconciliation.
- Native sequence validation.
- Book synchronization.
- Level updates.
- Level deletion.
- Book invalidation.
- Recovery.
- Book generations.
- Retained coverage.

### Integrity evidence

Financial integrity evidence is propagated into subsequent
publication and processing boundaries.

An accepted financial observation does not necessarily imply
complete exchange coverage.

The engine can preserve explicit financial limitations.

---

## 12. Recovery Infrastructure

MarketForge already contains a shared recovery subsystem.

Relevant source:

```text
engine/src/live/recovery/
```

Recovery responsibilities include:

- Recovery request coordination.
- Recovery operation identity.
- Scheduling.
- Execution.
- Bounded concurrency.
- Completion.
- Cancellation.

Recovery integrates with the applicable Source runtime and
existing REST infrastructure.

### Current trade recovery limitation

The inspected automatic REST trade recovery policy explicitly
enables only:

```text
Binance Spot
```

Other profiles are rejected by the current recovery-policy
constructor.

Therefore, the presence of historical REST endpoints for other
exchanges must not be interpreted as completed automatic trade
recovery support.

Completing the remaining exchange recovery strategies is a
genuine outstanding financial infrastructure task.

Depth recovery is substantially implemented, but its actual
profile-specific correctness requires separate verification.

---

## 13. Source Streams

A Source is the runtime representation of a particular native
financial input.

Conceptually:

```text
Exchange
    +
Instrument
    +
Financial channel
    +
Applicable configuration
    =
Source stream
```

For example:

```text
Binance BTCUSDT spot trades
Binance BTCUSDT spot depth
Bybit BTCUSDT linear perpetual trades
```

A Source brings together:

- Financial stream definition.
- Exchange subscription.
- Native message processing.
- Financial normalization.
- Financial integrity.
- Recovery.
- Publication authority.
- Runtime lifecycle.
- Readiness.
- Metrics.

Relevant implementation:

```text
engine/src/live/stream/source/
```

### Source readiness

Source readiness is not identical to transport connectivity.

Conceptually:

```text
Connection established
        ↓
Subscription established
        ↓
Financial data becomes available
        ↓
Required integrity conditions established
        ↓
Source ready
```

A trade Source must receive acceptable financial observations.

A depth Source must establish its applicable authoritative
synchronization state.

---

## 14. Stream Types

The current stream architecture distinguishes two principal
financial stream types.

### Source streams

Obtain native financial observations from an external exchange.

### Derived streams

Produce financial observations by processing existing streams.

The currently implemented Derived operations are:

```text
Merge
Convert
```

Conceptually:

```text
Source A ──────┐
               ├── Merge ─── Convert
Source B ──────┘                ▲
                                │
                         Reference Source
```

The stream architecture supports dependencies between financial
operations.

Future financial processors can potentially participate in
this model.

However, Spectra, feature engineering and ML execution are not
currently implemented Live operation families.

---

## 15. Stream Registry

The current stream registry separates several responsibilities.

```text
StreamGraph
DemandRegistry
LifecyclePlanner
StreamRuntimeRegistry
```

### StreamGraph

Represents validated stream definitions and their dependencies.

It establishes:

- Stream membership.
- Required dependencies.
- Reverse dependencies.
- Dependency ordering.
- Cycle rejection.
- Required dependency closure.

### DemandRegistry

Tracks the owners requiring streams.

Current demand concepts include:

```text
Processing
Unix
Direct
Manual
Recording
```

The Recording ownership model exists, but automatic recording
integration remains incomplete.

### LifecyclePlanner

Determines which streams must be activated or retired based
on applicable demand and dependencies.

### StreamRuntimeRegistry

Tracks runtime lifecycle and generation-specific authority.

These are separate responsibilities within the existing
execution architecture.

Do not confuse persistent stream definitions with currently
running stream instances.

---

## 16. Demand-Based Execution

Live supports two persistent activation policies.

### AlwaysOn

The stream remains required independently of temporary consumer
subscriptions.

### OnDemand

The stream becomes required when an applicable demand owner
requests it.

For example:

```text
Consumer subscribes
        ↓
Derived stream becomes required
        ↓
Required dependencies become required
        ↓
Required Sources activate
```

Shared dependencies remain active while at least one applicable
demand root requires them.

Consider:

```text
Consumer A ─── Merge A ─── Source X
                              ▲
Consumer B ─── Merge B ─────────┘
```

Releasing Consumer A must not unnecessarily retire Source X
while Consumer B still requires it.

Internal processing demand is distinguished from independent
activation roots.

This avoids making an internal dependency subscription
permanently keep its own processing graph alive.

---

## 17. Runtime Generations

Runtime generations distinguish different executions of the
same persistent stream identity.

Conceptually:

```text
Persistent stream: binance_btc_trades

First runtime instance:
    Generation A

Replacement runtime instance:
    Generation B
```

The replacement runtime must not accept new publications or
lifecycle completions belonging to an obsolete generation.

Generation fencing is a central architectural mechanism.

It protects against:

- Stale Source publications.
- Obsolete processor outputs.
- Late lifecycle completion.
- Revoked producer authority.
- Replacement runtime conflicts.

Runtime generations are not durable financial recording
positions.

---

## 18. StreamRouter

The StreamRouter is the central internal financial publication
and delivery infrastructure.

```text
Financial producer
        │
        ▼
   StreamRouter
        │
        ├── Consumer A
        ├── Consumer B
        ├── Derived processor
        └── External streaming adapter
```

The Router manages applicable:

- Producer registration.
- Consumer registration.
- Publication admission.
- Financial identity validation.
- Generation-specific publication authority.
- Fan-out.
- Bounded delivery queues.
- Publication positions.
- Backpressure.
- Consumer isolation.
- Financial integrity propagation.

The Router does not independently acquire exchange data or
perform financial processing.

It coordinates accepted financial publications between
authorized producers and consumers.

### Important distinction

The Router separates:

```text
Financial event calculated
Financial publication accepted
Financial publication delivered
Financial observation applied by consumer
```

These states must not be treated as interchangeable.

Router acceptance does not establish durable persistence.

---

## 19. Internal Order-Book Handoff

The current Live application already supports initialization
of late internal depth consumers.

When an internal processor attaches to an already synchronized
depth Source, it may request the current authoritative retained
book.

The mechanism uses:

```text
CurrentBookHandoff
```

The Source serializes the handoff with its authoritative
book mutations.

This provides an untimed current-book baseline using existing
financial authority.

It does not fabricate a new exchange event timestamp.

This mechanism is useful for internal processing initialization.

However, it is not:

- Historical replay.
- Trade history initialization.
- General Bootstrap.
- External order-book snapshot delivery.

External streaming currently has a separate snapshot omission
contract.

---

## 20. Processing Runtime

Live contains a dedicated CPU processing infrastructure.

Relevant source:

```text
engine/src/live/infrastructure/processing/
engine/src/live/stream/processing/
```

The processing runtime provides:

- Dedicated CPU workers.
- Processor registration.
- Bounded ready queues.
- Processor scheduling.
- Bounded execution turns.
- Input mailboxes.
- Output mailboxes.
- In-flight work tracking.
- Processor retirement.
- Failure reporting.
- Panic handling.
- Dynamic worker resizing.
- Shutdown coordination.

The financial processing runtime is separated from asynchronous
network and application orchestration.

Conceptually:

```text
Tokio runtime
├── Networking
├── Async orchestration
├── Application commands
└── Lifecycle coordination

Dedicated CPU workers
├── Merge computation
├── Convert computation
└── Other supported processor execution
```

The current worker pool already provides substantial local
execution management.

It is not yet a server-wide workload Resource Manager.

---

## 21. Merge

Live currently implements two Merge ordering modes.

### Arrival order

Observations are processed according to their applicable
admission order.

Arrival-order processing does not wait for every input to
advance an event-time watermark.

### Event time

Observations are processed under an explicit event-time
ordering and lateness contract.

The implementation maintains applicable:

- Per-input observed timestamps.
- Watermarks.
- Pending observations.
- Declared input rank.
- Ordering frontier.
- Retained state limits.
- Stall deadlines.

An input that does not advance its required frontier may
temporarily prevent additional event-time emission.

The existing implementation reports a processing failure
when applicable retained-work stall limits are exceeded.

### Merge financial semantics

Merge combines financial observations from multiple inputs.

It preserves original native financial identity.

It does not automatically construct an aggregated cross-exchange
order book.

It does not automatically convert observations into a common
quote currency.

Those are separate financial operations.

---

## 22. Convert

Live Convert attaches target-currency valuations to compatible
financial observations.

The implementation uses shared conversion infrastructure.

Supported concepts include:

- Identity conversion.
- Direct conversion.
- Inverse conversion.
- Multi-hop conversion paths.
- Declared reference streams.
- Last-trade reference prices.
- Reference staleness.
- Causal reference eligibility.
- Exact financial arithmetic.
- Valuation provenance.

Conceptually:

```text
Native financial observation
           │
           ├── Original financial representation
           │
           └── Separate target-currency valuation
```

Native price and quantity identity remain available.

Conversion does not replace authoritative native depth keys
with converted price keys.

### Current restrictions

The inspected implementation explicitly rejects:

- Depth-based conversion references.
- Conversion of observations that already contain a valuation.

The supported input and operation composition contracts must
therefore be considered when constructing Derived graphs.

Historical conversion and Live conversion also differ in
some ordering, reference-state and failure-disposition behavior.

These differences require targeted parity verification rather
than assuming universal equivalence.

---

## 23. PostgreSQL Persistence

Live includes PostgreSQL persistence infrastructure.

Relevant implementation:

```text
engine/src/shared/persistence/postgres/
engine/src/live/stream/persistence/
```

The inspected Rust migrations include:

```text
0001_create_live_tables.sql
0002_create_stream_definitions.sql
```

PostgreSQL currently participates in two distinct areas.

### Stream definition persistence

Persistent definitions and dependencies allow the application
to restore the configured stream graph.

Normal daemon startup requires database connectivity for
this purpose, independently of financial recording.

### Financial recording infrastructure

Existing schema and writer infrastructure provide a foundation
for storing financial observations.

The current schema includes:

```text
live.streams
live.trades
live.l2_updates
live.recording_coverage
```

Additional definition and dependency persistence is supplied
by the subsequent migration.

The presence of these tables does not independently establish
complete financial recording.

Actual schema initialization, migration ownership and database
integration require their own implementation review.

---

## 24. Financial Recording

The current recorder exists as an independently usable
subsystem.

Relevant implementation:

```text
engine/src/live/recording/
├── control.rs
├── worker.rs
├── writer.rs
└── mod.rs
```

Existing recording infrastructure includes:

- Recording control.
- Bounded command admission.
- Recording worker.
- Batch accumulation.
- PostgreSQL transaction execution.
- Commit confirmation.
- Recording metrics.
- Failure handling.

The existing recording event representation includes:

```rust
pub struct RecordingEvent {
    pub stream_key: i64,
    pub log_epoch: u64,
    pub event_offset: u64,
    pub event: CanonicalEvent,
}
```

The current PostgreSQL writer handles:

```text
Canonical trades
Canonical absolute L2 level updates
```

### Critical current limitation

The running Live application does not yet integrate automatic
financial recording.

Both the application validation and daemon entrypoint explicitly
reject:

```toml
[recording]
enabled = true
```

The implementation identifies missing faithful Router-to-recorder
integration and durable recording identity allocation.

Therefore, the existing recorder should be considered a partial
subsystem rather than a completed operational market-data
recording service.

### Remaining architectural requirements

The recording contract must eventually preserve sufficient
information for:

- Reconstructable depth history.
- Snapshot boundaries.
- Atomic depth events.
- Invalidations.
- Native sequence metadata.
- Financial integrity evidence.
- Durable recording positions.
- Recording coverage.
- Recording retention.
- Future Bootstrap export.

The completed recording design must be established before
Bootstrap implementation.

---

## 25. External Financial Streaming

Live already provides external financial publication through
Unix domain sockets.

Relevant implementation:

```text
engine/src/live/streaming/
├── protocol/
├── transport/
└── client/
```

The current portable communication architecture uses:

```text
Transport:       Unix domain socket
Serialization:   CBOR
Framing:         Length-prefixed messages
Protocol:        Version 1
Schema:          Version 1
```

The current protocol supports applicable:

- Version negotiation.
- Stream discovery.
- Stream description.
- Subscriptions.
- Multiple subscriptions per connection.
- Unsubscription.
- Financial publication.
- Integrity snapshots.
- Integrity updates.
- Subscription termination.
- Ping/pong.
- Explicit protocol errors.

The transport preserves financial provenance and exact numeric
representations.

It also establishes bounded queue and frame handling.

### Current consumption model

The current external streaming contract is live-tail consumption.

Full depth snapshots are projected as:

```text
snapshot_omitted
```

External consumers receive applicable depth updates and
synchronization metadata without complete book initialization.

The interface explicitly does not claim that the client book
has been initialized.

Historical Bootstrap, durable replay and automatic continuity
resumption are not implemented.

---

## 26. Standalone Rust Streaming Client

The existing standalone Rust client provides access to the
portable Live streaming protocol.

Conceptually:

```text
External Rust application
           │
    MarketForge client
           │
       Unix socket
           │
    MarketForge Live
```

Its responsibilities include:

- Establishing a connection.
- Protocol negotiation.
- Stream discovery.
- Stream subscription.
- Receiving financial publications.
- Receiving integrity observations.
- Managing subscription closure.
- Handling applicable errors.

The client does not require consumers to directly manage
exchange connectivity.

The separate client feature also avoids requiring the entire
Live acquisition and processing implementation merely to
consume financial observations.

Automatic reconnect with verified continuity, Bootstrap
consumption and durable replay remain future functionality.

---

## 27. Live Application

The existing application runtime brings the individual
subsystems together.

Relevant implementation:

```text
engine/src/live/application/
├── commands.rs
├── infrastructure.rs
├── managed.rs
├── runtime.rs
└── mod.rs
```

The application owner is:

```rust
LiveApplication
```

Its external runtime handle is:

```rust
LiveApplicationHandle
```

Management integration is coordinated through:

```rust
ManagedLiveApplication
```

### Application ownership

The application coordinates the applicable:

- Validated configuration.
- Stream graph.
- Runtime registry.
- Demand registry.
- Shared exchange limiters.
- WebSocket manager.
- REST infrastructure.
- Recovery service.
- Source supervisor.
- StreamRouter.
- Processing service.
- Unix streaming server.
- Metrics services.

Management services extend this running application through
the managed application interface.

The application does not introduce another financial
normalization, recovery or processing implementation.

It connects the existing authorities.

---

## 28. Application Startup and Shutdown

The executable entrypoint is:

```text
engine/src/bin/marketforge-live.rs
```

Normal application startup conceptually involves:

```text
Load configuration
        ↓
Load exchange and format profiles
        ↓
Connect to PostgreSQL
        ↓
Restore persistent definitions
        ↓
Validate graph and runtime compatibility
        ↓
Construct application services
        ↓
Establish publication and management interfaces
        ↓
Reconcile required stream execution
```

Existing diagnostic modes include:

```text
--validate-only
--empty-definitions
```

Static validation does not independently establish database
or public exchange connectivity.

The empty-definition mode is an explicit diagnostic mode.

It is not a replacement for persistent stream restoration.

### Shutdown

The application owns coordinated service shutdown.

Accepted runtime operations retain ownership even when the
requesting caller disappears.

An incomplete shutdown must remain distinguishable from
successful cleanup.

In particular, a CPU worker executing a non-returning
computation cannot be assumed to have been safely terminated
merely because a shutdown deadline expired.

---

## 29. Management Architecture

The existing management infrastructure provides an
administrative control plane.

Relevant implementation:

```text
engine/src/live/management/
├── protocol/
├── service/
├── http/
├── client/
└── tui/
```

The management interface is distinct from financial streaming.

```text
Financial data plane
    Unix socket / CBOR

Administrative control plane
    Loopback HTTP management API
```

The management infrastructure supports applicable:

- Authentication.
- Authorization.
- Stream inspection.
- Source definition creation.
- Derived definition creation.
- Supported definition changes.
- Desired-state changes.
- Manual demand ownership.
- Reviewed administrative plans.
- Operation status.
- Worker resizing.
- Supported configuration changes.
- Runtime notifications.
- Administrative shutdown.

The management layer uses existing application and financial
runtime authorities.

It must not independently bypass stream graph validation
or publication authority.

### Reviewed operations

Administrative operations distinguish:

```text
Request
    ↓
Validated plan
    ↓
Operator approval
    ↓
Apply
    ↓
Owned execution
    ↓
Final operation outcome
```

Operation acceptance does not automatically mean the requested
runtime transition has completed.

---

## 30. Ratatui Management Application

MarketForge contains a standalone Rust management TUI.

Entrypoints include:

```text
marketforge-live-tui
marketforge-tui
```

The main implementation resides within:

```text
engine/src/live/management/tui/
```

The TUI communicates with the running Live management interface.

It does not directly own market acquisition or financial
processing.

Current documented views include:

- Streams.
- Runtime.
- Integrity.
- Clients.
- Activity.
- Settings.

The TUI supports various administrative operations through
the existing management client and reviewed-plan contracts.

Closing the TUI does not automatically terminate the daemon.

This is already an important architectural separation
between runtime execution and operator presentation.

The actual completeness and usability of the individual
screens require a separate implementation review.

---

## 31. Metrics and Observability

The existing metrics infrastructure resides within:

```text
engine/src/live/metrics/
```

It provides observations from several runtime areas.

| Area | Existing observation categories |
|---|---|
| Source | Native messages, accepted events, readiness |
| Derived | Calculated events, processing observations |
| Router | Publication admission, delivery and capacity |
| Streaming | Connections, subscriptions, frames and queues |
| Runtime | Lifecycle and reconciliation observations |
| Recording | Pending and confirmed recording operations |
| Process | Supported CPU and resident-memory observations |

The application can expose completed metrics snapshots.

Prometheus export is already implemented.

Metrics availability is explicit.

For example, a disabled recorder must not be interpreted as
a functioning recorder that has simply written zero records.

Unsupported process observations remain unavailable rather
than being fabricated.

### Current platform limitation

Process resource observation includes Linux-specific sampling.

Equivalent process metrics must not be assumed to exist on
every supported platform.

---

## 32. Existing Resource Management

The current implementation already manages substantial local
resource limits.

Examples include:

- WebSocket connection capacity.
- Subscription capacity.
- REST request concurrency.
- Recovery concurrency.
- Application command capacity.
- Stream definition capacity.
- Router queue capacity.
- Router retained bytes.
- Processing worker count.
- Processor mailbox capacity.
- Derived retained state.
- Streaming frame limits.
- Streaming connection limits.
- Shutdown deadlines.

Dynamic processing worker resizing is implemented.

However, these mechanisms primarily manage the resources
of individual existing subsystems.

They do not establish one authoritative allocation of all
server resources across every workload.

### Missing global resource management

The current architecture does not yet provide a unified
server-wide Resource Manager for:

- CPU budget reservations.
- Memory budget reservations.
- Competing batch and Live workloads.
- Global disk budget allocation.
- Bootstrap workload admission.
- Dynamic allocation across independent processes.
- Operating-system workload enforcement.

This is a genuinely new architectural capability.

It should reuse existing component-specific resource limits
rather than replacing them.

The future Resource Manager belongs to Live, not Bootstrap.

---

## 33. Executables and Feature Boundaries

The current relevant executable entrypoints include:

```text
marketforge-live
marketforge-live-tui
marketforge-tui
```

Historical executables remain separate.

The existing Cargo architecture contains independently
selectable capabilities including:

```text
live
historical
postgres
stream-client
management-api
management-client
management-tui
```

This separation allows external interface implementations
to remain usable without necessarily compiling the complete
Live runtime.

The actual Cargo feature declarations remain authoritative
for dependency and platform requirements.

The Live architecture is primarily intended for Linux and
macOS environments, with Unix-specific communication and
platform-dependent resource observations.

---

## 34. Forge Integration Status

Ordinary Live execution is currently implemented as a
standalone Rust application.

The inspected Forge engine CLI currently exposes build
choices for:

```text
normalize
merge
convert
pipeline
```

Dedicated managed Live build and orchestration commands
are not present in that inspected CLI.

The intended future Forge integration may eventually
provide convenient operations for:

- Building the Live executables.
- Starting and stopping Live.
- Configuration validation.
- Runtime status.
- Logs.
- Launching the management TUI.

These are not established current Forge capabilities.

Python should not become necessary for ordinary Live
market acquisition and processing.

Future Bootstrap preparation may require Forge because
it deliberately invokes the Historical Pipeline.

---

## 35. Current Testing Infrastructure

Live already contains a substantial organized test suite.

```text
engine/tests/live/
├── application/
├── exchanges/
├── integration/
│   ├── config/
│   ├── derived/
│   ├── integrity/
│   ├── metrics/
│   ├── normalization/
│   ├── processing/
│   ├── recovery/
│   ├── rest/
│   ├── router/
│   ├── source/
│   └── websocket/
├── management/
├── network/
├── streaming/
└── support/
```

Relevant verification areas include:

- Exchange configuration contracts.
- Financial format contracts.
- Local WebSocket execution.
- Local REST execution.
- Trade normalization.
- Depth normalization.
- Financial integrity.
- Financial recovery.
- Source execution.
- Stream routing.
- Processing runtime.
- Derived financial operations.
- Application lifecycle.
- Management interfaces.
- External streaming.
- Rust clients.
- Public exchange connectivity.

The repository also contains bounded test execution
infrastructure under:

```text
scripts/engine/testing/
```

Some verification requires explicitly available external
dependencies.

These may include:

- Actual public exchange connectivity.
- Captured exchange fixtures.
- Historical recorded datasets.
- Authorized disposable PostgreSQL instances.
- Opt-in performance workloads.

The existence of tests does not prove that they currently
pass.

The final implementation review must distinguish deterministic
verification from external and production-path verification.

---

## 36. Current Implementation Status

The following classifications describe source implementation,
not newly executed verification.

| Component | Current implementation |
|---|---|
| Exchange configuration | Substantial |
| General configuration | Substantial |
| WebSocket infrastructure | Substantial |
| REST infrastructure | Substantial |
| Shared rate limiting | Substantial |
| Trade normalization | Substantial |
| Depth normalization | Substantial |
| Trade integrity | Substantial |
| Automatic trade recovery | Partial |
| Depth integrity | Substantial |
| Depth recovery | Substantial |
| Source execution | Substantial |
| Stream dependency graph | Implemented |
| Demand ownership | Implemented |
| Runtime generation authority | Implemented |
| StreamRouter | Substantial |
| Processing runtime | Substantial |
| Dynamic worker resizing | Implemented |
| Arrival-order Merge | Implemented |
| Event-time Merge | Implemented |
| Currency conversion | Implemented with restrictions |
| PostgreSQL definition persistence | Implemented |
| PostgreSQL recording worker | Implemented independently |
| Automatic Live recording | Not implemented |
| Durable recording integration | Incomplete |
| Unix streaming | Implemented |
| Rust streaming client | Implemented |
| Full external book initialization | Not provided |
| Automatic continuous resume | Not implemented |
| Live application | Implemented |
| Management API | Implemented |
| Management client | Implemented |
| Management TUI | Implemented |
| Metrics collection | Implemented |
| Prometheus export | Implemented |
| Global Resource Manager | Not implemented |
| Forge Live orchestration | Not implemented |
| Bootstrap | Planned |
| Spectra | Planned |
| Feature engineering | Planned |

The individual implementation documents must refine these
classifications using detailed source and verification evidence.

---

## 37. What Is Already Architecturally Established

The current implementation has already established several
important architectural decisions.

### Shared acquisition

Compatible financial consumers can reuse the existing Source
and exchange connection infrastructure.

### Dependency-based execution

Financial streams can be activated according to persistent
policy and runtime demand.

### Generation-specific authority

Obsolete execution instances cannot legitimately retain current
publication authority.

### Financial processing separation

Exchange acquisition, financial integrity and Derived processing
have distinct responsibilities.

### Dedicated computational execution

CPU-intensive processing is separated from asynchronous
network orchestration.

### Bounded resource ownership

Queues, retained state, subscriptions and worker execution
have explicit resource constraints.

### Independent application interfaces

Financial consumers and operators communicate with the running
Live application through distinct interfaces.

### Independent runtime and TUI

The management interface does not own the daemon lifecycle
merely because it presents administrative controls.

These existing decisions should be preserved unless actual
implementation evidence establishes a need for correction.

---

## 38. Principal Outstanding Development Areas

The following areas currently appear to require meaningful
additional development.

### 38.1 Financial infrastructure completion

Complete missing supported trade recovery strategies.

Resolve remaining exchange-specific financial limitations.

Perform representative public-network and production-path
verification.

### 38.2 Financial recording

Integrate accepted Live publications into durable PostgreSQL
recording.

Establish authoritative recording identities, coverage and
reconstruction contracts.

Verify actual database execution.

### 38.3 Recording retention

Establish the rolling financial history required for future
Bootstrap preparation.

Do not treat a simple age-based deletion policy as sufficient
proof that older financial history is safely replaceable.

### 38.4 Global resource management

Coordinate competing computational workloads, particularly
when future Bootstrap and financial analytical components
share the same server.

Reuse existing worker and subsystem limits.

### 38.5 Runtime administration

Review and complete operational management functionality and
the standalone Ratatui interface.

Distinguish existing controls from genuinely missing controls.

### 38.6 Operational verification

Establish realistic workload behavior, resource stability,
financial correctness and failure handling.

### 38.7 Forge integration

Provide convenient development and operational commands
without introducing a mandatory Python Live runtime.

These are preliminary findings.

The detailed completion roadmap should follow the complete
implementation review rather than precede it.

---

## 39. Deferred Financial Capabilities

The following are separate future development areas:

```text
Bootstrap
Spectra
Feature engineering
ML pipelines
Trading strategies
```

Their eventual architectural integration should be considered
when completing Live infrastructure.

However, their actual implementation is not required to
complete the existing manageable Live scope.

In particular:

- Recording must support future Bootstrap requirements.
- Resource management must accommodate future expensive workloads.
- Stream execution should remain extensible.
- Financial state and provenance should remain explicit.

Do not implement speculative future processing operations
solely to complete the current Live milestone.

---

## 40. Relationship With Bootstrap

Bootstrap has separate architectural planning references.

Its development depends on the completion of the relevant
Live recording infrastructure.

The intended future responsibility separation is:

```text
Historical Pipeline
    Historical financial preparation

Bootstrap
    PostgreSQL export, reconciliation and artifact reporting

Live
    Recording, resource management, runtime coordination,
    temporary segmentation, catch-up and continuous handoff
```

Bootstrap is not currently part of the implemented Live
execution path.

Do not interpret the existing internal order-book handoff
as completed general Bootstrap functionality.

Live should first become capable of reliably acquiring,
processing, recording and administering financial streams.

Bootstrap can then be developed against actual recorded
financial data.

---

## 41. Existing Documentation

The repository already contains Live development documentation:

```text
docs/content/development/live/
├── architecture.md
├── lifecycle.md
└── processing.md
```

Reference documentation:

```text
docs/content/reference/live/
├── configuration.md
├── management-api.md
└── streaming-protocol.md
```

Workflow documentation:

```text
docs/content/workflows/live/
├── index.md
├── consumption.md
└── management.md
```

These documents provide useful context.

However, some passages describe earlier implementation stages.

For example, older processing documentation refers to runtime
integration and worker resizing as future or absent, while
the current implementation contains those capabilities.

Older lifecycle descriptions also require comparison against
the current management-driven graph transition mechanisms.

When documentation and implementation disagree, inspect the
actual source and executable behavior.

Do not automatically treat every existing documentation claim
as an accurate description of the current revision.

---

## 42. Further Implementation Review

The remaining documents examine the current implementation
in the following order.

### Part I — Financial Infrastructure

```text
01-configuration.md
02-websocket-infrastructure.md
03-rest-and-rate-limiting.md
04-normalization.md
05-trade-integrity-and-recovery.md
06-depth-integrity-and-recovery.md
07-source-execution.md
```

### Part II — Stream Execution

```text
08-stream-registry-and-dependencies.md
09-stream-router.md
10-processing-runtime.md
11-merge-and-convert.md
```

### Part III — Persistence

```text
12-postgresql-and-stream-definitions.md
13-financial-recording.md
```

### Part IV — Runtime and Interfaces

```text
14-streaming-and-rust-client.md
15-live-application.md
16-management-api.md
17-management-tui.md
18-metrics-and-resource-management.md
```

### Part V — Verification

```text
19-testing-and-current-readiness.md
```

Each document should establish:

- Actual implementation.
- Internal execution flow.
- Important financial and operational contracts.
- Configuration behavior.
- Existing interfaces.
- Resource ownership.
- Existing verification.
- Current limitations.
- Genuinely missing functionality.

The final completion roadmap should be produced only after
these areas have been examined.

---

## 43. Inspection Limitations

This overview is based on the inspected GitHub repository
revision.

No fresh compilation or test execution was performed.

No public exchange connections were established.

No PostgreSQL data was written.

No production performance measurements were performed.

The inspected revision did not contain the earlier Live
verification reports under the previously used planning
directory.

Their absence from this repository revision does not establish
whether copies exist in another revision or local workspace.

Consequently, this document does not assign verified production
readiness based solely on earlier reported test counts.

Further review must distinguish implementation existence,
documented historical evidence and newly executed verification.

---

## 44. Architectural Conclusion

MarketForge Live already contains the foundation of a
substantial financial execution environment.

Its existing capabilities include continuous acquisition,
canonical financial normalization, financial integrity,
dependency-aware stream execution, dedicated CPU processing,
financial Merge and Convert, external consumption and runtime
administration.

The principal remaining work is not to recreate this
infrastructure.

It is to complete missing financial and persistence capabilities,
establish operational resource management, improve administration
where necessary and verify the system as a cohesive application.

Preserve functioning infrastructure.

Complete genuinely missing capabilities.

Correct demonstrated defects.

Establish financial and operational correctness through
actual verification.

Only then extend Live with Bootstrap and subsequent financial
analytical capabilities.
