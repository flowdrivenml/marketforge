# 02 — WebSocket Infrastructure

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
60bf66016b6c05c2bff8e699354d1ab724a69708
```

This document describes the existing MarketForge Live WebSocket
infrastructure.

It covers connection establishment, subscription management,
connection sharing, native message routing, heartbeat handling,
reconnection, generation authority and resource ownership.

The findings are based on source inspection.

No new tests or public exchange connections were executed.

---

## 2. Purpose

The WebSocket infrastructure provides continuous native financial
data acquisition from supported exchanges.

Its responsibilities include:

- Establishing physical WebSocket connections.
- Resolving native subscription requests.
- Managing shared connection ownership.
- Sending subscription commands.
- Validating subscription acknowledgments.
- Maintaining connection health.
- Routing incoming native messages.
- Detecting transport failures.
- Reestablishing failed connections.
- Restoring required subscriptions.
- Preserving acquisition generation identity.
- Delivering native financial messages to Source runtimes.

The WebSocket infrastructure does not independently establish
canonical financial correctness.

It does not perform:

- Trade normalization.
- Financial quantity conversion.
- Order-book reconstruction.
- Trade gap reconciliation.
- Currency conversion.
- Derived financial processing.

Those responsibilities belong to the appropriate downstream
MarketForge components.

---

## 3. Source Organization

The implementation resides within:

```text
engine/src/live/infrastructure/websocket/
│
├── manager/
│   ├── bootstrap.rs
│   ├── facade.rs
│   ├── state.rs
│   └── mod.rs
│
├── slots/
│   ├── allocation.rs
│   ├── coordinator.rs
│   ├── event_loop.rs
│   ├── managed.rs
│   ├── runner.rs
│   ├── task.rs
│   └── mod.rs
│
├── transport/
│   ├── connection.rs
│   ├── connector.rs
│   ├── generation_bootstrap.rs
│   ├── reconnect.rs
│   ├── session.rs
│   ├── supervisor.rs
│   ├── supervisor_plan.rs
│   ├── error.rs
│   └── mod.rs
│
├── subscriptions/
│   ├── ack.rs
│   ├── ack_binding.rs
│   ├── command_factory.rs
│   ├── driver.rs
│   ├── event_monitor.rs
│   ├── execution.rs
│   ├── identity.rs
│   ├── pending.rs
│   ├── protocol.rs
│   ├── resolver.rs
│   ├── restoration.rs
│   ├── restoration_dispatch.rs
│   ├── restoration_session.rs
│   ├── send_receipt.rs
│   ├── session.rs
│   └── mod.rs
│
├── heartbeat/
│   ├── coverage.rs
│   ├── plan.rs
│   ├── policy.rs
│   ├── protocol.rs
│   └── mod.rs
│
├── routing/
│   ├── availability.rs
│   ├── frame_dispatcher.rs
│   ├── message_router.rs
│   ├── stream_dispatcher.rs
│   └── mod.rs
│
├── lifecycle/
│   ├── fence.rs
│   ├── frame_relay.rs
│   ├── ingress.rs
│   ├── state.rs
│   └── mod.rs
│
├── streams/
│   ├── request.rs
│   ├── resolver.rs
│   ├── source.rs
│   ├── recovery.rs
│   ├── shared_recovery.rs
│   └── mod.rs
│
└── mod.rs
```

The architecture separates logical stream ownership from physical
connection management, subscription transactions, heartbeat
execution and native message routing.

---

## 4. Architectural Overview

```text
Live Application
        │
        ▼
WebSocketManager
        │
        ├── Connection slot A
        │       │
        │       ▼
        │   ReconnectRunner
        │       │
        │       ▼
        │   Physical connection
        │       │
        │       ├── Subscription driver
        │       ├── Heartbeat execution
        │       └── Native message routing
        │               │
        │               ├── Source A
        │               └── Source B
        │
        └── Connection slot B
                │
                ▼
            Physical connection
                │
                ├── Source C
                └── Source D
```

The central `WebSocketManager` owns logical attachments and
managed connection slots.

Each slot may contain multiple subscriptions.

A slot can survive replacement of its physical connection.

The Source runtime receives native messages without owning
the underlying WebSocket socket directly.

This separation allows financial Sources to reuse exchange
connections and transport infrastructure.

---

## 5. Important Architectural Identities

The implementation contains several distinct identity domains.

| Identity | Meaning |
|---|---|
| Runtime ID | Identifies the WebSocket runtime |
| Slot ID | Identifies a logical connection slot |
| Connection ID | Identifies one physical connection attempt/instance |
| Connection generation | Identifies one generation of physical connection authority |
| Stream ID | Identifies a logical financial stream attachment |
| StreamBinding | Identifies one particular transport attachment |
| Acquisition generation | Identifies an acknowledged acquisition within an attachment |
| Demand revision | Identifies the desired subscription population of a slot |
| Subscription transaction | Identifies a particular subscription operation |

These identities must not be treated as interchangeable.

For example:

```text
Logical connection slot
    Slot 7

Physical connection
    Generation 1

Connection fails.

Same logical slot
    Slot 7

Replacement physical connection
    Generation 2
```

The logical slot can remain required even when its current
physical connection has failed.

A connection generation is not a persistent financial recording
position.

An acquisition generation is not necessarily identical to the
application's Source runtime generation.

---

## 6. Runtime Construction

The application constructs the WebSocket runtime through:

```rust
compile_websocket(...)
```

Relevant implementation:

```text
engine/src/live/application/infrastructure.rs
```

This helper consumes applicable:

- Validated exchange configurations.
- Shared exchange limiter infrastructure.
- Recovery defaults.
- Explicit endpoint overrides.

It produces:

```rust
WebSocketManagerRuntime
```

The runtime contains:

```text
Runtime identity
Resolved exchange profiles
Resolved WebSocket URLs
Shared rate limiter
Reconnect policy
Connection bootstrap limits
Connection session limits
Event capacities
Early-frame capacities
```

Each compiled profile is represented through:

```rust
WebSocketProfileRuntime
```

The profile contains:

- Shared exchange configuration.
- Resolved default and named-route URLs.
- Compiled WebSocket limiters.
- Compiled heartbeat plan.
- Applicable subscription acknowledgment bindings.

The manager is constructed using:

```rust
WebSocketManager::from_runtime(...)
```

This establishes the shared runtime dependencies before individual
Source attachments are created.

The manager does not reload configuration files whenever a new
stream is attached.

---

## 7. WebSocket Manager

The public management interface is implemented primarily in:

```text
manager/facade.rs
manager/state.rs
manager/bootstrap.rs
```

Its principal type is:

```rust
WebSocketManager
```

The manager exposes operations including:

```rust
attach_request(...)
attach_request_with_formats(...)
attach(...)
detach(...)
shutdown(...)
slot_count(...)
stream_count(...)
```

The manager owns:

- Loaded exchange profile references.
- Logical stream attachments.
- Connection slot assignments.
- Managed connection slots.
- Native stream destinations.
- Attachment identities.
- Slot failure supervision.
- Shutdown state.

The manager coordinates transport ownership.

It does not directly reconstruct order books or validate
canonical financial events.

### Attachment acceptance

A successful attachment returns a `StreamBinding`.

That return value establishes successful local attachment
ownership.

It does not establish:

- Successful exchange connection.
- Successful subscription acknowledgment.
- Availability of financial observations.
- Financial Source readiness.

These conditions are established later through their respective
runtime mechanisms.

---

## 8. Stream Requests

The stream-facing request model is:

```rust
StreamRequest
```

Relevant implementation:

```text
streams/request.rs
```

Conceptually, a request contains:

```text
Exchange profile
Native instrument symbol
Requested channel
Optional logical stream identity
Explicit subscription parameters
```

For example:

```rust
let request = StreamRequest::new(
    "binance_spot",
    "BTCUSDT",
    "trades",
)?;
```

The application can also preserve its authoritative persistent
stream identity through:

```rust
request.with_stream_id(...)
```

Explicit native parameters can be added through:

```rust
request.with_parameter(...)
```

Examples of applicable parameters include:

```text
depth
interval
interval_ms
instrument type
native market category
```

The actual supported parameter names depend on the relevant
exchange profile.

Reserved symbol variables cannot be overwritten arbitrarily.

The request model deliberately avoids requiring callers to
manually construct complete exchange-native protocol messages.

---

## 9. Native Subscription Resolution

Subscription resolution occurs through:

```text
streams/resolver.rs
subscriptions/resolver.rs
subscriptions/protocol.rs
```

The main responsibility is translating a declarative stream
request into the native protocol representation required by
the exchange.

```text
StreamRequest
      │
      ▼
Exchange profile
      │
      ▼
Channel configuration
      │
      ▼
Subscription resolution context
      │
      ▼
Native subscription arguments
      │
      ▼
Resolved subscription
```

### 9.1 Native Symbol Resolution

The resolver receives the instrument's actual native symbol.

It provides template variables including:

```text
symbol
symbol_lower
symbol_upper
```

These support exchange-specific symbol capitalization.

It does not independently infer the economic identity of an
instrument or translate arbitrary symbols between exchanges.

The authoritative instrument identity must originate from
the applicable instrument resolution layer.

### 9.2 Subscription Templates

The resolver supports configured string templates and
structured JSON argument templates.

Explicit runtime or instrument parameters override applicable
channel defaults.

Missing required template variables produce explicit
resolution errors.

The implementation does not silently invent missing native
market parameters.

### 9.3 Protocol Families

The existing subscription implementation supports these
principal protocol strategies:

| Strategy | Example usage |
|---|---|
| JSON-RPC | Binance |
| JSON operation | Bybit, OKX, Bitget |
| Gate V4 channel/event | Gate.io |

Examples of native subscription arguments include:

```text
btcusdt@trade
publicTrade.BTCUSDT
```

Other exchanges use structured argument objects or
channel-specific payload arrays.

The subscription protocol compiler converts resolved
arguments into applicable native request messages.

---

## 10. Logical Connection Slots

Connection slot allocation is implemented within:

```text
slots/allocation.rs
```

Its principal internal types include:

```text
ConnectionSlots
SlotId
SlotKey
SlotAssignment
```

A slot compatibility key contains:

```rust
pub(crate) struct SlotKey {
    pub profile: String,
    pub route: Option<String>,
}
```

A compatible connection slot is selected according to:

- Exchange-market profile.
- Applicable configured route.
- Applicable subscription capacity.

For example:

```text
Binance spot connection
├── BTCUSDT trades
├── ETHUSDT trades
└── BTCUSDT depth
```

Multiple compatible streams may share one logical slot.

If the applicable subscription capacity is reached, the
allocator can establish another slot.

```text
Slot A
├── Subscription 1
├── Subscription 2
└── Capacity reached

Slot B
└── Subscription 3
```

Different exchange profiles and incompatible routes use
different slots.

The slot allocator is not an operating-system resource
scheduler.

Its responsibility is logical connection allocation.

---

## 11. Subscription Capacity

The manager obtains applicable per-connection subscription
capacity from the exchange configuration.

It considers:

```text
websocket.max_subscriptions_per_connection
```

or the corresponding nested WebSocket limits declaration.

When a capacity is supplied, it participates in compatible
slot allocation.

When no capacity is supplied, the allocator receives an
optional unrestricted subscription count.

This does not mean that all other resources are unlimited.

Other exchange, application, routing and subscription limits
may still constrain the workload.

However, the absence of a configured subscription capacity
must not be interpreted as an independently verified safe
production subscription count.

### Future verification

Representative large subscription populations should establish
that:

- Slot allocation remains bounded appropriately.
- Initial restoration does not exceed pending transaction limits.
- Exchange limits are enforced.
- Connection sharing remains operationally efficient.

---

## 12. Attachment Execution

The manager implements two attachment paths.

### 12.1 Creating a New Slot

```text
Source attachment requested
            │
            ▼
Reserve local stream identity
            │
            ▼
Allocate connection slot
            │
            ▼
Register native stream destination
            │
            ▼
Construct managed slot
            │
            ▼
Start connection runner
```

If slot construction fails, the local attachment is rolled
back.

An unsuccessful startup must not leave an attachment to a
nonexistent physical owner.

### 12.2 Extending an Existing Slot

When a compatible slot already exists:

```text
Reserve new attachment
          │
          ▼
Install native routing selector
          │
          ▼
Update desired subscription revision
```

The routing selector is installed before the connection runner
can observe the increased desired subscription population.

This prevents newly acquired messages from arriving without
their expected native routing contract.

However, the current physical subscription reconciliation
behavior contains an important limitation.

It is described in the next section.

---

## 13. Current Dynamic Subscription Behavior

This is one of the most important findings of the inspection.

The manager supports dynamic logical attachment and detachment.

However, the current `ConnectionSlotRunner` does not fully
reconcile changes to the desired subscription population in
place on an existing physical connection.

Relevant implementation:

```text
slots/runner.rs
```

The runner periodically checks the desired subscription revision.

The current polling interval is:

```text
100 milliseconds
```

When the desired revision changes, the runner terminates the
current physical session with a restoration-required error.

The reconnect infrastructure then creates a replacement
connection and restores the new desired subscription set.

### Adding a subscription

Current behavior:

```text
Existing physical connection
├── BTC trades
└── ETH trades

Add SOL trades
       │
       ▼
Desired revision changes
       │
       ▼
Existing physical session terminates
       │
       ▼
Replacement connection
├── BTC trades
├── ETH trades
└── SOL trades
```

The existing logical subscriptions remain required.

Their physical acquisition is interrupted and reestablished.

This is not equivalent to sending an additional subscribe
command while all existing subscriptions continue uninterrupted.

### Removing a subscription

The current manager detachment implementation explicitly
stops the old managed slot.

It removes the requested attachment.

If other subscriptions remain, it:

1. Notifies the surviving streams of the connection boundary.
2. Rebuilds the slot's routing state.
3. Starts a replacement connection containing the surviving
   subscriptions.

For example:

```text
Before detachment:

Slot A
├── BTC trades
├── ETH trades
└── SOL trades

Detach SOL trades

Current implementation:

Stop physical slot
        ↓
Remove SOL attachment
        ↓
Notify BTC and ETH of disconnection
        ↓
Start replacement slot
        ↓
Restore BTC and ETH subscriptions
```

### Architectural consequence

Connection sharing is implemented.

Dynamic logical subscription ownership is implemented.

Non-disruptive in-place subscription reconciliation is not
fully implemented.

This distinction matters when MarketForge contains many
OnDemand financial streams.

Frequent attachment and detachment activity may repeatedly
interrupt otherwise healthy shared acquisitions.

For depth Sources, such interruptions may require another
authoritative book initialization.

For trade Sources, they may introduce a coverage discontinuity
requiring recovery or explicit unverified coverage.

### Existing evidence

The repository contains an integration test named:

```text
demand_change_reconnects_healthy_connection
```

This confirms that connection recycling on demand change is
an explicitly tested current behavior.

It is not merely an accidental behavior inferred from
the code.

---

## 14. Physical Connection Establishment

Physical connections are established through:

```rust
WebSocketConnector
```

Relevant implementation:

```text
transport/connector.rs
```

The connector uses:

```rust
tokio_tungstenite::connect_async(...)
```

Its responsibilities include:

- Endpoint parsing.
- Endpoint identity validation.
- Connection-specific limiter construction.
- Shared connection-attempt admission.
- Physical WebSocket handshake.
- Connection timeout handling.

### Endpoint restrictions

The current connector accepts:

```text
wss://
```

It also accepts:

```text
ws://
```

for explicitly recognized local test hosts.

It rejects unsupported or insecure nonlocal endpoint forms.

It also rejects endpoint URLs containing embedded credentials
or fragments.

### Shared admission and handshake

One connection timeout covers the applicable shared limiter
admission and the WebSocket handshake.

Conceptually:

```text
Connection requested
        │
        ▼
Acquire shared connection-attempt budget
        │
        ▼
Execute WebSocket handshake
        │
        ▼
Physical connection established
```

The production application currently constructs a connection
timeout of ten seconds.

The connection attempt must not independently bypass the
shared exchange limiter.

---

## 15. Physical Connection Ownership

An established socket is represented through:

```rust
WebSocketConnection
```

Relevant implementation:

```text
transport/connection.rs
```

The connection retains its physical connection identity
and associated connection-specific limiter.

The module also contains bounded low-level operations for:

- Sending text.
- Sending subscription requests.
- Receiving messages.
- Closing the connection.

During normal managed execution, the physical socket is
owned by the WebSocket supervisor.

The financial Source runtime does not independently invoke
concurrent reads and writes against the same underlying socket.

This creates one clear physical socket ownership boundary.

---

## 16. Connection Lifecycle and Generation Fencing

Relevant implementation:

```text
lifecycle/state.rs
lifecycle/fence.rs
lifecycle/frame_relay.rs
lifecycle/ingress.rs
```

The central authority is:

```rust
ConnectionFence
```

A physical generation is identified through:

```rust
ConnectionStamp
```

The stamp includes applicable:

```text
Runtime identity
Logical slot identity
Connection generation
```

A native message can be associated with its originating
connection through:

```rust
FencedMessage<T>
```

### Why fencing matters

Consider:

```text
Connection generation 1 receives financial messages.

The connection fails.

Connection generation 2 becomes active.

A delayed generation-1 message reaches downstream processing.
```

The delayed message must not be interpreted as belonging to
generation 2.

The current infrastructure associates frames with their original
physical connection stamp.

The generation-local relay must not restamp an old frame using
whichever connection happens to be current when it is processed.

### Authority revocation

When a connection fails, the reconnect infrastructure revokes
the corresponding generation before communicating the failure.

Obsolete connection authority must not:

- Establish replacement connection readiness.
- Confirm replacement subscriptions.
- Deliver new native financial data.
- Complete operations belonging to the new generation.

This mechanism is fundamental to safe reconnect behavior.

---

## 17. Physical Connection Session

The physical session is coordinated through:

```rust
ConnectionSession
```

Relevant implementation:

```text
transport/session.rs
```

A session combines:

```text
Physical socket
Compiled heartbeat plan
Compiled acknowledgment protocol
Subscription session
Shared subscription recovery authority
Restoration commands
Desired subscription revision
```

It constructs bounded internal communication channels.

Conceptually:

```text
WebSocketSupervisor
        │
        ▼
Bounded inbound channel
        │
        ▼
SubscriptionDriver
        │
        ├── Subscription acknowledgment events
        └── Native market-data messages
```

The subscription event monitor validates applicable
subscription lifecycle transitions.

The session coordinates the lifetime of its supervisor,
subscription driver and restoration dispatch work.

An unexpected failure of these components terminates the
affected physical session.

The reconnect runner remains the authority for establishing
a replacement physical generation.

---

## 18. Subscription Transactions

Subscription acknowledgment is not treated as an arbitrary
incoming message.

The implementation maintains an explicit subscription
transaction lifecycle.

Relevant implementation:

```text
subscriptions/session.rs
subscriptions/pending.rs
subscriptions/driver.rs
subscriptions/execution.rs
subscriptions/send_receipt.rs
subscriptions/event_monitor.rs
```

Conceptually:

```text
Reserve subscription transaction
             │
             ▼
Admit outbound command
             │
             ▼
Wait for rate-limit permission
             │
             ▼
Transmit native subscription
             │
             ▼
Receive actual send receipt
             │
             ▼
Await matching acknowledgment
             │
             ▼
Confirm subscription
```

### 18.1 Separate Deadlines

The existing implementation distinguishes:

- Command queue admission.
- Actual wire transmission.
- Send receipt.
- Exchange acknowledgment.

The acknowledgment deadline starts after confirmed
transmission rather than simply when the command was
placed into an internal queue.

This matters because shared rate limits or outbound
backpressure may delay actual transmission.

### 18.2 Acknowledgment Correlation

The acknowledgment compiler interprets the applicable
exchange-specific response structure.

Depending on the native protocol, correlation may depend on:

- Native request ID.
- Operation type.
- Channel.
- Instrument identity.
- Structured subscription argument.
- Success or error fields.

The goal is to establish that an acknowledgment refers to
the actual requested subscription.

A generic success response must not automatically confirm
an unrelated pending subscription.

### 18.3 Failure Handling

Applicable failures include:

- Command queue timeout.
- Send timeout.
- Missing send receipt.
- Acknowledgment timeout.
- Exchange rejection.
- Invalid acknowledgment.
- Obsolete generation.
- Invalid transaction identity.

Uncertain subscription state is handled conservatively.

The physical session may terminate rather than continuing
with an incorrectly assumed subscription population.

---

## 19. Early Financial Frames

An exchange may begin sending market observations before
the corresponding subscription acknowledgment has been
fully processed.

The implementation explicitly handles this situation.

Relevant implementation:

```text
slots/coordinator.rs
subscriptions/driver.rs
```

Conceptually:

```text
Subscription requested
          │
          ├── Native market frame A arrives
          ├── Native market frame B arrives
          │
          ▼
Subscription acknowledgment confirmed
          │
          ▼
Connected acquisition notification
          │
          ├── Buffered frame A
          └── Buffered frame B
```

The early frames are retained within bounded buffers.

Once the applicable subscription has been confirmed, buffered
frames are delivered in their original arrival order.

The coordinator does not establish ordinary stream availability
merely because the physical socket is connected.

### Early-frame exhaustion

The early-frame population is bounded.

Exceeding the applicable early-frame limit produces an
explicit error.

The implementation does not silently discard buffered
market observations and continue claiming valid delivery.

### Generation replacement

Buffered frames belonging to an obsolete physical generation
are removed during connection loss handling.

They must not be delivered as new-generation financial
observations.

---

## 20. Heartbeat Infrastructure

Heartbeat behavior is implemented within:

```text
heartbeat/
transport/supervisor_plan.rs
```

The main configuration compiler is:

```rust
HeartbeatPlanCompiler
```

It compiles the applicable exchange configuration into:

```rust
CompiledHeartbeatPlan
```

The currently implemented execution families include:

```text
Server-initiated WebSocket control heartbeat

Client-initiated WebSocket control heartbeat

Application-level heartbeat
```

### 20.1 Server-Initiated Control Heartbeat

The exchange sends WebSocket Ping frames.

The client promptly returns the applicable Pong response.

For example:

```text
Exchange ─── Ping ───► MarketForge

Exchange ◄── Pong ─── MarketForge
```

The compiled server-control configuration requires applicable
Ping response and payload-echo behavior.

The managed supervisor uses Tungstenite's automatic Pong
handling and explicitly flushes the response.

### 20.2 Client-Initiated Control Heartbeat

MarketForge sends a WebSocket Ping frame and waits for the
corresponding Pong.

The response must match the outstanding Ping payload.

An unrelated Pong does not automatically confirm the current
heartbeat.

The applicable response deadline is enforced.

### 20.3 Application-Level Heartbeat

Some exchanges use application messages rather than only
WebSocket control frames.

Examples include:

```text
ping
pong
```

or structured JSON heartbeat messages.

The application heartbeat protocol compiles the corresponding
request and response matching behavior.

Supported scheduling includes:

- Periodic heartbeat.
- Receive-inactivity-triggered heartbeat.

Unrelated incoming market traffic does not independently
satisfy an outstanding heartbeat response requirement.

### 20.4 Configured Exchange Families

The configured profiles use different heartbeat families.

| Exchange | Principal configured heartbeat family |
|---|---|
| Binance | WebSocket control frames |
| Bybit | JSON application heartbeat |
| OKX | Text ping/pong |
| Bitget | Text ping/pong |
| Gate.io | WebSocket control frames |

The exact policy varies with the applicable profile.

### 20.5 Unsupported Heartbeat Compositions

The current compiler explicitly rejects an enabled separate
application heartbeat where a combined heartbeat plan would
be required.

It also rejects primary JSON channel heartbeat execution
through the currently unsupported compiler path.

The Gate.io optional application heartbeat declaration is
disabled in the inspected profile.

These are explicit implementation restrictions.

A strategy's existence in the configuration enumeration
does not prove that its runtime execution is supported.

---

## 21. Heartbeat Priority and Rate Limits

The production heartbeat supervisor is implemented within:

```text
transport/supervisor_plan.rs
```

It distinguishes ordinary outbound work from heartbeat work.

Heartbeat work uses high-priority limiter admission.

Ordinary outbound messages use normal-priority admission.

Conceptually:

```text
Ordinary subscription command awaiting quota
                     │
                     ▼
Heartbeat becomes due
                     │
                     ▼
Heartbeat receives priority
                     │
                     ▼
Ordinary command resumes
```

The implementation retains at most one displaced ordinary
outbound job in this particular scheduling mechanism.

It does not interrupt a socket write that has already started.

Current supervisor construction contains fixed operational
bounds including:

```text
Limiter admission timeout: 2 seconds

Wire send timeout: 500 milliseconds
```

These are MarketForge operational bounds, not universal
exchange protocol requirements.

They should be evaluated under representative production
conditions.

---

## 22. Native Message Routing

Incoming native messages must be delivered to the correct
financial Source.

Relevant implementation:

```text
routing/message_router.rs
routing/frame_dispatcher.rs
streams/resolver.rs
```

The principal native routing implementation is:

```rust
NativeMessageRouter
```

Routing selectors are constructed from the applicable
exchange configuration and subscription arguments.

The current supported routing modes include:

```text
raw
combined
topic
arg
channel
```

### Raw routing

Can identify a native message using fields such as its
instrument symbol and event type.

### Combined routing

Uses the exchange's combined-stream identifier.

Example:

```json
{
  "stream": "btcusdt@trade",
  "data": {}
}
```

### Topic routing

Uses a native topic identity.

Example:

```json
{
  "topic": "publicTrade.BTCUSDT",
  "data": []
}
```

### Argument routing

Uses fields within the native subscription argument envelope.

Example:

```json
{
  "arg": {
    "channel": "books",
    "instId": "BTC-USDT-SWAP"
  },
  "data": []
}
```

### Channel routing

Uses the exchange channel and event identity.

For applicable exchanges, this must additionally identify
the financial instrument within the payload.

The router uses configured native financial message identity,
not the timestamp or price of an observation.

---

## 23. Instrument-Aware Routing

Gate.io provides an important example of why envelope-only
routing is sometimes insufficient.

A native message may contain financial records for
multiple instruments.

Conceptually:

```json
{
  "channel": "futures.trades",
  "event": "update",
  "result": [
    {
      "contract": "BTC_USDT"
    },
    {
      "contract": "ETH_USDT"
    }
  ]
}
```

Routing the entire message to a single instrument Source
would be financially incorrect.

The existing implementation supports instrument-aware
payload routing.

It uses the corresponding financial format configuration
to establish:

- Payload location.
- Record representation.
- Instrument identity field.
- Applicable stream identity.

### Message partitioning

The router can partition a native payload into instrument-specific
message fragments.

```text
Original native message
├── BTC record
├── ETH record
└── BTC record

Routed result
├── BTC Source
│   ├── BTC record
│   └── BTC record
└── ETH Source
    └── ETH record
```

The implementation validates the applicable records before
dispatching the resulting native fragments.

It preserves record order within each instrument's fragment.

If the message belongs to only one destination, the original
message can be retained without reconstructing multiple
envelopes.

### Current routing bounds

The native router contains explicit limits:

| Resource | Current limit |
|---|---:|
| Native input message bytes | 16 MiB |
| Records in applicable array routing | 1024 |
| Destinations in one partitioned message | 64 |
| Serialized envelope size during splitting | 64 KiB |

These limits constrain the native routing and partitioning
implementation.

They are not a complete process-wide memory budget.

---

## 24. Routing Failure Semantics

The native router follows a conservative classification
contract.

Applicable failures include:

- Invalid JSON.
- Unsupported frame type.
- Unknown message identity.
- Ambiguous message identity.
- Duplicate routing selectors.
- Missing instrument identity.
- Invalid payload structure.
- Routing resource exhaustion.

The router does not arbitrarily select a financial Source
when multiple destinations match ambiguously.

A routing conflict can cause retirement of the affected
connection slot.

This is financially safer than delivering potentially
misidentified market observations.

However, the operational impact of a routing failure can
extend beyond the individual Source that caused it.

Sources sharing the affected physical connection may also
lose their current acquisition.

---

## 25. Native Stream Delivery

The Source-facing delivery interface is implemented within:

```text
routing/stream_dispatcher.rs
routing/availability.rs
```

The principal input representation is:

```rust
pub enum StreamInput {
    Connected(StreamAcquisition),

    Disconnected(StreamAcquisition),

    Data {
        acquisition: StreamAcquisition,
        message: Message,
    },
}
```

The corresponding acquisition identity contains:

```rust
pub struct StreamAcquisition {
    pub connection: ConnectionStamp,
    pub generation: u64,
}
```

The acquisition generation is monotonically increasing
within the logical attachment.

This interface provides the Source runtime with:

- A confirmed acquisition boundary.
- A disconnection boundary.
- Native financial messages associated with their acquisition.

It does not expose the physical WebSocket directly.

### Financial readiness separation

The `Connected` input means that the logical acquisition
has received the applicable subscription confirmation.

It does not independently establish a valid order book
or complete trade continuity.

The Source integrity implementation determines those
financial conditions.

---

## 26. Reconnection

Reconnection is coordinated through:

```rust
ReconnectRunner
```

Relevant implementation:

```text
transport/reconnect.rs
slots/runner.rs
```

The reconnection policy contains:

```rust
pub struct ReconnectPolicy {
    pub initial_delay: Duration,
    pub maximum_delay: Duration,
    pub stable_connection_duration: Duration,
    pub connection_timeout: Duration,
    pub maximum_consecutive_failures: Option<u32>,
}
```

The principal execution flow is:

```text
Connection required
        │
        ▼
Create connection generation
        │
        ▼
Attempt physical connection
        │
        ▼
Execute physical session
        │
        ├── Healthy execution
        │
        └── Session failure
                │
                ▼
        Revoke generation
                │
                ▼
        Report disconnection
                │
                ▼
        Apply reconnect backoff
                │
                ▼
        Establish replacement generation
```

The reconnect infrastructure handles applicable:

- Physical connection failure.
- Peer closure.
- Heartbeat failure.
- Subscription failure.
- Session execution failure.
- Generation-local relay failure.
- Desired subscription revision changes.

Terminal configuration failures are distinguished from
ordinary reconnectable transport failures.

---

## 27. Reconnect Backoff

The current reconnect policy uses exponential delay growth
bounded by the configured maximum.

With an illustrative configuration of:

```text
Initial delay: 500 milliseconds

Maximum delay: 60 seconds
```

The resulting progression is conceptually:

```text
500 ms
1 second
2 seconds
4 seconds
8 seconds
16 seconds
32 seconds
60 seconds
60 seconds
...
```

The application obtains its initial and maximum delays from:

```toml
[defaults.recovery]
initial_backoff_ms = 500
max_backoff_seconds = 60
```

It currently supplies:

```text
Stable connection duration: 60 seconds

Connection timeout: 10 seconds

Maximum consecutive failures: None
```

The absence of a maximum failure count allows continuing
reconnect attempts until the applicable runtime lifecycle
terminates them.

### Stable connection behavior

A successful handshake alone does not immediately reset the
consecutive-failure counter.

The connection must survive for the applicable stable
connection duration.

This helps prevent rapidly failing sessions from repeatedly
returning to the shortest backoff.

### Current jitter limitation

The existing `ReconnectPolicy` does not contain a jitter
setting.

Its delay calculation is deterministic.

Although the general recovery configuration and separate
shared backoff utility support jitter, the production
WebSocket reconnect policy does not currently consume that
configuration.

This confirms the wiring gap identified in the configuration
review.

---

## 28. Subscription Restoration

A replacement physical connection must restore the current
required subscription population.

Relevant implementation:

```text
transport/generation_bootstrap.rs
subscriptions/restoration.rs
subscriptions/restoration_session.rs
subscriptions/restoration_dispatch.rs
```

The principal preparation authority is:

```rust
ConnectionGenerationBootstrap
```

Restoration follows:

```text
Replacement physical connection established
                  │
                  ▼
Read current desired subscription snapshot
                  │
                  ▼
Validate current demand revision
                  │
                  ▼
Prepare subscription commands
                  │
                  ▼
Establish current generation tokens
                  │
                  ▼
Transmit subscriptions
                  │
                  ▼
Confirm applicable acknowledgments
                  │
                  ▼
Restore native stream availability
```

The desired subscription population is read after the
physical handshake.

The implementation does not blindly replay the obsolete
command queue of the previous physical session.

If the required subscription population changes during
restoration, the applicable revision checks prevent
silently accepting obsolete restoration work.

### Restoration versus financial recovery

Subscription restoration establishes native acquisition
availability.

It does not prove that financial observations missed during
the disconnection have been recovered.

For example:

```text
WebSocket subscription restored
          ≠
All missed trades recovered
```

Similarly:

```text
Depth subscription restored
          ≠
Authoritative order book synchronized
```

Financial recovery belongs to the downstream Source integrity
and recovery infrastructure.

---

## 29. Transport-Level Stream Recovery

The WebSocket infrastructure contains:

```text
streams/recovery.rs
streams/shared_recovery.rs
```

The principal types include:

```rust
StreamRecoveryCoordinator
StreamRecoveryToken
SharedStreamRecovery
```

This recovery authority associates subscription lifecycle
transitions with the appropriate connection and logical
stream generations.

It tracks applicable:

- Stream identity.
- Connection generation.
- Stream generation.
- Subscription generation.
- Subscription confirmation.
- Recovery confirmation.
- Current authority.

The shared recovery handle allows multiple applicable
transport components to operate against one underlying
recovery authority.

It does not create independent copies of the subscription
lifecycle state.

### Distinguish recovery subsystems

The WebSocket transport recovery infrastructure is different
from:

```text
engine/src/live/recovery/
```

The broader Live recovery subsystem coordinates applicable
financial recovery work, including REST-based operations.

Transport restoration and financial recovery must remain
distinct architectural responsibilities.

---

## 30. Backpressure

The existing infrastructure handles backpressure explicitly.

For example:

```text
Exchange produces native observations
                 │
                 ▼
Bounded native input queue
                 │
                 ▼
Source cannot consume quickly enough
                 │
                 ▼
Queue capacity exhausted
```

The current implementation does not silently discard market
data and continue treating the connection as uninterrupted.

Backpressure can produce:

- Inbound transport failure.
- Subscription driver failure.
- Native destination delivery failure.
- Early-frame overflow.
- Physical session termination.
- Managed slot retirement.

The exact consequence depends on the failing boundary.

### Physical session failure

Some failures terminate the current physical connection and
return control to the reconnect runner.

### Managed slot failure

Other failures require retirement of the entire affected
logical slot and its attachments.

These outcomes are intentionally distinguishable.

### Financial consequence

Even when reconnection succeeds, the financial Source must
establish whether the interruption introduced missing
observations.

Transport recovery does not erase the financial consequences
of backpressure.

---

## 31. Shared Connection Failure Isolation

Connection sharing introduces a natural failure boundary.

```text
Slot A
├── BTC trades
├── ETH trades
└── SOL depth

Slot B
├── XRP trades
└── ADA depth
```

A routing conflict or unavailable native destination in Slot A
may require retirement of Slot A.

The independently owned Slot B should remain operational.

This is a slot-level isolation model.

It is not a guarantee that every failure remains isolated
to one individual Source within a shared slot.

### Existing attachment extension failure behavior

The current manager treats native route installation and
desired-demand updates as separate operations.

If extending an existing slot fails after a potentially
partial transition, the manager cannot assume that the
slot remains unchanged.

It conservatively retires the entire affected slot.

This prevents continuing with an uncertain native subscription
or routing population.

---

## 32. Manager Synchronization

The WebSocket manager maintains its internal ownership through:

```rust
Arc<tokio::sync::Mutex<ManagerInner>>
```

The manager's attachment and detachment operations synchronize
access to the shared ownership state.

This protects applicable:

- Slot assignment.
- Stream attachment identity.
- Managed slot ownership.
- Connection replacement.
- Local routing state.
- Shutdown state.

### Potential contention consideration

The inspected manager retains its asynchronous mutex during
some existing-slot extension and shutdown/replacement
operations.

Those operations may await internal asynchronous work.

For example:

```text
Manager lock acquired
        │
        ▼
Stop existing slot
        │
        ▼
Await slot shutdown
        │
        ▼
Update logical ownership
        │
        ▼
Start replacement slot
```

This simplifies consistency and ownership coordination.

However, it may also serialize otherwise independent manager
operations behind a slow connection transition.

No production contention defect was established during
this inspection.

Representative concurrent attachment, detachment and shutdown
workloads should determine whether this becomes an operational
bottleneck.

Do not replace the synchronization architecture speculatively.

---

## 33. Current Resource Limits

The production application constructs multiple WebSocket
resource bounds.

Representative current values:

| Resource | Current value |
|---|---:|
| Maximum pending subscription transactions | 128 |
| Subscription acknowledgment timeout | 10 seconds |
| Connection inbound queue | 256 messages |
| Connection outbound queue | 128 messages |
| Connection command queue | 128 messages |
| Connection session event queue | 128 messages |
| Driver early-frame limit | 256 |
| Slot early-frame limit | 256 |
| Manager event capacity | 1024 |
| Driver queue timeout | 5 seconds |
| Driver receipt timeout | 5 seconds |
| Dispatch timeout | 5 seconds |
| Session shutdown timeout | 5 seconds |
| Reconnect connection timeout | 10 seconds |
| Stable connection duration | 60 seconds |
| Desired-demand polling interval | 100 milliseconds |

These values represent different resource scopes.

They must not be added together and interpreted as one
universal WebSocket memory budget.

Many are count-based limits rather than aggregate byte-based
reservations.

### Current memory-accounting limitation

The inspected connector uses the ordinary `connect_async`
entrypoint.

The inspected native routing path applies its own message
and payload limits.

However, this does not establish an explicit aggregate
WebSocket memory budget across all connection queues,
early-frame buffers and physical sessions.

Such a guarantee would require accounting for the actual
retained payload sizes and associated allocations.

This should be considered during future resource-management
development.

Do not claim that a bounded message count is equivalent to
a bounded total process memory reservation.

---

## 34. Shared Rate-Limiter Integration

The WebSocket infrastructure reuses the existing exchange
limiter architecture.

Applicable responsibilities are divided between:

```text
Shared exchange rate-limit manager

Connection-specific outbound rate limiter
```

The shared limiter controls applicable exchange-wide
connection-attempt budgets.

The connection-specific limiter controls applicable outbound
operations for one physical connection.

These may include:

- Subscription operations.
- Client messages.
- Heartbeat-related outbound work.
- Other configured request classes.

The manager runtime retains the shared limiter infrastructure
and distributes the appropriate compiled profile policies
to connection slots.

It does not independently create unrelated exchange-wide
quotas for each financial Source.

The complete shared limiter architecture will be examined in:

```text
03-rest-and-rate-limiting.md
```

---

## 35. Source Integration

The WebSocket manager is consumed by the existing Source
runtime.

Relevant implementation includes:

```text
engine/src/live/stream/source/builder.rs
```

The Source builder resolves its required:

- Exchange profile.
- Native symbol.
- Data channel.
- Financial format.
- Applicable subscription defaults.
- Source integrity plan.

It then attaches to the shared manager using the applicable
native message destination.

Conceptually:

```text
Persistent Source definition
             │
             ▼
SourceRuntimeBuilder
             │
             ▼
PreparedSourceStream
             │
             ▼
Shared WebSocketManager
             │
             ▼
Native StreamInput messages
             │
             ▼
Source normalization
             │
             ▼
Financial integrity
             │
             ▼
Canonical publication
```

The Source runtime does not construct an independent
WebSocket manager for every stream.

All compatible Sources participate in the shared acquisition
infrastructure.

---

## 36. Shutdown and Cleanup

The WebSocket manager exposes explicit shutdown.

Its shutdown contract includes:

- Preventing new attachments.
- Stopping managed connection slots.
- Retiring logical stream attachments.
- Closing native input destinations.
- Releasing owned runtime tasks.
- Attempting cleanup across independent slots.

The manager's shutdown is intended to be idempotent.

Once shut down, the existing manager is not intended to
be restarted as the same owner.

Connection generation revocation must occur as part of
physical authority termination.

The current application integrates this manager shutdown
with the broader Live lifecycle.

Shutdown completion must remain distinguishable from merely
requesting that a connection stop.

---

## 37. Confirmed Issue: Gate.io Native Settlement Routes

The Gate.io linear exchange configuration declares multiple
native settlement routes.

```toml
[market_mapping.native_types.usdt]
settlement = "usdt"
websocket_route = "usdt"

[market_mapping.native_types.usd1]
settlement = "usd1"
websocket_route = "usd1"
```

The corresponding URLs are configured independently.

However, the inspected trade and depth channel declarations
both contain:

```toml
route = "usdt"
```

The current manager's slot allocation obtains its route from:

```rust
channel.route.clone()
```

The subscription resolver likewise returns the configured
channel route.

It does not resolve the route dynamically from the actual
instrument's native settlement mapping in this path.

### Consequence

The configuration declares support for multiple native
settlement routes.

The inspected managed attachment path selects the static
channel route.

This prevents the declared mapping alone from establishing
correct instrument-specific route selection.

### Required investigation and correction

Establish authoritative native route resolution using the
actual instrument specifications.

Ensure that:

- The resolved route selects the correct physical endpoint.
- The route participates in slot compatibility.
- Restoration preserves the selected route.
- Different settlement markets are not incorrectly combined.
- Ambiguous route resolution is rejected.

Verify representative supported settlement variants.

Do not assume that every declared native settlement market
has been exercised successfully.

---

## 38. Confirmed Issue: Required WebSocket Headers

This is another important configuration-to-runtime integration
gap.

The Gate.io futures exchange profiles declare:

```toml
[websocket.headers]
X-Gate-Size-Decimal = "1"
```

The corresponding financial format profiles also declare
the required header and decimal-size support.

For example:

```toml
[protocol]
required_header = "X-Gate-Size-Decimal"
required_header_value = "1"
require_decimal_size_support = true
```

The purpose is to preserve the required native fractional
quantity representation.

### Current production connector

The inspected connector receives:

```text
URL
Connection identity
Compiled limiters
Shared limiter
Timeout
```

Its physical handshake uses:

```rust
connect_async(url).await
```

The inspected production runtime construction does not
propagate the configured WebSocket headers into this
handshake call.

The profile configuration and financial format declarations
therefore do not establish that the actual required header
is sent to the exchange.

### Financial significance

This is not merely an optional connection customization.

The required header may affect the exchange-native financial
quantity representation.

If the exchange does not supply the expected fractional
quantity representation, the resulting financial observations
may differ from those expected by the configured decoder.

### Recommended remaining work

Connect the validated required WebSocket headers to the
actual physical handshake.

Preserve the header configuration through:

```text
Exchange configuration
        ↓
Compiled profile
        ↓
Connection slot
        ↓
Physical connector
        ↓
Actual WebSocket request
```

Add a controlled handshake test that independently verifies
the header received by the test WebSocket server.

Then verify actual applicable Gate.io financial payloads.

Do not treat successful configuration validation as evidence
that the header was transmitted.

No actual financial quantity corruption was demonstrated
during this source inspection.

---

## 39. Native Instrument Parameter Coverage

Some native exchanges require additional market-specific
subscription parameters.

Bitget linear, for example, distinguishes:

```text
USDT-FUTURES

USDC-FUTURES
```

The existing `StreamRequest` and subscription resolver
support explicit parameters.

The Source builder also exposes:

```rust
with_subscription_parameter(...)
```

However, the existence of these interfaces does not
independently establish that ordinary persistent Source
startup automatically supplies every required native
instrument parameter.

The production Source preparation path must be verified
against the actual instrument definitions.

The important requirement is:

```text
Canonical instrument identity
           ↓
Authoritative native market classification
           ↓
Resolved native subscription parameters
           ↓
Correct physical route
```

Do not introduce a second independent instrument catalogue
inside the WebSocket manager.

---

## 40. Existing Verification Infrastructure

The repository already contains substantial WebSocket tests.

### Deterministic integration tests

```text
engine/tests/live/integration/websocket/
├── connection.rs
├── connection_generation_bootstrap.rs
├── connection_slot_e2e.rs
├── fenced_ingress.rs
├── heartbeat/
├── manager_api.rs
├── reconnect.rs
├── reconnect_fence.rs
├── reconnect_server.rs
├── subscriptions/
└── supervisor_stress.rs
```

These tests cover applicable:

- Physical connections.
- Connection generation bootstrap.
- Generation-fenced ingress.
- Subscription command construction.
- Subscription acknowledgments.
- Actual transmission receipts.
- Pending subscription behavior.
- Heartbeat execution.
- Subscription restoration.
- Connection replacement.
- Supervisor behavior.

### Exchange-specific contracts

```text
engine/tests/live/exchanges/contracts/heartbeat/

engine/tests/live/exchanges/contracts/subscriptions.rs
```

These establish applicable exchange configuration and
protocol compilation behavior.

### Existing connection-slot scenarios

Important tests include:

```text
connection_slot_reconnects_and_restores_current_demand

demand_change_reconnects_healthy_connection
```

The second test is particularly important when assessing
non-disruptive subscription management.

The currently tested behavior intentionally recycles a
healthy physical connection when demand changes.

---

## 41. Public Network Verification

Public exchange tests reside within:

```text
engine/tests/live/network/websocket/
├── bulk.rs
├── manager.rs
└── slot.rs
```

These tests require explicit opt-in execution.

The existing bulk verification test:

```text
all_exchange_profiles_live
```

enumerates representative trade and depth checks across
the fifteen configured exchange profiles.

It supports profile selection through:

```text
MF_LIVE_FILTER
```

Additional manager network tests include:

```text
websocket_manager_shared_slot_lifecycle_live

websocket_manager_backpressure_must_close_stream

websocket_manager_backpressure_isolated_between_slots

websocket_manager_routing_conflict_retires_entire_slot
```

These provide an existing foundation for production-path
network verification.

They should be reused rather than replaced.

### Current reporting defect

The inspected bulk test prints:

```text
PASSED: {passed}/30
```

The denominator remains fixed even when a profile filter
selects fewer checks.

The test also requires investigation of empty-selection
behavior so that selecting no profiles cannot appear to
establish successful network verification.

Selected, executed, passed, failed and blocked cases must
remain distinguishable.

### Verification limitation

A successful WebSocket subscription test does not independently
establish:

- Correct financial quantity interpretation.
- Correct Source recovery.
- Complete exchange coverage.
- Long-running financial stability.

Those require additional financial and operational
verification.

---

## 42. Current Implementation Status

The following assessments describe implementation existence,
not newly executed verification.

| Capability | Current status |
|---|---|
| Physical WebSocket connection | Implemented |
| Secure endpoint validation | Implemented |
| Shared connection-attempt limiter | Implemented |
| Connection-specific outbound limiter | Implemented |
| Native subscription resolution | Implemented |
| Multiple subscription protocol families | Implemented |
| Logical stream attachments | Implemented |
| Connection slot allocation | Implemented |
| Compatible connection sharing | Implemented |
| Subscription acknowledgment | Implemented |
| Actual wire send receipts | Implemented |
| Early-frame buffering | Implemented |
| Native message routing | Implemented |
| Instrument-aware payload partitioning | Implemented |
| Connection generation fencing | Implemented |
| Acquisition generation tracking | Implemented |
| Control-frame heartbeats | Implemented |
| Application-level heartbeats | Implemented |
| Combined heartbeat plans | Restricted |
| Reconnection | Implemented |
| Subscription restoration | Implemented |
| Logical subscription changes | Implemented |
| Non-disruptive physical subscription changes | Incomplete |
| Slot-level failure isolation | Implemented |
| Native delivery backpressure handling | Implemented |
| Dynamic native settlement-route resolution | Incomplete |
| Required handshake header propagation | Missing in inspected connector path |
| Configurable reconnect jitter | Incomplete |
| Aggregate WebSocket memory budgeting | Not established |
| Actual public exchange verification | Requires execution |
| Long-running production verification | Requires execution |

---

## 43. Recommended Remaining Work

The existing WebSocket architecture should be preserved.

The principal remaining implementation work is targeted.

### Priority 1 — Required handshake headers

Propagate required validated headers into the actual
production WebSocket handshake.

Establish exact transport compatibility for profiles whose
financial representation depends on these headers.

### Priority 2 — Native market route resolution

Complete instrument-aware route resolution.

Ensure that actual native settlement classifications select
the correct endpoint and connection slot.

### Priority 3 — Non-Disruptive Subscription Reconciliation

Evaluate extending the existing subscription transaction
infrastructure to apply desired subscription changes without
unnecessarily recycling healthy physical connections.

Preserve:

- Exact acknowledgment correlation.
- Native routing ownership.
- Generation fencing.
- Subscription capacity.
- Rate-limit enforcement.
- Financial continuity.

Do not replace the existing transaction architecture.

Connection recycling may remain a conservative fallback
when an in-place transition cannot be established safely.

### Priority 4 — Reconnect jitter

Connect the existing recovery configuration to the actual
production reconnect delay policy.

### Priority 5 — Resource Verification

Measure representative:

- Shared connection subscription populations.
- Native message sizes.
- Early-frame retention.
- Concurrent connection startup.
- Slow consumer behavior.
- Manager operation contention.
- Subscription restoration workloads.
- Reconnection frequency.

Determine which existing bounds require configuration
or aggregate resource accounting.

### Priority 6 — Public Network Verification

Exercise supported representative exchange profiles through
the actual production acquisition paths.

Preserve explicit distinctions between:

- Configured support.
- Transport connectivity.
- Subscription confirmation.
- Financial compatibility.
- Source readiness.
- Sustained operational reliability.

---

## 44. Inspection Limitations

This review was performed against the specified GitHub
repository revision.

No fresh compilation was performed.

No deterministic WebSocket tests were executed.

No public exchange connection was established.

No physical handshake was captured.

No actual server-side receipt of the configured Gate.io header
was verified.

No production memory or latency measurements were performed.

The identified subscription recycling, route selection and
header propagation behaviors are grounded in inspected
implementation paths.

Their complete operational consequences require targeted
executable verification.

---

## 45. Architectural Conclusion

MarketForge already contains a substantial managed WebSocket
acquisition infrastructure.

It is not necessary to recreate:

- Connection management.
- Subscription management.
- Connection sharing.
- Heartbeat handling.
- Reconnection.
- Generation fencing.
- Native routing.
- Instrument-aware message partitioning.

The existing architecture provides a strong foundation for
continuous financial acquisition.

The principal shortcomings concern selected transport
integration details and operational behavior under dynamic
subscription changes.

Preserve the established ownership hierarchy:

```text
WebSocketManager
       ↓
Logical connection slots
       ↓
Physical connection generations
       ↓
Acknowledged subscriptions
       ↓
Generation-fenced native messages
       ↓
Source runtimes
```

Complete missing native route and handshake integration.

Reduce unnecessary physical reconnection where financially
safe and operationally justified.

Preserve bounded execution and explicit failure handling.

Do not confuse successful transport restoration with complete
financial recovery.
