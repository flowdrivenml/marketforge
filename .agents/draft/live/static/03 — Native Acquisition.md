# 03 — Native Acquisition

## 1. Status

Status: Architectural reference — deferred implementation.

This document defines the native financial acquisition architecture
for MarketForge Static.

Implementation must begin only after the preceding Dynamic Live,
Resource Management, Bootstrap and unified Forge TUI milestones have
been completed and verified.

The following Static milestones establish the prerequisites for
this document:

- 00 — Architecture and Design Principles.
- 01 — Reusable Component Contracts.
- 02 — Pipeline Configuration and Compilation.

Native acquisition must reuse the completed MarketForge Live
WebSocket infrastructure.

The objective is not to implement another WebSocket engine.

The objective is to construct specialized acquisition environments
from the existing infrastructure while eliminating unnecessary
dynamic management, routing, synchronization and processing overhead.

The actual implementation must be based on the completed Live
architecture available when Static development begins.

All configuration examples and execution interfaces in this
document are illustrative.

---

## 2. Objective

Static native acquisition provides configurable, performance-oriented
access to exchange-native financial observations.

Users should be able to construct acquisition arrangements according
to their individual workload requirements.

These arrangements may include:

- A single native subscription.
- Multiple subscriptions for one instrument.
- Multiple instruments.
- Multiple financial channels.
- Multiple exchanges.
- Multiple native feed variants.
- Market-wide native publications.
- Dedicated physical connections.
- Fixed shared physical connections.
- Direct native consumers.
- Registered custom processing components.
- Built-in financial processing components.

The acquisition topology must be resolved during execution-plan
compilation.

The resulting subscription population, connection relationships and
consumer destinations remain structurally immutable throughout the
applicable execution lifetime.

Static should minimize the work performed between receiving a native
WebSocket message and delivering it to its intended consumer.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| WebSocket implementation | Reuse completed Live infrastructure |
| Exchange capabilities | Authoritative Live configuration |
| Subscription population | Fixed during initialization |
| Physical connection topology | Configurable and immutable |
| Native instrument population | Single or multiple instruments |
| Financial channels | All compatible supported native channels |
| Native identity validation | Required according to the acquisition contract |
| Dynamic subscription reconciliation | Not instantiated |
| Dynamic WebSocket manager | Not required for fixed acquisition |
| Native message routing | Direct delivery or compiled demultiplexing |
| Dynamic StreamRouter | Not instantiated |
| Financial normalization | Optional downstream component |
| Financial integrity | Optional according to the selected output contract |
| Financial recovery | Required only where selected contracts require it |
| Native timestamps | Preserve original semantics |
| Local receipt timestamps | Available according to the acquisition contract |
| Performance instrumentation | Optional and configurable |
| Exchange quotas | Mandatory |
| Reconnection | Restore the compiled subscription population |
| Custom processing | Registered compatible building blocks |
| Performance acceptance | Established through reproducible measurements |

These decisions establish the intended architectural direction.

The exact component extraction, construction interfaces and
specialization mechanisms must follow the completed implementation.

---

## 4. Relationship With Dynamic Live Acquisition

Dynamic Live provides an acquisition architecture capable of
supporting changing runtime demand.

A representative acquisition path is:

```text
Dynamic Live application
        │
        ▼
Stream ownership
        │
        ▼
WebSocketManager
        │
        ▼
Dynamic connection slots
        │
        ▼
Physical WebSocket connection
        │
        ▼
Subscription driver
        │
        ▼
NativeMessageRouter
        │
        ▼
Source runtime
```

This architecture supports:

- Dynamic stream attachment.
- Dynamic stream detachment.
- Connection sharing.
- Subscription reconciliation.
- Demand-based activation.
- Runtime destination registration.
- Managed connection ownership.

These capabilities are appropriate for Dynamic Live.

Static does not require the complete dynamic acquisition
environment when its connection and subscription relationships
are already known.

---

## 5. Static Acquisition Architecture

A representative Static acquisition path is:

```text
Compiled acquisition plan
        │
        ▼
Physical WebSocket construction
        │
        ▼
Required protocol handling
        │
        ▼
Fixed native acquisition validation
        │
        ▼
Compiled consumer relationship
        │
        ▼
Selected downstream component
```

The downstream component may be:

- A native output component.
- A native recorder.
- A financial normalizer.
- A registered custom processor.
- A native message decoder.
- A fixed collection of compatible consumers.

Static should establish these relationships without requiring
the Dynamic Live stream registry, dynamic WebSocket manager
or Dynamic Live StreamRouter.

Necessary physical connection supervision and protocol lifecycle
management remain present.

Eliminating dynamic management must not eliminate required
connection ownership.

---

## 6. Reusable WebSocket Building Blocks

Static must reuse the applicable components of the completed Live
WebSocket infrastructure.

Potential reusable components include:

| Component | Responsibility |
|---|---|
| Native capability resolver | Resolve supported exchange feeds |
| Native instrument resolver | Establish authoritative instrument identity |
| Endpoint resolver | Select compatible native endpoints |
| Transport connector | Establish physical WebSocket connections |
| Connection owner | Maintain physical socket ownership |
| Subscription protocol | Construct native subscription operations |
| ACK handling | Establish subscription confirmation |
| Heartbeat execution | Maintain required connection health |
| Exchange limiter | Enforce applicable exchange restrictions |
| Reconnect policy | Establish physical connection recovery |
| Generation fencing | Prevent obsolete acquisition authority |
| Native identity validation | Establish message compatibility |
| Native message representation | Preserve required payload information |
| Delivery primitives | Provide bounded component communication |
| Performance instrumentation | Measure enabled acquisition stages |

The actual reusable boundaries must be identified from the completed
Live implementation.

Do not independently implement a second exchange connector,
heartbeat protocol, subscription protocol or reconnect algorithm
inside Static.

Where an existing implementation combines reusable behavior with
Dynamic Live ownership, separate those responsibilities only where
necessary.

---

## 7. Static-Specific Acquisition Responsibilities

Static owns the construction of its acquisition environment.

Its responsibilities include:

- Consuming compiled native acquisition contracts.
- Constructing the selected physical connection population.
- Establishing fixed subscription relationships.
- Establishing fixed native consumer relationships.
- Selecting appropriate native delivery strategies.
- Assigning authorized acquisition resources.
- Coordinating acquisition startup.
- Coordinating fixed subscription restoration.
- Propagating acquisition lifecycle events.
- Performing orderly shutdown.

These responsibilities belong to Static's composition and
execution architecture.

They must not result in duplicated exchange-specific implementations.

---

## 8. Native Financial Channel Extensibility

The acquisition architecture must not assume that native financial
observations consist exclusively of trades and order-book depth.

Potential native financial channels include:

- Trades.
- Aggregate trades.
- Incremental order-book depth.
- Order-book snapshots.
- Best bid and offer.
- Open interest.
- Funding rates.
- Predicted funding rates.
- Liquidations.
- Mark prices.
- Index prices.
- Ticker observations.
- Other supported financial information.

Different exchanges may expose these observations through:

- Dedicated instrument channels.
- Combined financial channels.
- Market-wide channels.
- Exchange-wide channels.
- Periodic publications.
- Event-driven publications.

Not every financial observation is necessarily available through
a public WebSocket feed.

Static must consume only capabilities supported by the completed
MarketForge acquisition infrastructure.

Do not fabricate WebSocket availability for financial information
that an exchange exposes exclusively through REST or another
unsupported mechanism.

Future financial channel additions must not require a fundamental
redesign of the Static acquisition architecture.

---

## 9. Native Capability Authority

The completed Live exchange configurations remain authoritative
for native acquisition capabilities.

Static must not maintain a separate catalogue of:

- Exchange endpoints.
- Subscription channel names.
- Supported publication intervals.
- Supported depth populations.
- Native market classifications.
- Native instrument mappings.
- Required handshake headers.
- Timestamp representations.
- Subscription restrictions.
- Authentication requirements.
- Exchange rate limits.

The execution-plan compiler must reference and resolve the existing
authoritative capability definitions.

For example:

```text
Static acquisition request
        │
        ▼
Live exchange capability configuration
        │
        ▼
Native feed resolution
        │
        ▼
Compiled acquisition contract
```

Adding support for a new native feed to the shared Live
infrastructure should make that capability available to Static
when its acquisition and delivery contracts are compatible.

Static must not require a separate implementation of the same
native feed.

---

## 10. Native Feed Selection

Users should be able to select supported native feed variants
according to their financial and performance requirements.

Applicable feed properties include:

- Publication frequency.
- Depth coverage.
- Native protocol.
- Snapshot semantics.
- Incremental semantics.
- Timestamp precision.
- Trade aggregation semantics.
- Financial quantity representation.
- Authentication requirements.
- Native sequence representation.
- Instrument scope.

For example:

```text
Feed A

    Deeper incremental observations
    Slower nominal publication cadence

Feed B

    Limited-depth observations
    Faster nominal publication cadence
```

These feeds represent different observation contracts.

A faster feed must not automatically be considered financially
equivalent to a deeper or less aggregated feed.

The selected feed must remain explicit in the compiled plan and
native output provenance.

Unsupported feed selections must be rejected before acquisition.

Do not silently substitute a slower or financially different feed.

---

## 11. Deferred Native Capabilities

The exchange capability definitions may describe feeds that are
not currently executable.

Potential reasons include:

- Authentication requirements.
- Account eligibility requirements.
- Unsupported binary protocols.
- Unsupported compression.
- Unsupported financial formats.
- Unsupported synchronization mechanisms.
- Unverified native behavior.

Such capabilities should remain discoverable as documented but
unavailable building blocks.

For example:

```text
Native feed:
    High-frequency binary depth

Status:
    Deferred

Reason:
    Required authentication or protocol implementation
    is not available in the selected executable.
```

The Static constructor must not advertise a documented capability
as operationally available unless the necessary implementation and
authorization are present.

Authentication support must reuse the completed MarketForge
infrastructure where applicable.

Do not introduce a separate authentication framework inside Static
merely to enable additional native feeds.

---

## 12. Fixed Native Acquisition Contract

Each acquisition component must consume a resolved native
acquisition contract.

The contract may establish:

```text
Acquisition identity

Exchange identity

Native market classification

Native endpoint

Required handshake parameters

Native instrument population

Subscription population

Selected feed variants

Native subscription arguments

Expected native message population

Required protocol handling

Financial observation semantics

Native delivery strategy

Consumer relationships

Resource requirements

Applicable exchange quota ownership
```

The contract is established during execution-plan compilation.

The continuous acquisition path must not repeatedly resolve
configuration, instrument metadata or subscription templates.

Where an operational value can only be established during
connection construction, preserve its actual applied value
separately from the requested contract.

---

## 13. Configurable Connection Topology

Static must support multiple fixed physical connection arrangements.

### Dedicated connection per subscription

```text
Connection A
    BTCUSDT trades

Connection B
    BTCUSDT depth

Connection C
    ETHUSDT trades
```

### Dedicated connection per instrument

```text
Connection A
    BTCUSDT trades
    BTCUSDT depth
    BTCUSDT funding information

Connection B
    ETHUSDT trades
    ETHUSDT depth
```

### Fixed shared connection

```text
Connection A
    BTCUSDT trades
    ETHUSDT trades
    SOLUSDT trades
```

### Fixed multi-channel connection

```text
Connection A
    Compatible trade channels
    Compatible depth channels
    Compatible auxiliary financial channels
```

### Market-wide acquisition

```text
Connection A
    Supported market-wide financial publication
```

These arrangements are illustrative.

Actual compatibility depends on the selected exchange, native
endpoint, protocol and financial channel contracts.

Static must not enforce a universal single-instrument connection
policy.

The user determines the desired connection topology within
applicable exchange restrictions.

---

## 14. Connection Isolation and Performance

Dedicated connections may provide advantages such as:

- Reduced native demultiplexing.
- Reduced shared connection contention.
- Independent acquisition failure boundaries.
- More predictable message populations.
- Independent transport configuration.
- Reduced interaction between high-volume and low-volume feeds.

However, additional connections may also increase:

- Exchange quota consumption.
- TLS processing.
- Network traffic.
- Memory usage.
- Operating-system socket usage.
- Heartbeat traffic.
- Task scheduling overhead.
- Reconnection activity.

The fastest arrangement may depend on the actual workload.

Static should allow users to select meaningful connection
arrangements rather than universally assume that more
connections produce better performance.

The implementation must measure the trade-offs between dedicated
and shared acquisition.

---

## 15. Connection Topology Validation

The compiled acquisition topology must be validated before
physical connections are established.

Applicable validation includes:

- Native endpoint compatibility.
- Native market compatibility.
- Protocol compatibility.
- Required header compatibility.
- Subscription argument compatibility.
- Subscription population limits.
- Active connection limits.
- Shared exchange quota requirements.
- Native identity distinguishability.
- Consumer input compatibility.
- Required native message boundaries.

For example:

```text
Subscription A
    BTCUSDT depth variant A

Subscription B
    BTCUSDT depth variant B

Native messages
    Do not identify which variant produced them
```

These subscriptions may be incompatible on one physical
connection when separate downstream consumers require distinct
feed identities.

An authorized connection allocation policy may place them on
separate connections.

Otherwise, the compiler must reject the ambiguous topology.

Do not arbitrarily attribute native observations to a feed
merely because the configured subscription population contains
that feed.

---

## 16. Immutable Subscription Population

Each physical acquisition relationship must be constructed
from the compiled subscription population.

The population remains fixed throughout the applicable
execution lifetime.

Static should not support arbitrary runtime:

- Subscription addition.
- Subscription removal.
- Instrument replacement.
- Feed replacement.
- Channel replacement.
- Consumer registration.
- Consumer removal.

Changing these relationships requires a new execution plan
and an explicit instance restart or replacement.

However, Static must retain the subscription operations
required to establish, maintain and restore its fixed
acquisition population.

For example:

```text
Initial connection
        │
        ▼
Subscribe to compiled population
        │
        ▼
Continuous acquisition
        │
        ▼
Connection fails
        │
        ▼
Reconnect
        │
        ▼
Restore compiled population
```

Subscription restoration is a lifecycle operation.

It is not dynamic subscription reconciliation.

---

## 17. Elimination of Dynamic Acquisition Management

Static must not instantiate the complete Dynamic Live
WebSocketManager merely to acquire a fixed subscription
population.

The following responsibilities should already be resolved
by the execution plan:

- Which physical connections are required.
- Which subscriptions belong to each connection.
- Which consumers receive native observations.
- Which delivery mechanisms are required.
- Which resources are assigned.
- Which failure relationships apply.

Static should construct the necessary connection owners and
protocol execution components directly.

Avoid introducing:

- Runtime slot discovery.
- Dynamic connection allocation.
- Runtime attachment discovery.
- Dynamic subscription demand management.
- Dynamic destination registration.
- Unnecessary global acquisition synchronization.

Reusable connection supervision and lifecycle primitives
must remain available.

Do not recreate the Dynamic Live WebSocketManager under a
different name inside Static.

---

## 18. Native Message Classification

The fixed acquisition topology does not eliminate every
runtime message classification requirement.

A physical WebSocket connection may receive:

- Subscription acknowledgments.
- Subscription rejections.
- Application-level heartbeat messages.
- WebSocket control messages.
- Exchange notifications.
- Market-data messages.
- Native protocol errors.
- Unexpected or unsupported messages.

The acquisition implementation must distinguish these
message populations according to the applicable native
protocol.

Where several financial channels share one connection,
additional classification may be required.

For example:

```text
Incoming WebSocket message
        │
        ├── Protocol message
        │       Required protocol handling
        │
        └── Financial message
                Fixed native delivery
```

Static should minimize classification overhead without
misinterpreting protocol messages as financial observations.

The actual classification strategy must reuse the completed
MarketForge protocol contracts.

---

## 19. Fixed Native Identity Guardrails

Every acquisition relationship must establish an explicit
native identity contract.

Applicable identity properties include:

- Exchange.
- Native endpoint.
- Native market.
- Settlement.
- Instrument type.
- Native symbol.
- Financial channel.
- Feed variant.
- Subscription scope.

The required behavior is:

```text
Native financial message
        │
        ▼
Validate compiled acquisition contract
        │
        ├── Compatible
        │       Deliver according to compiled relationship
        │
        └── Incompatible
                Explicit protocol or acquisition failure
```

A dedicated single-instrument connection must not blindly
accept observations belonging to unrelated instruments.

A fixed multi-instrument connection must validate observations
against its expected native subscription population.

A market-wide acquisition must validate the applicable native
channel and market scope without incorrectly imposing an
exhaustive fixed instrument list.

For multi-record payloads, validation must cover the complete
applicable message population.

Checking only the first financial record is insufficient
where a native message may contain several instrument identities.

The guardrail implementation should be as efficient as the
native protocol permits.

---

## 20. Native Delivery Strategies

The execution-plan compiler should establish the appropriate
native delivery strategy for each connection.

### Direct native delivery

```text
WebSocket
    ↓
Protocol handling
    ↓
Fixed identity validation
    ↓
Single consumer
```

This arrangement should not require a general-purpose
native routing table.

### Fixed channel demultiplexing

```text
WebSocket
    ↓
Protocol handling
    ↓
Compiled channel classification
    ├── Trade consumer
    ├── Depth consumer
    └── Funding consumer
```

### Fixed instrument demultiplexing

```text
WebSocket
    ↓
Protocol handling
    ↓
Compiled instrument classification
    ├── BTC consumer
    ├── ETH consumer
    └── SOL consumer
```

### Complete native connection delivery

```text
WebSocket
    ↓
Required protocol handling
    ↓
Compatible native consumer
```

The selected consumer may intentionally process the complete
financial message population of a connection.

### Fixed fan-out

```text
Native observation
    ├── Native recorder
    ├── Normalizer
    └── Registered custom consumer
```

The actual implementation should select the least complicated
delivery mechanism capable of preserving the selected
financial and operational contracts.

---

## 21. Relationship With NativeMessageRouter

Distinguish the native WebSocket routing subsystem from
the canonical Dynamic Live StreamRouter.

The canonical Dynamic Live StreamRouter must not be instantiated
inside Static.

The native routing subsystem may contain independently
reusable identity classification, demultiplexing and payload
handling mechanisms.

Static should reuse those individual capabilities where
necessary.

However, Static should not require the complete dynamically
managed NativeMessageRouter when a simpler fixed delivery
relationship is sufficient.

For example:

```text
One physical connection
One native subscription
One fixed destination
```

does not require runtime destination discovery.

A more complex connection containing several native subscriptions
may still require efficient demultiplexing.

That demultiplexing should use relationships established during
execution-plan compilation.

Do not introduce a universal native routing layer merely because
some supported acquisition arrangements require classification.

---

## 22. Complete Native Connection Consumption

A registered custom component may intentionally consume the
complete financial message population of a physical connection.

For example:

```text
Physical connection
│
├── BTCUSDT trades
├── ETHUSDT trades
├── SOLUSDT trades
└── Other compatible subscribed observations
        │
        ▼
Registered native processing component
```

The custom component may implement its own:

- Native instrument classification.
- Native parsing.
- Financial interpretation.
- Statistical calculations.
- Multi-instrument aggregation.
- Recording.
- Feature generation.

MarketForge must not unnecessarily partition a native message
when the selected consumer requires its original combined
representation.

The output contract must explicitly identify:

- The connection population.
- The applicable subscription population.
- The native message representation.
- The validation performed by MarketForge.
- The responsibilities delegated to the custom consumer.

Required connection protocol handling remains under the
acquisition infrastructure's ownership.

A custom financial consumer must not interfere with required
heartbeat, acknowledgment or generation handling.

---

## 23. Original Native Message Preservation

Static should support consumers requiring original
exchange-native financial payloads.

Distinguish:

| Representation | Meaning |
|---|---|
| Original native payload | Financial message payload received from the exchange |
| Parsed native representation | Payload decoded into an internal representation |
| Classified native message | Payload associated with a resolved native identity |
| Partitioned native message | Records separated for individual consumers |
| Normalized observation | Financially interpreted canonical representation |

Preserving an original native payload does not necessarily mean
preserving physical TCP packets, TLS records, WebSocket compression
or WebSocket fragmentation.

The native acquisition contract must establish the actual boundary
at which the payload is captured.

For ordinary WebSocket acquisition, this may be the complete
application-level message returned by the WebSocket implementation.

Do not describe decoded application messages as raw network
packet captures.

Where a message has been reconstructed or partitioned, its
representation must remain distinguishable from the original
exchange payload.

---

## 24. Native Message Boundaries

Preserve native financial message boundaries wherever the
selected consumer contract requires them.

For example:

```text
Native message 1
    Trade A
    Trade B
    Trade C

Native message 2
    Trade D
    Trade E
```

The implementation must not silently flatten these observations
into a new representation that loses their original publication
boundaries.

These boundaries may be relevant to:

- Exchange trade batching.
- Native publication cadence.
- Depth update atomicity.
- Microstructure analysis.
- Trade arrival intensity.
- Feature generation.
- Historical research.

Where native messages are partitioned for separate consumers,
the resulting observations should preserve sufficient provenance
to identify their original acquisition and message population.

The exact metadata representation should follow the completed
MarketForge financial and native acquisition contracts.

---

## 25. Multi-Instrument Native Messages

Some native feeds may deliver observations for multiple
instruments within a single application-level message.

Static must support appropriate handling according to the
compiled consumer relationships.

### Dedicated consumer for the complete message

```text
Native batch
├── BTC record
├── ETH record
└── SOL record
        │
        ▼
One compatible native consumer
```

No instrument-level partitioning is necessary when the
consumer intentionally accepts the complete population.

### Separate fixed consumers

```text
Native batch
├── BTC record
├── ETH record
└── SOL record
        │
        ▼
Compiled demultiplexing
        ├── BTC consumer
        ├── ETH consumer
        └── SOL consumer
```

The implementation must preserve applicable record ordering
and financial batch semantics.

Where several consumers require distinct partitions, investigate
efficient record views, ownership transfer or structured
representations before resorting to repeated JSON reconstruction.

Do not split messages merely because the Dynamic Live
implementation ordinarily performs instrument-specific routing.

The selected consumer contract determines whether partitioning
is required.

---

## 26. Parsing Strategy

The completed Live acquisition infrastructure should be
inspected for repeated parsing across:

- Protocol classification.
- Subscription acknowledgment handling.
- Native identity validation.
- Native routing.
- Financial normalization.

A potentially inefficient path is:

```text
Native JSON
    ↓
Parse for protocol classification
    ↓
Discard parsed representation
    ↓
Parse for identity classification
    ↓
Discard parsed representation
    ↓
Parse for financial normalization
```

Static should investigate whether appropriate workloads can
reuse native parsing results.

For example:

```text
Native JSON
    ↓
Compatible parsed representation
    ├── Protocol classification
    ├── Native identity validation
    └── Financial interpretation
```

However, different consumers may have different requirements.

A raw native consumer may prefer original bytes without
constructing a complete JSON representation.

A financial consumer may benefit from reusing parsed values.

A specialized decoder may require a different representation
entirely.

The framework must not force every acquisition path through
one expensive universal parsed-message representation.

Select parsing strategies according to actual component
contracts and measured costs.

---

## 27. Native Data Ownership

Native acquisition should establish efficient payload
ownership relationships.

Potential mechanisms include:

- Ownership transfer.
- Borrowed native payloads.
- Shared immutable payloads.
- Reusable receive buffers.
- Structured record views.
- Bounded native message storage.

Avoid unnecessary:

- String allocation.
- Payload copying.
- JSON serialization.
- JSON reconstruction.
- Reference-counted cloning.
- Temporary collection allocation.

The selected representation must account for the consumer's
actual ownership requirements.

For example, borrowed payloads may be appropriate for direct
synchronous processing but unsuitable when a consumer retains
observations beyond the current receive operation.

Fan-out may require shared immutable ownership or explicitly
constructed copies.

Do not claim zero-copy behavior unless the complete relevant
ownership path has been verified.

---

## 28. Direct Component Execution

Static should support direct component invocation where
the selected workload permits it.

For example:

```text
Receive native observation
        │
        ▼
Validate native identity
        │
        ▼
Invoke custom component
        │
        ▼
Continue acquisition
```

This may eliminate:

- Intermediate native routing.
- Intermediate channel handoffs.
- Task scheduling boundaries.
- Repeated ownership transfer.
- Unnecessary synchronization.

However, direct execution also means downstream processing
can delay the acquisition context.

A slow component may interfere with:

- Socket reception.
- Heartbeat responsiveness.
- Outbound protocol operations.
- Subscription lifecycle handling.

Direct execution should therefore be selected only when
the actual component execution requirements permit it.

The compiler must not assume that eliminating every
communication boundary automatically improves performance.

---

## 29. Independent Acquisition and Processing Contexts

Some workloads may require independent acquisition and
processing execution.

For example:

```text
Acquisition context
        │
        ▼
Bounded native observation queue
        │
        ▼
Dedicated processing context
        │
        ▼
Financial or custom processing
```

This may be appropriate when:

- Processing is computationally expensive.
- Incoming traffic is bursty.
- Several independent acquisition sources feed one processor.
- A component performs blocking external operations.
- Acquisition latency must remain isolated from downstream
  computation.

The communication boundary must be established during
execution-plan compilation.

The selected mechanism should preserve:

- Native ordering.
- Acquisition generation authority.
- Backpressure semantics.
- Resource limits.
- Explicit failure reporting.

Static should reuse efficient bounded communication primitives
rather than construct a general-purpose dynamic message bus.

---

## 30. Transport Configuration

Static must consume the meaningful transport controls
established by the completed Live infrastructure.

Potential configuration includes:

| Parameter | Responsibility |
|---|---|
| TCP_NODELAY | Control applicable outgoing TCP behavior |
| TCP receive buffer | Configure kernel receive buffering |
| TCP send buffer | Configure kernel transmission buffering |
| WebSocket read buffer | Configure library receive buffering |
| WebSocket write buffer | Configure library transmission buffering |
| Maximum frame size | Bound accepted native frame resources |
| Maximum message size | Bound accepted application messages |
| TCP keepalive | Configure applicable connection liveness |
| Local bind address | Select authorized local network binding |
| Connection timeout | Bound connection establishment |
| Wire transmission timeout | Bound outbound operations |
| Operational shutdown timeout | Bound controlled connection shutdown |

Only parameters genuinely supported by the completed transport
implementation should be exposed.

The implementation must distinguish:

- Requested configuration.
- Supported configuration.
- Applied configuration.
- Effective operating-system behavior.

Do not silently accept ineffective transport configuration.

Do not assume that a particular socket option universally
reduces incoming market-data latency.

---

## 31. Runtime and Thread Configuration

Static should provide explicit control over applicable
execution resources.

Potential controls include:

- Async runtime implementation.
- Async runtime worker population.
- Blocking worker population.
- Dedicated acquisition contexts.
- Dedicated processing contexts.
- CPU affinity.
- CPU placement.
- Resource grant constraints.

The supported controls must be determined using the completed
MarketForge runtime and Resource Manager.

For example:

```text
Connection A
    Dedicated acquisition context

Connection B
    Dedicated acquisition context

Processing
    Separate computational context
```

Alternatively:

```text
Several connections
    Shared async runtime

Lightweight processing
    Direct execution
```

Different workloads may prefer different execution arrangements.

Do not assign a dedicated operating-system thread to every
WebSocket connection by default.

Thread placement and runtime specialization must be evaluated
using representative latency, throughput and resource measurements.

---

## 32. Queue and Buffer Configuration

Static must expose meaningful queue and buffer controls
where the selected acquisition topology requires them.

Potential controls include:

- Native inbound capacity.
- Outbound protocol capacity.
- Early-message capacity.
- Consumer input capacity.
- Native message byte limits.
- Retained payload byte limits.
- Maximum pending subscription transactions.
- Publication buffer capacity.

Distinguish:

```text
Message-count capacity

Financial record-count capacity

Retained payload-byte capacity

Aggregate memory ownership
```

These are different resource measurements.

A bounded queue containing large native depth messages
may consume substantially more memory than a queue with
the same number of small trade messages.

Queue configuration must remain compatible with the
completed resource accounting architecture.

Do not claim that a bounded message count establishes a
complete process-wide memory bound.

---

## 33. Backpressure

Static must establish explicit backpressure behavior at
every applicable native delivery boundary.

For example:

```text
Exchange continues publishing
        │
        ▼
Native acquisition
        │
        ▼
Downstream consumer cannot keep up
        │
        ▼
Configured resource boundary reached
```

Potential outcomes include:

- Bounded waiting.
- Explicit delivery failure.
- Consumer termination.
- Acquisition termination.
- Financial invalidation.
- Financial recovery.
- Instance failure.

The appropriate outcome depends on the selected
consumer and financial contracts.

A raw research consumer may intentionally use a documented
loss-tolerant observation policy if supported.

Such a policy must expose the resulting omissions and
discontinuities.

An integrity-dependent financial pipeline must not silently
lose required observations while continuing to advertise
authoritative financial state.

The implementation must not hide backpressure merely to
achieve higher reported throughput.

---

## 34. Exchange Quota Ownership

Static acquisition must reuse the authoritative MarketForge
exchange quota model.

Applicable restrictions may include:

- Connection attempts.
- Simultaneous physical connections.
- Subscription operations.
- Subscription argument populations.
- Outbound protocol messages.
- Heartbeat-related outbound traffic.
- REST recovery operations.
- Exchange cooldowns.
- Temporary exchange restrictions.

Multiple Static instances and Dynamic Live may operate
behind the same network egress identity.

Their independent process boundaries do not independently
create separate exchange quotas.

Before public acquisition begins, Static must obtain
appropriate authorized quota ownership.

Possible ownership arrangements include:

- Explicitly partitioned quotas.
- Centrally granted connection capacity.
- Shared exchange admission coordination.
- Independently authorized network egress identities.

The actual implementation belongs to milestone 08.

Do not permit the native acquisition implementation to
assume unrestricted exchange quota ownership while waiting
for the complete resource coordination milestone.

Controlled loopback verification may establish acquisition
correctness before public multi-instance execution is enabled.

---

## 35. Separation of Quota and Financial Message Paths

Exchange quota coordination should operate at the appropriate
admission boundaries.

For example:

```text
Connection requested
        │
        ▼
Acquire applicable quota and connection capacity
        │
        ▼
Establish physical connection
```

Similarly:

```text
Subscription operation requested
        │
        ▼
Acquire applicable operation allowance
        │
        ▼
Transmit subscription command
```

The steady-state inbound financial path should not require
inter-process quota coordination for every received message
unless the actual exchange contract establishes such a
requirement.

The architecture should preserve mandatory quota enforcement
without introducing unrelated coordination overhead into
incoming financial observation processing.

---

## 36. Physical Connection Lifecycle

Every physical connection must have an explicit owner.

The connection owner is responsible for:

- Physical connection establishment.
- Required handshake configuration.
- Connection identity.
- Subscription establishment.
- Required protocol handling.
- Native message reception.
- Connection health.
- Failure detection.
- Generation revocation.
- Reconnection.
- Subscription restoration.
- Controlled shutdown.

Static should reuse the completed connection lifecycle
mechanisms wherever compatible.

A fixed acquisition topology does not justify removing
physical connection supervision.

The native consumer must not independently compete for
ownership of the same physical socket.

---

## 37. Subscription Acknowledgment

Static must preserve the completed MarketForge native
subscription transaction guarantees.

A physical connection becoming established does not prove
that its requested financial subscriptions are available.

Conceptually:

```text
Physical connection established
        │
        ▼
Construct compiled native subscription operation
        │
        ▼
Acquire applicable outbound quota
        │
        ▼
Transmit subscription
        │
        ▼
Receive applicable confirmation
        │
        ▼
Establish native acquisition authority
```

The acknowledgment contract must follow the native protocol.

Do not assume that every exchange provides the same
acknowledgment representation.

The completed Live protocol implementation remains
authoritative.

Static must not interpret an unrelated success message
as confirmation of an incompatible subscription.

---

## 38. Early Native Messages

Native financial messages may arrive before the corresponding
subscription confirmation has been fully processed.

Static must reuse the applicable early-message handling
contracts.

For example:

```text
Subscription transmitted
        │
        ├── Native financial message A
        ├── Native financial message B
        │
        ▼
Subscription confirmed
        │
        ├── Deliver acquisition lifecycle event
        ├── Deliver buffered message A
        └── Deliver buffered message B
```

Early-message handling must preserve:

- Native ordering.
- Original receipt timestamps where captured.
- Connection generation.
- Subscription identity.
- Bounded retained resources.

Buffer exhaustion must produce explicit failure.

Obsolete-generation early messages must not be delivered
as observations belonging to a replacement acquisition.

Do not eliminate early-message handling solely because the
subscription population is fixed.

---

## 39. Heartbeat and Protocol Responsiveness

Required heartbeat execution must remain independent of
optional financial processing.

Static must preserve applicable:

- WebSocket Ping/Pong behavior.
- Application-level heartbeat behavior.
- Native response matching.
- Response deadlines.
- Outbound priority handling.
- Connection liveness detection.

For a direct execution strategy, verify that downstream
processing cannot indefinitely block required protocol work.

For a separate acquisition and processing strategy,
verify that backpressure does not prevent necessary
connection maintenance.

Do not provide a performance switch that disables required
heartbeat behavior while continuing to advertise a valid
managed acquisition.

Optional diagnostics concerning heartbeat processing may
remain configurable.

Required protocol handling does not become optional.

---

## 40. Reconnection and Fixed Subscription Restoration

Static must reuse the completed reconnect mechanisms.

After physical connection failure:

```text
Connection generation fails
        │
        ▼
Revoke obsolete connection authority
        │
        ▼
Notify affected consumers
        │
        ▼
Apply applicable reconnect policy
        │
        ▼
Establish replacement connection
        │
        ▼
Restore compiled subscription population
        │
        ▼
Confirm new acquisition authority
        │
        ▼
Resume native delivery
```

The replacement connection must consume the same
compiled acquisition contract.

Do not dynamically select a different instrument, feed
or consumer relationship during ordinary reconnection.

Native endpoint alternatives may be used only when
explicitly established as compatible within the compiled
acquisition contract.

A replacement connection must not silently change the
financial observation semantics of the pipeline.

---

## 41. Connection and Acquisition Generations

Static must preserve explicit generation authority.

Distinguish:

| Identity | Responsibility |
|---|---|
| Static instance identity | Logical execution environment |
| Execution generation | One instance execution lifetime |
| Acquisition identity | Fixed native acquisition relationship |
| Physical connection identity | One physical connection instance |
| Connection generation | Current physical acquisition authority |
| Subscription generation | Current native subscription authority |
| Financial generation | Applicable downstream integrity authority |

These identities are not interchangeable.

For example:

```text
Connection generation 1
    Receives financial observations.

Connection generation 1 fails.

Connection generation 2 becomes authoritative.

A delayed generation-1 observation arrives downstream.
```

The delayed observation must not be interpreted as belonging
to connection generation 2.

Static must preserve the applicable completed MarketForge
generation fencing contracts even when native delivery
uses direct component invocation.

---

## 42. Transport Readiness Versus Financial Readiness

Native acquisition readiness is distinct from downstream
financial readiness.

For example:

```text
Physical connection established
        │
        ▼
Native subscription confirmed
        │
        ▼
Native acquisition available
```

This does not independently establish:

- Complete trade continuity.
- Authoritative reconstructed depth state.
- Successful financial recovery.
- Valid reference observations.
- Completed Bootstrap initialization.
- Computational readiness.
- Output durability.

A minimal native consumer may be ready immediately after
its acquisition contract is established.

An integrity-dependent financial pipeline may require
additional financial initialization.

The acquisition component must expose accurate readiness
information without assuming responsibility for unrelated
financial stages.

---

## 43. Relationship With Financial Recovery

Static native acquisition must remain independently usable
without constructing financial REST recovery infrastructure.

For example:

```text
Native acquisition
        │
        ▼
Registered native processor
```

does not necessarily require:

- Historical trade recovery.
- REST depth snapshot recovery.
- Trade identity reconciliation.
- Financial continuity reconstruction.

However, a selected financial integrity component may
require these capabilities.

For example:

```text
Native incremental depth
        │
        ▼
Normalization
        │
        ▼
Depth integrity
        │
        ├── Required REST snapshot recovery
        │
        ▼
Authoritative financial state
```

The execution-plan compiler must resolve required
financial recovery dependencies.

Do not automatically instantiate REST recovery merely
because native acquisition is present.

Conversely, do not omit required recovery services from
a pipeline claiming financial integrity.

The complete financial processing composition belongs
to milestone 04.

---

## 44. Native Lifecycle Delivery

A native consumer must receive the lifecycle information
required by its declared input contract.

Conceptually:

```text
Acquisition established

Native message received

Native message received

Acquisition interrupted

Acquisition restored

Native message received
```

The actual representation should reuse completed
MarketForge native acquisition contracts.

Applicable lifecycle information may include:

- Acquisition identity.
- Connection generation.
- Subscription authority.
- Connection establishment.
- Connection interruption.
- Restoration.
- Delivery failure.
- Resource exhaustion.
- Terminal acquisition failure.

Native observations must remain associated with their
original applicable acquisition authority.

Lifecycle notifications must not be silently lost in a
way that allows downstream consumers to assume false
financial continuity.

---

## 45. Native Timestamp Preservation

The acquisition infrastructure must preserve the original
native timestamp semantics required by the selected feed.

Applicable native timestamp properties may include:

- Exchange event time.
- Trade execution time.
- Matching-engine time.
- Exchange publication time.
- Native sequence-associated time.
- Funding effective time.
- Funding observation time.
- Open interest observation time.
- Native timestamp precision.

Do not assume that all native timestamps represent the
same event.

For example, a funding rate publication may contain the
time at which the rate was observed and the future time
at which funding becomes effective.

These timestamps must not be treated as interchangeable.

The actual financial interpretation belongs to the
authoritative native format and downstream normalization
contracts.

Raw acquisition should preserve the necessary original
information.

---

## 46. Local Receipt Timestamps

Static should support capturing local receipt timestamps
at the earliest practical application-level WebSocket
receive boundary.

A representative observation boundary is:

```text
WebSocket implementation returns complete message
        │
        ▼
Capture application-level receipt timestamp
        │
        ▼
Protocol handling
        │
        ▼
Native identity validation
        │
        ▼
Consumer delivery
```

Distinguish:

- Application-level wall-clock receipt time.
- Application-level monotonic receipt time.
- Operating-system receive timestamp.
- Hardware network timestamp.

These are not equivalent.

Do not advertise application-level receipt time as a
hardware or kernel receive timestamp.

Where local receipt timestamps are required by the
selected financial or recording contract, they must
remain present independently of optional detailed
performance instrumentation.

Preserve the original receipt timestamp through early
buffering, native classification and consumer delivery.

Do not recreate it when a downstream consumer finally
processes the observation.

---

## 47. Native Feed Provenance

Native output must preserve sufficient provenance to
identify its observation mechanism.

Applicable provenance may include:

- Exchange.
- Native market.
- Native instrument or market scope.
- Native channel.
- Feed variant.
- Native endpoint or route identity.
- Native protocol.
- Nominal publication cadence.
- Depth coverage.
- Snapshot or incremental semantics.
- Trade aggregation semantics.
- Native timestamp representation.
- Acquisition generation.
- Original native message identity where available.
- Configuration identity.

Provenance may be established once in the acquisition
contract rather than copied into every message.

The implementation should avoid unnecessary repetition
of immutable metadata.

However, consumers must remain able to associate
observations with the correct acquisition contract.

Changing an acquisition configuration must not silently
reinterpret previously acquired observations.

---

## 48. Exchange Publication Versus Local Acquisition

Native feed performance must be interpreted correctly.

Distinguish:

```text
Actual exchange activity
        │
        ▼
Exchange observation and aggregation
        │
        ▼
Native feed publication
        │
        ▼
Network and transport
        │
        ▼
Local application receipt
        │
        ▼
Native delivery
```

Reducing local processing latency does not increase
the native exchange publication frequency.

Selecting a faster feed does not necessarily expose
every matching-engine event.

A native depth publication may represent the combined
result of several underlying financial operations.

Static must not infer exact order placement, cancellation
or amendment activity where the native feed does not
provide the necessary information.

This distinction is particularly important for:

- Microstructure research.
- Liquidity lifetime estimation.
- Cancellation intensity.
- Flash liquidity detection.
- Absorption calculations.
- Spectra feature generation.
- Historical research reproducibility.

Performance optimization must not change the stated
financial observation contract.

---

## 49. Optional Acquisition Instrumentation

Static must support configurable acquisition-stage
performance measurements.

Potential instrumentation levels include:

```text
Disabled

Basic operational counters

Detailed timing

Sampled detailed timing
```

These are conceptual categories.

The actual configuration should reuse the completed
MarketForge metrics infrastructure.

Where detailed instrumentation is disabled, avoid
unnecessary:

- Clock observations.
- Histogram updates.
- Diagnostic allocations.
- Metric aggregation.
- Per-message logging.
- Sampling tasks.
- Diagnostic serialization.

Resolve optional instrumentation during initialization
where practical.

Do not repeatedly inspect configuration files or
environment variables on the native financial hot path.

Required financial timestamps, connection lifecycle
handling and correctness evidence must remain independent
of optional performance diagnostics.

---

## 50. Acquisition Timing Boundaries

The acquisition infrastructure should expose meaningful
performance measurement boundaries.

A representative timing chain is:

```text
T0
Application-level WebSocket receipt
        │
        ▼
T1
Protocol classification begins
        │
        ▼
T2
Protocol classification completes
        │
        ▼
T3
Native identity validation or demultiplexing completes
        │
        ▼
T4
Native consumer delivery
        │
        ▼
T5
Consumer processing begins
```

Potential measurements include:

| Measurement | Definition |
|---|---|
| Acquisition queue residence | T1 - T0 |
| Protocol classification duration | T2 - T1 |
| Native classification duration | T3 - T2 |
| Delivery overhead | T4 - T3 |
| Consumer queue residence | T5 - T4 |
| Complete native delivery latency | T5 - T0 |

Not every execution strategy contains every boundary.

For a direct invocation strategy, some queue measurements
may be inapplicable.

Disabled, unavailable and inapplicable measurements must
remain distinguishable.

Do not manufacture zero-duration measurements for stages
that are not instantiated.

The full performance architecture belongs to milestone 10.

---

## 51. Acquisition Throughput Measurements

Where instrumentation is enabled, measure applicable:

- Native messages received.
- Native message bytes received.
- Financial records identified.
- Native messages delivered.
- Native messages rejected.
- Native messages buffered.
- Native messages explicitly omitted.
- Queue occupancy.
- Queue high-water marks.
- Retained payload bytes.
- Backpressure events.
- Connection failures.
- Reconnection attempts.
- Subscription restoration duration.

Distinguish:

```text
Physical connection throughput

Native subscription throughput

Instrument-level throughput

Consumer delivery throughput
```

These measurements are not necessarily interchangeable.

A physical connection may contain several instruments,
channels and consumers.

Avoid attributing the complete connection's message
population to every individual acquisition component.

For raw connection-level consumers, instrument-specific
statistics may be unavailable unless additional
classification has been requested.

Do not introduce unnecessary classification solely
to populate optional metrics.

---

## 52. Effective Acquisition Configuration Inspection

Static should expose an inspectable description of the
actual acquisition topology.

For example:

```text
STATIC ACQUISITION INSPECTION

Connection:
    acquisition-01

Exchange:
    Binance

Native market:
    Spot

Subscriptions:
    BTCUSDT trades
    BTCUSDT depth

Connection policy:
    Fixed shared connection

Native delivery:
    Compiled channel demultiplexing

Dynamic WebSocketManager:
    Not instantiated

Dynamic StreamRouter:
    Not instantiated

Connection generation:
    4

Subscription status:
    Confirmed

Native payload preservation:
    Enabled

Detailed instrumentation:
    Disabled
```

The representation should also expose applicable:

- Selected native feeds.
- Native publication cadence.
- Required handshake configuration.
- Actual transport configuration.
- Consumer relationships.
- Queue capacities.
- Resource grants.
- Exchange quota ownership.
- Reconnect configuration.
- Native validation strategy.
- Acquisition readiness.
- Explicit operational failures.

Requested configuration and actual applied configuration
must remain distinguishable.cessor"
kind = "user.native_research_processor"
version = "1.0.0"

[[connections]]
from = "acquisition.native"
to = "research_processor.input"
```

The compiler must resolve:

- Actual native feed capabilities.
- Actual subscription arguments.
- Native endpoint compatibility.
- Required protocol handling.
- Exchange quota requirements.
- Native consumer compatibility.
- Registered component availability.
- Executable compatibility.
- Resource ownership.

This pipeline should not instantiate financial
normalization, financial integrity or financial recovery
unless the registered consumer declares those dependencies.

---

## 54. Example Multi-Exchange Acquisition

Static must accommodate multiple independent acquisition
relationships inside one execution plan.

For example:

```text
Binance acquisition
    BTCUSDT trades
    BTCUSDT depth
            │
            ▼
Compatible financial processing
            │
            ├──────────────────────┐
            │                      │
Bybit acquisition                  │
    Supported open interest        │
            │                      │
            ├──────────────────────┤
            │                      ▼
OKX acquisition             Registered processor
    Supported funding              │
            │                      ▼
            └─────────────── Derived observations
```

The acquisition components do not independently establish
synchronization between these financial observations.

The downstream processor must define:

- Input synchronization.
- Temporal alignment.
- Reference freshness.
- Observation availability.
- State initialization.
- Discontinuity handling.

These relationships belong to the compiled financial
processing graph.

Do not force all acquisition components to use the same
native publication frequency.

---

## 55. Registered Custom Native Consumers

Native acquisition should integrate with compatible
registered custom building blocks.

Custom components are developed, tested, benchmarked,
built and registered through the Research and Development
environment.

Architectural reference:

```text
.agents/research-and-development/README.md
```

Static consumes the applicable registered component
implementations.

A custom native consumer may declare requirements such as:

- Original native payloads.
- Complete connection populations.
- Instrument-specific observations.
- Particular financial channels.
- Native message boundaries.
- Receipt timestamps.
- Acquisition lifecycle events.
- Particular native protocol representations.

The compiler must validate these requirements against the
selected acquisition contract.

Database registration alone does not establish that the
component implementation is available inside the selected
Static executable.

The actual component must be available through the
supported integration mechanism.

The complete Research and Development framework may be
implemented separately.

Its absence must not prevent initial Static verification
using built-in components and explicitly integrated
verification consumers.

---

## 56. Custom Consumer Responsibilities

A custom native consumer may intentionally replace
MarketForge's standard financial interpretation and
processing stages.

For example:

```text
Native acquisition
        │
        ▼
Registered custom native decoder
        │
        ▼
Registered custom financial processor
```

The consumer remains responsible for its declared:

- Native interpretation.
- Financial quantity semantics.
- Financial state.
- Sequence handling.
- Computational correctness.
- Derived output semantics.

MarketForge must not claim that custom financial logic
is verified merely because its acquisition is managed
by MarketForge.

The acquisition infrastructure remains responsible for
its own declared transport and native delivery contracts.

These responsibility boundaries must remain explicit
throughout component registration, compilation and execution.

---

## 57. Failure Isolation

Static may contain several independent acquisition
relationships.

For example:

```text
Connection A
    BTCUSDT trades

Connection B
    ETHUSDT depth

Connection C
    Funding rate observations
```

Failure of Connection A must not automatically terminate
Connections B and C unless the compiled execution
relationships require a broader failure transition.

The execution plan must establish the relevant dependency
and failure propagation relationships.

For example:

```text
Connection A ──┐
                ├── Required multi-input processor
Connection B ──┘
```

If Connection A fails, the dependent processor may become
unready even while Connection B remains operational.

The acquisition failure boundary must remain distinguishable
from the instance failure boundary.

Do not recreate dynamic dependency discovery solely to
propagate failures through relationships already established
during compilation.

---

## 58. Acquisition Startup

Acquisition startup must follow the applicable compiled
execution and resource dependencies.

A conceptual sequence is:

```text
Compiled acquisition contract
        │
        ▼
Validate authorized resource ownership
        │
        ▼
Construct native consumers
        │
        ▼
Establish fixed communication relationships
        │
        ▼
Acquire applicable connection capacity
        │
        ▼
Establish physical connection
        │
        ▼
Transmit compiled subscriptions
        │
        ▼
Establish native acquisition authority
        │
        ▼
Deliver native observations
```

The exact ordering must follow the completed transport
and lifecycle architecture.

Consumers must be prepared to receive applicable lifecycle
information before ordinary native delivery begins.

Failed startup must release:

- Partially constructed connections.
- Subscription state.
- Resource reservations.
- Delivery resources.
- Acquired connection capacity.
- Background execution tasks.

Do not leave an apparently operational acquisition after
incomplete initialization.

---

## 59. Acquisition Shutdown

Static must provide orderly acquisition shutdown.

Applicable operations include:

- Stop admitting new acquisition work.
- Notify dependent consumers.
- Revoke active connection authority.
- Stop applicable subscription operations.
- Perform required connection closure.
- Terminate reconnect activity.
- Release retained native messages according to policy.
- Release connection capacity.
- Release applicable resources.
- Report final acquisition state.

The exact shutdown sequence must preserve the completed
MarketForge lifecycle and delivery contracts.

A shutdown request is not equivalent to completed shutdown.

The instance must not report successful acquisition
termination while physical connection ownership or
background reconnect activity remains active.

---

## 60. Reuse of Existing Verification Infrastructure

Static native acquisition must reuse the completed
MarketForge verification infrastructure.

Applicable existing resources may include:

- Native WebSocket captures.
- Exchange protocol contract tests.
- Subscription argument fixtures.
- Acknowledgment fixtures.
- Heartbeat fixtures.
- Native feed variant fixtures.
- Connection lifecycle tests.
- Reconnect tests.
- Generation fencing tests.
- Native identity tests.
- Backpressure tests.
- Public exchange verification harnesses.

Do not collect a separate duplicate financial fixture
population merely because the acquisition is now consumed
by Static.

The completed financial normalization fixtures remain
authoritative for their applicable financial representations.

Static-specific fixtures should be added only where
required to verify a new acquisition topology, delivery
strategy or operational condition.

---

## 61. Deterministic Acquisition Verification

Deterministic tests should establish native acquisition
correctness without requiring public exchange connections.

Representative scenarios include:

- Single native subscription.
- Multiple channels for one instrument.
- Multiple instruments on one connection.
- Fixed connection populations.
- Market-wide native message consumption.
- Complete native message delivery.
- Compiled channel demultiplexing.
- Compiled instrument demultiplexing.
- Native fan-out.
- Early-message buffering.
- Subscription acknowledgment.
- Native identity rejection.
- Connection generation replacement.
- Fixed subscription restoration.
- Backpressure.
- Controlled shutdown.

Controlled loopback servers should exercise the actual
production acquisition construction path wherever practical.

Do not establish correctness solely through isolated
helper functions that the Static executable does not use.

---

## 62. Native Representation Verification

Verification must establish the selected representation
contract.

For original native delivery, verify applicable:

- Original payload preservation.
- Native message ordering.
- Native message boundaries.
- Original receipt metadata.
- Acquisition identity.
- Lifecycle information.

For partitioned delivery, verify applicable:

- Correct destination selection.
- Complete relevant record population.
- Record ordering.
- Original message provenance.
- Explicit representation of reconstructed partitions.

For parsed native delivery, verify that the representation
preserves the information required by its consumer.

Do not claim byte-identical native delivery when the
implementation has reserialized the payload.

---

## 63. Negative Verification

Representative negative cases include:

- Unsupported native feed.
- Unsupported financial channel.
- Incompatible native endpoint.
- Invalid subscription arguments.
- Invalid connection grouping.
- Ambiguous native identity.
- Unexpected instrument.
- Unexpected financial channel.
- Malformed native payload.
- Incompatible multi-record message.
- Missing required acknowledgment.
- Obsolete connection generation.
- Early-message buffer exhaustion.
- Consumer backpressure.
- Required heartbeat failure.
- Unauthorized resource consumption.
- Missing exchange quota ownership.

The implementation must produce explicit failure
information.

Do not silently fall back to another native feed,
another consumer relationship or an incompatible
acquisition topology.

---

## 64. Public Exchange Verification

Public exchange verification must exercise the actual
Static acquisition construction path.

The verification should establish applicable:

- Physical connection establishment.
- Required handshake configuration.
- Native subscription transmission.
- Native subscription confirmation.
- Financial message reception.
- Native identity compatibility.
- Fixed consumer delivery.
- Required heartbeat behavior.
- Connection restoration.
- Controlled shutdown.

Public verification must respect authorized exchange
quota ownership.

A feed producing no observations during a bounded
verification interval must remain distinguishable from
a feed that has demonstrated successful financial
message delivery.

Do not claim full feed verification based exclusively
on successful connection establishment.

Authenticated, unsupported or otherwise deferred feeds
must remain explicitly identified.

The verification matrix must follow the actual completed
native capability population.

---

## 65. Acquisition Performance Benchmarking

Static acquisition must be compared against the completed
Dynamic Live acquisition implementation.

Representative comparison scenarios include:

| Scenario | Purpose |
|---|---|
| Dynamic Live shared connection | Existing managed baseline |
| Dynamic Live dedicated connection | Isolate connection sharing effects |
| Static dedicated subscription | Measure direct native delivery |
| Static fixed shared connection | Measure compiled demultiplexing |
| Static complete connection delivery | Measure native population delivery |
| Static direct invocation | Measure removal of intermediate handoffs |
| Static bounded consumer queue | Measure isolation and queue trade-offs |
| Instrumentation enabled | Measure diagnostic overhead |
| Instrumentation disabled | Measure minimal optional overhead |

Benchmarks should use equivalent native observations
and comparable financial delivery contracts.

Do not compare raw native acquisition against a
financially validated pipeline and attribute the
entire difference to Static.

Such comparisons may be useful for workload selection,
but they do not establish equivalent-operation speedups.

---

## 66. Performance Measurement Requirements

Applicable measurements include:

- Native messages per second.
- Native bytes per second.
- Financial records per second.
- Successful consumer deliveries.
- Median acquisition latency.
- p95 acquisition latency.
- p99 acquisition latency.
- p99.9 acquisition latency.
- Maximum observed latency.
- Queue residence time.
- CPU consumption.
- Memory consumption.
- Allocation behavior.
- Backpressure events.
- Connection stability.

Benchmarks should record:

- Hardware configuration.
- Operating-system configuration.
- Compiler version.
- Build profile.
- Selected native feed.
- Connection topology.
- Message population.
- Offered input rate.
- Successfully processed input rate.
- Instrumentation configuration.
- Resource allocation.

Throughput measurements must account for rejected,
omitted and undelivered observations.

High throughput obtained through silent financial data
loss does not establish successful acquisition performance.

---

## 67. Optimization Priorities

The implementation should investigate performance
opportunities in the following areas:

### Native protocol handling

- Repeated native parsing.
- Repeated acknowledgment classification.
- Unnecessary protocol state synchronization.
- Repeated invariant resolution.

### Native identity handling

- Unnecessary routing-table searches.
- Repeated string construction.
- Redundant instrument matching.
- Unnecessary payload partitioning.

### Data representation

- Repeated JSON serialization.
- Payload copying.
- Temporary allocations.
- Unnecessary reference counting.

### Execution topology

- Intermediate queue handoffs.
- Excessive task scheduling.
- Unnecessary synchronization.
- Acquisition and processing contention.

### Optional instrumentation

- Repeated clock observations.
- Histogram overhead.
- Per-message diagnostic formatting.
- Background metric aggregation.

Optimization must follow measured evidence.

Do not maintain a slower and faster implementation of
the same operation when one efficient implementation
can satisfy all required contracts.

---

## 68. Unified TUI Integration Requirements

The unified Forge TUI should eventually expose native
acquisition as a configurable building block.

A conceptual constructor interface:

```text
NATIVE ACQUISITION

Exchange:
    Binance

Market:
    Spot

Instruments:
    BTCUSDT
    ETHUSDT

Channels:
    [x] Trades
    [x] Depth
    [ ] Other compatible channels

Feed selection:
    Explicit supported native feed variants

Connection topology:
    [ ] Dedicated per subscription
    [x] Dedicated per instrument
    [ ] Fixed shared connection

Delivery:
    [x] Original native observations
    [ ] Compiled instrument demultiplexing

Transport:
    TCP_NODELAY
    Receive buffer
    Send buffer
    Other supported controls

Execution:
    Runtime workers
    Dedicated acquisition contexts
    Queue capacities

Instrumentation:
    Disabled / Basic / Detailed

[Validate] [Inspect acquisition plan] [Add component]
```

The actual TUI must display only supported native
capabilities and compatible configuration options.

The interface should make sophisticated native
acquisition arrangements accessible without requiring
users to manually construct extensive TOML configurations.

Authoritative compatibility validation remains within
the Rust execution-plan compiler.

Detailed TUI integration belongs to milestone 11.

---

## 69. Implementation Tasks

When this milestone begins:

1. Inspect the completed Live WebSocket implementation.
2. Inventory reusable transport and protocol components.
3. Identify dependencies specific to Dynamic Live management.
4. Identify reusable connection ownership boundaries.
5. Establish independent native acquisition construction.
6. Reuse authoritative exchange capability resolution.
7. Consume compiled native acquisition contracts.
8. Construct fixed physical connection populations.
9. Establish fixed subscription ownership.
10. Establish native identity validation contracts.
11. Implement direct native delivery.
12. Establish compatible fixed native demultiplexing.
13. Support complete native connection consumption.
14. Establish compatible fixed fan-out.
15. Preserve original native message representations.
16. Investigate efficient parsed-message reuse.
17. Establish explicit native data ownership.
18. Integrate configurable transport settings.
19. Integrate applicable runtime configuration.
20. Integrate bounded communication and backpressure.
21. Integrate authorized exchange quota ownership.
22. Reuse required acknowledgment handling.
23. Reuse required early-message handling.
24. Reuse required heartbeat behavior.
25. Reuse generation fencing.
26. Reuse fixed subscription restoration.
27. Establish native lifecycle delivery.
28. Establish native receipt timestamp propagation.
29. Preserve native feed provenance.
30. Integrate optional acquisition instrumentation.
31. Establish effective acquisition inspection.
32. Integrate compatible registered component contracts.
33. Establish acquisition failure isolation.
34. Establish controlled startup and shutdown.
35. Reuse existing native verification infrastructure.
36. Establish deterministic Static acquisition tests.
37. Establish negative verification.
38. Establish public exchange verification when authorized.
39. Benchmark equivalent Dynamic Live and Static workloads.
40. Document supported and deferred acquisition capabilities.

Do not implement unrelated financial processing algorithms
within this milestone.

Financial normalization, integrity and recovery composition
belong to milestone 04.

The complete processing graph belongs to milestone 05.

---

## 70. Acceptance Criteria

This milestone is complete when:

- Static can construct native acquisition independently
  of the Dynamic Live daemon.
- The completed Live WebSocket infrastructure is reused.
- No independent exchange protocol implementation has
  been introduced.
- Native acquisition consumes authoritative exchange
  capability definitions.
- Supported native financial channels are not restricted
  to trades and order-book depth.
- Dedicated and compatible shared connection topologies
  can be constructed.
- Multiple instruments and channels can be acquired.
- Subscription populations remain structurally immutable.
- Dynamic subscription reconciliation is not instantiated.
- Dynamic WebSocket management is not required.
- Direct native delivery is supported.
- Compatible fixed demultiplexing is supported.
- Complete native connection delivery is supported.
- Native message boundaries remain explicit.
- Original and partitioned native representations remain
  distinguishable.
- Required native identity validation is preserved.
- Required acknowledgment handling is preserved.
- Required heartbeat behavior is preserved.
- Generation authority is preserved.
- Fixed subscription restoration is supported.
- Exchange quota ownership remains enforced.
- Native acquisition can operate without financial
  normalization and financial recovery.
- Compatible registered custom components can consume
  native observations when their implementations are available.
- Optional instrumentation can remain uninstantiated.
- Effective transport and acquisition settings are inspectable.
- Backpressure produces explicit outcomes.
- Acquisition failures propagate through compiled relationships.
- Startup and shutdown release applicable resources.
- Deterministic verification exercises the actual production path.
- Public acquisition capabilities are verified where authorized.
- Performance comparisons use equivalent observation contracts.
- Dynamic Live acquisition behavior remains intact.

The final acceptance criteria must be adapted to the
completed MarketForge implementation.

---

## 71. Deferred Decisions

The following decisions remain intentionally unresolved:

- Exact reusable WebSocket construction interfaces.
- Exact Static acquisition module organization.
- Physical connection ownership representation.
- Native delivery strategy representation.
- Fixed native demultiplexing implementation.
- Native message ownership representation.
- Shared parsed-message representation.
- Native payload partitioning strategy.
- Native lifecycle interface.
- Receipt timestamp representation.
- Native provenance representation.
- Transport specialization strategy.
- Async runtime construction.
- Thread placement and CPU affinity.
- Communication primitive selection.
- Shared exchange quota admission interface.
- Custom native consumer integration mechanism.
- Acquisition instrumentation specialization.
- Benchmark harness implementation.
- Exact native acquisition configuration schema.
- Effective acquisition inspection representation.

These decisions must be established using the completed
MarketForge infrastructure and measured execution
requirements.

Do not introduce speculative abstractions solely to
satisfy this architectural reference.

---

## 72. Final Architectural Principle

Static native acquisition must provide flexible financial
connectivity without unnecessary dynamic management.

```text
Authoritative exchange capabilities
        │
        ▼
Compiled acquisition contract
        │
        ▼
Fixed physical connection topology
        │
        ▼
Reusable WebSocket infrastructure
        │
        ▼
Required protocol handling
        │
        ▼
Minimal necessary native classification
        │
        ▼
Previously established consumer relationships
```

Users should be able to construct acquisition environments
ranging from one native WebSocket connection feeding a
custom processor to sophisticated multi-exchange financial
systems containing numerous registered building blocks.

The construction framework must remain flexible.

The resulting acquisition topology must remain fixed.

Native acquisition must not require the complete Dynamic
Live application.

The general-purpose Dynamic Live StreamRouter must not
be instantiated.

Native routing must exist only to the extent required
by the selected connection and consumer relationships.

Unused financial processing must remain uninstantiated.

Required protocol handling and exchange restrictions
must remain enforced.

Native observation semantics must remain explicit.

Optional diagnostics must remain genuinely optional.

Performance improvements must be demonstrated through
actual measurements.

Resolve acquisition relationships before execution.

Reuse the existing WebSocket implementation.

Deliver observations through the shortest correct execution
path required by the selected workload.

---

## 53. Example Native Acquisition Recipe

The following example illustrates how the acquisition
building block might be configured.

It does not establish the final recipe schema.

```toml
version = 1

[recipe]
id = "btc-native-research"

[[components]]
id = "acquisition"
kind = "marketforge.websocket"

[components.config]
profile = "binance_spot"
symbols = ["BTCUSDT"]
channels = ["trades", "depth"]

[components.config.connection]
policy = "single_instrument"

[components.config.delivery]
strategy = "complete_native_population"

[components.config.transport]
tcp_nodelay = true

[components.config.performance]
instrumentation = "off"

[[components]]
id = "research_pro
