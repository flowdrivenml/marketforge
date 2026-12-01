# 07 — Source Execution

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes how the existing MarketForge Live
financial infrastructure is assembled into independently
executing Source streams.

It examines:

- Source definitions.
- Source preparation.
- Instrument context.
- WebSocket attachment.
- Acquisition authority.
- Source execution.
- Financial processing.
- Recovery ownership.
- Publication authority.
- Financial readiness.
- Runtime supervision.
- Resource limits.
- Failure handling.
- Shutdown.
- Existing verification.
- Remaining implementation limitations.

This is the final implementation review of Part I —
Financial Infrastructure.

No fresh compilation, test execution or public exchange
verification was performed.

---

## 2. What a Source Is

A Source is the executable representation of one native
financial market-data input.

Conceptually:

```text
Exchange
    +
Instrument
    +
Market category
    +
Financial channel
    +
Financial configuration
    =
Source
```

Examples:

```text
Binance BTCUSDT spot trades

Binance BTCUSDT spot depth

Bybit ETHUSDT linear perpetual trades

OKX BTC-USDT-SWAP depth
```

A Source is not merely a WebSocket subscription.

It combines:

- Authoritative instrument identity.
- Exchange acquisition.
- Financial normalization.
- Financial integrity.
- Recovery.
- Canonical financial publication.
- Runtime lifecycle.
- Financial readiness.
- Operational metrics.

The Source establishes the native financial inputs
consumed by downstream Derived streams.

---

## 3. Source Organization

The principal implementation resides within:

```text
engine/src/live/stream/source/
├── acquisition.rs
├── attachment.rs
├── builder.rs
├── executor.rs
├── factory.rs
├── instance.rs
├── processor.rs
├── readiness.rs
├── recovery_mailbox.rs
├── runner.rs
├── supervisor.rs
├── transport_gate.rs
│
├── depth_attempt.rs
├── depth_policy.rs
├── depth_recovery.rs
│
├── trade_attempt.rs
├── trade_buffer.rs
├── trade_completion.rs
├── trade_pages.rs
├── trade_policy.rs
├── trade_publication.rs
├── trade_reconcile.rs
├── trade_recovery.rs
│
└── mod.rs
```

Supporting application coordination resides within:

```text
engine/src/live/application/runtime.rs
```

Supporting stream infrastructure resides within:

```text
engine/src/live/stream/registry/
engine/src/live/stream/request/
engine/src/live/stream/persistence/
engine/src/live/stream/router/
```

The Source implementation reuses the financial infrastructure
examined in the preceding documents.

It does not independently reimplement WebSocket management,
REST execution, normalization or integrity algorithms.

---

## 4. Complete Source Architecture

```text
Persistent Source definition
             │
             ▼
SourceRuntimeBuilder
             │
             ▼
PreparedSourceStream
             │
             ├── SourceStreamInstance
             ├── Normalizer
             ├── StreamIntegrityHandle
             ├── SourceProcessor
             ├── SourceStreamRunner
             ├── SourceAcquisitionBinder
             └── Recovery policy
             │
             ▼
Attach shared acquisition
             │
             ▼
SourceStreamExecutor
             │
             ▼
SourceRuntimeSupervisor
             │
             ├── Runtime registration
             ├── Router producer authority
             ├── Task execution
             ├── Readiness observation
             └── Lifecycle supervision
```

This architecture distinguishes preparation from execution.

Constructing a Source does not immediately establish
exchange connectivity.

Attaching a Source does not establish financial readiness.

Starting a Source task does not establish that the task
has successfully published financial observations.

---

## 5. Architectural Ownership

| Component | Responsibility |
|---|---|
| SourceRuntimeBuilder | Prepare executable financial Sources |
| SourceStreamFactory | Construct validated Source instances |
| SourceStreamInstance | Retain instrument context, normalizer and metrics |
| PreparedSourceStream | Own prepared but not yet attached execution state |
| SourceAttachment | Own one logical WebSocket attachment |
| SourceTransportGate | Validate acquisition-specific transport events |
| SourceAcquisitionBinder | Allocate trusted integrity acquisition epochs |
| SourceProcessor | Coordinate normalization, integrity and publication |
| SourceStreamRunner | Own financial Source lifecycle and state |
| SourceStreamExecutor | Execute the asynchronous Source event loop |
| SourceRuntimeSupervisor | Supervise Source tasks and runtime lifecycle |
| RecoveryCoordinator | Execute shared financial recovery work |
| StreamRouter | Accept and distribute authorized publications |

The architecture establishes clear ownership boundaries.

In particular:

```text
One Source executor
    Owns one logical acquisition attachment.

One Source runner
    Owns one financial processing state.

One WebSocket manager
    Can serve many compatible Sources.

One recovery coordinator
    Can serve many Sources.

One runtime registry
    Establishes current stream execution authority.
```

---

## 6. Persistent Source Definitions

The Source runtime operates against an accepted persistent
stream definition.

The principal persisted representation is:

```rust
PersistedStreamDefinition
```

It contains applicable:

```text
stream_id

recording_stream_key

definition

desired state

revision
```

For a Source, the definition contains:

```rust
StreamDefinition::Source(...)
```

The desired state establishes whether the definition is
enabled and its activation policy.

The revision identifies the applicable persisted definition
version.

The Source runtime does not independently create another
instrument or stream registration while executing.

Persistent registration and execution remain separate.

---

## 7. Source Preparation Requirements

The current Source builder requires:

- An enabled definition.
- A positive persistent definition revision.
- A positive registered recording-stream key.
- A Source rather than a Derived definition.
- A valid financial Source request.
- An available exchange profile.
- An available channel configuration.
- A compatible financial normalization format.
- A compatible integrity plan.

The registered recording-stream key is currently required
even though automatic market recording is not yet integrated.

Its presence establishes a registered Source identity.

It does not establish that financial observations are
being written to PostgreSQL.

### Architectural consequence

An ordinary production Source is not an arbitrary
unregistered WebSocket request.

It is constructed from the application's accepted
financial stream definitions.

Controlled tests can construct equivalent persisted
definition fixtures without performing real database writes.

---

## 8. SourceStreamFactory

The Source factory is implemented within:

```text
stream/source/factory.rs
```

Its principal type is:

```rust
SourceStreamFactory
```

The factory uses the existing:

```rust
NormalizerFactory
```

to construct a Source-specific financial normalizer.

The resulting instance is:

```rust
SourceStreamInstance
```

The factory validates the applicable stream identity and
Source request.

It does not independently establish a physical acquisition.

It also creates the applicable Source metrics owner.

---

## 9. SourceStreamInstance

The instance retains:

```text
Authoritative stream identity

Validated Source request

Source-specific Normalizer

Shared SourceMetrics handle
```

Relevant implementation:

```text
stream/source/instance.rs
```

The instance exposes read-only access to its financial
request and normalizer.

It also exposes a shared reference to the Source metrics.

The instance itself does not own:

- A running Tokio task.
- A physical WebSocket connection.
- A current acknowledged acquisition.
- A registered Router producer.
- A complete authoritative order book.

Those responsibilities are established by subsequent
Source construction and execution stages.

---

## 10. SourceRuntimeBuilder

The central Source construction authority is:

```rust
SourceRuntimeBuilder
```

Relevant implementation:

```text
stream/source/builder.rs
```

The builder retains:

- Shared exchange configuration store.
- Shared financial format store.
- SourceStreamFactory.
- Source initialization limits.

It exposes two principal preparation paths.

### Database-backed loading

```rust
load(pool, stream_id)
```

Loads the corresponding durable definition and prepares it.

### Accepted-definition preparation

```rust
prepare(definition)
```

Constructs a fresh executable Source from an already
accepted persisted definition.

The application primarily uses its restored and validated
stream graph as the definition authority.

The prepare operation does not independently write
PostgreSQL data or establish network connections.

---

## 11. Trade Source Preparation

For a trade Source, the builder constructs:

```text
SourceStreamInstance
         ↓
CompiledTradeIntegrityPlan
         ↓
TradeSourceBinding
         ↓
Bound trade integrity
         ↓
SourceAcquisitionBinder
         ↓
Optional automatic trade recovery policy
         ↓
SourceProcessor
         ↓
SourceStreamRunner
```

The Source starts with fresh local financial integrity
state.

The builder resolves the applicable native identity and
ordering policy from the trade format configuration.

The current automatic recovery policy remains restricted
to Binance Spot.

As identified in Document 05, the builder currently
suppresses unsupported trade recovery-policy errors
through:

```rust
SourceTradeRecoveryPolicy::for_source(source).ok()
```

This remains an important Source preparation compatibility
gap.

---

## 12. Depth Source Preparation

For a depth Source, the builder constructs:

```text
SourceStreamInstance
         ↓
CompiledDepthContinuityPlan
         ↓
DepthSourceBinding
         ↓
Bound depth integrity
         ↓
SourceAcquisitionBinder
         ↓
Optional REST synchronization policy
         ↓
SourceProcessor
         ↓
SourceStreamRunner
```

The builder resolves applicable:

- Subscribed depth.
- Default subscription interval.
- Default millisecond interval.
- Native sequence policy.
- Snapshot source.
- REST snapshot endpoint.

The Source starts without an authoritative synchronized
order book.

The new execution must establish its own financial
initialization boundary.

---

## 13. REST Depth Policy Construction

For REST-initialized depth Sources, the builder compiles
the applicable REST endpoint contract.

It constructs:

```rust
SourceDepthRecoveryPolicy
```

with the corresponding endpoint and requested depth.

The inspected requested-limit selection is:

```rust
depth.unwrap_or(100).min(endpoint.maximum_limit())
```

This means that the configured subscribed depth, when
available, is constrained by the endpoint maximum.

When no subscribed depth is available, the builder
uses a fallback of 100 before applying that maximum.

### Coverage distinction

The REST snapshot limit is not necessarily identical
to the WebSocket subscription depth.

For example:

```text
REST initialization:
    100 levels per side

Subsequent WebSocket feed:
    Incremental absolute updates
```

These populations must remain distinguishable in
coverage reporting.

The appropriateness of the current fallback and
limit-selection policy requires representative
exchange verification.

---

## 14. Native Subscription Construction

The builder constructs a WebSocket:

```rust
StreamRequest
```

using:

```text
Exchange-market profile

Native symbol

Financial channel

Authoritative stream ID
```

Applicable configured depth and interval parameters
are added.

The prepared Source also exposes:

```rust
with_subscription_parameter(name, value)
```

This permits an explicitly resolved native parameter
to participate in the subscription request.

For example:

```rust
.with_subscription_parameter(
    "native_ws_inst_type",
    "usdt-futures",
)
```

The existing interface is useful where canonical
market classification alone is insufficient.

However, an available interface is not equivalent
to complete production parameter resolution.

---

## 15. Confirmed Native Parameter Integration Gap

The current Source profile integration test contains
explicit special handling for Bitget Linear.

Relevant implementation:

```text
engine/tests/live/integration/source/pipeline.rs
```

The test manually supplies:

```rust
.with_subscription_parameter(
    "native_ws_inst_type",
    "usdt-futures",
)
```

before attaching the prepared Source.

The inspected application preparation path instead
performs:

```text
builder.prepare(definition)

prepared.attach(manager, recovery)
```

The application preflight similarly performs ordinary
preparation and subscription validation.

It does not supply this explicit instrument-specific
parameter through the inspected path.

### Consequence

A controlled Source test can provide a native subscription
parameter that the production application does not
independently resolve in the same manner.

The exact effect depends on the profile's other
configured defaults and resolution rules.

### Required correction

Establish one authoritative native instrument resolution
path used by:

- Application preflight.
- Ordinary Source startup.
- Management-created Sources.
- REST recovery.
- WebSocket subscription restoration.
- Source integration tests.

Do not rely on test-only manual parameter injection
to establish production compatibility.

This finding complements the settlement route and
native market classification issues identified in
Documents 02 and 03.

---

## 16. PreparedSourceStream

A successfully prepared Source becomes:

```rust
PreparedSourceStream
```

It owns the applicable:

```text
SourceStreamRunner

SourceAcquisitionBinder

Native StreamRequest

Persisted definition

Depth recovery policy

Trade recovery policy

Input capacity

Financial format store
```

The prepared Source exposes:

```rust
validate_subscription(...)

with_subscription_parameter(...)

runner()

stream_request()

definition()

attach(...)
```

The preparation boundary makes it possible to validate
financial execution compatibility without establishing
an actual exchange connection.

The application uses this capability during preflight.

---

## 17. Application Source Preflight

The Live application constructs a Source builder using
the applicable configuration stores and default
initialization limits.

For each enabled Source definition, it performs:

```text
Prepare Source
      ↓
Validate native subscription
```

This applies to enabled definitions even if their
activation policy is OnDemand and they are not
immediately required.

This is useful because invalid definitions can be
rejected before application execution.

However, successful preflight does not establish:

- Public exchange connectivity.
- Successful subscription acknowledgment.
- Correct native response representation.
- Actual financial integrity readiness.
- Available recovery history.
- Sustained Source operation.

The preflight is a local execution-compatibility check.

---

## 18. SourceAttachment

A Source obtains a logical WebSocket attachment through:

```rust
SourceAttachment
```

Relevant implementation:

```text
stream/source/attachment.rs
```

The attachment owns:

```text
Shared WebSocketManager reference

Authoritative StreamBinding

Bounded native input receiver

Detachment state
```

The default input channel capacity is:

```text
256 messages
```

The attachment connects the Source to the shared
WebSocket manager.

It does not expose the physical socket to the Source.

The native messages arrive through the existing
generation-aware transport interface.

---

## 19. Attachment Versus Acquisition

A successful attachment means:

```text
The logical stream has been registered with
the WebSocket manager.
```

It does not mean:

```text
The exchange connection is established.

The subscription has been acknowledged.

The Source has received financial observations.

The Source is financially ready.
```

The attachment can exist while the shared connection
runner is establishing or restoring the required native
subscription.

This distinction is particularly important for startup
deadlines and management status.

---

## 20. SourceTransportGate

The Source's first runtime admission boundary is:

```rust
SourceTransportGate
```

Relevant implementation:

```text
stream/source/transport_gate.rs
```

The gate receives native:

```rust
StreamInput
```

events and produces:

```rust
SourceTransportEvent
```

The supported event families are:

```text
Connected

Disconnected

Data

Ignored
```

The gate retains the current active acquisition and
the highest observed acquisition generation.

It validates complete acquisition identity, including
the originating connection stamp.

---

## 21. Transport Generation Fencing

Consider:

```text
Acquisition A connected.

Acquisition A disconnected.

Acquisition B connected.

A delayed message from acquisition A arrives.
```

The Source transport gate ignores the obsolete message.

It also ignores a delayed disconnection belonging to
an acquisition that is no longer active.

An obsolete disconnection must not interrupt the
replacement acquisition.

### Overlapping acquisitions

The gate rejects a replacement Connected notification
when another acquisition is still active.

The previous interruption must first be established.

This prevents silently replacing financial authority
without informing the integrity layer.

---

## 22. SourceAcquisitionBinder

The trusted acquisition allocator is:

```rust
SourceAcquisitionBinder
```

Relevant implementation:

```text
stream/source/acquisition.rs
```

The binder converts accepted transport acquisition
events into the applicable financial integrity epochs.

It retains:

- Authoritative financial binding template.
- Last stream integrity generation.
- Last connection integrity generation.
- Last subscription integrity generation.
- Last accepted transport acquisition.

Each accepted acquisition creates a trusted successor
binding.

The physical connection stamp remains independently
preserved by the transport acquisition representation.

The binder does not infer financial identity from
incoming market-data payloads.

---

## 23. Multiple Generation Domains

Several different identity domains participate in
Source execution.

| Identity | Authority |
|---|---|
| Persistent definition revision | Stream persistence |
| RuntimeGeneration | Runtime registry |
| Physical connection generation | WebSocket infrastructure |
| Transport acquisition generation | Logical WebSocket attachment |
| Source integrity epoch | SourceAcquisitionBinder |
| Book generation | Depth integrity controller |
| Recovery attempt | Recovery ownership |
| Publication revision | Depth publication fence |
| Router publication position | StreamRouter |

These values are not interchangeable.

For example, restarting an entire Source executor can
create a new runtime registry generation.

A WebSocket reconnect within the same executor can
advance the transport acquisition and integrity epochs
without independently restarting the Source task.

### Recording significance

None of these transient generation identities should
automatically become the durable PostgreSQL recording
position.

Durable recording requires an explicitly defined
persistent identity domain.

---

## 24. Initial Acquisition Generation

The production builder initializes financial integrity
bindings using generation values beginning at 1.

The acquisition binder then advances its local integrity
counters when accepting an acknowledged acquisition.

This also occurs on its first successful bind.

Consequently, the first actual transport acquisition
can transition the financial integrity owner to a newer
local generation even though no previous real exchange
acquisition existed.

For trades, the existing generation transition marks
continuity with the preceding generation as unverified.

This is conservative, but it raises a reporting question:

```text
Initial acquisition with no previous real acquisition

versus

Replacement acquisition after an actual interruption
```

These are not necessarily equivalent financial incidents.

The integrity and metrics contracts should distinguish
initial unknown historical coverage from a demonstrated
acquisition interruption.

This is a recommended verification area rather than a
demonstrated financial corruption issue.

---

## 25. SourceProcessor

The central financial processing coordinator is:

```rust
SourceProcessor
```

Relevant implementation:

```text
stream/source/processor.rs
```

It combines:

```text
StreamIntegrityHandle

Optional depth publication adapter

Applicable Source publication integration
```

Its responsibilities include:

- Invoking the existing normalizer.
- Submitting canonical observations to integrity.
- Preparing depth publication.
- Passing accepted trade outcomes to publication.
- Coordinating recovery completion.
- Processing integrity lifecycle events.
- Coordinating publication reset.
- Supplying applicable internal current-book handoffs.

The processor is not another independent financial
algorithm implementation.

It connects existing financial authorities.

---

## 26. SourceStreamRunner

The principal financial lifecycle owner is:

```rust
SourceStreamRunner
```

Relevant implementation:

```text
stream/source/runner.rs
```

The runner owns:

- SourceStreamInstance.
- SourceProcessor.
- Current runner state.
- Active financial processing epoch.
- Highest accepted integrity generation.
- Trade publication readiness evidence.
- Optional trade recovery buffer.

Its principal lifecycle states include:

```text
AwaitingConnection

Connected

Interrupted

Stopped
```

The runner coordinates financial state transitions
within one Source lifetime.

It does not independently own a physical WebSocket
connection or Tokio task.

---

## 27. Source Connection Transition

When the Source accepts an acknowledged Connected event,
the executor coordinates:

```text
SourceTransportGate
          ↓
Accept current transport acquisition
          ↓
SourceAcquisitionBinder
          ↓
Construct trusted financial epoch
          ↓
SourceStreamRunner
          ↓
Apply integrity generation transition
          ↓
Rebind recovery authority
          ↓
Prepare applicable initialization
```

For REST-initialized depth Sources, the executor schedules
an authorized snapshot attempt.

For WebSocket-initialized depth Sources, the Source awaits
its applicable native snapshot sequence.

Trade Sources await acceptable canonical financial
observations.

A connection transition does not independently publish
financial data.

---

## 28. SourceStreamExecutor

The asynchronous execution owner is:

```rust
SourceStreamExecutor
```

Relevant implementation:

```text
stream/source/executor.rs
```

The executor owns the runner and logical attachment.

It also retains applicable:

- Acquisition binder.
- Transport gate.
- Recovery handles.
- Depth recovery attempt.
- Trade recovery attempt.
- Retry deadline.
- Historical trade page collector.
- Completed reconciliation inputs.
- Recovery attempt counters.

The executor's main interface is:

```rust
run(...)
```

The executor executes as an independently supervised
Tokio task.

The financial runner and integrity state remain
single-owner within that task.

---

## 29. Main Source Event Loop

The executor uses an asynchronous selection loop.

The current event families include:

```text
Shutdown request

Native transport input

Internal current-book handoff request

REST depth recovery completion

REST trade recovery completion

Depth recovery retry deadline
```

Conceptually:

```text
Source actor
│
├── Process native market observation
│
├── Process connection lifecycle event
│
├── Process recovery completion
│
├── Process retry deadline
│
├── Process internal baseline request
│
└── Process shutdown
```

The corresponding operations are coordinated through
one serialized Source owner.

A REST completion does not independently mutate the
order book from another asynchronous task while the
Source is applying an ordinary WebSocket delta.

This is a valuable existing correctness property.

---

## 30. Native Message Processing

When the transport gate accepts a Data event, the
executor processes its native WebSocket message.

The inspected implementation accepts applicable:

```text
Text messages

Binary messages containing JSON
```

It parses their JSON representation.

Non-market control frames do not become canonical
financial observations.

The execution path is:

```text
Accepted native frame
         ↓
Capture Source processing observations
         ↓
Parse JSON
         ↓
SourceStreamRunner
         ↓
Normalizer
         ↓
Financial integrity
         ↓
Authorized publication
```

Malformed JSON produces an explicit Source execution
error.

Normalization errors remain distinguishable from
ordinary duplicate or sequence observations.

---

## 31. Source Processing And CPU Ownership

An important architectural distinction exists between
Source execution and Derived processing.

The current Source executor performs applicable:

- JSON parsing.
- Native financial normalization.
- Trade identity processing.
- Depth sequence validation.
- Book reconstruction.
- Publication callbacks.

These operations execute synchronously within the
Source's asynchronous task.

By contrast, the existing dedicated processing worker
pool primarily serves Derived computational execution.

Conceptually:

```text
Tokio Source task
    Acquisition interpretation
    Normalization
    Financial integrity
    Book mutation

Dedicated processing pool
    Derived financial operations
```

### Operational consequence

Increasing the configured Derived worker count does not
directly increase the number of dedicated threads
available for Source normalization or order-book
reconstruction.

Expensive Source work can occupy the Tokio runtime
thread on which the task is currently executing.

This does not establish an existing performance defect.

However, representative high-rate Sources and
simultaneous depth reconstruction workloads should be
measured before deciding whether additional execution
separation is required.

Do not move every Source operation to a separate worker
pool speculatively.

Preserve single-owner financial ordering.

---

## 32. Source Receive Timestamp

The inspected executor captures a local timestamp when
beginning Source message processing.

The source explicitly identifies this as:

```text
Source processing receipt
```

rather than:

```text
Original socket receipt
```

These boundaries can differ.

```text
Socket receives native message
             ↓
Native routing
             ↓
Bounded Source input queue
             ↓
Source executor receives message
             ↓
Local processing timestamp captured
```

The local timestamp can support Source processing
observations.

However, it includes any preceding routing and queue
delay.

The actual trade and depth normalization constructors
leave canonical system timestamps unavailable in the
inspected paths.

### Recommended remaining work

Establish explicit timestamp provenance for:

- Original transport reception.
- Source queue admission.
- Source processing start.
- Applicable publication admission.

Only retain timing fields justified by actual financial
and operational requirements.

Do not interpret Source processing receipt as verified
socket reception time.

---

## 33. Ordinary Trade Execution

The ordinary trade path is:

```text
Native WebSocket frame
          ↓
Normalize individual executions
          ↓
Validate authoritative Source binding
          ↓
Preview duplicate identities
          ↓
Evaluate applicable ordering evidence
          ↓
Apply coverage policy
          ↓
Publish accepted trades
          ↓
Commit accepted identity state
```

The Source runner records successful nonempty accepted
trade publication as readiness evidence.

An entirely duplicate batch may produce no new financial
records.

The corresponding integrity metadata can still remain
relevant.

If integrity establishes a coverage hold, the Source
runner creates the applicable subsequent-trade recovery
buffer.

The executor then schedules the supported recovery policy.

---

## 34. Ordinary Depth Execution

The ordinary depth path is:

```text
Native WebSocket frame
          ↓
Normalize complete snapshot or delta
          ↓
Validate acquisition identity
          ↓
Validate applicable sequence contract
          ↓
Apply authoritative book operation
          ↓
Prepare generation-specific publication
          ↓
Publish through Router adapter
          ↓
Acknowledge publication state
```

When synchronization fails, the controller invalidates
the authoritative book.

The publication mechanism communicates the applicable
downstream invalidation.

For REST-backed profiles, the executor can schedule
another bounded snapshot synchronization operation.

The existing WebSocket-backed fresh-snapshot recovery
limitations were examined in Document 06.

---

## 35. Recovery Ownership

The Source does not independently own an HTTP recovery
worker for every requested operation.

It uses:

```rust
StreamRecoveryHandle
```

The handle is bound to applicable:

- Stream identity.
- Source definition.
- Definition revision.
- Current financial recovery epoch.
- Shared recovery coordinator.
- Source metrics.

Conceptually:

```text
Source executor
       ↓
Stream-bound recovery handle
       ↓
Shared recovery coordinator
       ↓
Shared REST client
       ↓
Shared exchange quota manager
```

This preserves centralized recovery scheduling and quota
accounting.

The Source owns the financial meaning and eventual
acceptance of the recovery result.

---

## 36. SourceRecoveryMailbox

The existing recovery mailbox is:

```rust
SourceRecoveryMailbox
```

Relevant implementation:

```text
stream/source/recovery_mailbox.rs
```

It manages the applicable pending recovery ticket.

Its responsibilities include:

- Installing one authorized pending request.
- Validating requester identity.
- Validating current recovery epoch.
- Receiving the corresponding completion.
- Revoking obsolete completion admission.
- Preventing inappropriate pending-request replacement.

The mailbox distinguishes accepted and obsolete
completions.

The separate depth and trade attempt owners retain
additional operation-specific recovery context.

A generic REST response cannot independently bypass
the Source's financial recovery authorization.

---

## 37. Recovery Ownership After Reconnection

When a replacement acknowledged acquisition becomes
active, the executor rotates the corresponding recovery
authority.

The existing depth and trade rotation paths:

```text
Construct replacement recovery binding
                 ↓
Revoke local old completion admission
                 ↓
Cancel applicable old-epoch recovery work
                 ↓
Install replacement recovery owner
```

Cancellation is scoped to the old Source recovery epoch.

A failure to retire old recovery ownership can terminate
the Source rather than silently permitting uncertain
overlapping authority.

The new financial acquisition must not accept a result
belonging to an obsolete recovery request.

---

## 38. Confirmed Disconnect Cancellation Asymmetry

The inspected disconnection handler performs:

```text
Clear depth retry deadline.

Clear retained trade recovery session.

Interrupt Source financial integrity.

Cancel outstanding trade recovery.
```

However, it does not perform an equivalent immediate
depth recovery cancellation in that handler.

Relevant implementation:

```text
stream/source/executor.rs
```

The depth recovery owner is instead revoked and cancelled
during the next acquisition rotation or final executor
cleanup.

### Potential execution sequence

```text
REST snapshot request outstanding
                ↓
WebSocket disconnect
                ↓
Source runner becomes Interrupted
                ↓
REST snapshot response arrives
                ↓
Depth completion reaches Source executor
```

The Source runner's REST completion interface requires
the Connected state.

A completion arriving while the runner remains interrupted
can therefore be rejected as NotConnected.

The executor can then encounter a terminal completion
error rather than simply ignoring an obsolete acquisition
result.

### Recommended remaining work

Establish symmetric interruption handling for the
applicable depth and trade recovery owners.

On disconnection:

- Revoke local completion admission.
- Invalidate current financial authority.
- Cancel outstanding epoch-specific recovery work.
- Treat obsolete completions as obsolete rather than
  current financial failures.

Preserve explicit handling of real cancellation failures.

The cancellation asymmetry is confirmed from source.

The complete race scenario has not been reproduced
through execution.

---

## 39. Publication Authority

A Source does not directly publish arbitrary financial
records into downstream infrastructure.

The routed supervisor startup path obtains:

```text
Runtime generation

Publication authority

Router ProducerHandle
```

Relevant implementation:

```text
stream/source/supervisor.rs
```

The supervisor registers the Source with the shared
runtime registry.

It then attaches the corresponding authorized producer
to the StreamRouter.

The executor receives publication callbacks associated
with that producer.

Conceptually:

```text
Runtime registry
       ↓
Generation-specific publication authority
       ↓
Router producer
       ↓
Source publication callback
```

The Router remains responsible for enforcing the
applicable producer authority.

This prevents an arbitrary executor from claiming
publication ownership of an unrelated financial stream.

---

## 40. Source Publication Contracts

The Source exposes different financial publication
representations for trades and depth.

### Trades

```rust
SourceTradePublication
```

This distinguishes ordinary integrity outcomes from
applicable recovered financial observations.

### Depth

```rust
DepthPublicationEvent
```

This distinguishes:

```text
Snapshot

Delta

Invalidated
```

The production supervisor supplies the corresponding
Router adapters:

```rust
publish_source_trades(...)

publish_source_depth(...)
```

The Source does not directly implement external
streaming serialization.

That responsibility belongs to the downstream
streaming subsystem.

---

## 41. Internal Current-Book Handoff

The Source executor can receive an internal baseline
request notification.

The processor can then supply the currently authoritative
retained book through the existing publication adapter.

Conceptually:

```text
Existing synchronized Source
             ↓
New internal processor requests baseline
             ↓
Source executor observes notification
             ↓
Current retained book handed off
             ↓
New processor initializes
```

The handoff is serialized with ordinary Source book
mutations.

A failed auxiliary baseline handoff does not automatically
reset an otherwise healthy Source.

The waiting consumer retains its own applicable
readiness deadline.

This is already a useful internal initialization
mechanism.

It does not establish complete Bootstrap or historical
replay functionality.

---

## 42. Source Readiness

Source readiness is evaluated through:

```rust
SourceReadiness
```

Relevant implementation:

```text
stream/source/readiness.rs
```

The existing states are:

| State | Meaning |
|---|---|
| AwaitingData | Current acquisition has not established required financial readiness |
| Recovering | Integrity or continuity requires restoration |
| Degraded | Financial or publication authority is uncertain or blocked |
| Ready | Required current execution conditions are satisfied |

Readiness is distinct from:

- Persistent enabled state.
- Activation demand.
- Physical transport connectivity.
- Runtime task existence.
- Historical financial completeness.

This distinction allows the application to supervise
actual financial availability rather than simply
counting connected sockets.

---

## 43. Trade Readiness Requirements

The current evaluator requires:

```text
Runner connected

Trade integrity not quarantined

Trade integrity admissible

Successful accepted trade publication
```

A coverage hold can make trade integrity inadmissible.

A quarantined Source becomes degraded.

Without accepted trade publication evidence, the Source
remains awaiting data.

A Ready trade Source may still report unverified
historical coverage.

Readiness is not proof of globally complete trade
history.

---

## 44. Confirmed Trade Readiness Generation Issue

The runner retains:

```rust
accepted_trade_publication: bool
```

This flag is initially false.

Successful ordinary or recovered trade publication can
set it to true.

A processing failure can reset it to false.

However, the inspected:

```rust
connected(...)

disconnected(...)
```

transitions do not reset this flag.

### Potential consequence

```text
Acquisition A publishes accepted trades.
                ↓
accepted_trade_publication = true
                ↓
Acquisition A disconnects.
                ↓
Acquisition B connects.
                ↓
New integrity generation established.
                ↓
Old publication flag remains true.
```

If the new integrity generation is otherwise admissible,
the readiness evaluator can report Ready before
acquisition B has published its own accepted trade batch.

This contradicts the intended generation-specific
financial readiness contract.

### Required correction

Readiness evidence must belong to the current
authoritative acquisition.

At minimum, reset the applicable trade publication
evidence when acquisition authority changes.

A stronger representation may associate the accepted
publication evidence explicitly with its financial
epoch.

Do not allow previous-generation publication evidence
to establish replacement-generation readiness.

The missing reset is confirmed in the inspected
implementation.

A dedicated reconnect readiness regression test
should establish the complete runtime behavior.

---

## 45. Depth Readiness Requirements

The current depth readiness evaluator requires
applicable:

```text
Runner connected

Authoritative book synchronized

Publication fence Ready

Matching integrity/publication generation

Acknowledged published book generation
```

An internally synchronized book is not sufficient
without the corresponding publication acknowledgment.

A publication reset-required state prevents ordinary
Ready classification.

The depth readiness contract therefore accounts for
both authoritative financial reconstruction and the
downstream publication boundary.

This is a significant existing correctness mechanism.

---

## 46. SourceRuntimeSupervisor

The Source task supervisor is:

```rust
SourceRuntimeSupervisor
```

Relevant implementation:

```text
stream/source/supervisor.rs
```

The supervisor owns:

```text
Shared runtime registry

Managed Source task population

Outstanding cleanup task population
```

Each managed task retains applicable:

- Runtime generation.
- Shutdown sender.
- Task join handle.
- Latest readiness receiver.
- Startup timestamp.
- Initial readiness completion evidence.

The supervisor is the runtime lifecycle owner for
Source executors.

It does not own their physical WebSocket connections.

---

## 47. Shared Runtime Registry

The Source supervisor uses the same underlying
runtime registry as the processing infrastructure.

Conceptually:

```text
StreamRuntimeRegistry
         │
         ├── SourceRuntimeSupervisor
         │
         └── ProcessingService
```

This is an important architectural decision.

Source and Derived lifecycle authority is not maintained
through two independent competing registries.

The shared registry establishes:

- Current runtime generation.
- Current lifecycle state.
- Publication authority.
- Applicable readiness.
- Failure state.
- Retirement state.

The detailed registry and dependency architecture will
be examined in Part II.

---

## 48. Source Startup

The routed startup procedure performs:

```text
Verify executor identity
          ↓
Reject duplicate active executor
          ↓
Begin runtime generation
          ↓
Resolve publication authority
          ↓
Attach Router producer
          ↓
Install Source metrics
          ↓
Spawn Source executor task
          ↓
Retain shutdown and readiness handles
```

The supervisor does not immediately mark the Source
Running.

It waits for the actual financial readiness contract.

If Router producer attachment fails, the new runtime
generation is marked failed.

The prepared Source attachment is released through
the applicable cleanup mechanisms.

---

## 49. Readiness Notification

The executor communicates readiness through:

```rust
tokio::sync::watch
```

The watch channel retains the latest readiness state.

It does not preserve every intermediate readiness
transition as a durable event history.

For example:

```text
Ready
    ↓
Recovering
    ↓
Ready
```

A supervisor that samples only the latest value may
not independently observe every intermediate state.

This is appropriate for latest-state readiness
observation.

However, it is not a complete integrity incident log.

The corresponding financial and operational incident
evidence must remain available through its appropriate
reporting mechanisms.

---

## 50. Supervisor Readiness Synchronization

The supervisor periodically reads the latest readiness
state of active executors.

It updates the runtime registry only when the task
still belongs to the current runtime generation.

For example:

```text
SourceReadiness::Ready
        ↓
Runtime lifecycle Running
```

```text
SourceReadiness::Recovering
        ↓
Runtime lifecycle Recovering
```

```text
SourceReadiness::Degraded
        ↓
Runtime lifecycle Degraded
```

Completed, stopping or obsolete tasks must not
resurrect a retired runtime generation.

The application invokes this supervision as part of
its periodic reconciliation.

---

## 51. Initial Source Readiness Deadline

The current general application defaults include:

```toml
[runtime.application]
source_readiness_timeout_ms = 30000
```

The supervisor tracks the startup time of each
spawned Source task.

It also tracks:

```rust
ever_ready: bool
```

The initial deadline applies while the task has
not yet established observed financial readiness.

If the deadline expires, the supervisor:

```text
Marks the current runtime generation Failed.

Requests coordinated executor shutdown.
```

This is not merely a warning.

The corresponding Source execution loses its
ordinary readiness authority.

---

## 52. Initial Readiness Versus Ongoing Recovery Deadline

The inspected readiness expiration logic selects
tasks for which:

```rust
!task.ever_ready
```

is true.

Consequently, the initial readiness deadline does
not independently impose the same deadline on a
Source that became Ready earlier and later entered
Recovering or Degraded.

This is an important distinction.

```text
Initial readiness timeout:
    Implemented.

General maximum time spent recovering after
a previously successful acquisition:
    Not established by this supervisor deadline.
```

Other component-specific recovery limits can still
terminate the Source.

However, the supervisor's initial readiness timeout
does not independently establish a complete ongoing
financial recovery deadline.

This is particularly relevant for WebSocket-initialized
books waiting for replacement snapshots and unsupported
trade recovery holds.

### Recommended remaining work

Establish explicit recovery liveness requirements.

Do not indefinitely retain an unhealthy Source while
reporting its execution as operationally progressing.

Distinguish:

- Initial startup deadline.
- Physical reconnect policy.
- Financial recovery deadline.
- Explicitly authorized long-running degraded operation.

---

## 53. Application Source Startup Concurrency

The current general application configuration includes:

```toml
[runtime.application]
source_start_concurrency = 4
```

The application uses this limit when scheduling applicable
concurrent Source startup operations.

The startup operation contains:

```text
Prepare definition

Attach logical acquisition

Register and spawn routed executor
```

Once that operation completes, it leaves the application's
busy startup-operation population.

The corresponding Source may still be waiting for
financial readiness.

### Important distinction

The current startup concurrency setting limits
concurrent startup operations.

It is not independently a strict bound on every Source
that remains in initial synchronization or recovery.

For example, multiple batches of Sources may have
completed attachment and task creation while still
awaiting their financial initialization.

Recovery scheduling and exchange connection limits
provide additional bounds.

A global Resource Manager will eventually need to
consider the complete retained startup workload.

---

## 54. Cold Graph Activation

The application coordinates Source startup with
Derived dependency preparation.

The inspected runtime attempts to prepare the applicable
Derived consumers before activating a cold Source.

Conceptually:

```text
Demand for Derived stream
             ↓
Resolve dependency graph
             ↓
Prepare downstream processing associations
             ↓
Attach and activate required Sources
             ↓
Financial Source initialization
             ↓
Derived processing becomes ready
```

This avoids treating Source creation as an entirely
independent operation.

Cold Source publication can contain important initial
financial observations, particularly complete depth
snapshots.

Downstream processing associations must participate
in the applicable initialization lifecycle.

The detailed ordering and dependency contracts belong
to the subsequent stream registry and processing reviews.

---

## 55. Recoverable Transport Failure

A physical WebSocket disconnection does not necessarily
terminate the Source executor.

The logical attachment can remain active while the
WebSocket manager restores its underlying acquisition.

Conceptually:

```text
Physical socket fails
          ↓
Source receives Disconnected
          ↓
Financial integrity interrupted
          ↓
WebSocket manager reconnects
          ↓
Subscription restored
          ↓
Source receives Connected
          ↓
Replacement financial initialization
```

This is an existing recoverable acquisition lifecycle.

The Source runtime generation may remain unchanged
while the internal acquisition generation advances.

However, restored connectivity does not independently
establish recovered trade history or synchronized depth.

---

## 56. Terminal Source Failure

Some failures terminate the complete Source executor.

Applicable examples include:

- Invalid Source construction.
- Unrecoverable native message decoding error.
- Invalid recovery completion.
- Recovery buffer exhaustion where no supported
  replacement path exists.
- Recovery attempt-budget exhaustion.
- Publication failure not handled by an applicable
  recovery path.
- Unexpected transport input-channel closure.
- Task panic or execution failure.

The supervisor collects finished executor tasks.

Unexpectedly terminated Sources are marked:

```text
Failed
```

This prevents an uncontrolled automatic task restart
loop during ordinary reconciliation.

### Architectural distinction

```text
WebSocket reconnect:
    Automatic recovery of physical acquisition.

Source executor restart:
    Separate runtime lifecycle operation.
```

The existence of automatic WebSocket reconnection
does not establish automatic restart of every failed
Source executor.

---

## 57. Explicit Source Retry

The application exposes an explicit stream retry
operation.

The current retry workflow considers the requested
stream and its affected downstream dependents.

It requires applicable current demand.

The application establishes an ordered retirement
scope using the existing lifecycle planner.

Conceptually:

```text
Failed Source
      ↓
Operator requests retry
      ↓
Resolve affected dependents
      ↓
Retire dependent execution in required order
      ↓
Retire failed Source authority
      ↓
Return stream population to eligible lifecycle state
      ↓
Ordinary demand reconciliation restarts required streams
```

The retry operation is not simply a blind new
WebSocket connection.

It participates in the application's graph and
runtime authority contracts.

### Future operational consideration

Automatic retry of selected terminal Source failures
may eventually be desirable.

However, it must distinguish:

- Temporary external failures.
- Invalid configuration.
- Deterministic financial decoding defects.
- Repeated resource exhaustion.
- Persistent unsupported financial semantics.

Do not automatically restart every terminal failure
without a bounded retry and failure classification
policy.

---

## 58. Coordinated Source Stop

The supervisor supports:

```rust
request_stop(...)

stop(...)

shutdown_all(...)
```

A coordinated stop performs:

```text
Begin runtime retirement
          ↓
Remove active task ownership
          ↓
Send executor shutdown request
          ↓
Retain cleanup operation
          ↓
Await executor termination
          ↓
Commit generation-specific terminal status
```

The cleanup operation is owned by the supervisor.

The corresponding result receiver allows the caller
to await its completion.

Dropping the caller's wait does not independently
cancel the retained cleanup task.

This is a valuable separation between an administrative
request and ownership of the actual accepted
lifecycle operation.

---

## 59. Source Executor Cleanup

The existing executor attempts several cleanup operations
after leaving its main event loop.

```text
Revoke pending recovery completions
                 ↓
Release retained trade recovery inputs
                 ↓
Close local transport admission
                 ↓
Revoke active transport acquisition
                 ↓
Stop financial runner
                 ↓
Publish applicable invalidation
                 ↓
Cancel outstanding REST recovery
                 ↓
Detach logical WebSocket attachment
```

The implementation attempts applicable recovery
cancellation and transport detachment even when
another cleanup operation fails.

A successfully requested shutdown must not automatically
be interpreted as completed cleanup.

---

## 60. Attachment Drop Fallback

The logical Source attachment requires explicit
asynchronous detachment.

It also contains a Drop fallback.

If the attachment is dropped without successful explicit
detachment, the fallback:

```text
Closes local input admission.

Attempts to obtain the current Tokio runtime.

Schedules manager detachment of the exact binding.
```

This helps prevent leaked logical attachments when
preparation fails or a task is aborted.

However, this fallback is best-effort.

Its asynchronous detachment result is not awaited by
the dropped attachment owner.

It does not replace the normal coordinated shutdown
contract.

The application should not claim successful complete
cleanup solely because the attachment was dropped.

---

## 61. Terminal Error Preservation

The executor preserves the original execution error
when processing has already failed.

It still attempts the applicable cleanup operations.

However, when an original execution failure exists,
the inspected return path returns that original error
rather than independently exposing every cleanup failure.

Conceptually:

```text
Primary failure:
    Financial normalization error

Additional cleanup failure:
    REST cancellation failure

Returned executor error:
    Original normalization error
```

Preserving the original failure is useful.

Nevertheless, the complete terminal diagnostic contract
should also retain important secondary cleanup failures.

This matters when determining whether:

- Recovery resources remain allocated.
- A logical attachment remains registered.
- Downstream invalidation was acknowledged.
- The Source has completely relinquished ownership.

### Recommended remaining work

Preserve both primary execution failure and applicable
cleanup failure evidence.

Do not replace the original financial failure with an
unrelated secondary error.

A complete terminal report may be more appropriate
than a single error string.

---

## 62. Source Resource Limits

The current initialization limits include:

```rust
SourceInitializationLimits
```

The inspected defaults establish:

| Resource | Default |
|---|---:|
| Native input capacity | 256 messages |
| Normalized trade records | 1024 |
| Normalized depth levels | 4096 |
| Retained trade identities | 16384 |
| Maximum native trade ID size | 128 bytes |
| Integrity trade batch limit | 3000 records |
| Trade recovery buffered batches | 1024 |
| Trade recovery buffered records | 8192 |
| Trade recovery accounted bytes | 16 MiB |
| Depth pre-snapshot messages | 1024 |
| Depth pre-snapshot accounted bytes | 16 MiB |
| Depth integrity levels per message | 20000 |
| Pending depth snapshot levels | 20000 |
| Pending depth snapshot age | 30 seconds |
| Retained book levels | 20000 |
| Estimated retained book bytes | 32 MiB |

The retained book limits originate from the existing
depth controller defaults.

These capacities belong to different resource owners.

Some represent alternative channel-specific workloads.

They must not be summed and interpreted as the exact
memory consumption of every Source.

---

## 63. Aggregate Source Resource Management

The application currently constructs Sources using
default initialization limits.

The existing architecture provides meaningful local
resource bounds.

However, it does not establish a single aggregate
reservation across all Sources.

Consider:

```text
100 active trade Sources

100 active depth Sources

Concurrent reconnects

Concurrent snapshot acquisition

Derived financial processing

External streaming

PostgreSQL execution
```

Each subsystem may individually respect its own limits
while their combined resource requirements exceed
available server capacity.

The future Resource Manager should establish
applicable:

- Aggregate workload admission.
- Memory reservations.
- Source population limits.
- Recovery concurrency budgets.
- Startup resource ownership.
- Runtime pressure observations.
- Resource allocation priorities.

It should reuse the existing Source limits.

Do not introduce another independent resource scheduler
inside every Source executor.

---

## 64. Source Metrics

Each Source instance owns a shared metrics handle.

The existing executor and surrounding infrastructure
record applicable:

- Received native messages.
- Accepted financial observations.
- Normalization errors.
- Reconnection observations.
- Processing latency.
- Source delay observations.
- Recovery activity.

The routed supervisor associates the Source metrics
with the corresponding authorized Router producer.

The application collects the relevant metric handles
through its existing observation infrastructure.

### Measurement boundaries

The following observations must remain distinguishable:

```text
Native message received.

Native financial records decoded.

Financial records accepted.

Financial publication admitted.

Financial records delivered.

Financial records durably persisted.
```

One native message may contain several trades or many
depth levels.

Message throughput is therefore not automatically
identical to logical financial event throughput.

The complete metrics architecture will be examined
in Document 18.

---

## 65. Failure Isolation

Each logical Source has its own executor, financial
integrity state and runtime supervision.

This provides an important local failure boundary.

For example:

```text
Source A fails normalization.

Source B has independent financial state.

Source C has independent financial state.
```

The failure of Source A does not inherently require
termination of every other Source executor.

However, Sources may share:

- Physical WebSocket connections.
- Exchange rate-limit budgets.
- Recovery workers.
- Router resources.
- Tokio runtime execution resources.

The previously identified shared-slot reconstruction
behavior can introduce collateral acquisition
interruptions when an individual Source is detached.

### Architectural consequence

Independent Source task ownership is implemented.

Complete physical transport isolation is not guaranteed
for Sources sharing a connection.

Verification must establish both boundaries.

---

## 66. Relationship With PostgreSQL Recording

The current Source architecture already associates
execution with a registered financial stream key.

It also establishes an authoritative accepted
publication boundary.

However, automatic Live recording is not integrated.

The existing Source executor does not independently
write every accepted canonical observation into
PostgreSQL.

The future recording integration must establish:

```text
Accepted financial observation
             ↓
Authoritative recording custody
             ↓
Durable recording identity
             ↓
Bounded recording delivery
             ↓
PostgreSQL transaction
             ↓
Confirmed durable position
```

The Source must not confuse Router admission with
durable recording completion.

The recording architecture should reuse existing
accepted financial boundaries rather than adding
another competing financial integrity owner.

---

## 67. Relationship With Future Bootstrap

The Source infrastructure already provides important
mechanisms relevant to future Bootstrap:

- Authoritative instrument identity.
- Continuous native acquisition.
- Financial integrity.
- Current order-book state.
- Runtime generation authority.
- Shared recovery.
- Canonical publication.
- Internal baseline handoff.
- Explicit readiness.

However, a Source does not currently prepare historical
initialization populations.

It does not own:

- Historical Pipeline orchestration.
- PostgreSQL-to-Parquet historical export.
- Bootstrap process supervision.
- Long-duration temporary segment capture.
- Historical consumer catch-up.
- Final historical-to-live handoff.

Those remain separate future responsibilities.

Do not extend the Source executor into a general-purpose
Bootstrap manager.

---

## 68. Existing Source Verification Infrastructure

The Source integration tests reside within:

```text
engine/tests/live/integration/source/
├── database.rs
├── depth.rs
├── gateio.rs
├── harness.rs
├── main.rs
├── pipeline.rs
├── profiles.rs
├── recovery.rs
└── resources.rs
```

Additional unit verification resides throughout:

```text
engine/src/live/stream/source/
```

Relevant test areas include:

- Source construction.
- Persistent definition preparation.
- Native instrument profiles.
- Source transport gating.
- Acquisition generation transitions.
- Trade publication.
- Depth synchronization.
- REST recovery.
- Shared quota enforcement.
- Readiness.
- Repeated startup and shutdown.
- Failure isolation.
- Bounded publication.
- Recovery cancellation.

These tests provide a substantial existing verification
foundation.

They were not freshly executed during this inspection.

---

## 69. Source Profile Coverage

The existing Source profile fixtures use:

```text
engine/tests/live/support/data/instruments/btc_sources.json
```

The inspected fixture population contains:

```text
14 representative BTC instrument definitions
```

The tests construct both trade and depth Sources from
the applicable instrument definitions.

Representative tests include:

```text
all_btc_profiles_construct_both_source_channels

all_btc_profiles_prepare_fresh_integrity

fourteen_native_trade_profiles_preserve_exact_quantities
```

This is valuable existing preparation coverage.

However, the population does not contain fifteen
independently verified production instrument definitions.

The missing Bitget inverse financial semantics remain
relevant.

---

## 70. Production Precision Test Qualification

The Source-level trade profile tests use the ordinary
default normalization limits.

This is useful because it exercises the production
precision policy.

However, the inspected controlled trade test population
asserts a common execution price of:

```text
80000
```

Such controlled values may not expose difficult
non-terminating decimal divisions.

The earlier exchange fixture tests use an explicit
rounded derived-quantity policy.

Consequently, both verification populations are useful,
but neither should independently be interpreted as
complete production financial arithmetic verification.

The production quantity contract should be exercised
using representative actual prices, contract values
and quote-denominated quantities.

---

## 71. Source Lifecycle Integration Tests

Representative existing tests include:

```text
trade_profile_capability_matrix

publication_capacity_failure_terminates_without_false_readiness

repeated_start_stop_and_rapid_reconnect_cycles

shared_connection_source_failure_is_isolated

sustained_ordered_trade_throughput_uses_bounded_handoff

shutdown_during_publication_waits_for_the_acknowledged_boundary
```

These tests exercise meaningful Source execution
boundaries.

They provide useful starting points for verifying:

- Reconnection readiness.
- Generation transitions.
- Publication failure handling.
- Shared acquisition interference.
- Terminal cleanup.
- Sustained operational throughput.

The reconnect readiness issue identified in this
review requires an explicit regression scenario
covering the period before the first accepted trade
of the replacement acquisition.

---

## 72. Source Recovery And Resource Tests

The existing Source resource tests include:

```text
configured_websocket_subscription_quota_and_deadline_are_enforced

source_recovery_obeys_shared_rest_budget_and_cancellation_releases_waiter
```

The existing recovery tests cover applicable:

- Single-page trade recovery.
- Multi-page trade recovery.
- Invalid historical pages.
- Recovery publication failure.
- Bounded live recovery buffering.
- Shutdown cancellation.
- Reconnect fencing.
- HTTP timeout.
- REST depth synchronization.
- Snapshot bridge failure.
- Depth recovery buffer exhaustion.
- Depth recovery retry exhaustion.

The underlying test infrastructure should be extended
rather than replaced.

---

## 73. PostgreSQL Source Restoration Test

The existing Source database integration test is:

```text
authorized_persistence_restoration_and_cleanup
```

Relevant implementation:

```text
engine/tests/live/integration/source/database.rs
```

It is explicitly ignored unless invoked with the
appropriate database environment and scoped write
authorization.

The inspected test references:

```text
MARKETFORGE_DATABASE_URL
```

This test provides a foundation for verifying
persistent definition restoration and Source preparation.

It does not establish complete automatic market-data
recording.

Future database verification should use an explicitly
authorized disposable test environment.

Do not execute destructive recording or persistence
tests against operational data.

---

## 74. Current Implementation Status

These classifications describe inspected source
implementation.

| Capability | Current status |
|---|---|
| Persistent Source definition consumption | Implemented |
| Source factory | Implemented |
| Source-specific normalization context | Implemented |
| Fresh integrity preparation | Implemented |
| Side-effect-free Source preparation | Implemented |
| Native subscription construction | Implemented |
| Automatic native instrument parameter resolution | Incomplete |
| Logical WebSocket attachment | Implemented |
| Bounded native input channel | Implemented |
| Transport acquisition fencing | Implemented |
| Trusted integrity epoch allocation | Implemented |
| Single-owner Source processing | Implemented |
| Asynchronous Source executor | Implemented |
| Trade execution | Implemented |
| Depth execution | Implemented |
| Shared recovery integration | Implemented with restrictions |
| Recovery mailbox | Implemented |
| Recovery ownership rotation | Implemented |
| Immediate depth recovery cancellation on disconnect | Incomplete in inspected path |
| Authorized Router producer integration | Implemented |
| Internal current-book handoff | Implemented |
| Financial readiness evaluation | Implemented |
| Generation-specific trade readiness evidence | Requires correction |
| Shared runtime registry supervision | Implemented |
| Initial readiness deadline | Implemented |
| Complete ongoing recovery deadline | Not established |
| Explicit Source retry | Implemented |
| Automatic restart of terminal Source failures | Not provided |
| Coordinated Source stop | Implemented |
| Attachment cleanup fallback | Implemented, best-effort |
| Complete terminal cleanup diagnostics | Requires improvement |
| Per-Source resource bounds | Implemented |
| Aggregate Source resource reservations | Missing |
| Automatic PostgreSQL recording | Missing |
| General Bootstrap | Deferred |

These classifications do not represent fresh
verification results.

---

## 75. Recommended Remaining Work

The existing Source execution architecture should
be preserved.

The principal remaining work concerns integration
consistency and operational lifecycle correctness.

### Priority 1 — Generation-specific readiness

Reset or explicitly rebind trade publication readiness
evidence when acquisition authority changes.

Verify that the replacement acquisition cannot become
Ready using an earlier acquisition's accepted trade
publication.

### Priority 2 — Recovery compatibility

Reject or explicitly resolve Source definitions that
request unsupported automatic recovery behavior.

Complete missing recovery integrations identified in
Documents 05 and 06.

### Priority 3 — Native instrument resolution

Establish one production-native instrument parameter
resolution path.

Use it consistently in application preflight,
Source attachment, REST execution and test construction.

### Priority 4 — Recovery interruption handling

Correct the depth/trade cancellation asymmetry.

Verify completion races during disconnection and
replacement acquisition initialization.

### Priority 5 — Ongoing recovery liveness

Establish appropriate bounded recovery behavior after
a Source has previously become Ready.

Avoid indefinitely retaining unresolved financial
recovery without explicit operational evidence.

### Priority 6 — Terminal diagnostics

Preserve original execution failures together with
applicable secondary cleanup failures.

Verify complete resource relinquishment.

### Priority 7 — Receive timestamp provenance

Establish accurate transport and Source processing
timestamp boundaries.

Preserve applicable canonical timing evidence.

### Priority 8 — Production resource verification

Measure Source execution, queue behavior, recovery
concurrency and reconstruction peaks.

Determine whether Source CPU workloads require
additional scheduling controls.

### Priority 9 — Recording integration

Complete recording against the authoritative
accepted publication contract.

Preserve logical event and lifecycle boundaries.

### Priority 10 — Production-path verification

Reuse the existing integration tests.

Extend them to representative actual exchange workloads
and production application construction.

Do not create a replacement Source execution architecture.

---

## 76. Inspection Limitations

This document is based on the specified GitHub
repository revision.

No fresh Rust compilation was performed.

No Source integration tests were executed.

No public exchange connections were established.

No actual PostgreSQL persistence tests were executed.

No production CPU or memory measurements were obtained.

No complete acquisition-reconnect race was reproduced.

The identified readiness flag, native parameter and
recovery cancellation findings are grounded in inspected
source paths.

Their complete operational consequences require
targeted executable verification.

Recommendations concerning resource scheduling,
automatic Source retry and ongoing recovery deadlines
remain architectural decisions for subsequent development.

---

## 77. Architectural Conclusion

MarketForge already contains a substantial Source
execution environment.

Its existing architecture connects:

```text
Persistent financial definitions
                ↓
Validated Source preparation
                ↓
Shared exchange acquisition
                ↓
Generation-fenced transport admission
                ↓
Financial normalization
                ↓
Authoritative financial integrity
                ↓
Supported recovery
                ↓
Authorized Router publication
                ↓
Financial readiness
                ↓
Runtime supervision
```

The principal remaining work is not to recreate
the Source runtime.

It is to complete the missing financial recovery
contracts, correct demonstrated integration defects
and establish reliable production lifecycle behavior.

Preserve independent Source ownership.

Preserve shared acquisition infrastructure.

Preserve single-owner financial state.

Preserve generation-specific authority.

Establish readiness against the current acquisition.

Preserve complete failure evidence.

Complete durable financial recording.

Verify actual production execution.
