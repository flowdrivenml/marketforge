# 14 — Streaming and Rust Client

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing external financial
streaming infrastructure and standalone Rust client.

It examines:

- Unix domain socket transport.
- Connection management.
- Portable financial protocol.
- CBOR serialization.
- Frame validation.
- Stream discovery.
- Subscription ownership.
- Demand-based activation.
- Financial publication projection.
- Financial integrity propagation.
- Derived financial provenance.
- Delivery continuity.
- Connection and subscription resource limits.
- Client-side resource accounting.
- External order-book initialization.
- Existing consumer integration architecture.
- Current implementation limitations.
- Future Bootstrap integration boundaries.

The findings are based on source inspection.

No fresh compilation, test execution or performance
measurements were performed.

---

## 2. Architectural Purpose

The streaming subsystem provides external applications
with access to accepted MarketForge Live financial
publications.

An external application does not need to independently
implement:

- Exchange WebSocket connectivity.
- REST market-data acquisition.
- Financial normalization.
- Exchange-specific trade integrity.
- Order-book synchronization.
- Financial recovery.
- Stream dependency execution.
- Merge processing.
- Currency conversion.

Those responsibilities belong to the Live application.

The external consumer receives the applicable output of
the existing financial execution graph.

Conceptually:

```text
External exchanges
        │
        ▼
MarketForge Live
        │
        ├── Acquisition
        ├── Normalization
        ├── Integrity
        ├── Recovery
        ├── Merge
        └── Convert
        │
        ▼
StreamRouter
        │
        ▼
External streaming interface
        │
        ▼
Consumer application
```

The streaming subsystem is a delivery interface.

It is not an independent financial processing engine.

---

## 3. Source Organization

The implementation resides within:

```text
engine/src/live/streaming/
├── mod.rs
│
├── protocol/
│   ├── accounting.rs
│   ├── codec.rs
│   ├── integrity.rs
│   ├── market.rs
│   ├── message.rs
│   ├── validation.rs
│   └── mod.rs
│
├── transport/
│   ├── session.rs
│   ├── streaming.rs
│   ├── mod.rs
│   │
│   └── unix/
│       ├── connection.rs
│       ├── server.rs
│       └── mod.rs
│
└── client/
    ├── connection.rs
    ├── subscription.rs
    └── mod.rs
```

The corresponding internal publication infrastructure
resides within:

```text
engine/src/live/stream/router/
```

Application integration resides within:

```text
engine/src/live/application/runtime.rs
```

Existing streaming verification resides within:

```text
engine/tests/live/streaming/
├── client.rs
├── performance.rs
├── protocol.rs
└── transport.rs
```

The current implementation deliberately separates
portable protocol representations, transport execution
and client ownership.

---

## 4. Architectural Layers

The external streaming subsystem contains four principal
architectural layers.

```text
StreamRouter
     │
     ▼
Financial projection
     │
     ▼
Portable streaming protocol
     │
     ▼
Unix socket transport
     │
     ▼
External client
```

### StreamRouter

Owns accepted financial publications, applicable
subscription demand and internal delivery continuity.

### Financial projection

Converts existing Router publications into the portable
external protocol representation.

### Portable streaming protocol

Defines the messages, financial schemas, integrity
evidence and framing contract.

### Unix socket transport

Owns external connections, command execution,
serialization and bounded delivery.

### External client

Receives and validates protocol messages and provides
a consumer-facing asynchronous interface.

These responsibilities must remain separate.

---

## 5. Data Plane Versus Control Plane

MarketForge Live currently exposes two distinct external
interface families.

```text
Financial data plane
    Unix socket
    CBOR
    Streaming protocol

Administrative control plane
    Loopback HTTP
    Management protocol
```

The streaming interface supports:

- Financial stream discovery.
- Stream description.
- Subscription.
- Unsubscription.
- Financial publication.
- Financial integrity observation.

It does not provide administrative authority to:

- Create Source definitions.
- Create Derived definitions.
- Edit financial operations.
- Resize processing workers.
- Modify runtime configuration.
- Delete persistent stream definitions.
- Shut down the daemon.

Those responsibilities belong to the management API.

A financial subscription may nevertheless establish
runtime demand for an existing stream.

Therefore, a read-only financial interface is not
necessarily an operationally passive interface.

---

## 6. Cargo Feature Boundaries

The relevant Cargo features include:

```toml
[features]
default = []

stream-client = ["dep:tokio"]
```

The complete `live` feature contains the acquisition,
processing, persistence and application dependencies.

The standalone streaming client does not require that
complete feature.

The client module is gated by:

```rust
#[cfg(all(feature = "stream-client", unix))]
pub mod client;
```

The transport module is gated by:

```rust
#[cfg(feature = "live")]
pub mod transport;
```

The portable protocol module is independently available.

### Architectural significance

An external Rust application can use the streaming
client without enabling:

- PostgreSQL.
- Exchange WebSocket infrastructure.
- REST acquisition infrastructure.
- The processing runtime.
- Management services.
- Historical processing.

This is already an important library boundary.

The client remains part of the `marketforge-engine`
Cargo package.

It is not currently a separately maintained client
crate.

---

## 7. Public Rust Interfaces

The existing library exposes the client through:

```rust
marketforge_engine::live::streaming::client
```

A shorter public re-export is also available:

```rust
marketforge_engine::client::streaming
```

The portable protocol is exposed through:

```rust
marketforge_engine::stream_protocol
```

The client exports applicable:

```rust
MarketForgeStreamClient

ClientOptions

ClientError

Subscription

PageRequest

StreamDescription

StreamPage

StreamMessage
```

These interfaces provide the foundation for external
Rust consumer applications.

The consumer does not need to depend directly on
internal StreamRouter publication structures.

---

## 8. Unix Domain Socket Server

The principal server owner is:

```rust
UnixStreamingServer
```

Relevant implementation:

```text
streaming/transport/unix/server.rs
```

The server is constructed through:

```rust
UnixStreamingServer::bind(
    router,
    publication_config,
)
.await
```

The server receives an existing shared StreamRouter.

It does not construct another Router.

It does not independently create a stream registry
or application lifecycle owner.

Its responsibilities include:

- Validating publication configuration.
- Binding the Unix socket.
- Accepting connections.
- Enforcing connection capacity.
- Allocating connection identities.
- Owning connection tasks.
- Coordinating transport shutdown.
- Cleaning up its owned socket endpoint.

The Live application remains responsible for financial
stream execution.

---

## 9. Socket Configuration

External financial publication is configured through:

```toml
[publication]
socket_path = "data/.live/marketforge-data.sock"
max_connections = 64
subscriber_queue_bytes = 16777216
```

These settings establish:

| Field | Responsibility |
|---|---|
| socket_path | Local Unix socket endpoint |
| max_connections | Maximum simultaneous connection ownership |
| subscriber_queue_bytes | Connection-wide encoded publication budget |

The values above illustrate the existing configuration
contract.

They are not a verified copy of the operator's current
local configuration.

The Unix server consumes the existing validated
`PublicationConfig`.

There is no separate independent streaming configuration
loader.

---

## 10. Socket Path Validation

The server resolves relative socket paths against
the current working directory.

The daemon additionally resolves applicable managed
workspace paths during configuration preparation.

Before binding, the Unix server validates the socket
parent path.

The implementation rejects:

- Parent-directory traversal components.
- Symlinked directory ancestors.
- Invalid parent directories.
- Group-writable immediate parent directories.
- Other-writable immediate parent directories.
- Existing endpoint files.
- Existing Unix sockets.

The server also establishes that the immediate parent
owner agrees with the created socket owner.

The socket receives permissions:

```text
0600
```

The normal communication model is therefore local
access through a user-owned filesystem endpoint.

### Current authentication boundary

The inspected streaming session does not implement
an additional application-level authentication protocol.

It does not negotiate:

- Usernames.
- Passwords.
- Bearer tokens.
- Per-stream authorization policies.
- TLS identities.

The current access boundary primarily relies on Unix
socket filesystem permissions.

Do not confuse this with the separate management
authentication architecture.

---

## 11. Existing Socket Handling

The server explicitly rejects every existing endpoint
at its configured socket path.

For example:

```text
Previous daemon crashed.

Socket pathname remains.

New daemon attempts startup.

Startup fails because the endpoint already exists.
```

The implementation does not automatically remove the
existing socket.

This is intentional.

Blindly removing an existing pathname could interfere
with another running server or remove an unrelated
filesystem object.

### Operational limitation

Automatic stale socket recovery is not implemented.

Future daemon orchestration should provide a safe
operational procedure for diagnosing and resolving
stale endpoints.

Do not replace the current conservative ownership
contract with unconditional socket deletion.

---

## 12. Socket Cleanup Ownership

The Unix server retains a socket guard containing:

```text
Socket pathname

Filesystem device identity

Filesystem inode identity
```

During cleanup, the guard checks whether the current
pathname still identifies the socket instance that
the server originally created.

If the identity differs, the guard does not remove
the replacement.

Conceptually:

```text
Server A creates socket inode A.

Socket pathname is subsequently replaced.

Server A shuts down.

Current pathname refers to inode B.

Server A does not remove inode B.
```

This prevents an obsolete server owner from
unconditionally deleting a replacement endpoint.

The current implementation performs pathname validation
and filesystem operations separately.

Its checks should not be interpreted as a complete
security proof against every possible concurrent
filesystem mutation by another privileged or
same-user process.

---

## 13. Connection Management

Every accepted socket becomes an independently owned
transport connection.

The server maintains:

```text
Connection capacity semaphore

Connection task collection

Connection identity allocator

Shutdown notification
```

Connection identities are allocated through an atomic
counter.

The counter uses checked progression.

Each admitted connection retains its capacity permit
for the applicable connection lifetime.

The server also bounds the number of retained connection
tasks, including completed tasks that have not yet
been reaped.

This prevents an unbounded completed-task backlog
during rapid connection churn.

### Connection capacity exhaustion

When the server cannot admit another connection,
the accepted socket is dropped.

The server does not establish an unbounded waiting
population of connected but unauthorized clients.

The current capacity rejection occurs before protocol
negotiation.

A rejected client may therefore observe connection
closure rather than a negotiated capacity error.

---

## 14. Connection Architecture

Each Unix socket is separated into asynchronous read
and write halves.

Relevant implementation:

```text
streaming/transport/unix/connection.rs
streaming/transport/session.rs
```

The Unix adapter delegates the session semantics to
the generic session implementation.

```text
UnixStream
    │
    ├── Read half
    │       │
    │       ▼
    │   Frame reader
    │       │
    │       ▼
    │   Bounded command queue
    │
    └── Write half
            ▲
            │
       Session writer
            ▲
            │
       Bounded frame queue
            ▲
            │
       Subscription workers
```

Each connection contains:

- One frame-reading task.
- One bounded command channel.
- One coordinated session writer.
- A shared encoded-byte budget.
- One delivery worker per active subscription.

Independent subscriptions do not directly write
concurrently into the same socket.

This prevents interleaving bytes from unrelated
protocol frames.

---

## 15. Multiple Subscriptions Per Connection

A single external consumer can subscribe to multiple
existing financial streams through one connection.

For example:

```text
External application
        │
        ▼
Unix connection
        │
        ├── Subscription 1
        │       BTC trades
        │
        ├── Subscription 2
        │       BTC depth
        │
        └── Subscription 3
                Converted multi-exchange stream
```

Each subscription maintains an independent delivery
identity and sequence.

The underlying connection remains shared.

### Architectural consequence

The current protocol supports multiplexed consumption.

It does not require an independent socket connection
for every requested financial stream.

However, all subscriptions on one connection also
share the same socket writer and connection-level
failure boundary.

---

## 16. Portable Protocol

The current protocol uses:

```text
Serialization:
    CBOR

Framing:
    Length-prefixed messages

Protocol version:
    1

Schema ID:
    1

Schema version:
    1
```

The principal serialization library is:

```text
ciborium 0.2.2
```

The protocol models are implemented using Serde.

The protocol does not serialize arbitrary internal
Rust memory representations.

It establishes an explicit portable representation
with named fields and textual message discriminators.

This provides a foundation for consumers implemented
in languages other than Rust.

The existence of a portable protocol does not mean
that those language-specific clients already exist.

---

## 17. Why CBOR Is Used

The existing protocol provides a binary representation
without requiring consumers to interpret an internal
Rust object layout.

Conceptually:

```text
Internal Rust financial structures
                ↓
Portable protocol structures
                ↓
CBOR representation
                ↓
Unix socket bytes
```

The implementation preserves:

- Signed and unsigned integer identities.
- Nanosecond timestamps.
- Exact decimal representations.
- Optional values.
- Structured financial observations.
- Financial integrity evidence.
- Nested conversion provenance.

CBOR is a serialization format.

It is not itself a financial schema, transport protocol
or financial integrity authority.

Those contracts are defined by MarketForge.

---

## 18. Frame Representation

Each message is transmitted as:

```text
4-byte unsigned big-endian payload length

CBOR payload
```

Conceptually:

```text
┌────────────────┬───────────────────────────┐
│ Payload length │ Complete CBOR envelope    │
│ 4 bytes        │ N bytes                   │
└────────────────┴───────────────────────────┘
```

The length excludes the four-byte prefix.

The socket itself is a byte stream.

One socket read does not necessarily correspond to
one complete protocol frame.

The frame reader therefore handles:

- Partial length prefixes.
- Partial payloads.
- Multiple sequential frames.
- EOF between frames.
- EOF during a frame.
- Maximum frame size validation.

A zero-length or oversized payload is rejected.

The implementation does not provide protocol-level
compression or fragmentation.

One projected Router publication must fit into one
complete protocol frame.

---

## 19. Protocol Resource Validation

Relevant implementation:

```text
streaming/protocol/codec.rs
streaming/protocol/validation.rs
```

The CBOR codec performs structural preflight before
deserializing the protocol envelope.

Current structural bounds include:

| Resource | Maximum |
|---|---:|
| Absolute payload size | 16 MiB |
| Nesting depth parameter | 24 |
| Total CBOR items | 65536 |
| Entries in one array | 16384 |
| Pairs in one map | 64 |
| Individual text or byte string | 4096 bytes |

The preflight rejects unsupported representations
including:

- Indefinite-length values.
- Floating-point values.
- CBOR tags.
- Unsupported simple values.
- Invalid UTF-8 text.
- Trailing unrelated CBOR data.

The decoded envelope then passes model-specific
validation.

These limits constrain the accepted representation.

They do not establish a total operating-system memory
limit for the complete server or client process.

---

## 20. Protocol Envelope

The principal protocol envelope is:

```rust
pub struct Envelope {
    pub protocol_version: u16,
    pub schema_id: u16,
    pub schema_version: u16,
    pub request_id: u64,
    pub subscription_id: u64,
    pub subscription_sequence: u64,
    pub message: Message,
}
```

The envelope distinguishes two primary message
families.

### Control messages

```text
request_id:
    Nonzero

subscription_id:
    Zero

subscription_sequence:
    Zero
```

### Subscription messages

```text
request_id:
    Zero

subscription_id:
    Nonzero

subscription_sequence:
    Nonzero
```

Fatal connection-level errors may use request identity
zero.

The envelope rejects unsupported protocol and schema
versions.

It also rejects incompatible addressing combinations.

---

## 21. Protocol Message Families

The current principal message representation includes:

```text
Hello
Welcome

ListStreams
Streams

DescribeStream
Description

Subscribe
Subscribed

Unsubscribe
Unsubscribed

Ping
Pong

Stream

Error
```

Control message variants use textual discriminators.

The serialized representation is conceptually:

```text
kind
body
```

The actual encoding is CBOR.

JSON-like examples may be useful for understanding
the schema, but they are not the actual wire encoding.

The protocol currently does not expose commands for:

- Replay requests.
- Historical interval requests.
- Durable cursor resumption.
- Bootstrap requests.
- Full order-book snapshot requests.
- Consumer processing acknowledgments.
- Administrative stream modification.

---

## 22. Protocol Negotiation

A new connection must begin with:

```text
Hello
```

The client supplies supported protocol versions and
schema identities.

The server checks compatibility and responds with:

```text
Welcome
```

The current successful negotiation returns:

```text
Protocol version:
    1

Supported schema:
    1
```

The server also advertises:

```text
live_tail

integrity

depth_snapshot_omission
```

These capabilities accurately describe the current
consumer contract.

### Unsupported versions

Unsupported protocol or schema versions produce an
explicit error where the socket remains able to
deliver one.

The connection is subsequently terminated.

The existing implementation does not provide multiple
simultaneously executable protocol versions.

The negotiation architecture provides a foundation
for future version evolution.

It is not yet a complete multi-version compatibility
implementation.

---

## 23. Stream Discovery

The protocol supports:

```text
ListStreams
```

through the request representation:

```rust
pub struct PageRequest {
    pub after: Option<String>,
    pub limit: u16,
}
```

The response is:

```rust
pub struct StreamPage {
    pub streams: Vec<StreamDescription>,
    pub next: Option<String>,
}
```

The `after` field represents an exclusive stream-name
pagination boundary.

The `next` field provides the corresponding continuation
key when applicable.

Current discovery bounds include:

```text
Maximum returned descriptions:
    128

Maximum definitions inspected per page:
    256
```

The Router also applies a response-construction byte
budget.

This prevents discovery from requiring an unbounded
copy of the complete stream registry.

Discovery describes the known financial definitions.

It does not establish that every returned stream
currently has an active producer.

---

## 24. Stream Description

The protocol supports obtaining an individual stream
description.

The corresponding representation is:

```rust
pub struct StreamDescription {
    pub stream_id: String,
    pub semantics: String,
    pub dependencies: Vec<String>,
    pub schemas: Vec<u16>,
    pub source: Option<SourceDescription>,
    pub operation: Option<String>,
    pub reference_inputs: Vec<String>,
}
```

For Source streams, the description can provide:

```rust
pub struct SourceDescription {
    pub exchange: String,
    pub instrument_id: i64,
    pub symbol: String,
    pub market_category: String,
    pub instrument_type: String,
    pub base_asset: Option<String>,
    pub quote_asset: Option<String>,
}
```

Derived descriptions identify the applicable operation
and dependencies.

Conversion reference inputs are distinguishable from
ordinary financial inputs.

This allows consumers to understand the financial
meaning of an existing stream.

The description does not expose the complete persistent
management definition.

It is a financial consumption interface rather than
a complete management-state representation.

---

## 25. Subscription Requests

The external protocol represents subscriptions through:

```rust
Subscribe {
    stream_id: String,
    subscription_id: u64,
}
```

The client selects a nonzero subscription identity.

The server associates it with the current connection.

The same subscription identity cannot be reused during
the connection lifetime, including after closure.

The session retains at most:

```text
65536 used subscription identities
```

This is distinct from the maximum number of
simultaneously active subscriptions.

Once that lifetime identity limit is reached, the
connection cannot continue admitting new subscriptions.

A replacement connection would establish a new
connection identity domain.

---

## 26. Router Subscription Integration

External subscriptions use the existing Router
interface:

```rust
router.subscribe_live(...)
```

The corresponding demand owner is:

```rust
DemandOwner::Unix {
    connection_id,
    subscription_id,
}
```

The streaming subsystem does not independently
start an exchange Source.

Instead, it establishes demand through the Router.

Conceptually:

```text
Consumer requests financial stream
              ↓
Unix session
              ↓
StreamRouter::subscribe_live
              ↓
DemandRegistry
              ↓
Live application reconciliation
              ↓
Required dependency activation
              ↓
Financial publications
```

This preserves the existing application lifecycle
authority.

An external consumer can activate an existing
OnDemand stream without needing direct administrative
access to the underlying exchange infrastructure.

---

## 27. Subscription Acceptance

The server first obtains the corresponding Router
subscription.

It then writes:

```text
Subscribed
```

before starting the associated delivery worker.

Conceptually:

```text
Validate subscription
          ↓
Acquire Router ownership
          ↓
Write subscription acceptance
          ↓
Start delivery worker
          ↓
Deliver integrity and market messages
```

If writing the acceptance fails, the local Router
subscription owner is dropped.

This prevents the session from intentionally retaining
an inaccessible subscription after failed acceptance.

### Important distinction

A successful `Subscribed` response establishes
subscription ownership.

It does not establish:

- Active exchange connectivity.
- Source financial readiness.
- Complete historical coverage.
- Client order-book initialization.
- Availability of a first market publication.

A valid OnDemand subscription may need to wait for
application reconciliation and financial initialization.

---

## 28. Live-Tail Subscription Contract

The external streaming interface implements:

```text
Live tail
```

A new subscription receives publications admitted
after its applicable Router registration boundary.

It does not automatically receive all previous
publications of that stream.

For example:

```text
Existing Router publications:

100
101
102
103

Consumer subscribes.

Subsequent publications:

104
105
106
```

The consumer may begin receiving at publication 104.

It must not assume that the first Router sequence
will be one.

The previous financial observations are not
automatically replayed.

The Router's subscriber cutoff protects this
registration boundary.

### Current limitation

There is no general market-publication replay buffer
available through the streaming protocol.

A live subscription is not an archive query.

---

## 29. Initial Integrity Snapshot

A successful live subscription begins with an applicable
financial integrity snapshot.

The representation is:

```rust
DataIntegritySnapshot
```

The snapshot can contain:

- Requested stream identity.
- Current runtime generation.
- Router observation revision.
- Relevant original Source evidence.
- Recent retained evidence history.
- Scope truncation information.
- History truncation information.
- Applicable processing discontinuity.

The Router captures the snapshot under its subscription
registration synchronization boundary.

This establishes a coherent initial observation cut.

Conceptually:

```text
Register live observer
          +
Capture current integrity snapshot
          =
Initial integrity observation boundary
```

Subsequent applicable integrity updates can then
follow that boundary.

### Important distinction

An integrity snapshot is not a market-data snapshot.

It describes available evidence about financial
integrity.

It does not contain complete trade history or the
current external order book.

---

## 30. Integrity Observation Scope

A Derived stream may depend on multiple original
financial Sources.

For example:

```text
BTC trades ────────┐
                    ├── Merge ─── Convert
ETH trades ────────┘                  ▲
                                      │
                              Reference trades
```

The external integrity observation scope includes
the relevant dependencies.

Shared ancestors are deduplicated.

The existing live observer scope is bounded by:

```text
Maximum original Sources:
    128

Maximum graph nodes inspected:
    4096
```

The resolved Source interests are retained for the
subscription.

The Router does not need to traverse the complete
dependency graph for every applicable observation.

Excessive observation scopes are rejected rather than
silently omitting an arbitrary dependency population.

---

## 31. Financial Integrity Messages

The external stream message model is:

```rust
pub enum StreamMessage {
    Publication(StreamPublication),
    IntegritySnapshot(DataIntegritySnapshot),
    IntegrityUpdate(DataIntegrityUpdate),
    End(SubscriptionEnd),
}
```

Financial data and financial integrity metadata
are therefore independently representable.

A Source may report a financial discontinuity
without producing an accepted market observation.

For example:

```text
Trade coverage problem detected.

No new accepted trade is published.

IntegrityUpdate communicates the observation.
```

The consumer does not need a fabricated market event
to learn that financial continuity has changed.

---

## 32. Financial Integrity Evidence

The existing portable integrity representation is:

```rust
DataIntegrityEvidence
```

Its applicable information includes:

```text
Evidence identity

Source generation

Book generation

Publication sequence

Metadata-only applicability position

Coverage classification

Diagnostic information

Depth coverage

Received-record count

Duplicate-record count

Identity history truncation

Historical coverage uncertainty

Native trade identity

Cross-sequence

Native depth sequence

Recovered-record indication

Recovery relationship

Recovery completeness

Sequence observations
```

Unknown information remains optional.

For example, a native sequence discontinuity does not
automatically establish an exact missing-trade count.

The interface preserves unavailable information as
unavailable.

It does not synthesize financial evidence to make
consumer reporting appear complete.

---

## 33. Integrity Evidence Identity

The portable evidence identity is:

```rust
pub struct EvidenceId {
    pub source: String,
    pub runtime_generation: Option<u64>,
    pub revision: Option<u64>,
    pub record_ordinal: Option<u64>,
}
```

The identity allows consumers to recognize repeated
references to the same financial observation.

Consider:

```text
One Source publication contains 100 trades.

One integrity observation belongs to that publication.

A Derived processor splits the trades into multiple
output publications.
```

The same original evidence may appear in several
Derived records.

The consumer must not sum the associated integrity
counts repeatedly merely because multiple records
reference the same evidence.

Evidence identity is intended to preserve this
distinction.

It is not a cryptographic signature or portable
proof of custody.

---

## 34. Integrity History Bounds

The current portable and Router integrity contracts
include applicable bounds.

| Resource | Maximum |
|---|---:|
| Current Source entries | 128 |
| Sequence observations per evidence item | 64 |
| Recent evidence history entries | 32 |
| Accounted integrity snapshot view | 256 KiB |

The snapshot view uses a conservative serialized
JSON-size accounting contract inside the Router.

This is distinct from:

- CBOR frame size.
- Client structural memory accounting.
- Actual operating-system memory consumption.

The existing representation provides explicit
truncation indicators.

A bounded history must not be interpreted as a
complete historical incident archive.

---

## 35. Integrity Ordering Versus Market Ordering

The streaming interface exposes several independent
ordering domains.

Integrity updates may be delivered before market
publications that were accepted earlier.

For example:

```text
Market publication 100 is waiting in the delivery queue.

A newer integrity observation becomes available.

The consumer receives the integrity observation.

The consumer subsequently receives publication 100.
```

This can be valid.

The newer integrity observation does not retroactively
replace the evidence attached to publication 100.

The consumer must distinguish:

```text
Latest known financial integrity

Financial integrity applicable to a specific event
```

The Router bounds ordinary integrity-update scheduling
so that a queued market publication can be serviced
after at most eight consecutive ordinary updates.

Initial and terminal integrity summaries retain
their special delivery priority.

The mechanism is not a universal event-time ordering
contract across integrity and financial messages.

---

## 36. Financial Projection

The Router-to-protocol adapter is implemented within:

```text
streaming/transport/streaming.rs
```

Its principal operation is:

```rust
project(...)
```

The adapter converts:

```text
RouterStreamMessage
```

into:

```text
StreamMessage
```

Its responsibilities include:

- Portable financial structure construction.
- Native trade projection.
- Native depth projection.
- Derived provenance projection.
- Valuation projection.
- Integrity evidence projection.
- Continuity-failure projection.
- Applicable record and operation bounds.

It does not:

- Normalize native exchange messages.
- Recover missing trades.
- Reconstruct an authoritative order book.
- Evaluate conversion paths.
- Recalculate financial prices.
- Independently verify exchange coverage.

Financial calculation authority remains upstream.

---

## 37. Portable Financial Publication

The principal publication representation is:

```rust
pub struct StreamPublication {
    pub stream_id: String,
    pub runtime_generation: u64,
    pub router_sequence: u64,
    pub recovered_records: bool,
    pub records: Vec<Record>,
}
```

Each publication retains its Router identity.

The contained records preserve their applicable
ordinal within the publication.

The publication-level recovered flag identifies
canonical recovered trade batches.

Derived recovered provenance remains available
through the applicable record evidence.

A publication is not necessarily equivalent to one
individual financial execution.

For example:

```text
One trade publication:
    Multiple individual trades

One depth publication:
    One or more logical depth events

One Derived publication:
    Multiple processed financial records
```

The consumer must interpret the publication and
record boundaries correctly.

---

## 38. Portable Record Representation

The principal record representation is:

```rust
pub struct Record {
    pub ordinal: u64,
    pub native: NativeEvent,
    pub origin: Option<Position>,
    pub upstream: Option<Position>,
    pub processing_input_position: Option<u64>,
    pub processing_admission_ordinal: Option<u64>,
    pub baseline_barrier: Option<bool>,
    pub integrity: Option<DataIntegrityEvidence>,
    pub valuation: Option<Valuation>,
}
```

The record distinguishes:

- Original financial observation.
- Original Source provenance.
- Immediate upstream provenance.
- Processing admission information.
- Applicable financial integrity.
- Optional converted valuation.

This is important for Derived stream consumers.

The financial observation remains distinguishable
from the stream that ultimately delivered it.

For example, an observation originally acquired
from Binance remains a Binance observation after
passing through Merge and Convert.

---

## 39. Exact Decimal Representation

Financial prices and quantities are not transmitted
as ordinary floating-point values.

The portable representation is:

```rust
pub struct Decimal {
    pub coefficient: String,
    pub scale: u32,
}
```

For example:

```text
Financial value:
    65000.12345678

Coefficient:
    "6500012345678"

Scale:
    8
```

The represented financial value is:

```text
coefficient × 10^(-scale)
```

Native decimal scale is preserved when projecting
the existing `rust_decimal::Decimal`.

Conversion decimal values use the shared conversion
representation with scale 28.

The protocol validator permits decimal coefficient
text containing up to 78 digits, excluding an
optional minus sign.

The supported scale is at most 28.

### Consumer requirement

Consumers must use an appropriate decimal or
integer-based financial representation.

Converting every received financial value into
an `f64` would discard the exact representation
provided by the protocol.

---

## 40. Timestamp And Integer Representation

Financial timestamps use signed 64-bit nanoseconds.

Applicable sequence and position values use unsigned
64-bit integers.

For example:

```text
event_timestamp_ns

system_timestamp_ns

runtime_generation

router_sequence

record_ordinal

native_sequence
```

These values must survive language-specific decoding
without unintended numeric truncation.

This is particularly relevant for future JavaScript
consumers, where ordinary numeric values cannot
represent every 64-bit integer exactly.

Optional timestamps remain optional.

The protocol does not invent a missing receive
timestamp.

Limitations established in the normalization and
Source reviews remain applicable after projection.

---

## 41. Portable Trade Representation

The external trade structure preserves applicable:

```text
Event timestamp

System timestamp

Exchange

Instrument identity

Native symbol

Original stream identity

Native trade identity

Native sequence

Aggressor side

Price

Base quantity

Quote quantity

Contract quantity

Supplementary trade attributes
```

Supplementary fields include:

```text
is_rpi

trade_iv

mark_iv

index_price

mark_price
```

The streaming adapter copies these fields from the
canonical trade.

It does not independently populate absent values.

Consequently, the presence of these fields in the
portable schema does not establish that the Live
normalizer currently supplies them.

The normalization limitations identified in document
04 remain relevant.

---

## 42. Portable Depth Representation

The external depth representation is:

```rust
pub struct Depth {
    pub kind: String,
    pub source_generation: u64,
    pub book_generation: u64,
    pub last_sequence: Option<u64>,
    pub cross_sequence: Option<u64>,
    pub timestamp_ns: Option<i64>,
    pub timestamp_provenance: Option<String>,
    pub composition: Option<String>,
    pub internal_baseline_synchronized: Option<bool>,
    pub client_book_initialized: bool,
    pub operations: Vec<Level>,
}
```

The supported external depth message kinds are:

```text
snapshot_omitted

delta

invalidated
```

The portable representation distinguishes internal
financial synchronization from external client
initialization.

That distinction is central to the current depth
consumption contract.

---

## 43. Atomic Depth Operations

Each external depth delta retains its applicable
logical operation array.

An individual operation includes:

```rust
pub struct Level {
    pub operation: String,
    pub side: String,
    pub price: Decimal,
    pub quantity_base: Option<Decimal>,
    pub quantity_quote: Option<Decimal>,
    pub quantity_contracts: Option<Decimal>,
    pub order_count: Option<u64>,
}
```

Supported operations are:

```text
set

remove
```

Supported book sides are:

```text
bid

ask
```

A logical depth event can contain multiple level
operations.

For example:

```text
One depth delta
├── Set bid
├── Remove bid
├── Set ask
└── Remove ask
```

The complete operation array remains within the
logical event boundary.

The operation is determined using the canonical
book-level zero predicate.

It does not rely solely on the presence of one
particular quantity denomination.

The adapter preserves the native side and native
price key.

---

## 44. External Depth Identity

The portable depth structure does not repeat the
complete original instrument envelope on every
depth operation.

For a direct Source publication, the consumer can
resolve the instrument through the stream description.

For a Derived depth record, the applicable original
Source identity is available through its provenance
position.

Conceptually:

```text
Derived publication
        ↓
Depth record
        ↓
Original Source position
        ↓
Original Source description
        ↓
Financial instrument identity
```

A consumer reconstructing multiple books must
preserve this identity separation.

A single Derived publication may contain depth
observations originating from different Sources.

The consumer must not combine unrelated book states
merely because the observations share one outer
publication stream.

---

## 45. Critical Limitation: Snapshot Omission

This is the principal financial limitation of the
current external streaming interface.

When the Router produces:

```text
RouterDepthEvent::Snapshot
```

the streaming adapter projects it as:

```text
snapshot_omitted
```

The external representation contains applicable:

- Source generation.
- Book generation.
- Native sequence metadata.
- Timestamp provenance.
- Synchronization metadata.

However, it does not contain the actual snapshot
level population.

The operations array is empty.

The field:

```rust
client_book_initialized: false
```

is always false.

The protocol validator explicitly enforces that
restriction.

Therefore, the current external protocol cannot
initialize a complete client order book.

---

## 46. Why Late Depth Consumption Is Incomplete

Consider an internally synchronized order book:

```text
Bid levels:

60000.0    2.0 BTC
59999.5    3.0 BTC
59999.0    1.0 BTC

Ask levels:

60001.0    1.5 BTC
60001.5    2.5 BTC
60002.0    4.0 BTC
```

An external consumer subscribes after initialization.

The next financial observation changes:

```text
Bid 60000.0:
    2.0 BTC → 1.0 BTC
```

The consumer receives the applicable delta.

It does not receive the other existing book levels.

Those unchanged levels may remain unknown indefinitely.

The consumer therefore cannot reconstruct the complete
current book from that delta alone.

Receiving valid incremental updates is not sufficient
to establish an authoritative local order book.

---

## 47. Replacement Snapshot Omission

The snapshot omission contract also applies to
subsequent replacement snapshots.

For example:

```text
Client receives depth deltas.

Internal Source loses synchronization.

Internal Source performs recovery.

Internal Source establishes a replacement snapshot.

Client receives snapshot_omitted.
```

The replacement snapshot may contain a different
financial level population.

The external consumer does not receive that population.

Even a consumer that had independently initialized
a local book cannot blindly continue applying deltas
after an omitted replacement snapshot.

It must establish a new authorized initialization
boundary or treat its local book as incomplete.

The current protocol does not provide that
replacement initialization mechanism.

---

## 48. Internal Versus External Book Initialization

The existing Source architecture contains:

```text
CurrentBookHandoff
```

As established in the preceding Source, Router
and Derived processing reviews, this mechanism can
provide late internal processing consumers with an
authoritative retained book baseline.

However:

```text
Internal CurrentBookHandoff
             ≠
External full-book initialization
```

The external transport continues to omit full
snapshot contents.

Conceptually:

```text
Authoritative internal Source book
               │
               ├── Internal processing consumer
               │       CurrentBookHandoff
               │
               └── External streaming consumer
                       Snapshot omission contract
```

The internal handoff provides a useful existing
foundation for future external initialization.

It is not a completed implementation of that
capability.

Do not introduce another independent authoritative
order-book implementation inside the socket server.

---

## 49. Order-Book Invalidations

The portable protocol supports:

```text
invalidated
```

An invalidation communicates that the corresponding
financial book authority has been invalidated.

It retains applicable Source and book generation
information.

It does not contain an invented replacement book.

A consumer must treat an invalidated local book as
unusable for operations requiring authoritative
complete book state.

A later delta does not independently establish that
the previous local book has become valid again.

External book initialization and invalidation
handling must eventually form one coherent
consumer-side state machine.

---

## 50. Appropriate Current Depth Use Cases

The current depth streaming contract can support
consumers interested in:

- Observed individual level changes.
- Native update activity.
- Depth update arrival.
- Book generation changes.
- Internal synchronization metadata.
- Financial integrity observation.
- Processing outputs that do not require a complete
  externally reconstructed book.

It cannot independently establish:

- Complete current market depth.
- Authoritative best bid and ask.
- Complete retained liquidity.
- Reliable order-book imbalance.
- Complete book reconstruction.
- Correct stateful order-book initialization after
  reconnect.

These limitations depend on what financial state
the consumer actually requires.

Some statistical operations can legitimately use
incremental observations alone.

Others require complete book initialization.

Do not present all depth analytics as equally
supported by the current external interface.

---

## 51. Derived Financial Provenance

The streaming adapter preserves the provenance of
Derived financial records.

The portable position representation is:

```rust
pub struct Position {
    pub stream_id: String,
    pub runtime_generation: u64,
    pub publication_sequence: u64,
    pub record_ordinal: u64,
}
```

A Derived record can retain:

```text
Origin:
    Original Source publication position

Upstream:
    Immediate preceding stream position
```

For example:

```text
Source BTC trades
        ↓
Merge
        ↓
Convert
        ↓
External publication
```

The converted record retains the original BTC
Source position and its immediate upstream
processing position.

This allows a consumer to distinguish financial
origin from processing lineage.

These positions remain runtime-local.

They are not durable archive offsets.

---

## 52. Conversion Valuation Projection

The portable valuation representation contains
applicable:

```rust
pub struct Valuation {
    pub target_quote: String,
    pub rate: Decimal,
    pub numerator: String,
    pub denominator: String,
    pub references: Vec<Reference>,
    pub reference_integrity: Vec<DataIntegrityEvidence>,
    pub path: Vec<String>,
    pub values: Vec<ConvertedValues>,
}
```

The adapter preserves:

- Target quote currency.
- Calculated conversion rate.
- Exact rational witness.
- Applied reference observations.
- Reference financial integrity.
- Conversion path.
- Resulting converted values.

It does not recalculate the valuation.

For example:

```text
Original native observation
           │
           ├── Native price
           ├── Native quantities
           │
           └── Separate converted valuation
```

Native depth price keys remain unchanged.

Converted financial values are separate from
authoritative native book keys.

---

## 53. Conversion Reference Evidence

Each conversion reference can retain applicable:

```text
Dataset identity

Reference stream identity

Reference runtime generation

Reference event timestamp

Reference stream rank

Reference row sequence

Reference event ordinal

Conversion direction

Exact reference price
```

The corresponding valuation also retains relevant
reference integrity evidence.

This is important when a conversion uses financial
observations from another stream.

A valuation may have been calculated using an
earlier reference observation.

The latest reference integrity update must not
retroactively replace the evidence associated with
the reference actually used.

The projection preserves the existing calculation
witness rather than reconstructing it independently.

---

## 54. Snapshot Valuation Omission

When a Derived depth snapshot is omitted, the
adapter also omits its per-level valuation arrays.

Conceptually:

```text
Internal Derived depth snapshot
├── Native book levels
└── Converted level valuations

External projection
├── snapshot_omitted
├── Synchronization metadata
└── No level valuation arrays
```

This prevents communicating an array of converted
levels without the corresponding native snapshot
population.

Neighboring valid records remain independently
projectable within the same publication.

The interface does not claim that omitted snapshots
have initialized an external converted order book.

---

## 55. Delivery Identity Domains

The existing streaming architecture contains several
distinct ordering and identity domains.

| Identity | Purpose |
|---|---|
| Connection identity | One external transport session |
| Request identity | One control transaction |
| Subscription identity | One subscription within a connection |
| Subscription sequence | Delivery-message order |
| Router sequence | Market publication order |
| Runtime generation | Stream execution authority |
| Source generation | Financial Source authority |
| Book generation | Order-book authority |
| Record ordinal | Position inside a publication |
| Native sequence | Exchange-specific ordering evidence |
| Integrity revision | Router observation progression |

These values must not be treated as interchangeable.

In particular:

```text
Subscription sequence
    ≠
Native exchange sequence

Router sequence
    ≠
Durable recording offset

Book generation
    ≠
Connection identity
```

Each establishes a different portion of the
execution or financial contract.

---

## 56. Subscription Sequence

Each server subscription worker maintains its own
sequence counter.

The first delivered subscription message has:

```text
subscription_sequence = 1
```

Subsequent messages increment that sequence.

The counter includes:

- Integrity snapshots.
- Integrity updates.
- Financial publications.
- Terminal messages.

For example:

```text
Subscription sequence 1:
    IntegritySnapshot

Subscription sequence 2:
    Publication

Subscription sequence 3:
    IntegrityUpdate

Subscription sequence 4:
    Publication
```

The client validates the expected progression.

A missing or unexpected subscription sequence
causes a protocol continuity error.

This sequence establishes continuity within one
subscription delivery session.

It does not establish historical financial
continuity across different connections.

---

## 57. Router Publication Sequence

Financial publications additionally retain:

```text
router_sequence
```

The Rust client validates that subsequent market
publications increment the previously observed
Router sequence.

The first observed Router sequence is arbitrary.

For example:

```text
First observed Router publication:
    500

Next:
    501

Next:
    502
```

This is valid live-tail continuity.

If the next received publication is:

```text
505
```

the client identifies a market-publication
continuity violation.

Integrity-only messages do not independently
increment the Router market publication sequence.

### Important limitation

Contiguous Router sequences do not prove that the
exchange supplied every financial observation.

They establish continuity of the corresponding
accepted Router publication population.

---

## 58. Runtime Generation Continuity

The client also tracks the applicable stream
runtime generation.

Once established, subsequent market publications
must retain that generation within the subscription.

A generation change without an applicable
subscription boundary causes a protocol error.

Conceptually:

```text
Publication 100:
    Runtime generation A

Publication 101:
    Runtime generation A

Publication 102:
    Runtime generation B
```

The final publication cannot automatically be
treated as a continuation of generation A.

This protects the consumer from silently combining
obsolete and replacement execution authority.

The subscription may need to be reestablished
following a producer lifecycle transition.

No durable recovery bridge is automatically
constructed by the Rust client.

---

## 59. Three Different Continuity Contracts

The architecture requires careful distinction
between three forms of continuity.

### Exchange financial continuity

```text
Did the Source receive or recover the applicable
native exchange observations?
```

### Router publication continuity

```text
Did the consumer receive the applicable population
of accepted Router publications?
```

### Transport delivery continuity

```text
Did the subscription receive every applicable
protocol message in order?
```

A stream may satisfy transport continuity while
reporting unverified exchange coverage.

For example:

```text
Exchange gap occurs.

Source reports unverified coverage.

Router publishes subsequent accepted observations.

Unix client receives all applicable frames.
```

The transport can be functioning correctly while
financial coverage remains incomplete.

Do not represent a healthy socket connection as
proof of financial correctness.

---

## 60. Subscription Termination

The protocol represents explicit termination through:

```rust
pub struct SubscriptionEnd {
    pub reason: String,
}
```

Applicable projected Router termination reasons
include:

```text
consumer_capacity

producer_revoked

router_shutdown

router_dropped
```

The streaming adapter can additionally report:

```text
finite_input_complete

publication_too_large

connection_queue_capacity
```

The current terminal representation uses a textual
reason.

It does not provide a complete durable resumption
position or structured financial recovery plan.

A terminal reason explains why the current
subscription stopped.

It does not independently provide the information
required to reconstruct everything that was missed.

---

## 61. Terminal Integrity Evidence

The Router can retain applicable terminal integrity
evidence when financial processing fails.

For example:

```text
Derived financial processor detects discontinuity.

Processor captures the applicable conclusion.

Router terminates affected delivery.

Consumer receives terminal integrity information.

Subscription ends.
```

This can preserve the financial explanation even
when ordinary queued market publications are
discarded during termination.

Relevant failures may include:

- Ordering discontinuity.
- Depth continuity failure.
- Conversion integrity failure.
- Producer revocation.
- Integrity queue exhaustion.

The applicable integrity summary remains bounded.

However, transport failure may prevent that final
summary or End message from reaching the client.

The existence of terminal metadata does not
guarantee its delivery after socket failure.

---

## 62. Server Backpressure

The server maintains a shared encoded-byte budget
for every connection.

```text
subscriber_queue_bytes
```

Multiple subscriptions compete for that connection
budget.

For example:

```text
Connection budget
├── Trade publication frames
├── Depth publication frames
└── Derived publication frames
```

The budget is not independently allocated in full
to each subscription.

The server serializes a projected message and
attempts to reserve its encoded payload size.

A frame retains its reservation until destruction,
including during socket writing.

If the reservation cannot be obtained, the worker
attempts to produce an explicit terminal frame.

The subscription does not silently skip the
unadmitted financial publication and continue.

---

## 63. Reserved Terminal Delivery

The server provides a small reserved terminal
delivery mechanism outside the ordinary encoded
data budget.

This allows an affected worker to communicate:

```text
connection_queue_capacity
```

even when ordinary payload capacity has been
exhausted.

The reserve is bounded by the active subscription
population.

It is not an unlimited exception to the connection
resource policy.

Delivery still depends on the socket being
operational.

If the socket cannot make progress, the writer
deadline can terminate the entire connection.

---

## 64. Oversized Financial Publications

The streaming protocol does not fragment financial
publications across multiple protocol frames.

The adapter applies preliminary record and depth
operation bounds using:

```rust
(max_frame_bytes / 512).min(16384)
```

The resulting complete protocol envelope then
passes actual encoding and structural validation.

If the financial publication cannot be represented
within the applicable limits, the subscription
attempts to terminate with:

```text
publication_too_large
```

The current implementation does not silently
truncate individual financial records or depth
operation arrays.

### Operational consequence

A large valid internal Router publication may be
incompatible with the external transport limits.

The current default maximum frame size is 1 MiB.

The preliminary record or operation count at that
default is 2048.

Actual admissibility can be lower because of:

- Financial record size.
- Conversion provenance size.
- Integrity evidence size.
- CBOR total-item limits.
- Nested structure limits.

A frame size setting alone does not establish
compatibility with every valid upstream publication.

---

## 65. Server Read And Write Deadlines

The streaming session distinguishes connection
idleness from incomplete frame reception.

After negotiation, an idle connection may wait
without receiving a control command.

This supports a consumer that continuously reads
financial publications without sending commands.

Once the first byte of a new frame arrives, the
applicable partial-frame deadline begins.

The server also enforces bounded socket writes.

For example:

```text
Client stops reading.

Server attempts to write a publication.

Socket output becomes blocked.

Write deadline expires.

Connection terminates.
```

This prevents an indefinitely blocked external
socket from retaining normal transport execution
ownership.

---

## 66. Connection-Level Failure Isolation

Subscriptions on one connection share one writer.

Therefore, a blocked writer affects every
subscription using that connection.

Conceptually:

```text
Connection A
├── BTC trades
├── BTC depth
└── ETH trades

Connection B
└── Independent Derived stream
```

If connection A cannot make socket progress, all
its subscriptions may be terminated.

Connection B has an independent transport owner.

Internal processing consumers also do not depend
on connection A's socket writer.

The architecture therefore provides primarily:

```text
Connection-level transport isolation
```

Some subscription-specific capacity failures can
terminate only the affected subscription.

A transport-level connection failure remains a
shared failure boundary for every subscription
on that connection.

---

## 67. Unsubscription

The client can explicitly request:

```rust
Unsubscribe {
    subscription_id,
}
```

The server:

1. Removes the active subscription worker.
2. Cancels the worker.
3. Waits for its termination.
4. Releases the applicable Router subscription owner.
5. Returns `Unsubscribed`.

Previously queued frames associated with a removed
subscription are suppressed.

The server does not intentionally deliver additional
subscription frames after the unsubscription response.

The corresponding demand ownership is released.

The application may subsequently retire an
OnDemand stream if no other applicable demand
root requires it.

Other consumers of shared dependencies retain
their independent ownership.

---

## 68. Connection Cleanup

When a transport connection ends, the session
cancels its remaining subscription workers.

Their Router ownership is released.

Applicable connection and subscription metrics
are updated through lifetime guards.

The frame-reading task is also terminated.

The server does not intentionally leave financial
demand owners active merely because their external
socket has disappeared.

This integrates consumer connection lifetime with
the existing demand-based execution architecture.

Connection cleanup does not imply immediate physical
exchange disconnection.

The application remains responsible for determining
which streams and dependencies are still required.

---

## 69. Server Shutdown

The server exposes:

```rust
shutdown().await
```

Shutdown requests termination of the listener's
owned session population.

The server uses a bounded shutdown deadline.

If the sessions do not complete within that deadline,
their tasks are aborted and joined.

The server returns an error for the applicable
transport shutdown timeout.

The socket guard subsequently attempts to remove
only the owned endpoint instance.

This maintains the distinction between:

```text
Shutdown requested

Transport sessions terminated

Transport cleanup completed
```

The Live application owns the broader shutdown
sequence involving financial acquisition, Router,
processing and other runtime services.

---

## 70. Streaming Configuration Defaults

The optional streaming configuration is:

```toml
[publication.streaming]
max_subscriptions = 64
max_frame_bytes = 1048576
pending_commands = 32
handshake_timeout_ms = 5000
read_timeout_ms = 300000
write_timeout_ms = 5000
shutdown_timeout_ms = 3000
```

Current defaults:

| Field | Default |
|---|---:|
| max_subscriptions | 64 |
| max_frame_bytes | 1 MiB |
| pending_commands | 32 |
| handshake_timeout_ms | 5000 |
| read_timeout_ms | 300000 |
| write_timeout_ms | 5000 |
| shutdown_timeout_ms | 3000 |

The configuration also establishes applicable
validation bounds.

For example:

- Positive connection capacity.
- Positive subscription capacity.
- Maximum 1024 subscriptions per connection.
- Maximum 1024 pending commands.
- Absolute frame ceiling of 16 MiB.
- Frame size not exceeding the encoded queue budget.
- Positive bounded communication deadlines.

These values describe local streaming resources.

They do not establish a global server resource
allocation policy.

---

## 71. Server Memory Accounting

The current server byte budget measures encoded
CBOR payload bytes.

It does not measure complete process memory.

Additional retained resources include:

- Frame length prefixes.
- Queue and task metadata.
- Socket buffers.
- Decoded control commands.
- Router delivery handles.
- Projected portable financial structures.
- Serialization buffers.
- Reserved terminal frames.
- Integrity snapshot summaries.

Each active worker may retain an applicable Router
delivery and projected or encoded work while
preparing its next frame.

The server frame channel is additionally bounded
by the configured subscription count.

### Architectural significance

The encoded queue budget is useful and explicit.

It must not be advertised as the maximum total
memory attributable to external publication.

Future global resource management should account
for the additional resource categories without
replacing the existing local queue controls.

---

## 72. Standalone Rust Client

The principal external client owner is:

```rust
MarketForgeStreamClient
```

Relevant implementation:

```text
streaming/client/connection.rs
streaming/client/subscription.rs
```

The client provides asynchronous operations for:

```rust
connect_unix(...)

list_streams(...)

describe_stream(...)

subscribe(...)

ping()

close()
```

A subscription exposes:

```rust
recv()

close()

queued_payload_bytes()
```

The client does not directly participate in the
financial acquisition infrastructure.

Its responsibilities are protocol communication,
delivery validation and consumer-side resource
ownership.

---

## 73. Client Configuration

The client exposes:

```rust
pub struct ClientOptions {
    pub max_frame_bytes: usize,
    pub max_subscriptions: usize,
    pub subscription_queue_messages: usize,
    pub subscription_queue_bytes: usize,
    pub max_pending_requests: usize,
    pub request_timeout: Duration,
    pub write_timeout: Duration,
}
```

Current defaults:

| Field | Default |
|---|---:|
| max_frame_bytes | 1 MiB |
| max_subscriptions | 64 |
| subscription_queue_messages | 64 |
| subscription_queue_bytes | 1 MiB |
| max_pending_requests | 32 |
| request_timeout | 5 seconds |
| write_timeout | 5 seconds |

These settings are independent of server
configuration.

In particular:

```text
Server encoded connection queue:
    subscriber_queue_bytes

Client decoded subscription queue:
    subscription_queue_bytes
```

These represent different retained resources.

The client and server do not currently negotiate
their complete resource settings.

Operators and consumer developers must establish
compatible limits.

---

## 74. Client Connection Establishment

The client connects through:

```rust
MarketForgeStreamClient::connect_unix(
    path,
    options,
)
.await
```

The connection process performs:

```text
Validate client options
          ↓
Connect Unix socket
          ↓
Send Hello
          ↓
Receive Welcome
          ↓
Validate negotiated version and schema
          ↓
Construct shared connection owner
          ↓
Start asynchronous session task
```

Connection establishment, handshake writing and
handshake response reception use applicable
deadlines.

A successful connection does not independently
subscribe to any financial stream.

Discovery and subscription remain explicit
consumer operations.

---

## 75. Shared Client Ownership

The Rust client is cloneable.

Its underlying connection owner is retained through:

```rust
Arc<Inner>
```

Multiple client handles can therefore share the
same connection.

For example:

```text
Rust application
├── Discovery task
├── Trade subscription task
└── Depth subscription task
        │
        ▼
Shared MarketForgeStreamClient
        │
        ▼
One Unix connection
```

A Subscription also retains shared connection
ownership.

Dropping one client handle does not automatically
terminate active subscriptions that still own
the underlying connection.

Explicitly closing the client requests termination
of the shared connection.

This is an important distinction for downstream
applications using multiple concurrent tasks.

---

## 76. Client Control Request Correlation

The client maintains a bounded pending-request map.

Applicable control requests receive distinct
request identities.

Responses must correspond to a retained pending
request.

Conceptually:

```text
Request 2:
    ListStreams

Request 3:
    DescribeStream

Request 4:
    Subscribe
```

The connection task correlates each response with
its corresponding caller.

Unknown response identities are treated as protocol
errors.

The client maintains request deadlines.

The current session periodically checks pending
request expiration using a 50-millisecond ticker.

A pending request expiration can terminate the
complete shared connection.

This prevents indefinitely retained correlation
state.

---

## 77. Client Subscription Lifecycle

The client allocates its own increasing subscription
identities.

Before sending a subscription request, it constructs:

- Local subscription receiver.
- Local message sender.
- Terminal error storage.
- Retained payload accounting.
- Expected subscription sequence.
- Expected Router sequence.
- Expected runtime generation.

The local subscription is registered with the
connection owner before the request is transmitted.

The consumer receives its Subscription handle after
the applicable acceptance response.

The client validates that the response refers to
the expected subscription identity.

The local subscription guard also participates in
cleanup when an in-progress subscription future
is cancelled.

---

## 78. Receiving Financial Messages

A consumer receives messages through:

```rust
subscription.recv().await
```

The result is conceptually:

```rust
Result<Option<StreamMessage>, ClientError>
```

The consumer may receive:

```rust
StreamMessage::Publication(...)

StreamMessage::IntegritySnapshot(...)

StreamMessage::IntegrityUpdate(...)

StreamMessage::End(...)
```

An explicit End message establishes the protocol
termination boundary.

Subsequent calls return no additional messages.

Unexpected closure without an applicable End
is reported as an error.

This distinction allows consumers to distinguish
explicit protocol completion from lost transport
continuity.

---

## 79. Cancellation-Safe Receive

Socket framing belongs to the dedicated connection
reader task.

An individual Subscription receives already decoded
messages through its local channel.

This allows a consumer to cancel its current
`recv()` future without interrupting the underlying
socket frame halfway through decoding.

For example:

```rust
tokio::select! {
    message = subscription.recv() => {
        // Handle financial message.
    }

    _ = shutdown_signal => {
        // Stop consumer execution.
    }
}
```

Cancelling a receive does not inherently cancel
the corresponding subscription.

The existing queue remains owned by the Subscription
until its applicable closure or destruction.

This is important for external applications
combining financial consumption with their own
asynchronous lifecycle.

---

## 80. Client Payload Accounting

The standalone client maintains a structural
retained-payload charge.

Relevant implementation:

```text
streaming/protocol/accounting.rs
```

The principal accounting operation is:

```rust
retained_charge(...)
```

The accounting includes applicable:

- Inline `StreamMessage` storage.
- String allocation capacities.
- Vector allocation capacities.
- Inline vector element storage.
- Nested owned allocations.
- Financial provenance.
- Integrity evidence.
- Conversion references.

Checked arithmetic prevents accounting overflow.

The implementation avoids charging inline fields
twice merely because they also appear within
a containing allocation.

The charge represents application-owned Rust
payload storage.

It is not an estimate of allocator metadata,
Tokio channel overhead or complete process RSS.

---

## 81. Client Queue Reservation

Each queued client message retains a reservation.

Conceptually:

```text
Decode financial message
          ↓
Calculate retained payload charge
          ↓
Reserve subscription byte capacity
          ↓
Attempt bounded queue insertion
          ↓
Consumer receives or discards message
          ↓
Release reservation
```

The reservation is released when the associated
queued message is destroyed.

This includes applicable:

- Successful receipt.
- Failed queue insertion.
- Receiver destruction.
- Explicit subscription closure.
- Cleanup after connection failure.

The consumer can inspect the retained local
payload charge through:

```rust
subscription.queued_payload_bytes()
```

Once a message has been returned to the consumer,
its subsequent application-owned memory is no
longer included in the subscription queue charge.

---

## 82. Client Backpressure

The client maintains independent per-subscription
message and byte limits.

For example:

```text
Server publishes continuously.

Client application stops consuming.

Local subscription queue fills.
```

The client does not intentionally block the shared
connection reader indefinitely waiting for that
consumer to catch up.

Instead, it:

1. Establishes a local capacity failure.
2. Removes the affected local subscription.
3. Requests server-side unsubscription.
4. Allows already queued messages to be drained.
5. Reports the applicable capacity error.

This can isolate a slow local subscription from
other subscriptions sharing the connection.

However, cleanup itself must remain within the
connection's pending-request and command capacity.

If the cleanup cannot be safely admitted, the
shared connection may also be terminated.

---

## 83. Client Error Representation

The current client error model includes:

```rust
pub enum ClientError {
    ConnectionLost(String),
    Protocol(String),
    Rejected(String),
    Capacity,
    Timeout,
    Closed,
}
```

These distinguish:

- Transport connection failure.
- Invalid protocol behavior.
- Server request rejection.
- Local resource exhaustion.
- Request timeout.
- Closed client ownership.

The client does not automatically convert these
failures into successful resumed consumption.

A downstream application must explicitly establish
its desired recovery behavior.

The current error model is primarily operational.

It does not provide a complete durable financial
recovery cursor or missing-interval manifest.

---

## 84. Subscription Drop And Cleanup

The Rust Subscription supports explicit asynchronous
closure.

It also implements bounded cleanup when dropped.

Dropping a Subscription attempts to enqueue a
release command to the shared connection owner.

If the cleanup command cannot be admitted, the
client requests connection shutdown.

Conceptually:

```text
Subscription dropped
          ↓
Attempt bounded release command
          │
          ├── Success
          │       Unsubscribe
          │
          └── Failure
                  Close shared connection
```

The implementation does not create an unbounded
background cleanup task for every dropped
subscription.

It does not block the destructor while waiting for
asynchronous socket communication.

The current design prefers conservative cleanup
over retaining inaccessible demand ownership.

---

## 85. Confirmed Limitation: Client Automatic Reconnection

The standalone Rust client does not automatically
reconnect after a connection failure.

The module explicitly describes itself as a
bounded live-tail client without implicit reconnect
or resume behavior.

The consumer can establish another connection
through:

```rust
MarketForgeStreamClient::connect_unix(...)
```

and recreate the required subscriptions.

However, the new subscription establishes a new
live-tail boundary.

It does not resume from the previous Router or
subscription position.

For example:

```text
Previous connection receives publications through 1000.

Connection fails.

MarketForge continues publishing.

New connection subscribes.

First received publication is 1050.
```

The client does not automatically retrieve
publications 1001–1049.

Those observations remain missing from the
consumer's local history unless another applicable
recovery mechanism supplies them.

---

## 86. Reconnection Is Not Financial Resumption

Future consumer recovery must distinguish:

```text
Socket reconnect

Subscription restoration

Financial continuity restoration
```

These are different operations.

A successful socket reconnect establishes
transport connectivity.

A successful subscription establishes a new
runtime demand owner.

Neither independently establishes that previously
missed financial observations have been recovered.

This is especially important for:

- Stateful financial indicators.
- Stateful order-book analytics.
- Incremental statistical calculations.
- ML feature windows.
- Trading applications.
- Future Spectra consumers.

A stateful consumer cannot necessarily discard
the missing interval and continue using its
previous analytical state.

The current client correctly avoids silently
claiming that capability.

---

## 87. Client Reader Deadline Limitation

The established client connection reader uses:

```rust
read_frame(...)
```

rather than:

```rust
read_frame_with_deadline(...)
```

The server's post-handshake reader explicitly
supports a partial-frame assembly deadline.

The client reader does not currently apply the
equivalent partial-frame deadline after negotiation.

Consequently, a connection that delivers the
beginning of a frame and then ceases progress
can leave its reader awaiting the remainder.

Outstanding control request deadlines or explicit
client shutdown may subsequently terminate the
connection.

However, a purely passive consumer with no
outstanding control requests does not have an
equivalent automatic partial-frame timeout through
this reader path.

### Recommended remaining work

Establish a bounded client partial-frame deadline
while preserving legitimate idle live-tail
consumption.

Do not interpret an inactive financial market as
a failed transport merely because no frame has
arrived recently.

---

## 88. Ping And Pong

The current protocol supports explicit:

```text
Ping

Pong
```

The Rust client exposes:

```rust
client.ping().await
```

This allows an application to test applicable
control-plane communication over the financial
socket.

However, Ping does not establish:

- Financial Source readiness.
- Exchange connection health.
- Order-book synchronization.
- Complete market coverage.
- Successful application consumption.

The current client does not implement an automatic
periodic heartbeat and reconnection service.

Consumer connection supervision remains an
outstanding higher-level integration responsibility.

---

## 89. Client Continuity Validation Scope

The Rust client validates applicable:

- Protocol and schema versions.
- Envelope addressing.
- Control request correlation.
- Subscription sequence progression.
- Requested stream identity.
- Router publication sequence progression.
- Runtime generation consistency.
- Initial integrity-snapshot expectations.

These checks protect the transport consumption
contract.

However, the client does not independently repeat
the complete upstream financial validation.

It does not reconstruct:

- Native trade deduplication state.
- Exchange-specific trade recovery.
- Authoritative native sequence policies.
- Full order-book state.
- Conversion arithmetic.
- Complete integrity evidence history.

The client also does not enforce consecutive
Router-global integrity revisions.

Such a requirement would be inappropriate because
unrelated Sources can advance the global revision.

If stronger observation-order validation becomes
necessary, it must respect the actual scoped
integrity contract rather than require false
global consecutiveness.

---

## 90. Confirmed Issue: Unknown Trade Side Projection

The canonical trade model contains:

```rust
TradeSide::Unknown
```

The streaming projection converts that variant
into:

```text
unknown
```

However, the portable protocol validator currently
accepts only:

```text
buy

sell
```

for a trade side.

This establishes an inconsistency between the
projection and wire-validation contracts.

### Conditional consequence

If a canonical trade containing `TradeSide::Unknown`
reaches this projection path, the resulting message
fails portable protocol validation.

The server's general encoding-failure handling can
then classify the failed publication as:

```text
publication_too_large
```

even though the actual problem is an incompatible
trade-side value.

No actual production Source emitting such a trade
was demonstrated during this review.

The affected state may currently be prevented by
upstream financial validation.

Nevertheless, the portable representation and
validator should agree on their supported semantics.

### Recommended remaining work

Determine whether unknown aggressor-side observations
are intentionally unsupported by Live.

Then establish one consistent contract across:

```text
Canonical financial representation

Source acceptance

Portable projection

Protocol validation
```

Do not fabricate a buy or sell side for an
observation whose actual aggressor side is unknown.

---

## 91. Confirmed Issue: Encoding Failure Classification

The subscription worker converts a general
`encode(...)` failure into the terminal reason:

```text
publication_too_large
```

The codec can fail for reasons other than actual
payload size.

Applicable possibilities include:

- Unsupported representation.
- Invalid financial field representation.
- Structural preflight failure.
- Model validation failure.
- Excessive nesting or collection population.

Consequently:

```text
Encoding failed
```

is currently broader than:

```text
Publication exceeded its byte limit
```

The worker remains conservative because it does
not silently continue with a partially encoded
financial publication.

However, its terminal diagnostics can obscure
the underlying problem.

### Recommended remaining work

Preserve meaningful failure classification through
the existing transport termination path.

Distinguish at least:

- Actual frame capacity exhaustion.
- Unsupported protocol representation.
- Invalid financial projection.

Do not weaken validation merely to avoid terminating
an incompatible publication.

---

## 92. Potential Subscription Worker Termination Gap

The normal subscription worker communicates
termination through a queued terminal frame.

The connection session removes the worker when
that terminal frame has been written.

However, subscription worker tasks are retained
inside the session's subscription map rather than
independently supervised through its `JoinSet`.

Some internal worker paths can exit without
successfully queuing an End frame.

For example:

- Router delivery unexpectedly ends.
- Terminal frame construction fails.
- Subscription sequence identity is exhausted.
- The frame delivery channel becomes unavailable.

Several of these paths may occur only during
broader connection teardown or exceptional
conditions.

No ordinary production-path hanging subscription
was demonstrated.

Nevertheless, the session should have a verified
contract for unexpectedly completed subscription
workers.

### Recommended verification

Establish that every worker exit either:

- Produces the applicable terminal subscription
  boundary.
- Removes the corresponding active session owner.
- Or terminates the complete connection.

The session should not indefinitely retain a
completed worker as an apparently active
subscription.

---

## 93. Client Aggregate Resource Boundaries

The current client queue budget applies independently
to each subscription.

The default configuration allows:

```text
64 subscriptions

1 MiB retained payload charge per subscription
```

This permits up to 64 MiB of accounted subscription
payload storage, excluding other retained resources.

Additional memory can exist in:

- Decoded connection-reader frames.
- Pending control requests.
- Subscription channel metadata.
- Decoder input buffers.
- Intermediate CBOR structures.
- Application-owned messages.
- Other external application state.

The connection reader uses its own bounded channel
with capacity associated with `max_pending_requests`.

That channel is not covered by each subscription's
retained-payload counter.

The existing implementation is bounded by several
local mechanisms.

It does not provide a single authoritative
connection-wide decoded-memory reservation.

This distinction should remain explicit when
evaluating high-volume consumers.

---

## 94. Server And Client Resource Compatibility

The server and client apply different resource
accounting models.

```text
Server:
    Encoded CBOR publication payload

Client:
    Decoded Rust-owned payload representation
```

A financial publication that fits into the server's
encoded frame budget can require considerably more
decoded client memory.

For example, a publication containing many nested
financial records and provenance structures may
fit into an accepted CBOR frame but exceed the
client's local subscription payload budget.

The client then correctly reports capacity
exhaustion.

However, operators must not assume that:

```text
max_frame_bytes = subscription_queue_bytes
```

establishes automatic resource compatibility.

Representative financial publications should be
measured using both accounting contracts.

---

## 95. Streaming Metrics

The existing server integrates with:

```rust
PublicationMetrics
```

Applicable observations include:

- Connection openings.
- Connection closures.
- Subscription openings.
- Subscription closures.
- Encoded queue additions.
- Encoded queue removals.
- Queue overflow.
- Frame-capacity failure.
- Socket-write failure.
- Written frame bytes.
- Queued financial event counts.
- Publication preparation latency.

These metrics observe the applicable streaming
execution boundaries.

They do not independently measure:

- External financial calculation completion.
- Client application processing latency.
- Durable consumer persistence.
- End-to-end exchange-to-consumer latency.
- Complete consumer process memory.

For example, the inspected publication latency
observation begins after receiving the applicable
Router message and covers preparation and queue
admission work.

It is not a complete exchange-origin-to-consumer
processing latency measurement.

The broader metrics architecture will be examined
in document 18.

---

## 96. Live Application Integration

The running application constructs the Unix server
using the already established StreamRouter.

Conceptually:

```text
Validated Live configuration
           ↓
Stream registry
           ↓
Demand registry
           ↓
StreamRouter
           ↓
Processing service
           ↓
UnixStreamingServer::bind
           ↓
Application lifecycle execution
```

The server becomes part of the owned Live runtime.

Its connection and subscription demand changes
are observed by the existing application
reconciliation mechanism.

The external client does not need to start
individual exchange components manually.

The application remains the authority for:

- Source activation.
- Derived activation.
- Dependency readiness.
- Runtime generation allocation.
- Producer attachment.
- Shutdown coordination.

The streaming subsystem should continue consuming
these existing services rather than implementing
parallel lifecycle management.

---

## 97. Existing Rust Consumer Integration

An external Rust application can depend on the
existing Engine package with only the required
stream-client feature.

For example, within an external Cargo project:

```toml
[dependencies]
marketforge-engine = {
    path = "../marketforge/engine",
    default-features = false,
    features = ["stream-client"]
}

tokio = {
    version = "1",
    features = ["macros", "rt-multi-thread"]
}
```

The relative path is illustrative and depends
on the consumer's workspace layout.

An example consumer using the current interface:

```rust
use marketforge_engine::client::streaming::{
    ClientOptions,
    MarketForgeStreamClient,
    PageRequest,
    StreamMessage,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = MarketForgeStreamClient::connect_unix(
        "data/.live/marketforge-data.sock",
        ClientOptions::default(),
    )
    .await?;

    let page = client
        .list_streams(PageRequest {
            after: None,
            limit: 128,
        })
        .await?;

    for stream in page.streams {
        println!("{}", stream.stream_id);
    }

    let mut subscription = client
        .subscribe("example_stream")
        .await?;

    while let Some(message) = subscription.recv().await? {
        match message {
            StreamMessage::Publication(publication) => {
                println!(
                    "{}: {} records",
                    publication.router_sequence,
                    publication.records.len(),
                );
            }

            StreamMessage::IntegritySnapshot(snapshot) => {
                println!(
                    "Initial integrity revision: {}",
                    snapshot.revision,
                );
            }

            StreamMessage::IntegrityUpdate(update) => {
                println!(
                    "Integrity revision: {}",
                    update.revision,
                );
            }

            StreamMessage::End(end) => {
                println!("Subscription ended: {}", end.reason);
                break;
            }
        }
    }

    subscription.close().await?;
    client.close().await?;

    Ok(())
}
```

The stream identity must refer to an existing
available financial definition.

The example illustrates the inspected public
interface.

It was not compiled or executed during this review.

---

## 98. Confirmed Repository Issue: Missing Consumer Example

The inspected Cargo manifest declares:

```toml
[[example]]
name = "stream-consumer"
path = "../examples/engine/live/stream-consumer.rs"
required-features = ["stream-client"]
```

The existing consumption documentation also refers
to that example.

However, the declared example file is absent from
the inspected repository tree.

Consequently, the documented example cannot be
assumed to be available in a fresh checkout of
this revision.

The corresponding Cargo target points to an
unavailable source file.

### Recommended remaining work

Restore a tracked consumer example at the
appropriate repository location.

Alternatively, update the Cargo manifest and
documentation to match an intentionally relocated
example.

The example should demonstrate:

- Connection establishment.
- Stream discovery.
- Subscription.
- Integrity handling.
- Financial publication handling.
- Explicit termination.
- Clean resource release.
- Current external depth limitations.

Do not document a runnable integration example
without maintaining its actual source.

---

## 99. Other Programming Language Consumers

The protocol representation is independent of
internal Rust object layout.

A future consumer could therefore be implemented
using another language with:

- Unix socket support.
- CBOR support.
- Exact integer handling.
- Appropriate decimal arithmetic.
- MarketForge protocol validation.

Potential consumers include:

```text
Python

C++

Go

Java

JavaScript
```

However, the inspected implementation provides the
standalone Rust client.

It does not establish maintained production client
libraries for all these languages.

### Recommended architectural approach

Reuse the existing portable protocol.

Do not create an unrelated financial delivery
schema for each consumer language.

Language-specific clients should preserve:

- Exact financial values.
- Subscription continuity.
- Runtime generation boundaries.
- Native financial identity.
- Integrity evidence.
- Derived provenance.
- Explicit termination.

---

## 100. Python Integration Status

A Python consumer could be developed against the
existing Unix socket and CBOR protocol.

Possible future interfaces include:

```text
Native Python asynchronous client

Python bindings around the existing Rust client

Higher-level financial consumption API
```

These are possible architectural directions.

They are not existing implemented capabilities
established by the inspected streaming source.

The current Forge orchestration layer should not
become mandatory for ordinary Live financial
publication.

Future Python integration should remain a consumer
of the existing Live runtime.

It should not independently reproduce the
exchange acquisition and financial integrity
infrastructure.

---

## 101. Network Transport Limitations

The current implemented external financial transport
is a Unix domain socket.

It does not provide a native:

```text
TCP streaming server

WebSocket streaming server

HTTP financial streaming endpoint

TLS streaming transport

Distributed message broker
```

The session implementation is separated from the
Unix adapter and accepts asynchronous read and
write halves.

This provides a useful architectural foundation
for future additional transports.

However, adding another transport requires more
than changing the socket type.

A remote transport would require consideration of:

- Authentication.
- Authorization.
- Encryption.
- Connection admission.
- Remote backpressure.
- Failure isolation.
- Protocol compatibility.
- Deployment policy.

Remote financial streaming is not a prerequisite
for completing the current local Live milestone
unless an actual operational requirement demands it.

---

## 102. Finite Replay Restrictions

The current Router includes internal finite-replay
producer support.

However, live observer subscriptions explicitly
reject applicable finite-replay Source bindings.

The check also considers relevant reference
dependencies.

If a finite-replay producer is attached after
live subscription registration, the applicable
live observers are retired.

This prevents synthetic or finite replay data
from silently entering an external subscription
that claims live-tail semantics.

The transport adapter also recognizes the internal
`ReplayComplete` publication representation and
can project it into a terminal message.

That mapping does not establish a supported
external replay service.

The current protocol exposes no command for
requesting a finite replay interval.

---

## 103. Durable Delivery Is Not Implemented

The current streaming subsystem is an in-memory
delivery mechanism.

Its publication positions are runtime-local.

It does not expose:

- Durable consumer offsets.
- Persistent subscription checkpoints.
- Consumer acknowledgment-based retention.
- Replay from committed recording positions.
- Exactly-once consumer processing.
- Persistent delivery queues.
- Historical interval retrieval.

A successful socket write establishes that the
applicable write operation completed.

It does not establish that:

- The consumer decoded the publication.
- The consumer applied the financial event.
- The consumer persisted its state.
- The financial observation was durably recorded.

The future durable recording architecture must
establish its own authoritative position model.

Do not reinterpret existing Router or subscription
sequences as durable recording identities.

---

## 104. Relationship With Financial Recording

The current architecture contains separate:

```text
External streaming

Financial recording
```

Both are potential consumers of accepted Router
publications.

However, automatic Live recording is not
currently integrated, as established in document 13.

Conceptually, the intended responsibility separation
is:

```text
StreamRouter
    │
    ├── External streaming
    │       Bounded low-latency delivery
    │
    └── Financial recording
            Durable financial history
```

The external socket queue should not become
the authoritative historical recording store.

The recorder should not depend on an external
client maintaining continuous subscription
connectivity.

A slow external consumer must not automatically
prevent independent financial persistence once
the recorder is correctly integrated.

The exact recording admission and delivery
contract remains outstanding work.

---

## 105. Relationship With Future Bootstrap

Bootstrap has a separate planned architectural
responsibility.

The existing external streaming interface cannot
currently provide general Bootstrap initialization.

It supplies:

```text
Current live-tail observations

Applicable financial integrity evidence
```

Bootstrap will require a coherent historical and
continuous financial state boundary.

The previously established future architecture
distinguishes:

```text
Historical Pipeline
    Historical financial preparation

Live recording
    Durable recent financial history

Live runtime
    Current financial execution and retained tail

Bootstrap
    Historical preparation coordination and reconciliation
```

The current socket transport should not
independently become responsible for:

- Historical acquisition.
- PostgreSQL history export.
- Historical normalization.
- Historical Merge and Convert execution.
- Multi-stage reconciliation.
- Resource allocation for historical workloads.

Those responsibilities belong to the corresponding
existing or planned authorities.

---

## 106. Future Stateful Consumer Initialization

Consider a future analytical application requiring
one hour of continuous financial history.

The current behavior is:

```text
Consumer connects
       ↓
Consumer subscribes
       ↓
Consumer receives new financial observations
```

The consumer does not automatically receive the
preceding hour.

A future stateful initialization workflow may need:

```text
Identify required financial coverage
                 ↓
Prepare historical data
                 ↓
Include recorded recent Live history
                 ↓
Reconcile with applicable retained Live tail
                 ↓
Establish an authoritative handoff position
                 ↓
Initialize consumer state
                 ↓
Continue live consumption
```

This describes a future integration requirement.

It is not the inspected current implementation.

The detailed protocol between Bootstrap, Live and
external consumers remains an architectural
development task.

---

## 107. Future External Order-Book Initialization

Complete external book consumption does not
necessarily require general historical Bootstrap.

A consumer may need only an authoritative current
book and a continuous subsequent update stream.

For example:

```text
Consumer subscribes to depth
             ↓
Establish authoritative current book baseline
             ↓
Identify corresponding financial position
             ↓
Deliver subsequent applicable deltas
```

This is a more specific requirement than initializing
an analytical application using hours of historical
financial data.

The existing internal CurrentBookHandoff provides
a useful starting point.

Future external initialization should establish:

- Exact financial instrument identity.
- Current runtime generation.
- Current Source generation.
- Current book generation.
- Authoritative level population.
- Retained coverage limitations.
- Native sequence baseline.
- Subscription handoff position.
- Snapshot and delta ordering.
- Explicit invalidation behavior.

The snapshot boundary and subsequent delta boundary
must be coherent.

Do not merely expose a separately obtained snapshot
without establishing its relationship to the live
delta stream.

---

## 108. Future Protocol Evolution

The current portable protocol is version 1.

Its capabilities intentionally declare snapshot
omission and live-tail delivery.

Adding full-book initialization or durable
resumption may change the external financial
contract.

Potential future capabilities could include:

```text
Full book initialization

Snapshot and delta handoff

Durable replay

Explicit resume positions

Bootstrap preparation status

Verified continuous handoff
```

These names are illustrative future concepts.

No specific future protocol names or version
numbers are established by this review.

The appropriate protocol evolution should preserve
existing compatibility where practical.

Do not silently change a v1 message's financial
meaning while continuing to advertise the previous
contract.

---

## 109. Existing Verification Infrastructure

The current repository defines Cargo test targets:

```text
stream_protocol

stream_client

stream_transport

stream_performance
```

Relevant test files:

```text
engine/tests/live/streaming/protocol.rs

engine/tests/live/streaming/client.rs

engine/tests/live/streaming/transport.rs

engine/tests/live/streaming/performance.rs
```

The tests cover applicable:

- Portable financial representations.
- CBOR validation.
- Exact decimal preservation.
- Protocol framing.
- Unix socket lifecycle.
- Multiple subscriptions.
- Financial provenance.
- Integrity observation.
- Capacity failure.
- Connection shutdown.
- Client cancellation.
- Derived financial integration.

The existence of these tests establishes substantial
verification infrastructure.

It does not establish fresh passing results for
the inspected revision.

---

## 110. Protocol Verification

Existing protocol tests include:

```text
versioned_cbor_roundtrip_and_hostile_lengths

fragmented_frames_multiple_messages_and_mid_frame_eof

exact_decimal_and_optional_fields_roundtrip
```

These exercise important communication contracts.

For example:

```text
One protocol frame is delivered in multiple
socket fragments.

The reader must reconstruct the original envelope.
```

An EOF during the frame must remain distinguishable
from a clean boundary between complete frames.

The financial representation tests also establish
expected exact decimal and optional field behavior.

Future protocol extensions should preserve these
existing verification foundations.

---

## 111. Client Verification

Existing standalone client tests include:

```text
malformed_server_and_unexpected_eof_are_errors

cancelled_subscribe_sends_bounded_cleanup
```

The client implementation also contains unit tests
covering applicable:

- Payload reservation release.
- Failed queue insertion.
- Receiver destruction.
- Cancelled receive.
- Full cleanup command channel.
- Valid queued-message draining after failure.
- Local resource ownership.

These tests are particularly important because
the client manages multiple asynchronous ownership
boundaries.

A cancellation must not leave an inaccessible
external financial demand owner indefinitely
registered in Live.

---

## 112. Source, Merge And Convert Integration Verification

One of the principal transport integration tests is:

```text
source_merge_convert_real_socket_integrity_and_reference_witness
```

The existing test architecture exercises:

```text
Actual SourceProcessor

Actual StreamRouter

Production Merge implementation

Production Convert implementation

Actual Unix streaming server

Actual Rust streaming client
```

The exchange input is normalized test data.

It is not an actual public exchange acquisition
session.

This is valuable integration coverage because
it does not merely test isolated serialized
financial structures.

It verifies the existing financial processing
and consumer delivery architecture together.

No historical dataset is required by this
particular transport test.

---

## 113. Existing Integrity Integration Tests

Representative tests include:

```text
authoritative_source_processor_gap_without_accepted_data_reaches_socket

split_publication_keeps_one_evidence_identity_and_bounded_history

recovered_records_reference_review_without_claiming_complete_history

integrity_only_observation_does_not_advance_watermarks_or_reference_state

terminal_processing_discontinuity_survives_queue_discard

rejected_market_ack_retains_observed_gap_through_terminal_slot

delayed_conversion_keeps_event_and_reference_evidence_while_new_updates_overtake
```

These establish important intended contracts.

For example:

- Financial integrity can be reported without a
  market publication.
- Repeated evidence identities remain distinguishable.
- Recovered observations do not falsely establish
  complete history.
- Integrity metadata does not advance financial
  processing watermarks.
- Applicable terminal processing evidence survives
  ordinary market queue cleanup.
- Conversion reference evidence remains associated
  with the actual consumed reference.

These contracts should be preserved when extending
external consumption.

---

## 114. Existing Depth Streaming Verification

Representative tests include:

```text
depth_atomic_operations_snapshot_omissions_and_truthful_late_tail

mixed_derived_snapshot_omits_native_and_valuation_arrays

depth_generation_change_cannot_reuse_previous_verified_coverage
```

These tests explicitly establish the current
snapshot omission behavior.

The absence of full external book initialization
is therefore not merely an undocumented missing
serialization field.

It is an intentional current interface contract.

Future full-book initialization will require
an appropriate extension of that contract.

Do not silently remove the existing omission
behavior without revisiting the corresponding
financial continuity verification.

---

## 115. Existing Resource And Lifecycle Verification

Representative tests include:

```text
multiplex_cancel_receive_unsubscribe_and_disconnect

slow_application_queue_fails_locally_and_releases_router_demand

nonreading_socket_deadline_and_duplicate_ids

oversized_publication_ends_one_subscription_without_partial_records

partial_frame_deadline_does_not_expire_idle_live_sessions

bounded_connection_churn_releases_unread_subscriptions

cancelled_subscribe_after_attachment_and_acceptance_releases_ownership

shutdown_during_partial_publication_and_close_racing_eof

socket_lifecycle_rejects_unsafe_paths_and_preserves_replacements
```

The existing tests provide a substantial foundation
for operational correctness.

They target several important failure boundaries:

- Slow consumers.
- Unread subscriptions.
- Cancellation.
- Partial frames.
- Duplicate subscription identities.
- Connection loss.
- Socket ownership.
- Concurrent shutdown.

Additional verification should reuse and extend
these scenarios rather than replace the complete
test architecture.

---

## 116. Finite Replay Verification

The existing transport integration tests include:

```text
finite_replay_sources_cannot_cross_live_transport
```

This establishes the intended separation between
internal finite-replay execution and the current
external live-tail interface.

Future Bootstrap integration must not bypass this
contract accidentally.

If external replay or historical initialization
becomes available, it must be introduced through
an explicitly supported delivery mode.

The existing live-tail subscription should not
silently begin receiving synthetic or historical
observations without an appropriate financial
boundary.

---

## 117. Performance Verification

The existing performance target includes:

```text
local_streaming_measurement

unix_delivery_and_slow_reader_measurement
```

These tests are explicitly opt-in.

They do not establish fixed timing correctness
thresholds.

The existing performance infrastructure can
support investigation of:

- Publication throughput.
- Serialization cost.
- Client decoding cost.
- Local delivery latency.
- Slow consumer isolation.
- Encoded queue pressure.
- Client retained-payload accounting.

However, no new measurements were performed
during this review.

The current implementation must not be assigned
a particular maximum event rate or production
latency merely because a benchmark exists.

---

## 118. Performance Considerations

Several existing design decisions are favorable
for bounded local streaming.

These include:

- Shared Unix connections.
- Independent subscription workers.
- One coordinated writer per connection.
- Bounded frame queues.
- Explicit resource accounting.
- No repeated upstream financial calculations.
- Immutable original financial provenance.

However, the transport performs portable projection
and serialization for applicable subscription
workers.

Multiple consumers receiving the same stream can
therefore incur repeated projection and encoding
work.

Conceptually:

```text
One Router publication
        │
        ├── Consumer A projection and encoding
        ├── Consumer B projection and encoding
        └── Consumer C projection and encoding
```

This may become operationally important with large
consumer populations or complex Derived records.

No actual performance bottleneck was demonstrated.

Measure representative workloads before introducing
shared encoding caches, alternative serialization
formats or additional transport architectures.

---

## 119. Current Implementation Status

The following classifications describe inspected
source implementation rather than newly executed
verification results.

| Capability | Current status |
|---|---|
| Unix socket server | Implemented |
| Socket path ownership validation | Implemented |
| Socket permission restrictions | Implemented |
| Socket inode-aware cleanup | Implemented |
| Automatic stale socket recovery | Not implemented |
| Bounded connection management | Implemented |
| Multiple subscriptions per connection | Implemented |
| Portable CBOR protocol | Implemented |
| Length-prefixed framing | Implemented |
| Structural CBOR validation | Implemented |
| Protocol version negotiation | Implemented for v1 |
| Stream discovery | Implemented |
| Paginated discovery | Implemented |
| Stream description | Implemented |
| Demand-based subscription ownership | Implemented |
| Initial integrity observation snapshot | Implemented |
| Financial integrity updates | Implemented |
| Derived integrity observation scope | Implemented |
| Native trade publication | Implemented |
| Atomic depth delta publication | Implemented |
| Full external depth snapshots | Intentionally omitted |
| External book initialization | Not implemented |
| Book invalidation delivery | Implemented |
| Derived Source provenance | Implemented |
| Conversion valuation provenance | Implemented |
| Exact decimal wire representation | Implemented |
| Subscription message sequencing | Implemented |
| Router publication continuity checks | Implemented |
| Runtime generation continuity checks | Implemented |
| Explicit subscription termination | Implemented |
| Server encoded queue accounting | Implemented |
| Client decoded payload accounting | Implemented |
| Server partial-frame read deadline | Implemented |
| Client partial-frame read deadline | Incomplete |
| Server write deadlines | Implemented |
| Client write deadlines | Implemented |
| Standalone Rust client | Implemented |
| Cancellation-safe client receive | Implemented |
| Explicit client subscription cleanup | Implemented |
| Automatic client heartbeat supervision | Not implemented |
| Automatic client reconnect | Not implemented |
| Verified financial resume | Not implemented |
| Durable replay | Not implemented |
| Durable consumer positions | Not implemented |
| Native Python streaming client | Not established |
| Remote financial transport | Not implemented |
| External consumer Bootstrap | Not implemented |
| Aggregate global streaming resource allocation | Not implemented |
| Consumer example reproducibility | Requires correction |
| Production throughput verification | Requires execution |

---

## 120. Principal Outstanding Issues

The principal findings of this implementation review
can be grouped into four categories.

### 120.1 Confirmed implementation inconsistencies

- Missing tracked consumer example referenced by
  Cargo and documentation.
- Unknown trade-side projection versus protocol
  validation.
- General encoding failures classified as publication
  size failures.
- Missing equivalent client partial-frame deadline.
, server and
  client limits.
- Large financial publication compatibility.
- Multiple concurrent consumer throughput.
- Slow-reader isolation.
- Connection churn.
- Repeated projection and serialization cost.

### 120.4 Future integration requirements

- Durable recording positions.
- External book initialization.
- Stateful consumer initialization.
- Bootstrap.
- Continuous consumer handoff.
- Global resource management.

---

## 121. Recommended Remaining Work

The existing streaming architecture should be
preserved.

The proposed development order is:

### Priority 1 — Correct demonstrated inconsistencies

Restore the tracked Rust consumer example.

Align supported trade-side representation across
the canonical and portable contracts.

Preserve meaningful encoding and projection failure
diagnostics.

Establish the client partial-frame deadline.

### Priority 2 — Verify subscription lifecycle completion

Establish that every subscription worker exit
produces an appropriate ownership and terminal
delivery outcome.

Exercise unexpected worker completion and exceptional
cleanup paths.

### Priority 3 — Complete external book initialization

Reuse the authoritative internal order-book state
and existing handoff infrastructure.

Establish a coherent snapshot-to-delta delivery
boundary.

Preserve native financial identity, book generation,
sequence evidence and coverage limitations.

### Priority 4 — Verify resource compatibility

Measure representative direct and Derived financial
publications through the actual transport.

Compare Router resource limits, encoded server
limits and decoded client limits.

Determine whether existing bounds require adjustment
or additional coordination.

### Priority 5 — Complete consumer connection supervision

Establish explicit supported reconnect behavior.

Preserve the distinction between reconnecting
transport and restoring financial continuity.

Do not silently resume stateful analytical execution
after an unresolved delivery discontinuity.

### Priority 6 — Integrate durable recording

Complete the financial recording architecture
described in document 13.

Establish authoritative durable financial positions
and reconstructable history.

### Priority 7 — Introduce Bootstrap integration

Develop historical initialization and continuous
handoff against the completed recording and runtime
infrastructure.

Do not duplicate the Historical Pipeline inside
the streaming subsystem.

### Deferred capabilities

The following should remain requirement-driven:

- Remote network transport.
- Additional language-specific clients.
- Alternative serialization formats.
- Distributed message brokers.
- Shared encoded-publication caching.

They are not automatically required to complete
the current local Live infrastructure.

---

## 122. Inspection Limitations

This review was conducted against the specified
GitHub repository revision.

The following were not performed:

- Fresh Rust compilation.
- Protocol test execution.
- Client test execution.
- Unix socket integration test execution.
- External consumer application execution.
- Public exchange acquisition.
- Production throughput measurements.
- Production memory measurements.
- Cross-language protocol compatibility testing.

The Rust consumer example included in this document
was reconstructed from the inspected public
interfaces.

It was not compiled during this review.

The missing tracked example, projection-validation
inconsistency, encoding failure classification and
client partial-frame deadline limitation are grounded
in the inspected implementation.

Their complete operational consequences require
targeted executable verification.

The recommended future protocol and initialization
capabilities are architectural requirements, not
already implemented functionality.

---

## 123. Architectural Conclusion

MarketForge already contains a substantial external
financial streaming architecture.

Its current implementation establishes:

```text
Accepted financial publication
              ↓
StreamRouter
              ↓
Portable financial projection
              ↓
Bounded CBOR protocol
              ↓
Multiplexed Unix socket transport
              ↓
Standalone Rust client
              ↓
External consumer
```

The implementation preserves important financial
and operational information:

- Original Source identity.
- Exact financial representation.
- Atomic depth events.
- Runtime generation authority.
- Router publication order.
- Subscription delivery order.
- Financial integrity evidence.
- Derived processing provenance.
- Conversion reference evidence.
- Explicit delivery failure.

The external interface is already suitable as a
foundation for independent financial consumers
that can operate under its live-tail contract.

Its principal missing financial capabilities concern
complete external state initialization and recovery
across delivery discontinuities.

In particular:

```text
Trade consumption:
    Implemented as live tail.

Depth consumption:
    Implemented as live tail without full external
    order-book initialization.

Durable financial replay:
    Not implemented.

Stateful Bootstrap consumption:
    Not implemented.
```

The existing infrastructure should not be recreated.

Preserve the current portable financial protocol,
bounded transport execution, subscription ownership
and Rust client architecture.

Correct demonstrated implementation inconsistencies.

Complete external order-book initialization.

Establish durable financial recording and verified
continuous consumer handoff.

Do not confuse successful transport delivery with
complete financial continuity.
### 120.2 Current architectural restrictions

- External full-book snapshot omission.
- Live-tail-only financial consumption.
- No automatic client reconnection.
- No verified financial resumption.
- No durable external replay.
- Unix-only implemented transport.

These restrictions must not all be classified as
accidental defects.

Some are explicit current development boundaries.

### 120.3 Operational verification requirements

- Unexpected subscription worker completion.
- Resource compatibility between Router, server and
  client limits.
- Large financial publication compatibility.
- Multiple concurrent consumer throughput.
- Slow-reader isolation.
- Connection churn.
- Repeated projection and serialization cost.

### 120.4 Future integration requirements

- Durable recording positions.
- External book initialization.
- Stateful consumer initialization.
- Bootstrap.
- Continuous consumer handoff.
- Global resource management.

---

## 121. Recommended Remaining Work

The existing streaming architecture should be
preserved.

The proposed development order is:

### Priority 1 — Correct demonstrated inconsistencies

Restore the tracked Rust consumer example.

Align supported trade-side representation across
the canonical and portable contracts.

Preserve meaningful encoding and projection failure
diagnostics.

Establish the client partial-frame deadline.

### Priority 2 — Verify subscription lifecycle completion

Establish that every subscription worker exit
produces an appropriate ownership and terminal
delivery outcome.

Exercise unexpected worker completion and exceptional
cleanup paths.

### Priority 3 — Complete external book initialization

Reuse the authoritative internal order-book state
and existing handoff infrastructure.

Establish a coherent snapshot-to-delta delivery
boundary.

Preserve native financial identity, book generation,
sequence evidence and coverage limitations.

### Priority 4 — Verify resource compatibility

Measure representative direct and Derived financial
publications through the actual transport.

Compare Router resource limits, encoded server
limits and decoded client limits.

Determine whether existing bounds require adjustment
or additional coordination.

### Priority 5 — Complete consumer connection supervision

Establish explicit supported reconnect behavior.

Preserve the distinction between reconnecting
transport and restoring financial continuity.

Do not silently resume stateful analytical execution
after an unresolved delivery discontinuity.

### Priority 6 — Integrate durable recording

Complete the financial recording architecture
described in document 13.

Establish authoritative durable financial positions
and reconstructable history.

### Priority 7 — Introduce Bootstrap integration

Develop historical initialization and continuous
handoff against the completed recording and runtime
infrastructure.

Do not duplicate the Historical Pipeline inside
the streaming subsystem.

### Deferred capabilities

The following should remain requirement-driven:

- Remote network transport.
- Additional language-specific clients.
- Alternative serialization formats.
- Distributed message brokers.
- Shared encoded-publication caching.

They are not automatically required to complete
the current local Live infrastructure.

---

## 122. Inspection Limitations

This review was conducted against the specified
GitHub repository revision.

The following were not performed:

- Fresh Rust compilation.
- Protocol test execution.
- Client test execution.
- Unix socket integration test execution.
- External consumer application execution.
- Public exchange acquisition.
- Production throughput measurements.
- Production memory measurements.
- Cross-language protocol compatibility testing.

The Rust consumer example included in this document
was reconstructed from the inspected public
interfaces.

It was not compiled during this review.

The missing tracked example, projection-validation
inconsistency, encoding failure classification and
client partial-frame deadline limitation are grounded
in the inspected implementation.

Their complete operational consequences require
targeted executable verification.

The recommended future protocol and initialization
capabilities are architectural requirements, not
already implemented functionality.

---

## 123. Architectural Conclusion

MarketForge already contains a substantial external
financial streaming architecture.

Its current implementation establishes:

```text
Accepted financial publication
              ↓
StreamRouter
              ↓
Portable financial projection
              ↓
Bounded CBOR protocol
              ↓
Multiplexed Unix socket transport
              ↓
Standalone Rust client
              ↓
External consumer
```

The implementation preserves important financial
and operational information:

- Original Source identity.
- Exact financial representation.
- Atomic depth events.
- Runtime generation authority.
- Router publication order.
- Subscription delivery order.
- Financial integrity evidence.
- Derived processing provenance.
- Conversion reference evidence.
- Explicit delivery failure.

The external interface is already suitable as a
foundation for independent financial consumers
that can operate under its live-tail contract.

Its principal missing financial capabilities concern
complete external state initialization and recovery
across delivery discontinuities.

In particular:

```text
Trade consumption:
    Implemented as live tail.

Depth consumption:
    Implemented as live tail without full external
    order-book initialization.

Durable financial replay:
    Not implemented.

Stateful Bootstrap consumption:
    Not implemented.
```

The existing infrastructure should not be recreated.

Preserve the current portable financial protocol,
bounded transport execution, subscription ownership
and Rust client architecture.

Correct demonstrated implementation inconsistencies.

Complete external order-book initialization.

Establish durable financial recording and verified
continuous consumer handoff.

Do not confuse successful transport delivery with
complete financial continuity.
