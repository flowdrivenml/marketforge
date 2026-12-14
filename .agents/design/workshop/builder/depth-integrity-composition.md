# Depth Integrity Composition

## 1. Composition Patterns

| Market-state strategy | Required composition |
|---|---|
| No depth processing | Exclude depth integrity entirely. |
| Native BBO | Applicable identity, ordering and freshness policies. |
| Independent snapshots | Snapshot validation without incremental synchronization. |
| WebSocket snapshot + delta | Snapshot initialization and protocol-specific continuity. |
| WebSocket snapshot + bridge | Staged initialization and bridge validation. |
| REST snapshot + delta | Snapshot acquisition, bounded buffering, bridge validation and continuity. |
| Relative reconstruction | Applicable synchronization, ordering and duplicate prevention. |
| Approximate reconstruction | Explicitly declared reduced integrity guarantees. |

Resolve requirements from native feed contracts, selected reconstruction semantics and downstream consumers.

Storage implementation does not independently determine integrity requirements.

## 2. Selection Dimensions

| Dimension | Candidate selection |
|---|---|
| Synchronization | None, snapshot-only, WebSocket, WebSocket bridge, REST bridge. |
| Continuity | Range, previous-sequence, combined, monotonic, unsequenced. |
| Optional verification | Checksum, crossed-book detection, timestamp monitoring, cross-feed consistency. |
| Buffer storage | Native messages, decoded messages, compact representations. |
| Buffer allocation | Preallocated or dynamically allocated bounded storage. |
| Resource parameters | Message capacity, memory limits, synchronization deadlines. |
| Failure response | Invalidation, reporting, compatible recovery. |

Native continuity and bridging rules are compatibility constraints, not optimization parameters.

## 3. Static Specialization

- Eliminate unused synchronization and verification capabilities.
- Extract only required sequence and checksum metadata.
- Retain only required continuity baselines.
- Allocate synchronization buffers only where required.
- Exclude unnecessary REST acquisition dependencies.
- Specialize continuity policies independently of book storage.
- Share integrity state where source authority, reconstruction semantics and lifecycle are compatible.
- Discard integrity metadata after its final required consumer.

Do not impose a universal depth integrity controller.

## 4. Correctness Constraints

- Preserve mandatory reconstruction guarantees independently of optional integrity settings.
- Commit sequence baselines and auxiliary state consistently with successful book mutations.
- Prevent obsolete generations and synchronization attempts from modifying authoritative state.
- Reject incompatible feed, reconstruction, integrity and recovery compositions.
- Never expose approximate or unverified state as authoritative.
- Do not infer complete coverage from nonconsecutive sequence metadata.

## 5. Performance Evaluation

Compare compatible implementations under equivalent reconstruction guarantees.

Evaluate steady-state processing separately from initialization, synchronization and recovery.

Account for validation cost, metadata extraction, buffer memory, allocation frequency and end-to-end latency.

See [Depth Integrity and Synchronization](../../live/Integrity/depth-integrity.md).
See [Order Book Composition](order-book-composition.md).
