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

**Implemented for [experimental loopback diagnostics](../../../../workshop/builder/README.md#paired-okx-depth).**
The [D13 generator](../../../../workshop/builder/generate_depth.py)
can run independent books as in the [handwritten D10 pair](../../../../engine/src/live/tests/live_depth.rs).
This lets the caller inspect two views of one instrument with distinct
liquidity definitions. The original v1 pair runs one generation per stream.
The opt-in v2 pair follows [§11.1](#111-reconnect-ownership-decision).

### 6.1 Selection and identity

`DepthPair(ordinary=spec)` wraps a validated ordinary `Depth`.
The [selection](../../../../workshop/builder/depth.py) exposes the ordered
pair through `members`. By default only the channel changes for RPI.
Single selections keep their existing shape. The pair uses the
[OKX catalog](../../../../workshop/components/connectivity/exchanges/src/okx.rs)
spot JSON routes at 400 levels and 100 ms, native base size and WebSocket
initialization. Share revision, units, storage unless overridden under §6.4,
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

The generator drives two direct [D10](../../../../engine/src/live/live_depth.rs)
calls with `tokio::try_join!` on one current-thread runtime. Both connect
to one literal loopback listener on a nonzero port. Each starts at
generation 1 with its own subscription,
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

The [paired oracle](../../../../workshop/conformance/paired_depth.py)
checks each complete publication including the route, ordered bid and
ask totals, versions and change records. Normalize only the bounded
receipt time. Require the exact initiating stream and cause on terminal
failure in both v1 and v2.

### 6.3 Revocation under output pressure

D10 installs `Delivery` before connecting. Its terminal `close` invokes
`Invalidated` synchronously, including on future drop. Observed Close and
drop coalesce. A session can therefore invalidate without having published.
A never-polled future has no guard. Do not synthesize a second terminal
event or confuse intermediate invalidations with retirement.

For inline diagnostics, remember write failure even inside the terminal
callback. Require a successful flush before reporting success. This
path writes synchronously and may block on its consumer.

Revoke local query authority before attempting output, including when
output has failed. Keep borrowed books and changes inside the callback.
The single-session stdout lock can block both futures if carried into
a pair. Reuse the [diagnostic writer](../../../../workshop/builder/diagnostics.rs)
for owned lines with nonblocking admission, four queued lines, concurrent
failure observation and a one-second drain after releasing session senders.
The queue limits line count. Publication size depends on the selected data.

Ordinary callback refusal reaches D10 as backpressure. Terminal `close`
ignores the callback result. Each generated future remembers refusal
and checks it after a successful D10 return, before reporting success to
the join. This stops a pending sibling and precludes successful exit.
The [terminal refusal case](../../../../workshop/builder/test_depth_terminal.py)
holds a publication in a single-slot queue and checks that revocation
precedes the failed write. Preserve the initiating error through cleanup.
Require both limits, successful terminal reporting and successful drain
for exit zero. Output can be lost on failure. Printed records are historical
diagnostics and never confer query authority.

### 6.4 Role-specific stores

**Implemented H01.4 and H02.4.** Permit a narrow exception to §6.1
under [explicit permissions](COMPATIBILITY.md#5-ordered-store-permissions-for-paired-books).
In the concrete paired specification keep `ordinary` unchanged.
An optional sibling `rpi_store` contains exactly `storage`, `capacity`
and `grid` in the existing Store representation, with null for a
non-dense grid. Canonicalize equal stores to absence. Preserve old
serialized inputs and generated sources in that case. Apply the
override only to the derived RPI member before native selection.

Bind both roles through dispatch, compatibility, assessment and cache
validation. Generate two static store constructions in the
[paired runner](../../../../workshop/builder/generate_depth.py).
Keep independent books and the existing shared writer. A price outside
one owner's dense grid says nothing about the other's domain. Check each
trace against its own single-book control and preserve §§6.2–6.3 on
failure. Reject mixed pairs at the uniform §7 verifier boundary before
running peers or returning evidence.

## 7. Reusing paired verification

**Implemented H05.1.** Limit the claim to the selected §6 pair and the
exact synthetic prefix scenario under examination. Validate the
[selection decision](COMPATIBILITY.md#22-selection-and-freshness)
first. Reassess the concrete plan even if the policy now yields the
same winner. A changed policy alone need not invalidate an identical
case after that reassessment.

### 7.1 Applicable evidence

Form the scope before running the peer. Include the complete fresh
assessment digest, selection, recipe and profile, executable digest,
ordered owners and settings, case and expected outcome, fixture,
framing, driver, oracle and execution conditions. Include both exact
single controls when claiming agreement with them. A paired trace alone
cannot answer that question. Keep agreement between profiles separate
from the individual outcomes. Revalidate inputs after execution and
at every reuse. A change to proof can preserve `plan.identity`. A
changed ceiling can preserve executable bytes. Neither suffices for reuse.

The existing [peer records](../../../../workshop/builder/test_depth_pair.py)
hash a canonical JSON string for their filenames. C06 assessments hash
the object. Preserve both formats. These records lack the complete scope
above. File presence or a recorded success alone grants no authority.

### 7.2 Result ownership

Builder requests the required cases and reports coverage. Conformance
owns execution and the process-local set of observed results. No second
persistent evidence store. Require checked observations even under
optimized Python, or explicitly refuse that mode before execution.
A correctly observed expected refusal can pass its case. Distinguish
it from a harness exception, unexpected exit, cancellation or failed
comparison. An exact contradictory failure blocks reuse of a prior
pass. Keep unrelated cases independent. Incomplete runs never establish
a pass. Do not rewrite historical receipts, upgrade the experimental
plan or imply verified production eligibility.

## 8. Generated same-socket recovery validation

**Implemented H08.1.** Compare direct and prefix analytics on the
[generated Binance differential book](../../../../workshop/builder/test_depth.py).
Use the same explicit invocation for both. Bind the WebSocket and HTTP
addresses to local scripts through [Artifact.command](../../../../workshop/builder/artifact.py).
The existing [peer](../../../../workshop/builder/depth_peers.py) also exercises
raw argument overrides. An observation under those overrides cannot
establish coverage of different plan defaults.

Use the [handwritten gap control](../../../../engine/src/live/tests/live_depth.rs)
and [Live delivery rules](../../../../engine/src/live/DEPTH.md#binding-and-delivery)
as the independent lifecycle contract. On one subscription, withhold
each HTTP response until a transport Pong proves receipt of the scripted
tail. Bound waits and drain output concurrently. After snapshot 10 and
tail through 11, wait for the first publication before sending gap 15.
Change the bid quantity in the second replay so stale analytics cannot
satisfy the oracle.
Revoke the first view before reacquisition. Recovery must reach the gap,
even when the proposed replacement advances beyond the last publication.

| Second acquisition | Required observation |
|---|---|
| Image 16 and tail through 17 | Publish ordinal 2 in generation 1 with fresh quantities, then invalidate at the limit. |
| Image 7 through 8 or image 12 through 13 | Fail integrity. Neither stale history nor partial progress restores authority. |
| First request consumed the entire weight allowance | Fail budget admission without a second HTTP request. |
| Malformed replay while the second response is withheld | Fail closed without exposing the replacement. |

Both publications on success are recovered snapshots with no incremental
change list. Check the book and analytics versions and exact scaled answers
against independently computed expectations. Agreement between two paths
sharing a decoder alone cannot prove correctness. Require the exact
recovering, publication and invalidation sequence, including terminal
revocation on unsuccessful reacquisition. Distinguish an expected refusal
from a hung peer, truncated output or harness error.

Apply §7 to each comparison. Bind both assessed binaries, actual settings,
script, oracle and case, including expected failure. Keep coverage local
to that session. These checks cover one generation and cannot establish
reconnect, production readiness or historical continuity.

## 9. Authority before the first publication

**Implemented H08.2.** The [gap control](../../../../workshop/conformance/recovery_peer.py)
in §8 starts with a confirmed subscription. Verify the preceding boundary
separately. Keep its Binance fixture with one change to the weight-5
configuration, a publication limit of one. Bind the actual acknowledgment
deadline and limit. Keep the existing two-publication cases and defaults
distinct. This check establishes when a book can first be consumed.
It supplies no deployment readiness signal.

[Live depth](../../../../engine/src/live/live_depth.rs) retains one early
frame during confirmation. Fence an early update covering 9 through 11
with a transport Ping and observe its Pong before the matching reply.
No HTTP acquisition or book is allowed yet. After confirmation require
one request for image 10 on the §8 route. The early update alone must
supply the bridge. Expect recovering, exactly one recovered publication
at 11 with ordinal one, then terminal invalidation. Check generation,
absence of incremental changes and both analytics as in §8. A second
early update, incorrect correlation or expired confirmation must fail
before acquisition. Check the distinct native causes and a single
terminal revocation.

Exercise the [generated limits](../../../../workshop/builder/generate_depth.py)
separately after normal confirmation. Hold the HTTP response open.
Send small valid continuous updates within the byte budget. At 128
frames fence the complete tail with Pong before returning image 10.
Change the final quantity and require the complete final version in the
only publication. An additional frame must exhaust the replay bound.
A peer Close during the wait also precludes publication. For both
failures require recovering then invalidation, the corresponding cause,
cancellation of the request and no retry. Avoid waiting for a Pong after
a terminal event. Use bounded observations and cleanup on every path.

## 10. Bybit full recovery after an update ID reset

**Implemented H08.3.** Use the [native bridge control](../../../../workshop/components/recovery/tests/bridges.rs)
and [integrity rules](../../../../workshop/components/integrity/src/bridge.rs)
independently of generated output. For spot `orderbook.full` at 200 ms
with no WebSocket depth, request the 10,000-level image from
`/v5/market/full_orderbook?category=spot&symbol=X`. Each request costs
one. Confirm the selected route and policy through D10. Stay on one
subscription throughout. Apply §§7–8 for evidence and bounded fencing.

Use pairs in `(u, seq)` order. Fence a matching buffered delta before
returning image (12, 30). After publication send reset (1, 34).
Require invalidation before reacquisition. The engine sequence sets a
floor even though the update counter can restart. Across independent
scripts exercise the following outcomes.

| Replacement after reset | Required result |
|---|---|
| (2, 34) with matching delta | Recover with changed quantities at ordinal two in generation one, then revoke at the publication limit. |
| (20, 33) with matching delta | Reject as unmatched even though the update counter advanced. |
| Image (2, 34) with only (3, 34) buffered | Reject as unmatched. Equal engine sequence alone does not establish a bridge. |
| One weight unit already spent out of one | Refuse before issuing a second request. |

Check recovering and terminal events, full replacement without incremental
changes and both exact analytics. Never count the reset as a publication.
A stale view must remain unavailable throughout a failed reacquisition.

## 11. Returning to incremental delivery

**Implemented H08.4.** A replacement recovered under §10 starts a
new authoritative book within the same generation. Its first ordinary
delta must apply to the replacement, publish the next ordinal and
expose the effective change and totals of that version. A close while
the replacement is outstanding must retire the old authority without
publishing a replacement. Scope these checks to the actual publication
limit and script.

Batch 34 approved native ownership for the explicitly versioned OKX
ordinary/RPI reconstructed pair. Other generated selections retain v1.
The accepted scope and limits are in the [approval record](../../../tasks/34-builder-milestone-closure/APPROVALS.md).

<a id="111-reconnect-ownership-decision-pending"></a>

### 11.1 Reconnect ownership decision

The [native reconstructed run](../../../../engine/src/live/live_depth.rs)
defaults to generation one and zero retries. With internal retries it
increments the generation, restarts the stream and reacquires authority.
Its publication cap spans attempts. A supplied active-generation watch
fences a single attempt and excludes internal retries. The specialized
observation entry rejects retries. The [native independent RPI
control](../../../../engine/src/live/tests/live_depth.rs) keeps the RPI
owner live while ordinary depth reconnects.

| Decision | Supervisor-owned fresh runs | Versioned reconstructed-depth retry contract |
|---|---|---|
| Identity and lifetime | A supervisor owns attempt identity above each existing one-generation receipt. Record that outer identity even if a fresh executable again reports generation one and ordinal one. | D13 explicitly opts into a bounded retry count and backoff. Each socket owner increments its generation before admitting data and starts fresh publication versions. |
| Admission and allowance | A supervisor classifies causes and controls per-run caps plus cumulative retry, publication and HTTP budgets across launches. | Pin eligible native transport, heartbeat and specified integrity failures; retain the cumulative publication cap and define HTTP allowance lifetime explicitly. Verification must cover exhaustion across attempts. |
| Retirement | Fence and retire the failed run, cancel pending HTTP and drain output before transferring authority. Independent owners need independent restart scope. | Invalidate before resubscription, retire old transport and HTTP futures, fence queued output by generation and verify peer independence. The external watch and internal retry remain mutually exclusive. |
| Evidence | Each release preserves its original scope. Cross-run lifecycle evidence would additionally bind the supervisor, restart policy and ordered subjects. | Introduce a versioned declaration, plans, assessment and exact multi-generation cases covering refusal and successful retry. Old receipts remain readable with one-generation meaning. |

The approved v2 pair starts both owners at generation one. Ordinary can
retry once after 1 ms. RPI has zero retries. Publication caps span attempts
independently. The route acquires images on the WebSocket and has no HTTP
budget. A terminal pair error still retires both owners. Extension to REST
or supervisor-managed restart remains a separate decision.
