# 09 — StreamRouter

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing MarketForge Live
StreamRouter implementation.

It examines:

- Financial publication representation.
- Producer registration.
- Publication authority.
- Publication admission.
- Financial event provenance.
- Dependency generation validation.
- Consumer subscriptions.
- Demand ownership.
- Fan-out.
- Queue resource accounting.
- Backpressure.
- Depth synchronization.
- Internal current-book handoff.
- Integrity evidence.
- Producer retirement.
- Shutdown.
- Current implementation limitations.

The findings are based on source inspection.

No fresh compilation, test execution or production
performance measurements were performed.

---

## 2. Purpose

The StreamRouter is the central internal financial
publication infrastructure of MarketForge Live.

It connects financial producers with their applicable
financial consumers.

```text
Financial producers
         │
         ▼
    StreamRouter
         │
         ├── Derived processors
         ├── Direct consumers
         ├── External streaming
         └── Future recording integration
```

The Router establishes:

- Which producer may publish.
- Which financial stream receives the publication.
- Whether the publication matches its declared identity.
- Whether the applicable execution authority remains valid.
- Whether bounded ingress capacity is available.
- Which consumers are entitled to receive the publication.
- Whether individual consumers retain valid continuity.

The Router does not independently:

- Acquire native exchange data.
- Normalize exchange messages.
- Reconstruct authoritative Source order books.
- Calculate currency conversion prices.
- Perform general financial computations.
- Persist financial records.

These responsibilities belong to their corresponding
financial and operational owners.

---

## 3. Source Organization

The principal implementation resides within:

```text
engine/src/live/stream/router/
├── admission.rs
├── event.rs
├── facade.rs
├── integrity.rs
├── source.rs
├── tests.rs
└── mod.rs
```

Supporting infrastructure resides within:

```text
engine/src/live/stream/registry/
engine/src/live/stream/source/
engine/src/live/stream/processing/
engine/src/live/streaming/
engine/src/live/metrics/
```

The Router reuses the existing:

```text
StreamGraph

DemandRegistry

RuntimePublicationAuthority

Source financial representations

Derived financial representations
```

It does not create independent replacements for those
authorities.

---

## 4. Architectural Overview

The principal publication path is:

```text
Source or Derived producer
             │
             ▼
       ProducerHandle
             │
             ▼
    Publication admission
             │
             ├── Runtime authority validation
             ├── Financial identity validation
             ├── Dependency validation
             ├── Resource admission
             └── Custody evidence
             │
             ▼
       Bounded ingress
             │
             ▼
       Router dispatcher
             │
       ┌─────┼─────┐
       ▼     ▼     ▼
     Queue Queue Queue
       A     B     C
       │     │     │
       ▼     ▼     ▼
    Consumer population
```

The publication admission and consumer delivery boundaries
are separate.

A successfully admitted financial publication has not
necessarily been delivered to every consumer.

---

## 5. Architectural Ownership

| Component | Responsibility |
|---|---|
| StreamRouter | Own shared publication and subscription infrastructure |
| ProducerHandle | Authorized publication interface |
| SubscriptionHandle | Consumer delivery and subscription ownership |
| RouterPublication | Financial publication payload |
| RouterAdmission | Evidence of accepted publication |
| EventEvidence | Original and immediate upstream financial custody |
| RouterDelivery | Consumer-facing delivery outcome |
| RouterTradeIntegrity | Trade integrity metadata |
| RouterDepthEvent | Complete depth publication operation |
| DemandRegistry | Temporary consumer activation requirements |
| RuntimePublicationAuthority | Revocable producer execution permission |

The Router coordinates financial publications.

It does not independently own the authoritative financial
algorithms producing those publications.

---

## 6. StreamRouter Construction

The central infrastructure is:

```rust
StreamRouter
```

Relevant implementation:

```text
stream/router/facade.rs
```

Construction requires:

```rust
RouterConfig

RouterContext
```

The context contains:

```rust
pub struct RouterContext {
    pub graph: Arc<StreamGraph>,
    pub demand: Arc<Mutex<DemandRegistry>>,
}
```

The Router therefore receives the application's existing
validated dependency graph and shared demand authority.

It does not independently restore financial definitions
from PostgreSQL.

The Router constructs one asynchronous dispatcher task
using the current Tokio runtime.

This task manages the transfer of admitted publications
into applicable consumer queues.

---

## 7. Shared Router State

The shared Router state retains applicable:

```text
Installed dependency graph

Graph revision

Producer bindings

Consumer subscriptions

Bounded ingress queue

Ingress byte accounting

Financial integrity revision

Retained integrity evidence

Blocked graph-transition identities

Router status

Shared metrics
```

The central synchronization mechanism includes a
shared Router state mutex.

Individual consumer queues have their own synchronization
boundaries.

The current architecture serializes admission and
applicable dispatch transitions through the shared
Router state.

This provides clear ownership but also introduces
potential contention under high publication and
subscription workloads.

---

## 8. Router Configuration

The default Router configuration contains:

```rust
RouterConfig {
    ingress: QueueLimits {
        publications: 1024,
        bytes: 64 * 1024 * 1024,
    },

    consumer: QueueLimits {
        publications: 1024,
        bytes: 64 * 1024 * 1024,
    },

    max_subscriptions: 1024,

    max_producers: 1024,

    source_lock_timeout: Duration::from_millis(50),
}
```

The queue limits are represented through:

```rust
pub struct QueueLimits {
    pub publications: usize,
    pub bytes: usize,
}
```

Both publication count and estimated retained bytes
participate in capacity admission.

A queue with sufficient publication-count capacity
can still reject a publication because its byte
budget is exhausted.

---

## 9. Production Router Configuration

The actual Live application modifies the applicable
Router construction defaults.

Relevant implementation:

```text
engine/src/live/application/runtime.rs
```

The application calculates the declared subscription
population using:

```text
External maximum connections
    ×
Maximum subscriptions per connection

+

Declared Derived input associations
```

The combined declared population must not exceed:

```text
16384 subscriptions
```

The application then constructs the Router with:

```text
Maximum subscriptions:
    16384

Maximum producers:
    runtime.application.max_definitions
```

The other queue and lock timeout values retain
the Router defaults.

### Important distinction

The declared combined subscription population is used
as a configuration validation boundary.

The resulting Router subscription capacity is still
set to 16384.

It is not reduced to the exact calculated declared
population.

---

## 10. Producer Registration

A producer obtains access to the Router through an
authorized producer attachment.

The principal interfaces include:

```rust
attach_producer(...)

attach_replay_producer(...)

attach_derived_producer(...)

attach_processing_producer(...)
```

The normal Source path uses:

```rust
attach_producer(...)
```

The normal financial processing path uses the
appropriate Derived processing producer interface.

An arbitrary financial task cannot legitimately claim
publication ownership merely by specifying a stream ID.

It requires an applicable:

```rust
RuntimePublicationAuthority
```

issued by the runtime registry.

---

## 11. Runtime Publication Authority

Producer attachment validates the supplied runtime
publication authority.

Applicable checks include:

- Stream exists in the installed graph.
- Stream definition agrees with the supplied authority.
- The authority is currently valid.
- The runtime generation is appropriate.
- Producer capacity is available.
- The stream is not blocked by a graph transition.
- The authority has not already been claimed.

The producer claim is atomic.

One runtime publication authority cannot independently
create multiple ordinary Router producer bindings.

This remains true across clones of the corresponding
authority.

---

## 12. Producer Bindings

Each attached producer receives an internal binding
identity.

The Router retains applicable:

```text
Binding ID

Logical stream ID

Runtime generation

Publication sequence

Financial publication semantics

Dependency identities

Current Source acquisition generation

Current book generation

Financial integrity evidence

Source or Derived metrics

Completion state
```

The binding identifies the current publication owner.

It is not a persistent financial identifier.

A replacement runtime can create another producer
binding for the same persistent stream identity.

The previous producer must no longer retain valid
publication authority.

---

## 13. Producer Replacement

The existing attachment path permits replacement of
an older producer binding by a newer authorized
runtime generation.

Conceptually:

```text
Stream X

Producer binding A
Runtime generation 5

Replacement producer arrives.

Producer binding B
Runtime generation 7
```

The Router retires the old binding before installing
the replacement.

The retirement process also addresses applicable:

- Undelivered ingress publications.
- Consumer continuity.
- Retained integrity evidence.
- Demand ownership.

Existing consumers must not silently treat a new
producer generation as an uninterrupted continuation
of the old execution.

A replacement producer is a financial continuity
boundary unless an explicitly supported stronger
handoff contract establishes otherwise.

---

## 14. Publication Semantics

The current publication semantics model contains:

```rust
pub enum PublicationSemantics {
    Source,
    Derived,
    CanonicalCompatibility,
}
```

### Source

Native canonical financial observations produced by
an authoritative Source.

### Derived

Financial events processed through the existing
Derived event and custody representation.

### CanonicalCompatibility

A restricted identity-preserving canonical
transformation path.

The compatibility path currently supports a
single declared Source dependency without additional
reference inputs.

It is not the general Merge or Convert output
representation.

The production Derived publication path does not
accept canonical-compatibility producers as ordinary
upstream Derived custody authorities.

This prevents incompatible financial representation
paths from being silently mixed.

---

## 15. RouterPublication

The principal publication representation is:

```rust
pub enum RouterPublication {
    ReplayComplete,

    Derived(Arc<[DerivedEvent]>),

    Trades {
        records: Arc<[Trade]>,
        recovered: bool,
        integrity: Option<RouterTradeIntegrity>,
    },

    Depth(Arc<[RouterDepthEvent]>),
}
```

A publication can contain multiple financial records
or complete financial operations.

The Router does not treat every individual price level
as an independent publication.

This is important for preserving atomic depth
operations.

---

## 16. Trade Publications

A trade publication contains an immutable population
of canonical trades.

Applicable metadata includes:

```text
Recovered publication classification

Source generation

Received record count

Duplicate count

Coverage evidence

Native ordering observations

Accepted trade baseline
```

For example:

```text
Trade publication 100

Received native records:
    10

Accepted canonical trades:
    8

Duplicates:
    2
```

The Router retains the applicable trade integrity
representation.

The existing Source adapter converts ordinary accepted
trade outcomes and recovered trade batches into this
publication model.

The Router does not independently repeat the complete
trade identity and recovery algorithm.

---

## 17. Depth Publications

The owned Router depth representation is:

```rust
RouterDepthEvent
```

Its principal event families are:

```text
Invalidated

Snapshot

Delta
```

A snapshot contains applicable:

```text
Source acquisition generation

Book generation

Accepted sequence baseline

Complete retained book levels

Timestamp composition and provenance
```

A delta contains applicable:

```text
Source acquisition generation

Book generation

Accepted sequence baseline

Atomic accepted book changes

Timestamp composition and provenance
```

An invalidation revokes the authority of the
corresponding book generation.

The Router preserves the event distinction.

It does not convert every depth observation into
an unrelated series of price-level messages.

---

## 18. Depth Event Time

The Router exposes a timestamp accessor for depth
operations.

The accessor returns a timestamp only when the
applicable latest contributing Source timestamp
has exchange-native provenance.

It does not treat a receive-time fallback as an
ordinary exchange event timestamp.

For example:

```text
Exchange timestamp available:
    Eligible native event timestamp.

Only receive-time fallback available:
    No native event timestamp returned.
```

An internal current-book handoff is also untimed.

Invalidation operations do not independently contain
a native event timestamp.

This preserves the distinction between native financial
time and local reconstruction or delivery activity.

---

## 19. NativeMarketEvent

The existing Derived representation contains:

```rust
pub enum NativeMarketEvent {
    Trade(Trade),
    Depth(RouterDepthEvent),
}
```

This preserves the original canonical financial
observation inside the Derived processing path.

A Derived operation does not need to overwrite
the original native Source identity merely because
its own output stream has a different name.

For example:

```text
Native event:
    Binance BTCUSDT trade

Derived output:
    BTC merged trades
```

The original Binance financial identity remains
available within the Derived observation.

---

## 20. EventOrigin

The existing provenance representation is:

```rust
pub struct EventOrigin {
    pub stream_id: String,
    pub generation: RuntimeGeneration,
    pub publication_sequence: u64,
    pub record_ordinal: u64,
}
```

This identifies a record within an accepted Router
publication.

For example:

```text
Original Source:
    binance-btc-trades

Runtime generation:
    7

Publication sequence:
    100

Record ordinal:
    3
```

This is an internal custody identity.

It is distinct from:

```text
Native trade ID

Native depth sequence

Persistent recording position
```

The provenance identifies where the observation
entered the Router's accepted financial execution
environment.

---

## 21. Original Versus Immediate Upstream Provenance

The existing Derived event retains two provenance
representations.

```text
origin

upstream
```

Consider:

```text
Source A
   ↓
Merge B
   ↓
Convert C
```

When Convert C processes an observation from
Merge B:

```text
Original origin:
    Source A

Immediate upstream:
    Merge B
```

The current representation retains the original
financial Source and the immediate upstream
publication.

It does not construct an indefinitely growing
recursive lineage list.

This provides a bounded provenance representation
through chains of financial processing.

### Current limitation

The complete sequence of every intermediate
processing operation is not retained as a
recursive per-event lineage history.

If such lineage becomes necessary for future
research or auditing, it requires a separate
explicit provenance contract.

---

## 22. DerivedEvent

The existing Derived event representation contains:

```rust
pub struct DerivedEvent {
    pub origin: EventOrigin,
    pub upstream: EventOrigin,
    pub input_position: usize,
    pub admission_ordinal: u64,
    pub native: NativeMarketEvent,
    pub baseline_barrier: bool,
    pub valuation: Option<EventValuation>,
    pub evidence: EventEvidence,
}
```

This representation combines:

- Original financial observation.
- Original Source provenance.
- Immediate upstream provenance.
- Declared processing input position.
- Applicable admission ordering.
- Baseline initialization evidence.
- Optional financial valuation.
- Router-issued custody evidence.

The Derived operation can enrich or order the
financial observation without independently
fabricating its original native identity.

---

## 23. EventValuation

The existing valuation representation contains
applicable:

```text
Target quote asset

Evaluated conversion result

Conversion path

Reference runtime generations

Reference integrity evidence

Converted financial values
```

For a trade, the valuation contains one applicable
converted financial value population.

For depth, valuation corresponds to the native
level population.

The native financial representation remains
available independently.

For example:

```text
Native price:
    0.035 BTC

Converted valuation:
    2100 USDT
```

The converted value must not become the native
price key of an existing authoritative order book.

This is an important financial representation
decision already present in the implementation.

---

## 24. Router-Issued Custody Evidence

The existing custody implementation resides within:

```text
stream/router/admission.rs
```

The principal representation is:

```rust
EventEvidence
```

This contains private evidence associated with:

```text
Original admitted financial observation

Immediate upstream admission

Original record ordinal

Immediate upstream record ordinal
```

Consumers can clone the evidence.

They cannot use the public interface to arbitrarily
mint or modify its internal financial identity.

This is stronger than merely trusting a producer
to supply an arbitrary Source string.

---

## 25. AdmissionIdentity

The internal admission representation contains:

```rust
AdmissionIdentity
```

with applicable:

```text
Router owner identity

Producer binding

Stream identity

Runtime generation

Publication sequence

Publication semantics

Record count
```

This ties the custody evidence to the actual Router
and publication population.

Evidence issued by one independent Router does not
automatically become valid evidence for another.

The implementation uses shared owner identity and
applicable record bounds when validating custody.

---

## 26. Original Financial Content Preservation

The custody representation retains the applicable
original canonical financial observation.

For trades, it checks canonical content equality.

It also explicitly compares decimal serialization
representations for applicable numeric fields.

This is significant because ordinary Decimal equality
can consider differently scaled decimal values
numerically equivalent.

For example:

```text
1.0

1.00
```

may be numerically equal.

The custody mechanism additionally preserves the
applicable original decimal representation.

For depth, the existing comparison verifies the
applicable operation, generation, baseline,
timestamp and shared immutable level population.

This prevents a Derived producer from modifying
the original native financial contents while
retaining unrelated custody evidence.

### Important qualification

The custody evidence establishes preservation of
the originally admitted canonical financial data.

It does not independently prove that the original
normalization or exchange acquisition was
financially correct.

---

## 27. Fixed-Size Provenance Chains

Consider a chain:

```text
Source
   ↓
Merge 1
   ↓
Merge 2
   ↓
Convert
```

The Derived evidence continues to reference:

```text
Original Source admission

Immediate upstream admission
```

It does not recursively embed the full previous
Derived event history at every stage.

This reduces unnecessary lineage growth as
financial processing chains become deeper.

The original financial content and its applicable
integrity evidence remain associated with the
observation.

The architecture is useful for future deeper
financial processing graphs.

---

## 28. RouterAdmission

A successfully accepted publication receives:

```rust
RouterAdmission
```

The admission representation associates the publication
with its applicable custody identity and original
record evidence.

For an ordinary Source publication, the Router
constructs original custody evidence.

For a Derived publication, it preserves the existing
original Source evidence.

This allows a new Derived operation to construct
its own output from an actual accepted upstream
delivery.

The Router does not need an independently unbounded
historical receipt registry to validate every
delayed financial observation.

---

## 29. DerivedEvent Construction

The existing interface provides:

```rust
DerivedEvent::from_delivery(...)
```

It accepts an applicable Router delivery, input
position, admission ordinal and record index.

It validates that:

- The delivery is a publication.
- The delivery is valid for financial consumption.
- Runtime generation agrees with admission evidence.
- Publication sequence agrees with admission evidence.
- The requested record exists.
- Original custody evidence is available.

The resulting DerivedEvent retains the native
financial observation and applicable valuation.

For an untimed depth snapshot, it establishes the
corresponding baseline-barrier classification.

This is the ordinary financial custody transition
used by Derived processing.

---

## 30. Producer Admission Interfaces

The ProducerHandle exposes two principal publication
admission paths.

```rust
try_publish(...)
```

and the internal Source-specific interface:

```rust
publish_for_source(...)
```

The distinction concerns contention handling.

### try_publish

Attempts ordinary admission without waiting for
unavailable admission locks.

Contention can produce:

```text
Busy
```

### publish_for_source

Permits a bounded attempt to acquire the applicable
Router and publication-authority locks.

The default bound is:

```text
50 milliseconds
```

This allows Sources to tolerate short periods of
internal synchronization contention.

The Source-specific interface does not indefinitely
wait for queue capacity.

---

## 31. Complete Publication Admission Flow

The existing admission operation conceptually performs:

```text
Acquire Router state
          ↓
Validate Router availability
          ↓
Resolve current producer binding
          ↓
Validate producer authority
          ↓
Validate dependency authority
          ↓
Validate publication representation
          ↓
Validate financial identity
          ↓
Construct applicable integrity evidence
          ↓
Issue publication custody evidence
          ↓
Calculate retained byte charge
          ↓
Validate ingress queue capacity
          ↓
Commit publication sequence
          ↓
Insert publication into ingress
          ↓
Return RouterAcceptance
```

The publication becomes accepted at its bounded
ingress insertion boundary.

The accepted sequence is committed only after the
applicable capacity and publication validation
succeed.

This does not establish consumer delivery or
durable persistence.

---

## 32. RouterAcceptance

Successful admission returns:

```rust
pub struct RouterAcceptance {
    pub sequence: u64,
    pub runtime_generation: RuntimeGeneration,
}
```

The sequence belongs to the current producer binding.

For example:

```text
Producer binding A:
    Sequence 1
    Sequence 2
    Sequence 3
```

A replacement binding can begin a new sequence
population.

The runtime generation distinguishes the corresponding
execution authority.

The publication sequence is not a durable recording
cursor.

A future PostgreSQL recording subsystem must establish
its own persistent position contract.

---

## 33. Source Financial Identity Validation

For an ordinary trade publication, the Router checks
the canonical envelope against the authorized
Source definition.

Applicable checks include:

- Stream identity.
- Instrument ID.
- Native symbol.
- Native exchange.
- Expected financial channel.

For example:

```text
Authorized producer:
    Binance BTCUSDT trades

Publication:
    Bybit ETHUSDT trades
```

The publication is rejected.

The Router does not silently rewrite canonical
financial identity to match the producer's stream
name.

---

## 34. Source Depth Publication Validation

For Source depth publications, the Router validates
applicable:

- Nonzero acquisition generation.
- Nonzero book generation.
- Nonregressing acquisition generation.
- Snapshot or invalidation before entering a new
  acquisition generation.
- Synchronized snapshot baseline.
- Matching active book generation for deltas.
- Applicable highest book-generation boundary.

The Router retains the active book generation
associated with the producer.

A delta cannot independently establish an
uninitialized book generation.

The Router's validation is a secondary publication
authority check.

The full exchange-specific native sequence
validation remains the responsibility of the
Source integrity controller.

---

## 35. Derived Publication Validation

Derived publication admission validates substantially
more than the output stream identity.

The Router examines applicable:

```text
Derived publication semantics

Original custody evidence

Immediate upstream custody evidence

Declared input position

Input role

Original Source membership

Current upstream binding

Current upstream runtime generation

Native financial identity

Depth generation and baseline

Applicable conversion valuation
```

For example, an observation originating from a
financial Source outside the declared data dependency
population cannot be accepted merely because a
Derived producer supplies it.

The evidence must correspond to an actual compatible
upstream Router admission.

---

## 36. Data Versus Reference Publication Roles

The Derived publication validator checks the
declared input role.

Only an applicable data input can establish an
ordinary Derived output observation.

For example:

```text
ETHBTC trade stream:
    Data input

BTCUSDT trade stream:
    Reference input
```

The reference input supports currency conversion.

It must not independently become an ETHBTC
converted execution.

The existing Router checks the Derived event's
input position against the applicable data-input
specification.

This complements the graph's data and reference
dependency distinction.

---

## 37. Conversion Valuation Validation

For Convert output, the Router validates applicable:

- Target quote asset.
- Required valuation presence.
- Valuation population size.
- Compatibility with the native financial observation.

For a trade, the valuation population must contain
the expected single converted value representation.

For a depth observation, the valuation population
must correspond to its applicable native level
population.

An untimed baseline barrier can remain without
an ordinary financial valuation.

### Important boundary

These checks establish structural and provenance
compatibility.

The Router does not independently recalculate the
conversion price, reference eligibility or complete
economic arithmetic.

Those responsibilities remain with the existing
Convert implementation.

---

## 38. Dependency Generation Freezing

The Router can retain the applicable upstream
dependency identities of a Derived producer.

These include:

```text
Dependency stream identity

Producer binding identity

Runtime generation

Applicable depth book generation
```

The existing interface includes:

```rust
freeze_dependencies(...)
```

Conceptually:

```text
Derived generation 10

Input A:
    Binding 3
    Runtime generation 5

Input B:
    Binding 7
    Runtime generation 9
```

The Derived execution becomes associated with
those dependency authorities.

If the expected dependency authority changes,
the existing output cannot automatically claim
that its retained financial processing state
remains compatible.

---

## 39. Transitive Dependency Authority

The Router validates more than the immediate
upstream producer.

It traverses the applicable frozen dependency
authority population.

For example:

```text
Source A
   ↓
Merge B
   ↓
Convert C
```

Convert C may depend on the continuing validity
of Merge B and the applicable upstream Source
authority.

Revoking Source A can invalidate the dependency
authority supporting later Derived output.

The Router does not independently trust the
continued existence of the immediate Derived
producer when its required upstream authority
has become obsolete.

This is an important existing safety mechanism
for chained financial computations.

---

## 40. Dependency Book Generation Fencing

For applicable direct depth Source dependencies,
the Router retains the authorized book generation
as part of dependency identity.

Consider:

```text
Derived processor initialized from:

Source generation 4
Book generation 10
```

The Source subsequently loses synchronization and
establishes:

```text
Source generation 4
Book generation 11
```

The previous Derived dependency authority no
longer matches the original book generation.

The current Router dependency checks can reject
further publications or delivery belonging to
that obsolete dependency state.

This prevents an existing processor from silently
continuing to use an incompatible old book
baseline.

### Operational consequence

A recovered Source can become locally ready while
an existing Derived execution still requires
retirement or reinitialization.

Source recovery and dependent financial recovery
are separate lifecycle concerns.

---

## 41. Subscription Registration

Consumers obtain a subscription through:

```rust
subscribe(...)

subscribe_live(...)
```

The request contains:

```rust
pub struct SubscribeRequest {
    pub stream_id: String,
    pub owner: DemandOwner,
}
```

The Router validates applicable:

- Router availability.
- Existing stream definition.
- Enabled desired state.
- Graph transition reservation.
- Consumer identity.
- Subscription capacity.
- Applicable integrity observation scope.

The subscription is registered together with its
corresponding demand ownership.

This connects the consumer registration boundary
with the application's dependency-aware activation
architecture.

---

## 42. Subscription Before Producer Availability

A subscription does not require the requested
producer to be immediately active.

For example:

```text
OnDemand Source currently stopped.

Consumer subscribes.

Router registers subscription and demand.

Application activates Source.

Source begins financial publication.
```

This is necessary for cold graph activation.

The Router is not merely a registry of currently
running producers.

It can accept applicable demand for declared
financial streams that have not yet established
runtime execution.

---

## 43. Subscription Ownership

Each Router subscription retains its own:

```text
Internal subscription ID

Target stream ID

Demand owner

Consumer queue

Synchronization state

Notification mechanism

Terminal state
```

Multiple subscriptions can target the same financial
stream.

For example:

```text
Source X
   │
   ├── Processing consumer A
   ├── Processing consumer B
   ├── Unix consumer C
   └── Direct consumer D
```

Each consumer has an independent retained queue.

A slow consumer does not independently own the
producer's global financial execution state.

---

## 44. Subscription Demand Integration

The Router acquires demand when registering an
applicable consumer.

When the subscription is closed or failed, it
releases that consumer's demand ownership.

Conceptually:

```text
Register consumer
        ↓
Acquire demand
        ↓
Resolve required graph
        ↓
Activate applicable financial execution
```

and:

```text
Remove consumer
        ↓
Release exact demand owner
        ↓
Recompute required population
        ↓
Retire no-longer-required execution
```

Internal processing subscriptions retain their
special demand-owner semantics.

They do not become independent persistent activation
roots merely because they exist.

---

## 45. Subscription Admission Cut

The Router records a subscription cutoff when
accepting a publication.

A pending ingress publication contains an applicable:

```text
subscriber_cutoff
```

During dispatch, the Router delivers the publication
only to eligible subscriptions created before that
cutoff.

Consider:

```text
Publication A accepted.

Consumer X subscribes.

Publication A dispatched later.
```

Consumer X does not automatically receive publication
A merely because it existed by dispatch time.

The publication admission boundary defines the
applicable eligible subscription population.

This provides a clear live-tail subscription cut.

It is not a historical replay mechanism.

---

## 46. Router Dispatcher

The existing dispatcher runs as an asynchronous task.

Its main operation is:

```text
Pop one pending ingress publication
                ↓
Release corresponding ingress charge
                ↓
Revalidate current producer binding
                ↓
Revalidate dependency authority
                ↓
Find eligible consumer subscriptions
                ↓
Admit publication to each consumer queue
                ↓
Notify applicable consumers
```

The dispatcher yields after processing an applicable
publication.

When no publication is available, it waits for
applicable new work or publication-authority
revocation.

The dispatcher does not independently execute
financial Merge or Convert computations.

---

## 47. Fan-Out

A publication can be delivered to multiple consumers.

For example:

```text
One accepted BTCUSDT trade publication

Consumer A receives it.

Consumer B receives it.

Consumer C receives it.
```

The publication payload is retained through shared
immutable Arc ownership.

This avoids independently duplicating the complete
financial payload for every queue entry.

Applicable admission evidence is also shared or
cloned through its immutable ownership representation.

However, every consumer retains independent queue
entries and resource charges.

Shared allocation does not eliminate the need for
consumer-specific capacity enforcement.

---

## 48. Consumer Queue Accounting

Each consumer queue maintains applicable:

```text
Queued publications

Accounted retained bytes

Subscription state

Book synchronization state
```

The default capacity is:

```text
1024 publications

64 MiB accounted bytes
```

Admission checks both limits.

For example:

```text
Consumer queue has only 10 publications.

One incoming depth publication is very large.

The byte budget is exhausted.
```

The consumer can still fail capacity admission.

The count limit is not treated as sufficient proof
of available memory.

---

## 49. Global Ingress Accounting

The Router also maintains one bounded shared
ingress population.

The default ingress capacity is:

```text
1024 publications

64 MiB accounted bytes
```

This protects the publication admission boundary
from retaining an unlimited population while the
dispatcher is delayed.

The queue byte charge includes applicable:

- Publication representation.
- Native financial record population.
- Financial strings.
- Depth level population.
- Custody evidence.
- Associated queue overhead.

The accounting uses checked arithmetic.

An accounting overflow causes admission failure
rather than permitting an invalid unbounded charge.

---

## 50. Queue Accounting Is Not Exact Memory Usage

The Router's retained byte estimates are conservative
accounting representations.

They are not exact allocator measurements.

For example:

```text
One shared publication.

Ten consumer queues reference the same publication.
```

The accounting can charge the publication against
each consumer's independent queue budget.

The actual shared payload may occupy less memory
than the sum of those logical charges.

Conversely, other temporary allocations and
consumer-owned payloads can exist outside the
Router's retained queue accounting.

The Router explicitly does not account for
consumer-owned deliveries after extraction as
ordinary retained Router queue resources.

Therefore:

```text
Bounded Router accounted bytes
```

does not mean:

```text
Hard process-wide memory limit
```

---

## 51. Potential Aggregate Router Capacity

The production application permits up to 16384
Router subscriptions.

Each ordinary consumer queue has a default
accounted capacity of 64 MiB.

The arithmetic theoretical combined consumer queue
budget is therefore:

```text
16384 × 64 MiB = 1 TiB
```

This does not establish that the Router preallocates
or will physically consume 1 TiB of memory.

Payloads are shared, and actual retained queue
populations vary.

Nevertheless, the independent per-consumer bounds
do not establish a realistic aggregate memory
reservation for the entire application.

### Recommended remaining work

Establish an appropriate aggregate Router resource
budget as part of the future Live Resource Manager.

Preserve:

- Per-consumer isolation.
- Per-queue capacity.
- Shared immutable payload ownership.
- Explicit continuity failure.
- Separate consumer-owned memory accounting.

Do not rely solely on the theoretical sum of
independent maximum queue capacities.

---

## 52. Backpressure

The current Router uses bounded fail-closed
publication behavior.

It distinguishes two important resource boundaries.

### Ingress capacity exhaustion

The producer cannot admit another publication into
the shared ingress queue.

### Consumer capacity exhaustion

An individual consumer cannot retain another
publication in its own queue.

These failures have different operational effects.

A consumer capacity failure need not independently
reject an otherwise accepted publication for every
other consumer.

---

## 53. Ingress Exhaustion

If the shared ingress cannot admit the publication,
the producer receives:

```text
PublishError::Capacity
```

The publication sequence is not ordinarily committed
for the rejected payload.

The Source or Derived execution must handle the
publication failure according to its own contract.

For trades, the existing integrity callback-before-
commit mechanism helps preserve the accepted
identity boundary.

For depth, the existing publication fence can
require an explicit reset.

The Router does not independently invent successful
financial delivery when ingress admission fails.

---

## 54. Slow Consumer Isolation

If one consumer's queue becomes full, the dispatcher
fails that consumer explicitly.

Consider:

```text
Producer X
    │
    ├── Consumer A — healthy
    ├── Consumer B — queue exhausted
    └── Consumer C — healthy
```

The dispatcher can retire Consumer B's subscription
while continuing delivery to A and C.

The failed subscription receives an applicable:

```text
ContinuityFailure::ConsumerCapacity
```

Its queued financial publications are discarded.

Its demand ownership is released.

It must not continue as though its financial history
remained uninterrupted.

This is an important existing operational property.

---

## 55. ContinuityFailure

The current terminal continuity representation is:

```rust
pub enum ContinuityFailure {
    ConsumerCapacity,
    ProducerRevoked,
    RouterShutdown,
    RouterDropped,
}
```

These describe Router delivery and ownership failures.

They are not universal classifications of every
exchange-native financial gap.

For example:

```text
ConsumerCapacity
```

means the consumer's Router delivery continuity
could not be preserved.

It does not independently establish that the
original exchange Source lost native data.

---

## 56. Subscription State

The existing subscription state representation is:

```rust
pub enum SubscriptionState {
    Active,
    Failed(ContinuityFailure),
    Closed,
}
```

### Active

The consumer remains registered for applicable
delivery.

### Failed

The subscription encountered a terminal continuity
failure.

### Closed

The subscription was ordinarily closed.

A failed subscription is not automatically repaired
by silently clearing its queue and resuming delivery.

A replacement subscription must establish its own
applicable continuity and initialization contract.

---

## 57. RouterDelivery

The current delivery representation contains:

```rust
RouterDelivery::Publication {
    sequence,
    runtime_generation,
    publication,
    synchronized,
    event_valid,
    admission,
}
```

and:

```rust
RouterDelivery::ContinuityLost(...)
```

The publication carries both financial payload and
applicable custody information.

It also carries consumer-specific synchronization
and event-validity evidence.

This is important because different consumers may
attach at different financial boundaries.

For example, an existing depth consumer may possess
a valid current book while a newly attached consumer
has not received its initialization snapshot.

---

## 58. Consumer Synchronization

The Router tracks synchronization independently for
each subscription.

For a trade Source, the consumer does not require
an order-book initialization snapshot.

For a depth Source, the consumer begins without
an acknowledged book baseline.

A compatible snapshot can establish synchronization.

An invalidation removes the corresponding
synchronization state.

For Derived streams containing multiple original
depth Sources, the Router tracks the applicable
per-origin book generations.

Conceptually:

```text
Required book population:
    Source A
    Source B
    Source C

Initialized:
    Source A
    Source B

Overall synchronized:
    False
```

The full required depth population must be
established before overall synchronization is true.

---

## 59. Event Validity Versus Overall Synchronization

The delivery representation distinguishes:

```text
event_valid

synchronized
```

These are not identical.

For example:

```text
Derived stream requires three original books.

Consumer receives a valid initial snapshot for book A.

Books B and C are not yet initialized.
```

The individual observation may be valid.

The overall consumer synchronization remains false.

This distinction allows financial initialization
to proceed without falsely claiming complete
multi-book readiness.

A DerivedEvent can be constructed only from an
applicable delivery marked valid for consumption.

---

## 60. Late Depth Consumer Behavior

Consider an already synchronized depth Source.

```text
Initial snapshot published at time T0.

Many deltas published.

New consumer attaches at time T1.
```

The new consumer does not automatically possess
the book established at T0.

Receiving a subsequent delta is insufficient
to reconstruct the complete current order book.

The Router therefore maintains independent
consumer synchronization evidence.

The existing implementation does not retain an
unbounded replay history of every previously
published financial observation.

A separate initialization mechanism is required.

---

## 61. Internal Current-Book Handoff

The existing Router supports initialization of
late internal processing consumers.

During registration of an applicable:

```rust
DemandOwner::Processing
```

subscription, the Router identifies original
financial data Sources.

For already initialized depth Sources, it can
notify the corresponding producer's baseline
signal.

Conceptually:

```text
Internal processor subscribes
             ↓
Router registers subscription
             ↓
Router resolves original depth Sources
             ↓
Router notifies baseline request
             ↓
Source actor observes request
             ↓
Source produces current authoritative snapshot
```

Registration and baseline request notification
participate in the same Router admission boundary.

The Source serializes the actual handoff with
its ordinary authoritative financial book
operations.

---

## 62. Current-Book Handoff Validation

The Source processor checks applicable:

- Publication fence is Ready.
- Authoritative synchronized book exists.
- Current book generation has been acknowledged.

The handoff contains:

```text
Complete retained book

Current acquisition generation

Current book generation

Current sequence baseline

CurrentBookHandoff timestamp composition
```

It does not fabricate a new native exchange
event timestamp.

The resulting snapshot is a current internal
state transfer.

It is not a newly observed native exchange
snapshot event.

---

## 63. Current-Book Handoff Is Not Targeted Delivery

This is an important property of the inspected
implementation.

The baseline request is associated with a newly
registered internal consumer.

However, the resulting current-book handoff
uses the ordinary Source publication callback.

The Router does not create a separate publication
addressed exclusively to the requesting consumer.

Consequently, the current-book handoff enters
ordinary publication admission and fan-out.

Conceptually:

```text
Existing consumer A

New consumer B requests baseline.

Source emits CurrentBookHandoff snapshot.

Eligible consumer A receives publication.

Eligible consumer B receives publication.
```

The snapshot composition identifies the
operation as a current-book handoff.

### Potential consequence

Existing consumers can receive an auxiliary
snapshot that they did not independently
request.

This requires particular attention in:

- Event-time Merge.
- Convert.
- Previously initialized financial processors.
- Depth feature computation.
- Future recording.
- Financial event statistics.

An auxiliary initialization snapshot must not
be mistaken for a new native financial event.

---

## 64. Confirmed Cross-Component Handoff Concern

The inspected Derived processing implementation
contains a check rejecting an untimed baseline
after ordered data has already been observed
for the corresponding input and origin.

At the same time, the current-book handoff can
be delivered through ordinary Source fan-out.

This creates a potential incompatibility.

```text
Existing ordered Derived processor
        ↓
Processes ordinary timed financial observations
        ↓
Another internal consumer subscribes
        ↓
Source emits untimed CurrentBookHandoff
        ↓
Existing processor receives auxiliary baseline
        ↓
Ordered processor may reject the untimed operation
```

The source-level behavior is confirmed:

```text
Current-book handoff uses ordinary publication.

Ordered processing rejects applicable untimed
baselines after ordered observations.
```

The complete failure scenario has not been reproduced
through executable verification.

### Recommended remaining work

Establish an explicit initialization delivery scope.

Possible approaches include:

- Consumer-specific baseline delivery.
- Explicit initialization custody distinct from
  ordinary financial event fan-out.
- A compatible existing-consumer handling rule.

The final choice requires careful examination of
financial ordering, provenance and generation
authority.

Do not weaken ordered processing checks merely
to accommodate an unnecessary auxiliary
publication.

---

## 65. External Consumer Initialization

The current external streaming contract does not
provide complete native order-book initialization.

The Router's internal current-book handoff is
requested for applicable Processing consumers.

Ordinary Unix and Direct demand ownership does not
automatically invoke the same internal baseline
request mechanism.

The external protocol also has an explicit
depth-snapshot omission contract.

Consequently:

```text
Router can initialize a late internal processor
```

does not establish:

```text
An arbitrary external client can reconstruct
the complete current authoritative book.
```

The external streaming implementation will be
examined separately in Document 14.

---

## 66. Finite Replay Producers

The current Router contains explicit support for
a finite replay producer interface.

```rust
attach_replay_producer(...)
```

A finite producer opts into this representation
before claiming its runtime authority.

The corresponding publication model includes:

```rust
RouterPublication::ReplayComplete
```

The explicit completion is ordered within the
Router publication path.

It is not inferred from:

- Producer disconnection.
- Runtime stop.
- Queue exhaustion.
- Ordinary transport failure.

### Current scope

This provides an existing controlled finite
execution mechanism useful for applicable
verification and processing scenarios.

It does not independently establish:

- Historical Parquet replay orchestration.
- Durable stream resumption.
- Bootstrap.
- General external historical playback.

The current external live observation path rejects
applicable finite replay dependencies.

---

## 67. Producer Revocation During Ingress

An accepted publication can still be pending when
its producer authority is revoked.

For example:

```text
Publication accepted into ingress.

Runtime generation retired.

Dispatcher later examines pending publication.
```

The dispatcher revalidates the current producer
binding and applicable dependency authorities.

An obsolete publication must not be treated as
ordinary authorized output from the replacement
runtime generation.

The Router can retire the affected binding and
discard pending work.

This is financially conservative.

### Important consequence

Router acceptance is volatile.

It does not guarantee eventual delivery after
runtime retirement.

A recorder requiring durable custody must not
interpret this boundary as a durable financial
commit.

---

## 68. Producer Revocation During Consumer Extraction

The Router also validates applicable authority
when a consumer extracts a delivery.

This addresses another important race.

```text
Publication accepted.

Publication enters consumer queue.

Producer authority revoked.

Consumer attempts to receive queued publication.
```

The consumer receive path revalidates the
applicable producer and dependency authority.

If the authority is obsolete, the Router can
retire the corresponding producer binding and
consumer continuity.

This prevents obsolete queued data from silently
crossing a current execution boundary.

It does not revoke a financial observation that
has already been returned into independent
consumer ownership.

That consumer must preserve its own applicable
lifecycle and processing authority.

---

## 69. Subscription Closure

The existing subscription handle supports
explicit closure.

```rust
close(...)
```

Dropping the subscription handle also invokes
its applicable removal mechanism.

The removal operation:

- Removes the consumer registration.
- Clears its ordinary queued financial data.
- Resets synchronization.
- Releases demand ownership.
- Notifies applicable waiting operations.

A failed or closed consumer must not retain an
unnecessary ordinary activation requirement.

The Router retains applicable cleanup error
information if demand release fails.

---

## 70. Terminal Continuity Notification

After an applicable terminal failure, the consumer
can receive:

```rust
RouterDelivery::ContinuityLost(reason)
```

The terminal indication is delivered once through
the applicable terminal-pending mechanism.

Subsequent receive operations can return the
corresponding end-of-stream result.

This is distinct from ordinary absence of
currently available financial data.

For example:

```text
No data available yet:
    Wait for future publication.

ContinuityLost:
    Previous subscription cannot continue
    with its original continuity guarantee.
```

This distinction is valuable for external clients
and internal financial processors.

---

## 71. Financial Integrity Evidence

The Router contains a separate integrity
publication and observation architecture.

Relevant implementation:

```text
stream/router/integrity.rs
```

The existing representations include:

```text
DataIntegrityEvidence

DataIntegritySnapshot

DataIntegrityUpdate

RouterStreamMessage
```

The Router can communicate financial evidence
without fabricating a corresponding ordinary
market-data event.

For example:

```text
Trade coverage review required.

No accepted trade population produced.
```

The integrity observation can still be published
through its own applicable path.

---

## 72. Trade Integrity Evidence

The Source publication adapter transfers
applicable trade integrity information into the
Router.

This includes:

```text
Source acquisition generation

Received records

Duplicate records

Identity history truncation

Unverified financial coverage

Native ordering observations

Accepted numerical baseline
```

Recovered publications can establish an applicable
relationship with earlier coverage-review
evidence.

The Router does not automatically interpret a
successful recovered publication as proof of
globally complete trade history.

Recovered financial coverage remains distinct
from ordinary accepted local observations.

---

## 73. Depth Integrity Evidence

Depth integrity evidence can describe applicable:

- Source acquisition generation.
- Book generation.
- Native sequence.
- Cross-sequence.
- Book synchronization.
- Retained depth coverage.
- Snapshot source.
- Snapshot composition.
- Invalidation.

The Router checks whether retained integrity
context corresponds to the actual admitted
depth operation.

It avoids attaching unrelated stale coverage
metadata to a new book generation or
different sequence baseline.

For publications containing multiple depth
operations, admission evidence adjusts the
applicable record-level generation and
sequence context.

This is particularly important for publication
populations containing:

```text
Invalidation

Replacement snapshot
```

The two operations must retain their respective
financial authority identities.

---

## 74. Integrity-Only Publications

The existing producer interface can publish
trade integrity evidence independently of an
ordinary trade payload.

For example:

```rust
publish_trade_integrity(...)
```

This is useful for:

- Coverage holds.
- Duplicate-only accepted observations.
- Financial uncertainty.
- Other applicable integrity changes.

Integrity-only publication carries an integrity
revision.

It can also identify the applicable previous
financial publication sequence.

It does not independently advance the ordinary
market publication sequence merely to represent
a diagnostic observation.

---

## 75. Integrity Revision

The Router maintains an integrity revision
independent of producer publication positions.

Conceptually:

```text
Producer publication sequence:
    100

Integrity revision:
    250
```

The two values identify different observation
domains.

An integrity update may occur without a new
ordinary financial publication.

The integrity representation can associate its
evidence with an applicable publication sequence
or previous publication boundary.

Consumers must use these associations rather
than assuming that every integrity update is
a financial market event.

---

## 76. Integrity History Retention

The Router maintains a bounded retained
integrity history.

The inspected history retains up to:

```text
32 evidence entries
```

Applicable observations retained in history
include evidence associated with:

- Sequence observations.
- Identity-history truncation.
- Recovered records.
- Diagnostic information.

When capacity is exceeded, older evidence can
be removed.

The Router exposes corresponding history
truncation information.

### Important limitation

This is not durable financial incident history.

A long-running application can generate many
more than 32 relevant observations.

The future recording and operational diagnostics
contracts must determine which integrity evidence
requires durable retention.

Do not use the bounded Router observation history
as the only historical financial coverage record.

---

## 77. Integrity Snapshot Bounds

The Router constructs bounded integrity
snapshots for applicable consumers.

The inspected snapshot construction uses an
approximate serialized size ceiling of:

```text
256 KiB
```

The implementation can reduce retained detail
when the snapshot would exceed the supported
representation bound.

Applicable truncation includes:

- Older evidence history.
- Detailed sequence observations.
- Source scope entries.

The corresponding truncation indicators remain
available.

This prevents an oversized integrity population
from silently becoming an unlimited external
response.

It also means that a bounded integrity snapshot
may not contain every previously observed
financial incident.

---

## 78. Pending Integrity Evidence

The producer retains an applicable pending
integrity observation.

This supports a failure path where a financial
publication cannot be admitted but its associated
integrity observation remains important.

For example:

```text
Source detects a coverage problem.

Ordinary publication admission fails.

Producer is retired.
```

The Router can retain the reserved pending
integrity evidence during binding retirement.

The observation can be associated with the
last accepted publication boundary.

This avoids losing every diagnostic observation
merely because the corresponding ordinary
publication path failed.

The pending mechanism is bounded.

It is not a general durable incident queue.

---

## 79. Data Discontinuity Sink

The existing integrity implementation includes:

```rust
DataDiscontinuitySink
```

This allows applicable processing or publication
failures to retain diagnostic discontinuity
evidence.

The Router can include this evidence in the
appropriate terminal integrity observation.

This is useful because a consumer receiving
terminal continuity failure may also require
the financial context explaining why its
execution could not continue.

The exact retained observation population
remains bounded.

Complete historical incident persistence is
not established by this mechanism.

---

## 80. Unified Live Observation Interface

The Router exposes:

```rust
recv_live(...)
```

for consumers requesting the applicable
combined financial and integrity observation
interface.

The corresponding message representation
distinguishes:

```text
Market publication

Integrity snapshot

Integrity update
```

This allows an external streaming adapter to
consume financial observations together with
their relevant integrity context.

The initial integrity snapshot is captured at
the corresponding subscription-registration
boundary.

It is not generated from an unrelated later
runtime observation.

---

## 81. Integrity And Market Delivery Scheduling

The unified receive path maintains separate
ordinary market and integrity queues.

Initial and terminal integrity snapshots have
specific precedence behavior.

For ordinary integrity updates, the receiver
contains a fairness mechanism.

After eight consecutive integrity updates,
an available market publication can receive
service before additional ordinary integrity
updates.

This prevents a continuously changing integrity
population from automatically starving all
market delivery.

### Important qualification

This means the unified receive interface is
not simply one universal chronological queue
containing both financial publications and
integrity observations.

Consumers must use the explicit evidence
identities, publication associations and
generation boundaries.

---

## 82. Integrity Queue Resource Accounting

The integrity observation population has
separate queue and byte accounting from
ordinary market publications.

This allows the Router to bound both
financial and diagnostic retained work.

However, the ordinary RouterStatus consumer
publication and consumer byte totals are
calculated from the ordinary financial
queues.

They do not independently include every
separate integrity allocation.

### Operational consequence

The currently exposed ordinary consumer queue
totals must not be interpreted as complete
memory accounting for all Router-owned data.

A future aggregate resource-management and
metrics review should establish the full
retained population.

Preserve the distinction between ordinary
market and integrity queue usage.

---

## 83. Router Contention

The central Router state is protected through
a shared synchronization boundary.

Publication admission, dispatch, subscription
registration, producer retirement and applicable
integrity observation work participate in
this shared state.

Consider:

```text
Many active financial producers

Many active consumers

Large depth publications

Rapid subscription churn
```

These activities may contend for the same
central ownership boundary.

The implementation already provides:

- Nonblocking ordinary publication attempts.
- Bounded Source lock acquisition.
- Explicit contention timeout errors.
- Existing contention verification infrastructure.

This is a useful existing operational design.

However, no production contention measurements
were obtained during this review.

---

## 84. Source Lock Timeout Semantics

The existing Source-specific lock timeout
defaults to:

```text
50 milliseconds
```

The admission method can wait for applicable
Router state and producer authority locks
within the corresponding deadline.

It checks the deadline after applicable lock
acquisition.

However, this setting is primarily a lock
admission bound.

It is not a complete end-to-end publication
execution deadline.

After lock acquisition, the method still
performs applicable:

- Financial validation.
- Dependency inspection.
- Custody construction.
- Retained byte accounting.
- Integrity evidence handling.
- Queue insertion.

Consequently, a successful admission operation
may perform additional work after acquiring
the required locks.

### Recommended verification

Measure separately:

```text
Lock waiting duration

Admission critical-section duration

Dispatcher duration

End-to-end publication latency
```

Do not interpret the configured 50-millisecond
lock timeout as a verified maximum total
publication latency.

---

## 85. Admission Accounting Allocation Cost

The existing custody accounting performs
applicable retained-size calculation.

Some inspected evidence accounting paths
serialize integrity evidence to determine its
size.

The native trade evidence accounting can also
construct temporary cloned trade publication
representations when calculating an estimate.

These operations occur within the broader
admission accounting path.

### Potential performance consequence

High-rate financial admission can incur:

- Temporary allocations.
- Canonical trade cloning.
- Integrity serialization work.
- Additional critical-section duration.

The current accounting provides valuable
bounded admission behavior.

However, allocation and serialization costs
should be measured under representative
production workloads.

Possible future optimization may include
nonallocating accounting or cached immutable
payload charges.

Do not replace the existing accounting contract
without preserving its resource guarantees.

---

## 86. Dispatch Scalability

The current dispatcher identifies eligible
consumers by filtering the active consumer
population for the corresponding stream
and subscription cutoff.

This is straightforward and maintains clear
publication ownership.

However, a large Router may contain many
subscriptions unrelated to one particular
financial producer.

For example:

```text
1000 active subscriptions.

One financial Source publication.

Only 3 consumers require this Source.
```

The current population scan still examines the
consumer inventory to identify eligible
recipients.

### Potential optimization

A stream-indexed consumer inventory could
reduce unnecessary scanning under sufficiently
large workloads.

This is a performance consideration rather
than a demonstrated current defect.

Representative profiling must justify any
additional indexing complexity.

---

## 87. Financial Depth Sequence Validation Boundary

The Source integrity controller implements
the exchange-specific native sequence rules.

The Router's ordinary Source publication
validation primarily checks:

- Acquisition generation.
- Book generation.
- Snapshot availability.
- Synchronized baseline representation.

It does not independently repeat every native
sequence continuity transition.

The Derived admission and processing paths
contain additional numerical sequence
progression checks.

This distinction is architecturally important.

### Cross-component compatibility concern

The existing depth integrity implementation
supports linked native sequence decreases
for applicable exchange maintenance behavior.

Some Derived depth checks require the current
baseline sequence to be strictly greater than
the previous retained sequence.

Consequently, a transition accepted by the
exchange-specific Source integrity policy
may not be accepted by the generic Derived
processing or publication checks.

### Recommended remaining work

Verify compatibility between:

```text
Exchange-specific Source continuity

Derived depth operation ordering

Router Derived publication validation
```

Do not replace native sequence semantics
with one universal numerical progression rule.

This issue should be examined further in the
Merge and Convert implementation review.

---

## 88. RouterStatus

The Router exposes:

```rust
RouterStatus
```

with applicable:

```text
Shutdown state

Producer count

Subscription count

Ingress publication count

Ingress accounted bytes

Consumer publication count

Consumer accounted bytes

Accepted publication count

Consumer failure count

Cleanup error
```

These provide useful operational observations.

However, they do not independently establish:

- Complete process memory usage.
- Complete financial coverage.
- Complete end-to-end delivery.
- Consumer computation completion.
- Durable recording.

The corresponding metrics must retain their
actual measurement boundaries.

---

## 89. Source And Derived Metrics Integration

The Router associates applicable metric handles
with producer bindings.

These distinguish Source and Derived publication
populations.

The admission path records applicable:

- Accepted output event counts.
- Financial publication shape.
- Source event totals.
- Derived event totals.
- Queue overflow observations.

The runtime application collects these metric
handles through the existing metrics
infrastructure.

### Important distinction

An accepted logical publication count differs
from:

```text
Native received messages

Canonical trade records

Logical depth operations

Depth level operations

Consumer deliveries
```

Metrics must preserve these distinctions.

---

## 90. Graph Transition Integration

The Router maintains the installed graph and
graph revision.

It participates in applicable graph replacement
through:

```text
Graph transition reservation

Affected stream admission blocking

Runtime registry installation

Demand validation

Replacement graph installation
```

The Router prevents new applicable admission
against identities currently blocked by a
reserved graph transition.

The application coordinates asynchronous
retirement and replacement outside the
ordinary atomic graph-installation boundary.

The Router does not independently perform
PostgreSQL definition mutations.

---

## 91. Producer Retirement

Retiring a producer binding performs applicable:

```text
Preserve reserved pending integrity evidence
                  ↓
Preserve terminal discontinuity context
                  ↓
Remove producer binding
                  ↓
Discard corresponding pending ingress
                  ↓
Fail affected consumer subscriptions
                  ↓
Release corresponding demand ownership
```

This is a terminal publication-authority
transition.

It is not ordinary financial recovery.

A future replacement producer cannot
automatically reuse the previous binding's
continuity guarantee.

---

## 92. Shutdown

The Router provides explicit asynchronous
shutdown.

The existing shutdown contract:

- Stops ordinary admission.
- Cancels undelivered volatile work.
- Fails remaining applicable consumers.
- Releases corresponding ownership.
- Waits for its dispatcher task.
- Reports applicable cleanup errors.

The implementation explicitly does not promise
durable draining or completed end-consumer
processing.

This is appropriate for its current volatile
publication responsibility.

However, the future recording architecture
must establish a separate durable shutdown
contract.

It must not rely on ordinary Router shutdown
to guarantee that every accepted record has
been written to PostgreSQL.

---

## 93. Relationship With Financial Recording

The Router is a natural existing integration
boundary for future recording.

It already provides:

- Authorized financial publication.
- Native financial identity.
- Original Source provenance.
- Logical depth operations.
- Publication positions.
- Recovery classification.
- Financial integrity evidence.
- Subscription ownership.
- Bounded delivery.

However, its existing ordinary consumer
contract is volatile.

A slow consumer can fail continuity and have
its queued publications discarded.

A producer retirement can discard pending
accepted publications.

Router shutdown can cancel undelivered work.

### Architectural implication

A recorder cannot simply be treated as an
ordinary consumer while claiming guaranteed
durable recording of every accepted
publication.

The recording architecture must establish:

- Recorder admission.
- Recording custody.
- Durable identity allocation.
- Commit confirmation.
- Recording discontinuity handling.
- Retention and recovery policy.
- Shutdown completion.

The appropriate integration must preserve the
existing financial publication authority.

Do not introduce an unrelated financial
acceptance path inside the recorder.

---

## 94. Recording Representation Decision

The Router publishes accepted canonical
financial observations.

For depth, these can represent:

```text
Complete authoritative snapshots

Accepted state-changing deltas

Invalidations

Recovery-reconstructed snapshots

Internal current-book handoffs
```

These operations are not necessarily identical
to the original native normalized message
population.

For example, an internal current-book handoff
must not become another genuine historical
exchange snapshot merely because it crossed
the ordinary Router publication boundary.

The future recorder must establish which
publication classes belong in its durable
financial dataset.

This decision remains outstanding.

---

## 95. Relationship With Future Bootstrap

The existing Router provides important custody
and continuity mechanisms.

However, it does not independently provide:

- Durable replay positions.
- Retained historical publication inventories.
- Long-duration segmented buffers.
- Historical catch-up.
- Bootstrap session ownership.
- Durable consumer acknowledgments.
- Continuous historical-to-live handoff.

The existing current-book handoff is a
short current-state initialization mechanism.

It is not complete Bootstrap.

Future Bootstrap integration should reuse the
existing Router's financial authority and
provenance where appropriate.

It must establish additional initialization,
retention and handoff guarantees explicitly.

---

## 96. Relationship With Spectra

Future financial processors can potentially
consume the existing Router publication
architecture.

For example:

```text
Trade Source ─────┐
                  ├── Spectra processor
Depth Source ─────┘
```

The current Router already supplies important
financial evidence:

```text
Native financial observations

Source provenance

Book generation

Depth initialization

Financial integrity

Publication ordering

Consumer continuity
```

However, the current `NativeMarketEvent`
representation supports trades and depth.

It does not yet represent general feature
vectors, analytical outputs or ML predictions.

Future operation families may require additional
typed publication contracts.

The existing Router should not be assumed to
support every future financial output merely
because it supports a general dependency graph.

---

## 97. Existing Router Verification Infrastructure

The principal integration tests reside within:

```text
engine/tests/live/integration/router/
├── contention.rs
├── contracts.rs
├── harness.rs
├── integrity_publication.rs
├── main.rs
└── pipeline.rs
```

Additional tests reside within:

```text
engine/src/live/stream/router/tests.rs
```

The current application tests also exercise
applicable Router integration.

Relevant verification areas include:

- Producer authority.
- Publication admission.
- Consumer subscription ownership.
- Financial identity.
- Dependency generation fencing.
- Queue capacity.
- Consumer isolation.
- Contention behavior.
- Integrity publication.
- Source and Derived execution.
- Internal current-book initialization.

These tests provide an existing foundation for
targeted runtime hardening.

They were not freshly executed during this
review.

---

## 98. Required Additional Verification

The following scenarios deserve explicit
verification through the production integration
paths.

### Producer authority

Verify that obsolete producers cannot admit
or deliver new ordinary financial data.

### Shared dependency replacement

Verify that replacing an upstream Source or
book generation cannot leave an incompatible
Derived execution operating silently.

### Late internal consumer

Verify that initializing a new consumer does
not unexpectedly disrupt existing healthy
ordered processors.

### Large publication admission

Measure actual admission cost and retained
resource behavior for large depth operations.

### Slow consumer isolation

Verify that one failed consumer does not
unnecessarily interrupt unrelated consumers
or financial Sources.

### Linked sequence maintenance

Verify that Source-accepted native sequence
resets remain compatible with downstream
financial processing.

### Aggregate resource pressure

Exercise realistic combined producer,
subscriber and integrity observation
populations.

---

## 99. Current Implementation Status

These classifications describe inspected
source implementation rather than newly
executed verification.

| Capability | Current status |
|---|---|
| Shared Router construction | Implemented |
| Authorized Source producers | Implemented |
| Authorized Derived producers | Implemented |
| Single producer authority claim | Implemented |
| Producer generation replacement | Implemented |
| Canonical trade publication | Implemented |
| Atomic depth publication | Implemented |
| Derived financial representation | Implemented |
| Native financial identity validation | Implemented |
| Original Source provenance | Implemented |
| Immediate upstream provenance | Implemented |
| Router-issued custody evidence | Implemented |
| Native financial content preservation | Implemented |
| Conversion valuation representation | Implemented |
| Dependency authority freezing | Implemented |
| Transitive dependency validation | Implemented |
| Bounded ingress queues | Implemented |
| Bounded consumer queues | Implemented |
| Consumer-specific demand ownership | Implemented |
| Publication subscription cutoff | Implemented |
| Shared immutable fan-out | Implemented |
| Slow consumer isolation | Implemented |
| Consumer synchronization | Implemented |
| Consumer event-validity evidence | Implemented |
| Internal current-book handoff | Implemented |
| Consumer-targeted current-book handoff | Not established |
| Compatibility of auxiliary baselines with existing ordered consumers | Requires verification |
| Finite replay completion | Implemented |
| Durable replay | Missing |
| External complete book initialization | Not provided |
| Integrity-only publication | Implemented |
| Integrity snapshots and updates | Implemented |
| Bounded integrity history | Implemented |
| Complete durable integrity history | Missing |
| Source lock admission timeout | Implemented |
| Complete publication latency bound | Not established |
| Aggregate Router resource reservation | Missing |
| Native linked-sequence compatibility in Derived paths | Requires correction or verification |
| Automatic recording integration | Missing |
| Durable publication acknowledgment | Missing |
| Bootstrap handoff | Deferred |

---

## 100. Recommended Remaining Work

The existing Router architecture should be
preserved.

The principal remaining work concerns
financial compatibility, initialization
scope, resource accounting and durable
recording integration.

### Priority 1 — Internal Baseline Delivery Scope

Verify the complete current-book handoff
behavior with existing ordered consumers.

Prevent auxiliary baseline requests from
unnecessarily invalidating healthy financial
processing.

Establish targeted or otherwise explicitly
compatible initialization delivery.

### Priority 2 — Financial Sequence Compatibility

Align downstream depth progression checks
with the applicable Source continuity
contracts.

Verify linked sequence decreases, maintenance
transitions and replacement snapshots.

### Priority 3 — Recording Custody

Establish the authoritative recording
admission and durable commitment contract.

Do not confuse volatile Router acceptance
with successful recording.

### Priority 4 — Aggregate Resource Management

Establish realistic aggregate Router
resource limits.

Account for applicable:

```text
Ingress

Consumer queues

Integrity queues

Admission evidence

Shared payload ownership

Consumer-owned deliveries

Temporary accounting allocations
```

Reuse the existing per-queue limits.

### Priority 5 — Contention And Admission Performance

Measure actual:

- Lock wait duration.
- Admission critical-section duration.
- Financial payload accounting cost.
- Custody evidence allocation.
- Dispatch duration.
- Subscriber population scanning.
- Publication throughput.

Optimize only demonstrated bottlenecks.

### Priority 6 — Integrity Evidence Retention

Determine which financial integrity and
terminal discontinuity observations require
durable storage.

Preserve the distinction between bounded
operational observations and complete
financial history.

### Priority 7 — Production Verification

Reuse existing Router and application tests.

Extend them to representative actual financial
workloads and lifecycle transitions.

Do not replace the existing publication
architecture merely to complete targeted
integration work.

---

## 101. Inspection Limitations

This document is based on source inspection
of the specified repository revision.

No fresh Rust compilation was performed.

No Router integration tests were executed.

No public exchange workload was executed.

No publication latency benchmark was performed.

No production queue allocation measurements
were obtained.

No auxiliary baseline disruption was reproduced
through executable verification.

The identified current-book handoff fan-out,
queue accounting and sequence compatibility
concerns are grounded in the inspected
implementation.

Their complete operational consequences require
targeted verification.

The recommended targeted initialization delivery
and aggregate memory ownership policies remain
architectural proposals.

---

## 102. Architectural Conclusion

MarketForge already contains a substantial
internal financial publication architecture.

The established execution contract is:

```text
Authorized producer
         ↓
Financial identity validation
         ↓
Dependency authority validation
         ↓
Router-issued custody evidence
         ↓
Bounded publication admission
         ↓
Consumer-specific fan-out
         ↓
Continuity-aware delivery
```

The existing Router provides a strong foundation
for Source, Merge and Convert execution.

Its financial provenance and revocable authority
mechanisms should be preserved.

The principal remaining work is not to recreate
the Router.

It is to complete financial initialization
compatibility, verify operational scalability
and establish durable recording integration.

Preserve native financial identity.

Preserve original Source provenance.

Preserve logical financial event boundaries.

Preserve independent consumer continuity.

Preserve generation-specific publication authority.

Do not confuse volatile acceptance with durable
financial commitment.

Extend the architecture only when actual future
financial operations require additional
publication contracts.
