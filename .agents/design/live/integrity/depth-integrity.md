# Depth Integrity and Synchronization

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Integrity |
| Family | Depth integrity and synchronization |
| Responsibility | Establish and maintain the validity of selected market-state semantics. |
| State ownership | Independent depth stream and reconstruction context. |

Use the existing implementation under `engine/src/live/integrity/depth/` as an architectural reference.

Develop new implementations within Workshop and reusable capability-specific contracts within SDK.

Keep synchronization, optional integrity verification, order book storage and recovery execution independently selectable.

## 2. Reconstruction-Dependent Integrity

Integrity requirements derive from the selected market-state semantics and downstream consumer contracts.

| Market-state strategy | Required guarantees |
|---|---|
| No depth processing | No depth integrity machinery. |
| Native BBO | Applicable identity, ordering and freshness guarantees. |
| Independent bounded snapshots | Snapshot validity and applicable ordering. |
| Incremental absolute reconstruction | Initial synchronization and applicable sequence continuity. |
| Incremental relative reconstruction | Synchronization, continuity, ordering and duplicate prevention. |
| Approximate market state | Explicitly declared tolerance for incomplete observations. |
| Authoritative reconstruction | All applicable reconstruction guarantees. |

Missing intermediate independent snapshots does not necessarily invalidate subsequent snapshots.

Missing incremental updates may invalidate all subsequent reconstructed state.

Storage selection between BTreeBook, DenseBook and SortedVecBook does not independently determine integrity requirements.

Recording requirements remain independent of live market-state validity.

## 3. Synchronization Policies

| Policy | Responsibility |
|---|---|
| `NoSynchronization` | No reconstruction or synchronization required. |
| `SnapshotOnly` | Independently authoritative snapshots. |
| `WebSocketSnapshot` | Establish baseline from an authoritative WebSocket snapshot. |
| `WebSocketSnapshotBridge` | Stage snapshot until a compatible incremental update establishes continuity. |
| `RestSnapshotBridge` | Reconcile REST snapshot with buffered WebSocket updates. |

Select synchronization policies according to native feed contracts and required reconstruction semantics.

Do not allocate synchronization buffers or maintain reconstruction state where unnecessary.

## 4. Continuity Policies

Reuse applicable legacy continuity patterns.

| Policy | Legacy application |
|---|---|
| `RangeContinuity` | Binance Spot, Gate.io. |
| `RangeAndPreviousContinuity` | Binance Futures. |
| `PreviousSequenceContinuity` | Bitget, OKX. |
| `MonotonicCrossSequence` | Bybit. |
| `Unsequenced` | Feeds without applicable sequence guarantees. |

Support protocol-defined:

- Overlapping sequence ranges.
- Stale update handling.
- Previous-sequence linkage.
- Equal-sequence keepalives.
- Linked sequence decreases.
- Sequence resets.
- Snapshot bridging conditions.

These are native protocol constraints, not freely selectable correctness parameters.

Verify applicability independently for each feed, market and encoding.

Monotonic nonconsecutive sequences do not independently establish complete update coverage.

Overlapping relative updates require explicit reconciliation; do not apply previously consumed quantity changes twice.

## 5. Integrity Capabilities

| Capability | Requirement |
|---|---|
| Source identity validation | Mandatory where required. |
| Initial synchronization | Reconstruction-dependent. |
| Sequence continuity | Reconstruction- and protocol-dependent. |
| Generation fencing | Required where obsolete results may arrive. |
| Atomic message application | Required by applicable mutation contracts. |
| Checksum verification | Protocol- and consumer-dependent. |
| Crossed-book detection | Optional diagnostic. |
| Timestamp regression monitoring | Optional diagnostic. |
| Cross-feed consistency | Optional diagnostic. |
| Freshness monitoring | Consumer-dependent. |

Allow the end user to select optional integrity capabilities.

Do not disable guarantees necessary for the selected reconstruction contract.

Support explicitly approximate or unverified market-state contracts without presenting their outputs as authoritative state.

## 6. Synchronization Buffer Variants

Where snapshot bridging requires temporary update retention, support compatible:

- Preallocated bounded buffers.
- Dynamically allocated bounded buffers.
- Native message retention.
- Decoded or compact representation retention.

Parameterize message capacity, memory limits and synchronization deadlines.

Preserve required message boundaries and ordering.

Buffer overflow or failed reconciliation must invalidate the affected synchronization attempt.

## 7. State Transitions

Distinguish:

- Uninitialized state.
- Pending synchronization.
- Valid reconstructed state.
- Invalidated state.
- Explicitly unverified or approximate state.

Do not expose partially synchronized state as authoritative.

Commit sequence baselines and auxiliary state only after successful corresponding book mutations.

Reject obsolete acquisition generations and synchronization results.

Invalidate authoritative state when mandatory reconstruction guarantees fail.

Recovery execution remains external.

## 8. Static Specialization

Resolve required integrity and synchronization capabilities statically.

Support zero-sized disabled policies.

Eliminate unnecessary:

- Sequence and checksum extraction.
- Integrity metadata storage.
- Continuity checks.
- Synchronization buffers.
- Diagnostic state.
- Recovery request machinery.

Evaluate continuity before expensive payload decoding where protocol semantics permit.

Operate directly on compatible native or compact representations.

Do not impose a universal integrity controller, mandatory allocation, synchronization or dynamic dispatch.

## 9. Verification

Establish reusable conformance cases covering applicable:

- Snapshot initialization and replacement.
- Snapshot bridging.
- Sequence continuity and overlap handling.
- Stale updates and duplicate prevention.
- Keepalive and maintenance exceptions.
- Sequence resets.
- Generation fencing.
- Failed mutation and baseline preservation.
- Buffer exhaustion.
- Checksum verification.
- Coverage and validity classification.
- Disabled capability behavior.

Reuse applicable legacy tests and independently verified native fixtures.

Benchmark compatible implementations under equivalent reconstruction and integrity guarantees.
