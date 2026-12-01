# 06 — Depth Integrity and Recovery

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing Live order-book integrity,
synchronization, reconstruction and recovery implementation.

It examines:

- Authoritative order-book ownership.
- Native exchange sequence semantics.
- Snapshot initialization.
- Incremental depth updates.
- REST snapshot reconciliation.
- WebSocket snapshot synchronization.
- Book generations.
- Financial coverage.
- Resource limits.
- Publication acknowledgment.
- Publication invalidation.
- Recovery behavior.
- Existing verification.
- Remaining implementation limitations.

The findings are based on source inspection.

No fresh compilation, test execution or public exchange
verification was performed.

---

## 2. Purpose

Depth integrity establishes and maintains an authoritative
local representation of an exchange-native L2 order book.

```text
Native exchange depth messages
             ↓
Financial normalization
             ↓
Canonical depth observations
             ↓
Depth integrity
             ↓
Authoritative local order book
             ↓
Accepted depth publication
```

A successfully normalized depth observation is not necessarily
a valid update to the current order book.

Before applying it, the engine must establish:

- Correct financial instrument identity.
- Correct acquisition generation.
- Valid snapshot or delta classification.
- Applicable sequence continuity.
- Valid price-level quantities.
- Compatible retained book state.
- Applicable resource availability.

The depth integrity subsystem must prevent an invalid,
incomplete or obsolete book from being represented as an
authoritative current financial state.

---

## 3. Source Organization

The principal depth integrity implementation resides within:

```text
engine/src/live/integrity/depth/
├── binding.rs
├── book_budget.rs
├── buffer.rs
├── continuity.rs
├── continuity_compiler.rs
├── controller.rs
├── ingress.rs
├── publication.rs
├── resources.rs
├── timestamps.rs
├── mod.rs
│
└── rest/
    ├── endpoint.rs
    ├── request.rs
    ├── sync.rs
    └── mod.rs
```

Shared financial book infrastructure resides within:

```text
engine/src/shared/domain/book/
├── batch.rs
├── level.rs
├── snapshot.rs
├── store.rs
├── validation.rs
├── sequence.rs
├── emit.rs
├── segment.rs
└── boundary/
```

Additional integration resides within:

```text
engine/src/live/integrity/book_adapter.rs
engine/src/live/integrity/sequence_adapter.rs
engine/src/live/integrity/facade/
engine/src/live/integrity/incidents/
```

Source-level recovery execution resides within:

```text
engine/src/live/stream/source/
├── depth_attempt.rs
├── depth_policy.rs
├── depth_recovery.rs
├── processor.rs
├── runner.rs
└── executor.rs
```

Downstream publication integration resides within:

```text
engine/src/live/stream/router/
```

---

## 4. Architectural Overview

The principal execution path is:

```text
WebSocketManager
        │
        ▼
SourceStreamExecutor
        │
        ▼
Normalizer
        │
        ▼
StreamIntegrityHandle
        │
        ▼
BoundDepthIngress
        │
        ├── WebSocket synchronization
        │
        └── REST synchronization coordinator
                    │
                    ▼
            LiveDepthController
                    │
                    ├── Continuity validation
                    ├── Book resource validation
                    └── Shared BookStore
                              │
                              ▼
                    DepthPublicationFence
                              │
                              ▼
                         StreamRouter
```

The implementation distinguishes several separate financial
and operational authorities.

| Component | Responsibility |
|---|---|
| DepthSourceBinding | Authoritative Source identity |
| DepthContinuityCompiler | Compile exchange-specific sequence rules |
| DepthContinuityValidator | Evaluate sequence transitions |
| LiveDepthController | Own authoritative book and accepted baseline |
| BookStore | Store and atomically update native price levels |
| RestDepthSyncCoordinator | Coordinate snapshot and buffered delta reconciliation |
| PreSnapshotDepthBuffer | Retain unaccepted incremental observations |
| DepthPublicationFence | Track acknowledged downstream book state |
| SourceStreamExecutor | Coordinate acquisition and recovery execution |
| StreamRouter | Distribute accepted financial publications |

These components cooperate within the existing Live runtime.

They are not separate standalone processes.

---

## 5. Shared Order-Book Representation

The authoritative financial book is represented through:

```rust
BookStore
```

Relevant implementation:

```text
engine/src/shared/domain/book/store.rs
```

The store maintains independently ordered bid and ask maps.

Conceptually:

```rust
BookStore {
    bids: BTreeMap<Price, BookLevel>,
    asks: BTreeMap<Price, BookLevel>,
    initialized: bool,
}
```

Each native price identifies a retained price level.

The bid and ask sides remain separate identity domains.

For example:

```text
Bid side
├── 59998 → quantity 2.0
├── 59999 → quantity 1.5
└── 60000 → quantity 0.8

Ask side
├── 60001 → quantity 1.2
├── 60002 → quantity 3.0
└── 60003 → quantity 0.5
```

The store uses canonical exact decimal prices as keys.

It does not independently convert native prices into another
quote currency.

This is essential because native price-level identity must
remain stable throughout order-book reconstruction.

---

## 6. BookLevel Representation

A retained level contains applicable:

```text
quantity_base

quantity_quote

quantity_contracts

order_count
```

Unavailable representations remain optional.

The native economic quantity and its derived representations
remain distinguishable.

For example:

```text
Native contract count:
    100

Derived base quantity:
    1 BTC

Derived quote quantity:
    60000 USDT
```

The order-book state can preserve all applicable quantity
representations without replacing the native contract
quantity with its derived equivalent.

The store does not independently retain individual order
identities.

It is an L2 aggregated price-level representation rather
than an L3 individual-order representation.

---

## 7. Book Mutation Semantics

The current book representation uses absolute level
quantities.

Consider an existing bid:

```text
Price:    60000
Quantity: 5 BTC
```

An incoming update:

```text
Price:    60000
Quantity: 3 BTC
```

means:

```text
Replace the existing quantity with 3 BTC.
```

It does not mean:

```text
Add another 3 BTC.
```

The resulting book level contains 3 BTC.

A zero quantity removes the corresponding level.

```text
Price:    60000
Quantity: 0
```

means:

```text
Delete the price level.
```

Any native exchange representation requiring relative
quantity interpretation must be converted appropriately
before reaching this absolute book-state contract.

---

## 8. Book Validation

The shared BookStore validates applicable:

- Strictly positive prices.
- Nonnegative quantities.
- Presence of at least one quantity representation.
- Consistent zero-versus-positive quantity representation.
- Duplicate side/price identities.
- Book initialization before incremental updates.

Snapshot levels must contain positive quantities.

For example:

```text
Snapshot:

Price 60000:
    quantity 0
```

is not accepted as an ordinary retained snapshot level.

Zero quantities belong to the applicable incremental
deletion representation.

### Validation limitations

The inspected shared structural validation does not
independently establish:

- Valid exchange sequence continuity.
- Exchange checksum agreement.
- Complete exchange-wide depth coverage.
- Valid market-wide economic conditions.

These are separate financial concerns.

For example, structural book validation does not by itself
establish that a crossed book is impossible.

The appropriate exchange-specific treatment of crossed or
otherwise unusual market states requires explicit policy
and verification.

---

## 9. Atomic Incremental Updates

The existing shared implementation provides:

```rust
BookStore::apply_batch(...)
```

Relevant implementation:

```text
engine/src/shared/domain/book/batch.rs
```

The complete incoming batch is structurally validated
before ordinary book mutation begins.

For example:

```text
One depth message
├── Valid bid replacement
├── Valid ask deletion
└── Invalid negative quantity
```

The implementation rejects the invalid batch rather than
intentionally applying its valid prefix.

It also rejects duplicate side/price identities inside
one atomic update batch.

The current mutation contract preserves input ordering.

### Returned changes

The shared book implementation returns only changes
that actually modify the retained book.

An observation that assigns the same quantity already
stored at a price level may therefore produce no actual
book-level change.

However, the exchange sequence may still advance.

This distinction is important:

```text
No changed price levels
        ≠
No accepted financial observation
```

---

## 10. Atomic Snapshot Replacement

The shared book implementation provides:

```rust
BookStore::apply_snapshot(...)

BookStore::replace_snapshot(...)
```

A snapshot replaces the complete retained book population.

For example:

```text
Previous bids:

59998
59999
60000
```

```text
Replacement snapshot:

59999
60001
```

The resulting book contains only the applicable
replacement levels.

The old 59998 and 60000 levels must not remain
authoritative.

The implementation constructs and validates the
replacement maps before assigning them to the store.

The `apply_snapshot` interface returns the corresponding
book differences.

The `replace_snapshot` interface restores complete state
without allocating the discarded difference population.

---

## 11. Authoritative Source Identity

Depth Source identity is represented through:

```rust
DepthSourceBinding
```

Relevant implementation:

```text
integrity/depth/binding.rs
```

The binding retains applicable:

- Logical stream identity.
- Native exchange identity.
- Market category.
- Instrument identity.
- Native symbol.
- Subscribed depth.
- Acquisition epoch.

The binding prevents canonical observations from an
unrelated instrument or acquisition being accepted into
the current authoritative book.

An empty depth observation still requires trusted Source
and generation authority.

The absence of price levels does not eliminate the
requirement for provenance.

---

## 12. Acquisition Generations

The existing depth acquisition model distinguishes:

```text
Stream generation

Connection generation

Subscription generation
```

Together, these identify the applicable authorized
acquisition epoch.

Consider:

```text
Connection generation 1 receives a REST snapshot request.

Connection generation 1 disconnects.

Connection generation 2 becomes active.

The old REST response finally arrives.
```

The old response must not modify the replacement
generation's authoritative book.

Generation fencing is enforced through the existing
Source binding and synchronization-attempt contracts.

A delayed obsolete message is different from an invalid
current-generation message.

The former must not invalidate an otherwise healthy
replacement book.

---

## 13. Book Generations

The depth controller separately maintains:

```text
book_generation
```

A book generation identifies one authoritative initialized
book state and its subsequent valid incremental evolution.

For example:

```text
Source generation 7
│
├── Book generation 20
│   ├── Snapshot
│   ├── Delta
│   └── Delta
│
├── Invalidation
│
└── Book generation 21
    ├── Replacement snapshot
    ├── Delta
    └── Delta
```

A new authoritative snapshot establishes a new book
generation.

Book generation is not identical to:

- Physical WebSocket connection generation.
- Native sequence identity.
- Router publication position.
- Publication revision.
- Durable recording position.

These identity domains must remain distinguishable.

---

## 14. Depth Continuity Compiler

The existing compiler is:

```rust
DepthContinuityCompiler
```

Relevant implementation:

```text
integrity/depth/continuity_compiler.rs
```

The compiler constructs:

```rust
CompiledDepthContinuityPlan
```

from validated depth format configuration.

The compiled plan contains applicable:

- Continuity family.
- Snapshot source.
- Initial snapshot bridge.
- Update-buffer requirement.
- WebSocket snapshot acceptance.
- Overlapping-range behavior.
- Equal-sequence keepalive behavior.
- Linked sequence-decrease behavior.
- Generation-fencing requirement.

Unsupported combinations are rejected.

The compiler does not permit an arbitrary configuration
strategy to silently become a permissive generic sequence
validator.

---

## 15. Implemented Continuity Families

The current implementation contains six distinct
continuity families.

```rust
pub enum DepthContinuityFamily {
    BinanceSpotRange,
    BinanceFuturesPrevious,
    BybitV5,
    BitgetV3Previous,
    GateRangeCover,
    OkxV5Previous,
}
```

These correspond to different native exchange
order-book continuity models.

| Family | Primary continuity evidence |
|---|---|
| Binance Spot | First and last update range |
| Binance Futures | Previous update linkage and range |
| Bybit V5 | Update ID and cross-sequence progression |
| Bitget V3 | Previous and current sequence linkage |
| Gate.io | Range covering next required update |
| OKX V5 | Previous and current sequence linkage |

The engine does not assume a universal consecutive
sequence representation.

This is one of the most important established
financial correctness decisions.

---

## 16. Current Exchange Synchronization Coverage

The inspected continuity implementation supports the
following configured profile families.

| Profile | Initial snapshot | Continuity family |
|---|---|---|
| Binance Spot | REST | BinanceSpotRange |
| Binance Linear | REST | BinanceFuturesPrevious |
| Binance Inverse | REST | BinanceFuturesPrevious |
| Bybit Spot | WebSocket | BybitV5 |
| Bybit Linear | WebSocket | BybitV5 |
| Bybit Inverse | WebSocket | BybitV5 |
| Bitget Spot | WebSocket + bridge | BitgetV3Previous |
| Bitget Linear | WebSocket + bridge | BitgetV3Previous |
| Bitget Inverse | WebSocket + bridge | BitgetV3Previous |
| OKX Spot | WebSocket | OkxV5Previous |
| OKX Linear | WebSocket | OkxV5Previous |
| OKX Inverse | WebSocket | OkxV5Previous |
| Gate.io Spot | REST / supported WS snapshot | GateRangeCover |
| Gate.io Linear | REST / supported WS snapshot | GateRangeCover |
| Gate.io Inverse | REST / supported WS snapshot | GateRangeCover |

This table describes the compiled synchronization
architecture.

It does not establish verified financial compatibility
for every configured market variant.

In particular, the previously identified Bitget inverse
quantity semantics and Gate.io transport integration
issues remain relevant.

---

## 17. Depth Sequence Baseline

The existing baseline model is:

```rust
pub struct DepthSequenceBaseline {
    pub last_sequence: u64,
    pub cross_sequence: Option<u64>,
    pub synchronized: bool,
}
```

The baseline establishes the applicable accepted native
sequence state.

It does not represent a count of every price-level
operation.

A native sequence can describe:

- One update.
- A range of updates.
- A broader exchange-native event population.

The baseline must be interpreted according to the
applicable continuity family.

---

## 18. Depth Continuity Validator

The existing validator is:

```rust
DepthContinuityValidator
```

Relevant implementation:

```text
integrity/depth/continuity.rs
```

The validator receives:

```text
Compiled continuity plan

Accepted baseline

Incoming sequence metadata

Whether the message contains level operations
```

It produces an applicable decision:

```text
Accept

Ignore

Resynchronize
```

The validator itself does not mutate the order book.

It proposes the applicable continuity transition.

The controller commits the sequence baseline only
after the corresponding book operation succeeds.

---

## 19. Binance Spot Continuity

The Binance Spot strategy uses native update ranges.

Conceptually:

```text
U = first update ID

u = last update ID
```

Assume the accepted baseline is:

```text
100
```

The next required identity is:

```text
101
```

An incoming range:

```text
U = 99
u = 105
```

covers the next required identity.

The existing validator accepts the overlapping range.

The new baseline becomes:

```text
105
```

### Stale range

```text
Previous baseline:
    105

Incoming range:
    98–104
```

The incoming range is completely stale and is ignored.

### Gap

```text
Previous baseline:
    105

Incoming range:
    108–110
```

The required next identity is 106.

The incoming range does not cover it.

The validator requests resynchronization.

The controller must not simply apply the update and
advance to 110.

---

## 20. Binance Futures Continuity

The Binance futures strategy additionally requires
the previous-update linkage.

Conceptually:

```text
U  = first update ID

u  = last update ID

pu = previous final update ID
```

For an ordinary incremental transition, the inspected
implementation requires:

```text
pu = previously accepted final update ID
```

It also validates the incoming range.

The current implementation additionally requires the
range to cover the next required numerical ID.

For example:

```text
Accepted baseline:
    100

Incoming:
    U  = 101
    u  = 105
    pu = 100
```

The transition is accepted.

A previous-update mismatch causes resynchronization.

### Verification consideration

The combination of explicit previous-update linkage and
numerical range requirements must be verified against
actual supported futures observations.

Do not assume that a rule valid for Binance Spot is
necessarily sufficient for every futures profile.

---

## 21. Bybit V5 Continuity

The Bybit strategy uses:

```text
Update ID

Cross-sequence
```

The implementation does not require consecutive update
IDs.

For example:

```text
Previous update ID:
    100

Incoming update ID:
    105
```

does not independently establish that four native book
updates were lost.

The current validator checks applicable progression
and cross-sequence behavior.

### Stale update IDs

Incoming update IDs that do not advance the accepted
update ID are classified as stale.

### Cross-sequence regression

For a progressing update ID, the applicable cross-sequence
must also satisfy the existing progression rule.

The inspected implementation rejects non-increasing
cross-sequence values in that situation.

### Reset behavior

A delta carrying update ID 1 after an existing different
baseline requires a new snapshot.

The implementation does not treat the reset-marked delta
as an ordinary continuation of the previous book.

---

## 22. Bybit Depth-1 Behavior

The controller implements a specific Bybit depth-1
restriction.

A subscription bound to depth 1 is treated as
snapshot-only under the configured contract.

An ordinary delta for such a subscription is rejected.

The effective depth originates from:

```text
Authoritative subscribed depth
```

or, where applicable:

```text
Normalized message declared depth
```

If neither establishes the actual depth for a Bybit delta,
the controller fails conservatively.

This prevents an unidentified depth-1 subscription
from being processed as an ordinary incremental book.

---

## 23. Bitget V3 Continuity

The Bitget strategy uses:

```text
seq  = current sequence

pseq = previous sequence
```

For ordinary incremental processing:

```text
pseq = previously accepted seq
```

The sequence values are not assumed to be consecutive.

For example:

```text
Previous accepted seq:
    100

Incoming:
    pseq = 100
    seq  = 150
```

can establish a valid linked transition.

The generic numerical distance does not establish
missing updates.

### Reset sentinel

An incoming delta with:

```text
pseq = 0
```

requires a new snapshot under the inspected contract.

The initial snapshot's own pseq value is interpreted
separately.

### Maintenance behavior

The configured Bitget continuity contract permits
linked sequence decreases under its maintenance rules.

The important requirement is the applicable previous
sequence relationship.

A lower current sequence must not automatically be
classified as data loss when the native protocol
explicitly permits the transition.

---

## 24. OKX V5 Continuity

The OKX strategy uses:

```text
seqId

prevSeqId
```

An ordinary update must establish the applicable
previous-sequence linkage.

The current compiler also supports two configured
exceptions.

### Empty keepalive

An update can be ignored as a keepalive when:

- The previous sequence matches.
- The current sequence remains unchanged.
- No bid or ask level operations are present.
- The compiled policy permits this behavior.

For example:

```text
Previous sequence:
    100

Incoming:
    prevSeqId = 100
    seqId     = 100
    bids      = []
    asks      = []
```

The observation does not modify the order book.

### Linked sequence decrease

The configured maintenance contract may permit a
decrease in the current sequence.

The previous-sequence relationship must remain valid.

This is not equivalent to accepting arbitrary
sequence regression.

### Snapshot sentinel

The native snapshot configuration establishes its
applicable previous-sequence sentinel.

The snapshot is interpreted separately from ordinary
incremental updates.

---

## 25. Gate.io Range Continuity

The Gate.io strategy uses native update ranges.

The next required identity is:

```text
last accepted sequence + 1
```

An incoming range must cover the required identity.

For example:

```text
Accepted baseline:
    100

Incoming:
    U = 99
    u = 105
```

The incoming range covers 101 and can be accepted.

Completely stale ranges are ignored.

Ranges beginning after the required next identity
cause resynchronization.

### WebSocket replacement snapshots

The compiled Gate.io strategy also permits supported
authoritative WebSocket full snapshots.

These may establish a replacement book generation.

A valid WebSocket snapshot can supersede an outstanding
REST initialization attempt.

A delayed obsolete REST response must not overwrite
the replacement book.

---

## 26. Checksum Support

The current depth continuity compiler explicitly
requires:

```toml
[integrity]
checksum_strategy = "none"
```

The implementation identifies that no checksum
algorithm is currently compiled.

Consequently, the current authoritative sequence
validation does not independently perform
exchange-native order-book checksum validation.

### Architectural significance

Sequence continuity and checksum validation establish
different forms of evidence.

For example:

```text
All native sequences appear continuous.

One retained quantity was interpreted incorrectly.
```

Sequence validation alone may not detect the
incorrect retained quantity.

A compatible native checksum can provide additional
evidence where the actual exchange protocol exposes
and requires it.

### Remaining work

Determine which supported exchange protocols provide
usable and applicable checksum evidence.

Implement checksum validation only for verified
supported contracts.

Do not invent checksum algorithms or apply obsolete
exchange requirements.

The current absence of checksum support is confirmed.

Whether checksum support is required for a particular
current feed must be established separately.

---

## 27. LiveDepthController

The authoritative book owner is:

```rust
LiveDepthController
```

Relevant implementation:

```text
integrity/depth/controller.rs
```

The controller owns:

- Source identity.
- Subscribed depth.
- Compiled continuity plan.
- Current stream generation.
- Current book generation.
- Authoritative BookStore.
- Accepted sequence baseline.
- Optional staged Bitget snapshot.
- Active REST synchronization attempt.
- Last REST synchronization attempt.
- Depth resource limits.
- Retained book limits.
- Snapshot provenance and coverage.

The controller does not own:

- Physical WebSocket connections.
- HTTP request execution.
- Recovery job scheduling.
- External consumer connections.
- Durable recording.

The surrounding Source runtime serializes access to
the controller.

---

## 28. Controller Outcomes

The existing controller produces explicit outcomes.

```rust
DepthControllerOutcome
```

The principal outcome families are:

```text
Accepted

Ignored

RecoveryRequired

SnapshotStaged
```

### Accepted

A valid book operation was applied.

The result contains applicable:

- Accepted book changes.
- Snapshot or delta classification.
- Book generation.
- Sequence baseline.
- Timestamp metadata.

### Ignored

The observation does not modify authoritative
book state.

Examples include stale updates, obsolete generations
and applicable keepalives.

The AwaitingSnapshot reason can also indicate that a
delta was retained for future synchronization rather
than applied.

### RecoveryRequired

The controller cannot safely continue ordinary
authoritative processing.

### SnapshotStaged

A private Bitget snapshot candidate has been
validated but has not yet established a synchronized
book.

---

## 29. Ordinary Incremental Processing

The ordinary depth processing path is:

```text
Validate current Source generation
                ↓
Validate Source identity
                ↓
Validate message resource limits
                ↓
Validate native acquisition representation
                ↓
Validate subscribed depth
                ↓
Require synchronized book baseline
                ↓
Evaluate native sequence continuity
                ↓
Validate projected retained book size
                ↓
Apply complete atomic level batch
                ↓
Commit accepted sequence baseline
                ↓
Prepare downstream publication
```

The accepted sequence baseline advances only after
the book operation succeeds.

An invalid sequence or invalid book operation causes
the applicable recovery transition.

This avoids advancing sequence authority past an
unsuccessfully applied financial update.

---

## 30. Book Invalidation

The controller exposes an explicit invalidation
mechanism.

Invalidation clears applicable:

```text
Accepted sequence baseline

Pending Bitget snapshot

Active REST synchronization attempt

Authoritative BookStore

Snapshot source information

Snapshot declared-depth information
```

The invalidated book is not retained as though it
remained authoritative.

The current book generation identifier remains part
of the runtime's identity history.

A later successfully initialized book establishes a
new book generation.

### Invalidation versus deletion

Book invalidation is not equivalent to receiving
zero-quantity updates for all previous levels.

Invalidation means that the current financial
authority has been revoked.

It does not claim that every exchange price level
was genuinely deleted.

The downstream publication protocol represents
invalidation explicitly.

---

## 31. WebSocket Snapshot Initialization

For supported WebSocket-initialized profiles, an
authoritative native snapshot can establish book state.

The ordinary snapshot path performs:

```text
Validate snapshot capability
            ↓
Validate sequence metadata
            ↓
Reserve next book generation
            ↓
Validate retained-state budget
            ↓
Construct replacement bid and ask maps
            ↓
Commit complete authoritative snapshot
            ↓
Commit sequence baseline
            ↓
Return full retained book population
```

The controller returns the full newly synchronized
book rather than only the difference relative to
the previous generation.

This is important for downstream consumers.

A consumer initializing a replacement book needs
the complete retained baseline.

---

## 32. Bitget Staged Snapshot Initialization

The Bitget V3 implementation contains a separate
snapshot-staging mechanism.

A native WebSocket snapshot alone does not establish
synchronization under the compiled policy.

The controller builds:

```rust
PendingBitgetSnapshot
```

The candidate contains:

```text
Private BookStore

Snapshot sequence

Monotonic staging timestamp
```

The candidate is not exposed through the ordinary
authoritative book accessor.

Conceptually:

```text
Bitget snapshot
       ↓
Validate snapshot
       ↓
Build private candidate
       ↓
Wait for valid bridging delta
```

During this period:

```text
Authoritative book:
    Not initialized

Accepted sequence baseline:
    Not established

Source readiness:
    Not established
```

A replacement Bitget snapshot supersedes the previous
candidate and invalidates the previously committed
book.

---

## 33. Bitget Snapshot Bridge

The first applicable bridging delta must satisfy the
implemented relationship:

```text
previous sequence <= snapshot sequence <= current sequence
```

For example:

```text
Snapshot sequence:
    100

Incoming delta:
    pseq = 95
    seq  = 105
```

The delta bridges the staged snapshot.

The controller applies it to the private candidate.

Only after successful financial validation and book
mutation does the candidate become authoritative.

The resulting output is a complete synchronized
snapshot.

```text
Staged snapshot
       +
Valid bridging delta
       =
Authoritative initialized book
```

A delta ending before the snapshot sequence can be
ignored as stale while retaining the candidate.

A delta beginning after the snapshot sequence fails
the bridge requirement.

### Coverage provenance limitation

The inspected bridge completion sets the resulting
snapshot source to WebSocket.

However, it sets the committed snapshot declared-depth
field to None.

The staged candidate does not retain the original
declared-depth field separately.

The subscription depth remains available through
its independent binding.

Preservation of the original snapshot coverage
evidence should be reviewed.

---

## 34. Bitget Pending Snapshot Resource Limits

The existing pending snapshot mechanism contains:

```text
Maximum pending snapshot levels

Maximum pending snapshot age
```

The default pending snapshot age is:

```text
30 seconds
```

The controller checks expiry when processing applicable
subsequent delta observations.

It also exposes an explicit pending-snapshot expiration
interface.

### Production timer limitation

The inspected Source executor event loop contains
recovery timers and acquisition handling.

However, it does not contain an explicit periodic
pending-Bitget-snapshot expiration branch.

Consequently, the existence of a 30-second controller
expiry policy does not independently establish that a
completely idle pending snapshot is actively expired
after exactly 30 seconds in normal daemon execution.

The snapshot may remain retained until another
applicable event or lifecycle action occurs.

The current resource and readiness consequences require
targeted runtime verification.

---

## 35. REST-Based Depth Synchronization

REST synchronization is implemented through:

```rust
RestDepthSyncCoordinator
```

Relevant implementation:

```text
integrity/depth/rest/sync.rs
```

This coordinator manages the relationship between:

- Current authoritative depth controller.
- Active snapshot synchronization attempt.
- Buffered WebSocket observations.
- Snapshot response.
- Current synchronization phase.

Its principal phases include:

```text
AwaitingAttempt

Buffering

Synchronized
```

The coordinator does not independently construct
another authoritative financial book owner.

It delegates authoritative book commitment to the
existing LiveDepthController.

---

## 36. REST Synchronization Attempt Identity

The synchronization token is:

```rust
pub struct DepthSyncToken {
    pub stream_generation: u64,
    pub attempt: u64,
}
```

This distinguishes synchronization attempts within
the applicable stream generation.

For example:

```text
Stream generation 7
├── Snapshot attempt 1
├── Snapshot attempt 2
└── Snapshot attempt 3
```

A response from attempt 1 must not be accepted
as the result of attempt 3.

The controller retains the current authorized REST
attempt.

It also retains the most recently started attempt
to prevent inappropriate reactivation of an old
attempt after ordinary invalidation.

---

## 37. REST Snapshot Request Context

The existing REST synchronization request context
associates the acquisition with:

```text
Source epoch

Synchronization token

Configured REST endpoint identity

Authorized requested depth
```

The actual endpoint is compiled against the applicable:

- Source binding.
- Exchange configuration.
- Depth format.
- Snapshot normalization requirements.

The Source executor prepares integrity before
submitting the REST request.

This allows incoming WebSocket updates to enter the
existing synchronization buffer while the REST operation
is outstanding.

The request context must remain associated with the
actual completion.

---

## 38. Pre-Snapshot Update Buffer

The existing bounded buffer is:

```rust
PreSnapshotDepthBuffer<NormalizedDepth>
```

Relevant implementation:

```text
integrity/depth/buffer.rs
```

The buffer retains normalized but unaccepted WebSocket
deltas during REST snapshot initialization.

Conceptually:

```text
Start REST snapshot request
             │
             ├── WebSocket delta 1
             ├── WebSocket delta 2
             ├── WebSocket delta 3
             │
             ▼
REST snapshot arrives
             │
             ▼
Reconcile buffered observations
```

The buffered deltas are not independently applied
to an uninitialized authoritative book.

They remain associated with the applicable
synchronization token.

---

## 39. Buffer Resource Accounting

The current production Source defaults include:

```rust
DepthBufferLimits {
    max_messages: 1024,
    max_bytes: 16 * 1024 * 1024,
}
```

The synchronization coordinator calculates a retained
memory estimate for normalized depth messages.

This estimate accounts for applicable:

- Canonical level structures.
- Retained vector population.
- Stream identity.
- Instrument symbols.
- Allocation overhead.

The effective charge is the greater of:

```text
Caller-provided accounted bytes

Internally estimated retained bytes
```

The caller cannot bypass the internal accounting
by supplying an artificially small value.

### Buffer exhaustion

When applicable limits are exceeded, synchronization
fails explicitly.

The buffer is invalidated rather than silently
dropping required observations.

A delayed snapshot response must not subsequently
complete the invalidated synchronization attempt.

---

## 40. REST Snapshot Reconciliation

When an authorized REST snapshot arrives, the
controller performs a complete candidate reconstruction.

```text
Validate current synchronization attempt
                   ↓
Validate snapshot identity
                   ↓
Validate snapshot source and classification
                   ↓
Validate snapshot sequence
                   ↓
Validate resource limits
                   ↓
Construct private candidate book
                   ↓
Transfer buffered WebSocket updates
                   ↓
Discard applicable stale updates
                   ↓
Find valid initial bridge
                   ↓
Apply remaining valid updates
                   ↓
Validate final retained book
                   ↓
Commit candidate as authoritative
```

The candidate remains private during reconciliation.

A partially reconstructed candidate must not become
the ordinary authoritative book.

The Source runtime serializes completion handling
with incoming WebSocket processing.

This prevents a new observation from bypassing the
buffered reconciliation boundary.

---

## 41. Binance Spot REST Bridge

Assume the REST snapshot establishes:

```text
lastUpdateId = 100
```

The next required identity is:

```text
101
```

Buffered WebSocket observations:

```text
95–99
98–100
100–104
105–110
```

The first two ranges are stale relative to the
snapshot.

The range 100–104 covers the next required identity.

It establishes the applicable initial bridge.

The following range continues the accepted book.

The final authoritative baseline becomes:

```text
110
```

The controller returns the complete reconstructed
book at this accepted boundary.

---

## 42. Binance Futures REST Bridge

The current futures initialization logic distinguishes
two acceptable initial bridge forms.

### Crossing the snapshot boundary

An incoming update range can cross the snapshot
boundary and extend beyond it.

For example:

```text
Snapshot:
    100

Incoming:
    U = 98
    u = 105
```

The applicable range crosses 100 and provides newer
observations.

### Direct continuation

An update can directly continue after the snapshot
when the explicit previous-update linkage agrees
with the snapshot boundary and the required next
identity is covered.

For example:

```text
Snapshot:
    100

Incoming:
    U  = 101
    u  = 105
    pu = 100
```

The inspected implementation discards updates ending
at or before the snapshot boundary.

Their absolute quantities must not overwrite the
newer snapshot state.

The exact initial bridge semantics should continue
to be verified against actual supported native
futures observations.

---

## 43. Gate.io REST Bridge

The Gate.io strategy uses:

```text
Required next update = snapshot ID + 1
```

For example:

```text
Snapshot ID:
    100

Required:
    101
```

The applicable buffered range must cover 101.

The controller discards stale ranges and rejects
ranges that begin after the required identity.

This establishes an exchange-specific joining
contract between the REST snapshot and continuous
WebSocket updates.

---

## 44. Current REST Bridge Restriction

The inspected controller requires at least one
successful applicable buffered bridging delta before
committing a REST-reconstructed book.

Consider:

```text
REST snapshot received.

Buffered updates:
    None.
```

Or:

```text
REST snapshot received.

Every buffered update is older than the snapshot.
```

The implementation does not commit the snapshot
as synchronized and retain it for a later bridging
delta.

Instead, the synchronization attempt fails with
the applicable bridge failure.

### Operational consequence

This conservative behavior may introduce unnecessary
snapshot retries when:

- An instrument has low update activity.
- REST responds before the next applicable delta.
- The snapshot is newer than every buffered update.

### Recommended investigation

Evaluate whether REST synchronization should support
a bounded staged-snapshot state similar in principle
to the existing Bitget candidate mechanism.

The implementation must preserve the actual
exchange-specific bridge requirements.

It must not publish an unbridged snapshot as a
fully synchronized continuous book.

The current fail-without-bridge behavior is confirmed.

Its operational frequency has not been measured.

---

## 45. REST Synchronization Output

A successful REST synchronization produces the
complete final retained book.

It does not publish each buffered historical
delta as an independently accepted historical
book transition.

Conceptually:

```text
REST snapshot at sequence 100

Buffered delta 101

Buffered delta 102

Buffered delta 103
```

becomes:

```text
Authoritative reconstructed snapshot
at accepted sequence 103.
```

This is suitable for initializing current
downstream order-book state.

However, it is not equivalent to preserving the
complete intermediate financial history.

### Recording significance

Future recording must distinguish:

```text
Recovered current order-book state
```

from:

```text
Recovered complete historical depth update sequence
```

The current synchronization process establishes
the first.

It does not independently establish the second.

---

## 46. Depth Recovery Execution

The Source executor coordinates applicable REST
synchronization through:

```text
SourceDepthRecoveryPolicy

SourceDepthAttempt

StreamRecoveryHandle

RecoveryCoordinator

RecoveryRestExecutor
```

The principal execution flow is:

```text
Book requires synchronization
            ↓
Prepare authorized snapshot attempt
            ↓
Initialize bounded delta buffering
            ↓
Submit recovery operation
            ↓
Acquire shared REST quota
            ↓
Execute snapshot request
            ↓
Receive authorized completion
            ↓
Normalize REST snapshot
            ↓
Reconcile book
            ↓
Publish authoritative replacement
```

The depth integrity controller does not independently
own a separate REST client.

Recovery reuses the existing shared acquisition and
rate-limiting infrastructure.

---

## 47. REST Recovery Limits

The current Source executor contains:

```rust
MAX_DEPTH_ATTEMPTS_PER_ACQUISITION = 3
```

and:

```rust
DEPTH_RETRY_DELAY = Duration::from_millis(500)
```

The attempt budget belongs to the current acquisition.

It is not necessarily three retries for every
individual recovery incident.

The counter advances when a synchronization attempt
is scheduled.

A replacement acquisition resets the corresponding
attempt ownership.

### Current retry behavior

The inspected executor can schedule another attempt
after applicable:

- Failed HTTP acquisition.
- Successful HTTP response that fails to establish
  synchronization.
- Recovery buffer exhaustion.
- Other explicitly supported recovery transitions.

Not every error classification is retryable.

Normalization and publication failures have separate
handling.

### Remaining work

Measure realistic recovery behavior under:

- Repeated native discontinuities.
- REST throttling.
- High update rates.
- Quiet instruments.
- Slow snapshot responses.
- Buffer exhaustion.

Determine whether the current fixed attempt budget
and retry delay remain operationally appropriate.

---

## 48. WebSocket-Based Recovery Limitation

This is an important current integration gap.

For profiles whose primary snapshot source is
WebSocket, the Source does not install the ordinary
REST depth recovery policy.

These include the applicable:

```text
Bybit

Bitget

OKX
```

The inspected executor's ordinary recovery method
returns immediately when no REST depth policy exists.

This is reasonable with respect to avoiding an
incompatible REST synchronization algorithm.

However, the inspected execution path does not
independently establish an alternative automatic
fresh-snapshot request mechanism.

Consider:

```text
OKX book synchronized
          ↓
Invalid previous-sequence linkage
          ↓
Authoritative book invalidated
          ↓
Further incremental updates arrive
```

Those updates cannot safely reconstruct the
authoritative book without a new compatible
snapshot.

The current controller can accept a valid replacement
snapshot if one subsequently arrives.

The inspected executor does not explicitly request
a new subscription or physical reconnection solely
because this WebSocket-initialized book requires
a fresh snapshot.

### Consequence

An unsynchronized Source may remain dependent on:

- A naturally arriving replacement snapshot.
- A later connection interruption.
- An external lifecycle transition.
- Another applicable failure or restart mechanism.

### Recommended remaining work

Establish an explicit recovery strategy for every
WebSocket-initialized continuity family.

Depending on the actual native protocol, this may
require:

- Native resubscription.
- An explicit snapshot request.
- A controlled acquisition restart.
- Another verified snapshot restoration mechanism.

Reuse the existing WebSocket manager and generation
authority.

Do not implement another independent connection
management subsystem.

---

## 49. Publication Is a Separate State Boundary

A particularly important feature of the existing
architecture is the distinction between:

```text
Internally synchronized order book

Acknowledged downstream book publication
```

Consider:

```text
Native depth update validated.

Authoritative book mutation succeeds.

Downstream publication fails.
```

The internal book may already contain the newly
accepted financial state.

A downstream consumer may still contain the previous
state.

The implementation therefore maintains a separate
publication authority.

This is necessary because restoring financial
integrity alone does not restore downstream
delivery continuity.

---

## 50. DepthPublicationFence

The existing publication authority is:

```rust
DepthPublicationFence
```

Relevant implementation:

```text
integrity/depth/publication.rs
```

Its acknowledged state is:

```rust
pub struct DepthPublicationState {
    pub stream_generation: u64,
    pub published_book_generation: Option<u64>,
    pub publication_revision: u64,
}
```

The publication revision advances on applicable
acknowledged nonempty publication transitions.

It is independent of:

```text
Native sequence

Book generation

Source generation
```

The publication fence establishes which authoritative
book transition has successfully crossed the
corresponding downstream handoff boundary.

---

## 51. Publication Phases

The existing publication phase representation is:

```rust
pub enum DepthPublicationPhase {
    Ready,
    Pending,
    ResetRequired,
}
```

### Ready

No publication preparation is currently outstanding.

### Pending

An authorized publication preparation exists but
has not yet been resolved.

A second ordinary preparation is forbidden.

### ResetRequired

An earlier publication handoff failed or its
delivery outcome is uncertain.

Normal incremental publication cannot continue
until the applicable reset protocol has established
a new authoritative downstream baseline.

These phases distinguish publication correctness
from the controller's internal synchronization state.

---

## 52. Depth Publication Events

The existing publication representation distinguishes:

```rust
DepthPublicationEvent::Invalidated

DepthPublicationEvent::Snapshot

DepthPublicationEvent::Delta
```

### Invalidated

Revokes the downstream authority of a previously
published book generation.

### Snapshot

Establishes a complete retained authoritative
book population.

It carries applicable:

- Stream generation.
- Book generation.
- Sequence baseline.
- Complete retained levels.
- Timestamp metadata.

### Delta

Provides applicable accepted changes belonging to
an already established book generation.

It carries applicable:

- Stream generation.
- Book generation.
- Sequence baseline.
- Accepted level changes.
- Timestamp metadata.

The publication protocol must preserve the
distinction between these event families.

---

## 53. Snapshot Publication Ordering

An initial book generation requires an accepted
snapshot publication.

Conceptually:

```text
Book generation 20

Snapshot
    ↓
Acknowledgment
    ↓
Delta
    ↓
Acknowledgment
    ↓
Delta
```

A delta must not cross the publication boundary
before its corresponding authoritative snapshot.

The publication fence validates that a delta
belongs to the currently acknowledged book
generation.

### Replacement snapshot

When a new authoritative snapshot replaces an
already published book, the publication preparation
contains the applicable invalidation before the
replacement snapshot.

```text
Invalidate book generation 20
              ↓
Publish book generation 21
```

The replacement must not be interpreted as an
ordinary incremental change to the previous book.

---

## 54. Publication Acknowledgment

The existing publication flow follows:

```text
Authoritative controller outcome
              ↓
Prepare publication
              ↓
Reserve publication transition
              ↓
Attempt downstream handoff
              ↓
Acknowledge successful transition
              ↓
Commit publication revision
```

The publication fence prevents overlapping
unresolved preparations.

If handoff fails, it does not simply advance its
acknowledged state.

Instead, it enters the applicable reset-required
condition.

### Important qualification

The Source's downstream acknowledgment establishes
the corresponding Router ingress handoff.

It does not independently prove:

- Delivery to every external consumer.
- Successful application by every Derived processor.
- Durable PostgreSQL commitment.
- Complete end-to-end financial history.

Those remain separate boundaries.

---

## 55. Publication Reset

An unsuccessful or uncertain publication requires
an explicit reset.

The existing fence supports:

```text
Prepare reset invalidation

Acknowledge reset invalidation

Prepare authoritative replacement snapshot

Acknowledge replacement snapshot

Resume ordinary publication
```

Conceptually:

```text
Publication uncertain
         ↓
ResetRequired
         ↓
Invalidate previous downstream book
         ↓
Receive invalidation acknowledgment
         ↓
Establish fresh authoritative snapshot
         ↓
Publish replacement snapshot
         ↓
Resume deltas
```

An ordinary incremental update cannot be used as a
replacement snapshot merely because its delivery
succeeds.

The reset protocol requires the applicable complete
authoritative book baseline.

This protects downstream consumers from extending
an uncertain retained state.

---

## 56. Confirmed REST Publication Reset Integration Issue

The existing publication fence and Source processor
contain substantial explicit reset functionality.

However, the inspected Source executor contains
an inconsistent REST reset transition.

After a publication handoff failure, the executor
can:

1. Establish the reset-required state.
2. Request downstream invalidation.
3. Verify invalidation acknowledgment.
4. Schedule a fresh REST recovery retry.

The retry subsequently calls:

```rust
recover_unsynchronized_depth(...)
```

That method first recognizes the reset condition
and checks whether invalidation has completed.

However, a later guard rejects any remaining:

```text
DepthPublicationPhase::ResetRequired
```

with an error indicating that publication reset
is required before REST recovery.

The publication fence intentionally remains in
ResetRequired after invalidation acknowledgment,
until a replacement snapshot has been successfully
published.

### Apparent conflict

```text
Reset invalidation acknowledged
              ↓
Fence remains ResetRequired
              ↓
Schedule REST snapshot retry
              ↓
Recovery method rejects ResetRequired
```

The inspected path therefore contains a contradictory
guard relative to its intended reset protocol.

### Recommended remaining work

Complete the explicit reset-specific REST recovery
transition.

Verify that the production Source executor can:

- Acknowledge downstream invalidation.
- Prepare a new REST synchronization attempt.
- Buffer applicable updates.
- Reconstruct a replacement book.
- Publish its complete authoritative snapshot.
- Return the publication fence to Ready.

Reuse the existing publication fence and processor
reset infrastructure.

Do not remove the reset-required safety mechanism.

The contradictory source-level checks were identified
during inspection.

The complete runtime failure has not been reproduced
through executable verification.

---

## 57. WebSocket Publication Reset Limitation

The Source processor contains functionality for
restoring publication from an authoritative
WebSocket snapshot.

However, the inspected executor's automatic
publication-failure handler restricts its recovery
path to REST-backed depth Sources.

When no REST recovery policy exists, that handler
returns the corresponding error rather than invoking
a complete automatic WebSocket replacement path.

Consequently, the presence of processor-level
WebSocket reset methods does not independently
establish complete production recovery.

### Required work

Integrate the existing WebSocket snapshot restoration
mechanism with the actual executor lifecycle.

Ensure that an uncertain publication can be recovered
without silently continuing ordinary deltas.

A deliberate Source retirement and restart may remain
a valid fallback when in-place reset cannot be
established safely.

---

## 58. Timestamp Composition

The existing depth integrity implementation preserves
how an accepted financial book operation was
constructed.

```rust
DepthTimestampComposition
```

contains:

```text
SingleMessage

RestReconciliation

StagedSnapshotBridge

CurrentBookHandoff
```

This is an important distinction.

### SingleMessage

One native observation produced the accepted book
operation.

### RestReconciliation

The accepted book was constructed from a REST
snapshot and buffered WebSocket updates.

### StagedSnapshotBridge

The accepted book was constructed from a staged
WebSocket snapshot and a bridging delta.

### CurrentBookHandoff

An existing authoritative book is supplied to a
newly attached internal consumer.

This is not a newly occurring native exchange
snapshot event.

---

## 59. Depth Timestamp Provenance

The accepted depth timestamp representation retains:

```rust
DepthAcceptedTimestamp
```

with applicable:

```text
Latest contributing source timestamp

Timestamp provenance

Composition
```

The latest contributing timestamp does not describe
the age of every retained price level.

For example:

```text
Bid A entered the book at 10:00.

Bid B entered the book at 10:03.

Latest accepted delta occurred at 10:05.
```

The current book state may have an accepted operation
timestamp of 10:05.

That does not establish that all retained levels
originated at 10:05.

The book representation does not independently retain
complete per-level historical observation timestamps.

### REST reconciliation

A successfully applied buffered delta can become the
latest contributing message for the reconstructed
snapshot.

The resulting timestamp describes the latest accepted
contributing operation.

It is not necessarily the maximum timestamp across
every contributing observation.

### Existing timestamp limitation

As identified in the normalization review, the
production REST recovery path currently captures its
local fallback timestamp at completion handling.

This is not the original HTTP receive timestamp.

---

## 60. Retained Depth Coverage

The existing controller exposes:

```rust
pub struct DepthCoverage {
    pub subscribed_depth: Option<u64>,
    pub retained_bid_levels: usize,
    pub retained_ask_levels: usize,
    pub synchronized: bool,
    pub snapshot_source: Option<NormalizationSource>,
    pub snapshot_declared_depth: Option<u64>,
}
```

This distinguishes configured subscription coverage from
the actual retained book population.

For example:

```text
Subscribed depth:
    500

Retained bids:
    472

Retained asks:
    489

Synchronized:
    true
```

These values describe current retained state.

They do not independently establish complete exchange-wide
order-book coverage.

A depth-limited snapshot may omit levels outside the
initially supplied population.

Later incremental observations can introduce additional
known levels.

The controller's retained-state budget constrains the
resulting total population.

### Financial implication

Future liquidity analysis must understand the actual
retained coverage.

A synchronized depth-limited book is not necessarily a
complete unlimited-depth representation of the exchange.

---

## 61. Depth Resource Limits

The existing depth architecture maintains several
independent resource bounds.

### Normalization defaults

```text
Maximum normalized depth levels:
    4096
```

### Depth integrity defaults

```rust
DepthResourceLimits {
    max_levels_per_message: 20_000,
    max_pending_snapshot_levels: 20_000,
    max_pending_snapshot_age: Duration::from_secs(30),
}
```

### Retained book defaults

```rust
DepthBookLimits {
    max_levels: 20_000,
    max_estimated_bytes: 32 * 1024 * 1024,
}
```

### Pre-snapshot buffer defaults

```text
Maximum buffered messages:
    1024

Maximum accounted bytes:
    16 MiB
```

These limits describe different retained populations.

They are not interchangeable.

The production effective limit may be constrained by
an earlier normalization or transport boundary.

---

## 62. Book Resource Budgeting

The retained book budget is implemented through:

```rust
DepthBookBudget
```

Relevant implementation:

```text
integrity/depth/book_budget.rs
```

The implementation estimates the retained memory
cost of each price level.

The estimate includes applicable:

- Decimal price key.
- BookLevel representation.
- Map and pointer overhead.
- Conservative allocation overhead.

Before applying an ordinary delta, the budget
projects the resulting retained level population.

For example:

```text
Current retained levels:
    20,000

Incoming:
    Delete one existing level.
    Insert one new level.
```

The final projected retained population remains
20,000.

A compatible replacement or deletion does not
necessarily require additional retained capacity.

### Important qualification

The projected retained population is not a complete
measurement of temporary peak allocation.

For example, an atomic batch may allocate temporary
structures or transiently contain a larger intermediate
population.

The accounting estimate does not establish a hard
process-wide RSS guarantee.

---

## 63. Private Candidate Memory

REST synchronization and staged Bitget initialization
can construct private candidate books.

These operations can temporarily retain:

```text
Snapshot representation

Buffered normalized observations

Candidate book

Temporary book changes

Prepared publication population
```

The existing architecture bounds several of these
populations independently.

However, the complete combined memory peak is not
established by one server-wide reservation.

This matters when many depth Sources require
simultaneous reconstruction.

For example:

```text
Multiple exchange connections interrupted
               ↓
Many Sources become unsynchronized
               ↓
Concurrent snapshot acquisition
               ↓
Concurrent book reconstruction
               ↓
Temporary resource pressure
```

Future Live resource management should account for
these reconstruction workloads.

It should reuse existing depth-specific limits rather
than replacing them.

---

## 64. Internal Current-Book Handoff

The existing architecture includes a mechanism for
supplying the current authoritative book to a newly
attached internal consumer.

The applicable timestamp composition is:

```text
CurrentBookHandoff
```

Conceptually:

```text
Source already synchronized
          ↓
Derived processor attaches
          ↓
Source supplies current retained book
          ↓
Derived processor establishes its baseline
          ↓
Continuous incremental processing
```

This is coordinated through the existing Source
processor and Router.

The Source serializes the handoff with authoritative
book mutations.

It does not require another exchange subscription.

It does not fabricate a new exchange event timestamp
for the complete retained book.

### Current scope

This is an internal consumer initialization mechanism.

It does not establish:

- Historical depth replay.
- Complete previous depth history.
- General Bootstrap.
- Full external consumer initialization.

The existing external streaming snapshot omission
contract remains separate.

---

## 65. Depth Source Readiness

Depth readiness depends on both integrity and
publication conditions.

The current Source readiness evaluation requires
applicable:

```text
Connected Source runtime

Synchronized authoritative book

Ready publication fence

Matching integrity/publication generation

Acknowledged published book generation
```

Consider:

```text
WebSocket connected:
    Yes

Snapshot received:
    Yes

Snapshot bridge validated:
    No
```

The Source is not financially ready.

Similarly:

```text
Internal book synchronized:
    Yes

Initial downstream publication acknowledged:
    No
```

does not establish the complete required Source
readiness condition.
ot replace missing
previous trades.

### Depth recovery

Can establish a correct current book by obtaining
a fresh authoritative snapshot and applicable
incremental continuity.

However, the replacement snapshot does not recover
every previous missing intermediate depth observation.

For example:

```text
Depth book invalidated at 10:00.

New book synchronized at 10:02.
```

The current book may be authoritative at 10:02.

The complete financial evolution between 10:00 and
10:02 remains potentially unavailable.

This distinction is essential for historical
research and future feature engineering.

---

## 68. Relationship With Historical Processing

Historical and Live already reuse the shared
BookStore representation.

This is a useful existing architectural decision.

However, the two execution environments have
different synchronization requirements.

Historical processing can operate against:

- Finite recorded datasets.
- Explicit publication boundaries.
- Recorded snapshot populations.
- Historical causal order.
- Established reconstruction context.

Live processing must additionally handle:

- Continuous native arrival.
- Physical connection interruption.
- Subscription restoration.
- Asynchronous snapshot acquisition.
- Runtime generation authority.
- Bounded recovery buffering.
- Downstream publication acknowledgment.

Shared financial book mutation does not mean that
Historical and Live execution should have identical
runtime synchronization machinery.

Financial equivalence should be verified for
compatible input histories.

---

## 69. Relationship With PostgreSQL Recording

The current depth integrity contract demonstrates why
recording cannot be reduced to storing independent
price-level rows.

A reconstructable financial recording must preserve
applicable:

```text
Source identity

Native financial observation identity

Snapshot boundaries

Delta boundaries

Complete atomic level populations

Book generation

Acquisition generation

Native sequence evidence

Timestamp provenance

Invalidation

Recovered-state classification

Durable recording positions
```

For example:

```text
Recording row:
    BTCUSDT bid 60000 quantity 2
```

does not independently establish whether the row
belongs to:

```text
Initial snapshot

Incremental delta

Replacement snapshot

Recovery-produced snapshot
```

Those distinctions affect reconstruction.

The current PostgreSQL recording architecture must
be evaluated against these actual Live publication
contracts before enabling automatic recording.

---

## 70. Recording Accepted Depth State Versus Native History

The existing Live book application can suppress
unchanged level operations.

REST synchronization can combine a snapshot and
multiple buffered deltas into one final reconstructed
snapshot.
must explicitly determine
which representation is required.

It must not accidep With Bootstrap

Future Bootstrap preparation requires reconstructable
financial history and sufficient initialization context.

The current depth architecture already establishes
important reusable concepts:

- Authoritative snapshot boundaries.
- Atomic depth operations.
- Native sequence semantics.
- Book generations.
- Coverage evidence.
- Invalidation.
- Current authoritative book handoff.
- Financial reconstruction.

However, the current in-memory depth recovery
mechanisms are designed for bounded live acquisition
synchronization.

They are not intended to prepare hours or days of
Historical financial observations.

Bootstrap will have separate responsibilities involving:

```text
Historical Pipeline publications

PostgreSQL recordings

Committed Live segments

Preparation and reconciliation boundaries
```

Do not implement Bootstrap as another private
order-book synchronization subsystem inside the
current depth controller.

---

## 72. Existing Depth Integrity Verification

The existing deterministic verification resides within:

```text
engine/tests/live/integration/integrity/
├── depth_publication.rs
├── depth_recovery.rs
├── failure_injection.rs
├── incident_lifecycle.rs
│
└── facade/
    ├── all_profiles.rs
    ├── depth_lifecycle.rs
    ├── depth_processing.rs
    └── rest_snapshot_sync.rs
```

Additional unit verification exists throughout:

```text
engine/src/live/integrity/depth/
```

The implementation contains substantial tests
covering applicable:

- Snapshot initialization.
- Valid incremental updates.
- Stale observations.
- Invalid sequence handling.
- Atomic financial mutation.
- Replacement snapshots.
- Generation fencing.
- Bitget snapshot staging.
- REST synchronization.
- Retained book capacity.
- Snapshot resource limits.
- Buffer exhaustion.
- Publication acknowledgment.
- Publication reset.

The existence of these tests does not establish
fresh successful execution.

---

## 73. Representative Controller Tests

The controller contains representative tests including:

```text
snapshot_initializes_book_and_sequence

valid_delta_advances_book_and_sequence

stale_delta_does_not_mutate_book

invalid_sequence_invalidates_book

malformed_batch_never_partially_mutates_book

replacement_snapshot_removes_obsolete_levels

obsolete_generation_cannot_modify_book

delta_before_snapshot_requires_recovery

bitget_snapshot_is_staged_not_synchronized

bitget_valid_bridge_commits_candidate_atomically

bitget_failed_bridge_invalidates_candidate

bitget_reset_delta_requires_new_snapshot

bitget_new_generation_discards_pending_snapshot
```

These establish useful existing verification boundaries
for authoritative book-state behavior.

They should be reused when completing the remaining
runtime integration.

---

## 74. Representative REST Recovery Tests

Existing REST synchronization tests include:

```text
rest_snapshot_bridges_buffered_deltas_and_publishes_book

obsolete_rest_response_cannot_complete_newer_attempt

wrong_rest_instrument_invalidates_without_book_commit

missing_bridge_cannot_publish_partial_snapshot

invalid_rest_request_preserves_current_attempt

buffer_overflow_cancels_rest_attempt_and_fences_late_response

retained_book_limits_reject_oversized_rest_snapshot
```

These provide substantial verification infrastructure
for the private candidate reconstruction and
attempt-fencing contracts.

Future tests should exercise the actual production
Source assembly rather than only the individual
controller or ingress interface.

---

## 75. Representative Publication Tests

Existing depth publication tests include:

```text
snapshot_and_deltas_reach_publication_in_order

pending_publication_prevents_next_handoff

failed_publication_requires_invalidation_and_snapshot

obsolete_source_epoch_cannot_mutate_authoritative_book

invalid_sequence_revokes_publication_authority

repeated_failed_reset_handoffs_preserve_invalidation

stale_snapshot_cannot_restore_publication_after_reset

current_authoritative_snapshot_can_restore_after_delivery_reset

legacy_depth_publication_does_not_invent_timestamp_provenance
```

The tests establish detailed publication-fence
behavior.

However, verification of the fence in isolation
does not independently establish that the production
Source executor successfully completes every reset
transition.

The confirmed reset integration inconsistency should
receive an actual executor-level regression test.

---

## 76. Existing Source-Level Verification

The current Source-level depth tests reside within:

```text
engine/tests/live/integration/source/depth.rs
```

Representative scenarios include:

```text
depth_profile_capability_matrix

retryable_depth_http_failure_recovers

depth_http_unavailable_exhausts_bounded_retry_budget

malformed_depth_http_response_fails_safely

snapshot_cannot_bridge_buffered_depth_fails_safely

uncertain_depth_snapshot_publication_never_becomes_ready

failed_depth_invalidation_is_not_reported_as_clean_shutdown

depth_buffer_overflow_revokes_snapshot_and_restarts_bounded_recovery

accepted_depth_gap_invalidates_and_recovers_through_rest
```

These are valuable existing integration scenarios.

The remaining work should extend them to establish
complete automatic recovery across all supported
snapshot-source families.

---

## 77. Current Implementation Status

These classifications describe inspected implementation
rather than newly executed verification.

| Capability | Current status |
|---|---|
| Shared L2 BookStore | Implemented |
| Exact native price keys | Implemented |
| Atomic snapshot replacement | Implemented |
| Atomic incremental book updates | Implemented |
| Zero-quantity deletion | Implemented |
| Depth Source identity binding | Implemented |
| Acquisition epoch fencing | Implemented |
| Book generation ownership | Implemented |
| Exchange continuity compiler | Implemented |
| Binance Spot continuity | Implemented |
| Binance Futures continuity | Implemented |
| Bybit continuity | Implemented |
| Bitget continuity | Implemented |
| OKX continuity | Implemented |
| Gate.io continuity | Implemented |
| Native checksum verification | Missing |
| WebSocket snapshot initialization | Implemented |
| Bitget staged snapshot | Implemented |
| Bitget bridge validation | Implemented |
| Active idle snapshot expiration | Not established |
| REST synchronization coordinator | Implemented |
| Bounded pre-snapshot buffer | Implemented |
| REST snapshot reconciliation | Implemented |
| Private candidate reconstruction | Implemented |
| Retained book resource accounting | Implemented |
| Automatic REST recovery | Implemented with restrictions |
| Automatic WebSocket fresh-snapshot recovery | Incomplete |
| Publication fence | Implemented |
| Snapshot-before-delta publication | Implemented |
| Explicit invalidation | Implemented |
| Publication reset primitives | Implemented |
| Production REST publication reset | Contains integration inconsistency |
| Production WebSocket publication reset | Incomplete |
| Internal current-book handoff | Implemented |
| External full-book initialization | Not provided |
| Complete depth recording | Missing |
| Historical depth continuity recovery | Not established |
| Production-path exchange verification | Requires execution |

---

## 78. Recommended Remaining Work

The existing depth integrity architecture should be
preserved.

The principal remaining tasks concern production
recovery integration and financial verification.

### Priority 1 — WebSocket snapshot recovery

Establish explicit automatic fresh-snapshot restoration
for WebSocket-initialized depth Sources.

Verify the appropriate native mechanism for each
supported exchange family.

### Priority 2 — REST publication reset

Correct the contradictory reset-required checks.

Establish an actual successful replacement snapshot
after acknowledged downstream invalidation.

### Priority 3 — WebSocket publication reset

Connect existing processor-level reset functionality
to the actual Source executor lifecycle.

Preserve conservative failure behavior.

### Priority 4 — Exchange-specific financial semantics

Resolve outstanding normalization and transport issues,
including:

- Bitget inverse quantity denomination.
- Gate.io required handshake headers.
- Gate.io native settlement routes.
- Actual supported sequence and reset behavior.

### Priority 5 — REST bridge behavior

Evaluate bounded waiting for a valid initial
bridging update when the snapshot is newer than
all currently buffered observations.

Do not weaken the synchronization contract.

### Priority 6 — Resource and timeout verification

Measure representative:

- Retained book memory.
- Snapshot reconstruction peaks.
- Buffered depth update populations.
- Simultaneous recovery workloads.
- Pending snapshot age.
- Recovery attempt exhaustion.

Verify actual idle pending-snapshot expiration.

### Priority 7 — Coverage and recording semantics

Establish the precise recording contract for
snapshot, delta, invalidation and recovery boundaries.

Distinguish accepted reconstructed state from
complete native observation history.

### Priority 8 — Exchange checksum evidence

Determine actual applicable checksum support.

Implement only verified checksum contracts that
are needed for supported financial feeds.

### Priority 9 — Production verification

Reuse existing tests.

Execute representative actual public exchange
acquisition and recovery scenarios.

Verify the normal production configuration and
Source execution paths.

---ion was demonstrated.
# 80. Architectural Conclusion

MarketForge already contains a substantial
exchange-aware depth integrity subsystem.

Its established architecture provides:

```text
Authoritative Source identity
             ↓
Native sequence validation
             ↓
Snapshot synchronization
             ↓
Private candidate reconstruction
             ↓
Atomic authoritative book mutation
             ↓
Generation-specific publication
             ↓
Explicit downstream acknowledgment
```

The principal remaining work is not to recreate
order-book reconstruction.

It is to complete automatic recovery and publication
reset integration across the supported exchange
families.

Preserve the shared BookStore.

Preserve native sequence semantics.

Preserve atomic financial operations.

Preserve acquisition and book generation authority.

Preserve explicit downstream invalidation.

Establish truthful retained coverage.

Distinguish recovered current book state from
recovered historical financial continuity.

Complete durable recording against the actual
financial publication contract.
The identified integration limitations are grounded
in inspected source paths.

Their complete operational consequences require
targeted executable verification.

---

#

## 79. Inspection Limitations

This document is based on the specified GitHub
repository revision.

No fresh compilation was performed.

No deterministic integrity tests were executed.

No public exchange WebSocket connections were
established.

No actual REST snapshot requests were executed.
performance measurements
were performed.

No actual book corrupt
No financial sequence contract was independently
verified against current exchange documentation
during this implementation inspection.

No production reconstruction ntally claim complete native
historical coverage when only accepted reconstructed
book-state publications were retained.

This is especially important for future Bootstrap
reconciliation with Historical publications.

---

## 71. Relationshi
Consequently, recording accepted Router depth
publications is not necessarily equivalent to
recording the original normalized native message
population.

These are distinct products.

### Accepted book-state history

Preserves the authoritative book evolution exposed
to downstream financial consumers.

### Native observation history

Preserves original applicable native snapshot and
delta observations, including their source boundaries.

The future recording design 
This separation should be preserved.

---

## 66. Source Interruption

When the currenover missing individual executions.

A newly received trade cannt acquisition is interrupted, the
depth Source must revoke its applicable book
authority.

Conceptually:

```text
WebSocket disconnect
         ↓
Revoke acquisition epoch
         ↓
Invalidate authoritative book
         ↓
Publish downstream invalidation
         ↓
Cancel or fence obsolete recovery work
         ↓
Establish replacement acquisition
         ↓
Synchronize replacement book
```

A previous book must not remain authoritative
mereerent financial objectives.

### Trade recovery

Attempts to recly because its retained levels are still
available in memory somewhere.

A new connection establishes transport availability.

It does not automatically establish a valid order
book.

---

## 67. Relationship With Trade Recovery

Trade and depth recovery have fundamentally
diff
