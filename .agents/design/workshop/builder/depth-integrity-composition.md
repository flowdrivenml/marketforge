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

See [Depth Integrity and Synchronization](../../live/integrity/depth-integrity.md).
See [Order Book Composition](order-book-composition.md).

## 6. Paired ordinary and RPI authority

**Proposed for generated loopback diagnostics.** The [handwritten D10
pair](../../../../engine/src/live/tests/live_depth.rs) runs independent
books. The [D13 generator](../../../../workshop/builder/generate_depth.py)
currently constructs one depth session. A pair lets the caller inspect
two views of one instrument with distinct liquidity definitions.

### 6.1 Selection and identity

Wrap a validated ordinary `Depth` in an explicit pair selection. Derive
its second binding by changing only the channel. Preserve existing
[single selections](../../../../workshop/builder/depth.py). Use the
[OKX catalog](../../../../workshop/components/connectivity/exchanges/src/okx.rs)
spot JSON routes at 400 levels and 100 ms, native base size and WebSocket
initialization. Share revision, units, bounded storage configuration,
change and analytics options, proof requirements and operational settings.
Instantiate mutable state twice.

| Stream | Channel | Four-field row semantics |
|---|---|---|
| 0 | `books` | Price, quantity, reserved zero and count |
| 1 | `books-rpi` | Price, total quantity, organic quantity and count |

The [decoder](../../../../workshop/components/parsing/depth/src/json.rs)
selects the row shape by exact route. The [normalizer](../../../../workshop/components/parsing/depth/src/normalize.rs)
uses the total once and checks that organic quantity does not exceed it.
Adding either the organic amount or the other book could double count
liquidity. Never combine these views or infer synchrony from equal positions.

Validate both actual selections through the [D13 adapter](../../../../workshop/components/declarations/examples/registry/depth.rs).
Export each single specification with its own route and request. Keep
the wrapper outside the exported configuration. Resolve both under
one stable set of build inputs and one assessment. Distinguish each
owner's feed, socket, session and consumer wiring even where component
identities recur. The adapter's stream zero for checking valuation terms
cannot establish runtime identity. Bind analytics to the actual stream.

### 6.2 Independent publication and retirement

Generate two direct [D10](../../../../engine/src/live/live_depth.rs)
calls on one current-thread runtime. Both connect to one nonzero literal
loopback listener. Each starts at generation 1 with its own subscription,
heartbeat, acknowledgment deadline, empty store, integrity state, optional
changes and optional analytics. Apply the same positive publication cap
separately. A confirmed book can publish and retire while its peer awaits
confirmation. Neither acceptance order nor socket arrival assigns identity.

Apply the [OKX continuity rule](../../../../workshop/components/integrity/src/policy.rs)
within each stream. A linked decrease can advance the publication ordinal
without advancing generation. An empty linked keepalive at the same
sequence consumes neither an ordinal nor allowance. Publish only committed
views. Preserve coverage, change semantics and per-stream event order.
Interleaving conveys no cross-stream order.

Normal limit retirement revokes only that view. Await the other session.
With reconnects disabled, premature Close, a gap or another terminal
session error fails the invocation and cancels outstanding work. Identify
the initiating stream and cause. Cancellation revokes the sibling's view
without attributing the integrity failure to its data. This joint lifetime
is diagnostic policy. See [Builder §§7.9–7.11](DESIGN.md#79-invalidation-propagation).

### 6.3 Revocation under output pressure

D10 installs `Delivery` before connecting. Its terminal `close` invokes
`Invalidated` synchronously, including on future drop. Observed Close and
drop coalesce. A session can therefore invalidate without having published.
A never-polled future has no guard. Do not synthesize a second terminal
event or confuse intermediate invalidations with retirement.

Revoke local query authority before attempting output, including when
output has failed. Keep borrowed books and changes inside the callback.
The single-session stdout lock can block both futures if carried into
a pair. Reuse the [diagnostic writer](../../../../workshop/builder/diagnostics.rs)
for owned lines with nonblocking admission, four queued lines, concurrent
failure observation and a one-second drain after releasing session senders.
The queue limits line count. Publication size depends on the selected data.

Ordinary callback refusal reaches D10 as backpressure. Terminal `close`
ignores the callback result. Record failed terminal admission independently
so it stops a pending sibling and precludes successful exit even when
both calls return success. Preserve the initiating error through cleanup.
Require both limits, successful terminal reporting and successful drain
for exit zero. Output can be lost on failure. Printed records are historical
diagnostics and never confer query authority.
