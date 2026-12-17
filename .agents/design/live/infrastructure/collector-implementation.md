# Trade Collector — First Implementation

Implement one independently compiled trade collector and one filesystem replay adapter. The collector supplies Bootstrap with committed Lab-compatible Parquet and coverage evidence. The Live splice and activation remain governed by [Bootstrap Lifecycle](bootstrap-lifecycle.md).

## 1. Compose one trade source

Add an independently buildable `marketforge-collector` binary. Prefer a feature-gated binary in the existing Live package if that permits sharing the typed trade loop and keeps Engine and Parquet dependencies optional for ordinary Live builds. Confirm the dependency graph before choosing the package boundary.

Support one explicitly configured exchange, market, instrument, and individual-trade feed. Resolve the instrument identity and specification revision before connecting. Reuse typed acquisition from `engine/src/live/live_trades.rs`, Workshop normalization and admission, and the canonical schema and writer under `engine/src/shared/persistence/parquet/`. Factor only the shared acquisition code required by both entry points.

```text
Acquisition → normalized frame → financial admission → owned batch → rolling Parquet sink
```

The acquisition callback borrows the decoded frame. Validate the storage projection and reserve bounded batch capacity before committing mutable admission. Transfer accepted rows into owned storage before returning. Duplicate handling belongs to financial admission. If the callback cannot accept the frame, decline it before side effects and retire the connection explicitly.

Preserve the native trade identity, relevant sequence, event and receive timestamps, side, and exact values and units. Resolve canonical instrument and stream IDs through the existing catalogue contracts. Verify the projection through Lab readback. Reuse `ParquetTradeWriter` through an explicit conversion if it is lossless for the selected route. If its `Trade` representation cannot express a supported value exactly, reuse the canonical Arrow schema and encoding logic at the storage boundary.

### 1.1 Offline source authority

The [collector package](../../../../engine/src/collector/README.md) shares
the typed Live loop under its optional `loopback` feature. The v1 variable
fixture uses Binance spot BTCUSDT individual JSON trades. Writer and reader
each resolve the trusted declaration independently of the spool. The
[spot resolver](../../../../engine/src/live/collector/spot.rs) checks the
Shared v1 catalogue key, BTC/USDT units and stream. The synthetic declaration
supplies instrument ID 4 and specification revision 23. The v1 spool binding
also includes acquisition generation 7. Check the complete binding on reuse.

These values apply only to the fixture. A matching historical ID, catalogue
version or archived trade cannot establish both canonical identity and
applicable terms. Public capture still requires a trusted namespace and ID,
an instrument specification with a revision valid for the capture, and
separate access approval. The source of that authority remains open.

### 1.2 Instrument and specification evidence

**Implemented for the v2 loopback fixture.** Before admitting a trade, the collector
must establish which instrument the canonical ID denotes and which
specification governs the execution. The current
[projection](../../../../engine/src/live/collector/projection.rs) checks
agreement with the supplied instrument. It relies on the caller to resolve
the identity and terms.

| Existing source | What it establishes | What remains to be supplied |
|---|---|---|
| [Shared catalogue](../../../../engine/src/shared/domain/instrument/catalog.rs) and [spot resolver](../../../../engine/src/live/collector/spot.rs) | Exact exchange, symbol, instrument and contract kinds, base and quote currencies | Namespace, canonical ID, applicable specification and revision |
| [Forge identity mapping](../../../../forge/historical/metadata/service.py) and [historical policy](../../../../forge/historical/metadata/policy.py) | A canonical ID scoped to a namespace and a key such as `binance/spot/spot/BTCUSDT` | Authority to use that mapping for the chosen acquisition. The existing namespace is `marketforge:testing:historical:v1`. |
| [Specification registration](../../../../forge/catalog/service.py) and [resolution](../../../../forge/historical/metadata/resolution.py) | Evidence kind, definition, fingerprint and historical applicability under the selected policy | A trusted mapping from the exact terms to the [normalizer's revision](../../../../workshop/components/parsing/trades/src/normalize.rs) for this source and interval |

A catalogue row number, evidence row number, schema version and acquisition
generation all have different scopes. None supplies the missing revision.
An observation records what was seen at one time. A historical declaration
or an inferred interval does not establish present applicability.

For each v2 run, the composition supplies one independently reviewed
fixture definition outside the spool. [`Source::resolve`](../../../../engine/src/collector/src/evidence.rs)
checks the requested definition against it and the Shared catalogue before
the caller can submit writer work. Reuse the resolver,
typed settings and canonical projection at the collector boundary. Keep
Forge, database lookups and evidence parsing out of the acquisition callback.

- Bind the namespace and positive canonical ID to the full instrument key,
  the stream `binance.spot.spot.BTCUSDT.trades` and the individual Binance
  spot JSON feed. Require BTC base quantity, USDT quote and no contract
  sizing.
- Bind a nonzero revision to one exact specification, including its
  provenance, evidence kind and validity bounds. Reuse the applicable
  [Shared terms](../../../../engine/src/shared/domain/instrument/spec.rs)
  for spot, including a positive decimal tick size. Preserve the observed
  price and quantity exactly. This check grants no authority to round
  trades or apply order-entry filters.
- Compare the complete typed definition with the independent expectation.
  The caller owns the provenance of that expectation. The collector
  cannot authenticate a reference copied from the candidate itself.
- Require the specification to cover the entire requested, nonempty
  execution-time interval. Use half-open bounds in checked Unix nanoseconds
  for the fixture. Refuse missing, conflicting or ambiguous evidence.
  Keep the resolved binding immutable for the run.

Check each confirmed trade's execution time `T` against the requested
interval before mutating admission, even for an ID already seen. Exchange
transmit time `E`, the C04 receipt and the monotonic rotation clock serve
different purposes. A row outside the interval retires the acquisition.
Drain only the accepted prefix under §2. Never switch terms mid-run or
infer coverage from interval membership. Recheck stored execution times
on pinned replay against the original binding, independent of replay time.

The [process scenario](../../../../engine/src/collector/src/loopback/variable/tests/sources.rs)
exercises these checks on loopback. A native issuer,
the rule assigning Live revisions and the basis for trusting terms over a
real capture remain open. No fixture value or evidence flag selects a
public endpoint.

## 2. Bound acquisition and persistence

Give one writer exclusive ownership of the open segment. Keep blocking encoding and filesystem operations off acquisition if they can delay protocol progress. Use one bounded handoff in that topology, with event and byte limits accounting for queued batches and the writer's in-flight batch. Keep the queue specific to the collector composition.

Rotate on elapsed monotonic time or target size, at complete accepted-batch boundaries. A timer must seal a nonempty segment even when the feed goes quiet. Treat size as a target that can be exceeded by the final batch. Existing Parquet row-group and file targets govern physical encoding inside a logical segment.

On orderly shutdown, stop admission, drain accepted batches, and commit the final nonempty segment. On source retirement, close the generation and record the reason. Seal an already accepted prefix only if it can be finalized successfully with accurate coverage evidence. On encoding, write, or commit failure, stop and leave the affected unpublished segment outside the committed inventory. Report the last accepted and last committed positions separately.

### 2.1 Evidence from one capture

**Implemented for the v2 loopback fixture.** Await
[`Source::run_observed` or `Source::restart_observed`](../../../../engine/src/collector/src/loopback/capture.rs)
to obtain a `Capture` for the original spool, independently resolved source,
generation and optional writer epoch. An empty reservation can belong to
a quiet confirmed connection, a pending subscription or a run that never
entered C04. The [ordinary outcome](../../../../engine/src/collector/src/loopback.rs)
retains its existing precedence. Keep the following facts separate through shutdown.

| Question | Authority |
|---|---|
| Was the subscription confirmed? | The transition in [subscription §6.1](../networking/subscription-protocol.md#61-evidence-of-acceptance) on this connection. A stop can cancel the acquisition future before it returns. Keep the observation outside that future. |
| What reached the consumer? | [C04](../../../../engine/src/live/live_trades.rs) counts early rows separately. A delivered frame has returned successfully from the synchronous consumer. On this single-trade route that includes suppressed duplicates. |
| Which rows were admitted? | Only a C07 acceptance followed by handoff assigns an accepted position and retains the original C04 receipt. A refused callback can retire the connection without contributing to the delivered count. |
| Why did the run end? | Retain the observed acquisition or stop reason separately from the writer result. Preserve the specific callback refusal behind C04 backpressure. A sink failure still takes precedence in the final outcome. |
| What became visible? | Successful publication advances the committed position. Readback requires an independent observation under pins as specified in [recording §4.3](recording-bootstrap.md#43-verifying-a-capture). |

The shared shutdown path closes the producer and joins any submitted
writer. A join error propagates to the caller. `started` records entry
to C04. `WriterStatus` distinguishes skipped initialization, successful
exit and sink failure. A stop can be observed before startup. A failed
initializer or loss of the writer's generation sender alone leaves
`acquisition` absent. A caller that abandons the run or a process that
dies may leave no final report.

For this route, with exact counters, delivered rows equal accepted plus
suppressed rows. The committed position cannot exceed the accepted
position. Their difference counts unpublished admissions at writer exit.
Keep the handoff peaks and monotonic commit lag scoped to the run. Only
published rows contribute to lag. No observation here advances financial
coverage.

### 2.2 Limits for one acquisition

**Implemented for opt-in v2 loopback capture.** Use
[`Source::run_limited` or `Source::restart_limited`](../../../../engine/src/collector/src/loopback/capture.rs)
to add [acquisition limits](../../../../engine/src/collector/src/loopback/limits.rs)
to the observed session in §2.1.
An accepted-row limit leaves room for repeated duplicates. A transport
read timeout starts again on the next receive. Neither bounds total
acquisition time.

Give each attempt one positive duration, a positive message allowance
and a positive cumulative payload byte allowance. Validate these and
form a checked monotonic deadline before writer submission. Carry the
same deadline through writer startup, connection, subscription and
acquisition. Restart creates a new attempt. Keep the independent limits
on the handoff, admissions, segment rotation and optional
[verification copies](recording-bootstrap.md#43-verifying-a-capture).

The typed loop calls the selected `InputPolicy` at the
[complete-message boundary](../networking/websocket-transport.md#51-accounting-for-received-messages).
The collector retains the policy through cancellation. Existing entry
points statically select the unit policy and keep their original clocks.

| Input at the boundary | Disposition |
|---|---|
| A whole payload fits | Charge one message and its bytes together before interpretation. This includes replies, early data, duplicates and input later rejected by the decoder or consumer. |
| A payload exceeds the remaining bytes | Record the refused length separately. Charge neither counter. Retire before classification, confirmation or admission. Never truncate or skip ahead. |
| The charge exactly exhausts either allowance | Give that message its usual processing, subject to the deadline and existing protocol checks. On success retire before another receive, even after a control, early row or suppression. Record both limits if both are reached. |
| The last permitted input fails | Preserve the actual rejection, protocol error or callback refusal. Counters still reflect the charged input. |

Use checked arithmetic. Report the configured limits, charged totals
and termination cause separately from the §2.1 counters. For example,
an acknowledgment can exhaust the allowance with a confirmed subscription
and zero delivered rows. A refused over-budget acknowledgment cannot
confirm anything. No payload budget here establishes a wire, disk or
venue request limit.

### 2.3 Deadline and shutdown

**Implemented in the [collector session](../../../../engine/src/collector/src/loopback.rs).**
Race expiry against acquisition,
including queued initialization and pending I/O. Check elapsed time
also when work stays ready, before starting the connection, processing
the next message, applying a reply and handing a decoded trade to
admission. At or after the deadline decline new work. A timer alone
can miss successive buffered messages in one poll. A charged message
can expire during decoding and contribute no delivery. Finish a
synchronous admission already begun, including its receipt and any
verification copy.

Preserve the [session clocks](../../../../engine/src/live/session.rs)
and [acceptance rules](../networking/subscription-protocol.md#61-evidence-of-acceptance).
Keep earlier protocol deadlines effective. When stop and capture expiry
are ready at the same outer selection, retain the existing stop priority.
Expiry takes priority over new input. Preserve an already observed
terminal outcome through cleanup. If the run ends before a valid reply
is processed, the subscription stays unconfirmed.

Retire the connection without reading further to drain queued input.
A cancelled send can leave transmission uncertain. Do not retry it.
Close the producer. As in §3.1, a queued initializer that sees
cancellation skips opening the spool. Initialization already in
progress can leave a reservation. Await every submitted
writer and drain accepted rows subject to §2. A sink failure takes final
precedence while the observed acquisition reason remains available.
Never apply a timeout that drops the entire capture future and loses
the report. This is a cooperative acquisition deadline. Scheduling,
synchronous work and writer shutdown can extend the caller's wait.

## 3. Publish one immutable segment

Use one spool per stream on a local Linux filesystem. Hold a writer lock for the spool lifetime. On restart, allocate a fresh writer epoch and clean abandoned staging while holding the writer lock. Preserve committed segments. A segment belongs to one acquisition generation.

```text
<spool>/
  writer.lock
  inventory.lock
  staging/<writer-epoch>/<segment-ordinal>/
  committed/<writer-epoch>/<segment-ordinal>/
  trash/
```

Finalize Parquet and the manifest in staging. Publish the entire segment directory by same-filesystem rename into its unique committed path. Include a segment-local pin lock file before publication. Serialize publication with inventory changes. For crash-durable commitment, sync finalized files and staging metadata before rename and sync the affected parent directories before reporting durable success.

The versioned manifest carries:

- Stream identity, feed and event granularity, schema version, instrument specification revision, and normalization and integrity policy identity.
- Writer epoch, segment ordinal, acquisition generation, and inclusive collector-local accepted positions.
- Ordered payload paths, row counts, and applicable native identity and sequence evidence.
- Verified coverage intervals or frontier where evidence exists, plus unknown coverage, known discontinuities, and generation boundaries.

Collector-local positions establish storage order within an epoch. Native feed evidence establishes financial coverage. A successful write, increasing trade IDs, subscription acknowledgment, or a quiet interval cannot prove completeness on its own. Start with unknown coverage wherever the selected feed and admission path cannot establish more. Explicitly account for observations received before subscription acceptance and for uncommitted tails after interruption.

### 3.1 Restart of a variable fixture

The [variable writer](../../../../engine/src/collector/src/loopback/variable.rs)
reuses the deterministic fixture's [spool implementation](../../../../engine/src/collector/src/spool.rs)
with a distinct binding. For v1 use `variable::run` and `variable::restart`.
For v2 use `Source::run` and `Source::restart`. Each `run` requires a fresh
root. Each `restart` starts one independent acquisition in an initialized,
matching private spool. Never infer restart from a nonempty directory.

Resolve the binding in §1.1 or §1.2 and require a literal loopback address with a nonzero port
before opening the spool. The blocking writer acquires its exclusive
lease, checks the existing binding and validates the inventory under
`inventory.lock` before changing staging. Connect only after the writer
signals readiness. Keep the queue lock out of filesystem operations.

| State at the boundary | Required handling |
|---|---|
| Busy writer, invalid locks or binding, missing initialization, malformed or noncontiguous reservations | Refuse restart before connecting or moving staging. Like the reader, treat zero reservations as uninitialized. |
| Staging absent or empty for the latest epoch | Proceed after removing any empty staging directory. |
| Unpublished data in the latest staging directory | Detach the directory intact to its unique trash location. Refuse ambiguous staging or an occupied destination. Never promote or overwrite data. |
| Writer dies after reservation or after publication | Preserve every reservation, including empty ones, and every published segment. Allocate the next epoch with checked arithmetic before staging. |
| Stop or sender loss before submission, or while initialization is queued | Suppress startup when cancellation is observed before opening. Await submitted work on cooperative shutdown. Once initialization starts, a reservation may survive cancellation. |
| Retirement or sink failure after admission | Drain the accepted prefix on retirement. Stop on sink failure and report it even if stop races it. Only successful publication advances the committed position. |

The writer records `Outcome.epoch` when it creates the reservation,
before staging setup. Use this epoch to associate each completed run with
its positions and receipts. A refusal before reservation has no new epoch.
Each run owns a new gate, handoff and timing evidence. Keep the current
limits of eight events across the queue and writer, 8192 charged bytes
and 32 accepted rows per run. Start segment ordinals and accepted positions
at one. Both variable fixtures use generation 7 within each independent run.
Its repetition cannot authorize callbacks from another run. This fixture
has no shared admission state across runs. Reconnection of a continuing
Live stream remains governed by [integrity §8](../integrity/trade-liquidation-integrity.md#8-state-and-lifecycle).

### 3.2 Preserving source evidence

The [v1 writer binding](../../../../engine/src/collector/src/lib.rs)
contains stream, instrument ID, revision and generation. Two different
namespaces can produce the same four values. The [v1 parser](../../../../engine/src/collector/src/manifest.rs)
also rejects unknown fields. The [v2 writer](../../../../engine/src/collector/src/storage.rs)
uses a separate `marketforge.spot-fixture/2` root and manifest version 2.
Both versions use the same canonical trade schema.

The v2 root and every immutable segment carry the same resolved identity.
Its required `evidence` object records namespace, instrument key, currencies,
exact tick size as normalized decimal text, kind, provenance, validity and
requested execution bounds. The format fixes individual spot JSON, BTC
base quantity and absence of contract sizing. Preserve the independent
reference for as long as the recordings need to be interpreted.

Apply [recording §4.2](recording-bootstrap.md#42-source-evidence-on-reuse).
Check the writer binding under the lease before detaching staging or
reserving another epoch. Publish segment evidence atomically with the
payloads. Keep lock identities, reservation order, pin lifetimes and
retirement preflight as in §§3.1 and 4.1. A change of namespace, terms,
revision or interval requires a separate spool in this composition.
Never infer the mode from disk, upgrade a v1 spool in place or fall back
to a less specific check after a mismatch.

## 4. Expose a pinned replay reader

Provide `discover → select and pin → read → release` operations. Revalidate the selected committed paths under the inventory lock and acquire shared process-held locks on their exact segment pin files before releasing the inventory lock. Keep the pins until replay readers close. Validate manifest version, stream, paths, schema, and row counts. Read in manifest order.

Retention takes the inventory lock and attempts an exclusive pin lock on each candidate. Skip pinned segments. Move eligible segments to `trash/` before releasing the inventory lock, then delete them outside it. Use a consistent inventory-to-segment lock order and preserve lock-file identity for each segment. Report blocked retention and surface disk exhaustion as an explicit collector failure.

### 4.1 Variable replay across epochs

The [variable reader](../../../../engine/src/collector/src/loopback/variable/reader.rs)
offers `Reader::multi_epoch` for discovery, pinning and retirement.
`Reader::new` and the complete-prefix oracle still refuse an extra empty
epoch. Both modes use v1. `Reader::for_source` selects v2 across epochs
using an independently resolved source, as described in §3.2.
Pair each selection's `file_rows()` with the next entries in `Pinned::paths()`.

Apply [recording §4.1](recording-bootstrap.md#41-reading-across-writer-epochs).
Use numeric epoch and ordinal order, then manifest file and physical row
order. Check nonempty intervals and the 32-position bound separately in
each epoch. Adjacent ordinals require adjacent positions. Skipped ordinals
require space for at least one row each. Never compare positions across
epochs. Empty reservations contribute no rows.

Revalidate each selected snapshot, including original manifest bytes and
member identities, under inventory protection. Publication of a later
epoch alone leaves earlier snapshots valid. Retirement or replacement of
a selected member invalidates the selection. Pin the entire selection
before decoding any file. Release inventory before decoding, and drop all
pins on any failure without returning partial paths. Discovery costs grow
with inventory size and each pinned segment requires a file descriptor.
The per-epoch row limit does not bound either cost. Retention validates the
whole request before the first move. A later rename or cleanup error can
leave a partial retirement. Rediscover before continuing.

Check schema, footer, row-group and decoded counts, field semantics and
native ID endpoints on every selected segment. Keep one bounded ID history
for the current epoch across files and selected segments, including gaps.
Reject any repeat within that history. Reset it only at an epoch transition.
Preserve repeated IDs across independent runs as separate observations,
including any disagreement in content. Never sort by ID or clock.

Structural validation cannot detect every plausible substitution. Verify
exact source equality separately against independent peer rows and the
corresponding run's committed C04 receipt prefix before retirement. A fresh
reader needs neither those expectations nor a receipt sidecar. Retain
`coverage = unknown` and `durable = false` throughout.

## 5. Verify in order

1. Feed the production writer path from a deterministic normalized fixture. Force time and size rotation. Read all committed segments through the Lab-compatible reader and compare the complete ordered accepted-event trace, identities, units, and values.
2. Run collector and replay reader as separate processes. Exercise concurrent publication, pin-versus-retention races, reader death, collector restart, interruption during finalization and publication, malformed manifests, queue exhaustion, and orderly shutdown. Assert that incomplete segments remain invisible and pinned segments remain readable.
3. Run one real public trade capture through existing acquisition. Report accepted, committed, and read-back counts, queue high-water marks, and commit lag. Exercise an interrupted or retired generation and verify that the manifest reflects the resulting coverage uncertainty.

The milestone is a collector that publishes independently replayable trade segments with honest coverage evidence. Exact Bootstrap activation requires a later demonstration of continuity across independent collector and Live connections. Defer that splice, depth recording, Derived outputs, checkpoints, and remote deployment from this implementation.

### 5.1 Public capture prerequisites

Step 3 remains pending. Before selecting a real source, establish the
authority described in §1.2 for the intended capture and confirm the
current endpoint, subscription, instrument eligibility, units, timing and
shared limits. Obtain separate authorization for the exact route, duration,
request and storage budgets and destination. An absent loopback peer must
remain an error in offline entry points. In [C04](../../../../engine/src/live/live_trades.rs)
an absent peer selects the configured venue.

The [limits for one acquisition](#22-limits-for-one-acquisition)
control local processing. A public run would still need to account
for actual requests, shared quotas and storage at the approved destination.

Distinguish source selection, actual subscription acceptance, admission,
publication and readback as in [§2.1](#21-evidence-from-one-capture). Account for early
rows, suppressed duplicates, the retirement reason and any unpublished
tail alongside the step 3 measurements. A valid specification explains
how to interpret an observation. Financial continuity still requires
independent feed evidence.

Treat steps 1 and 2 as the offline evidence boundary. Reopen them for
a demonstrated defect, a changed storage or acquisition contract, or a
specific requirement from a reader. Replaying a captured payload through
a synthetic peer can verify local processing but cannot exercise step 3.
The [pinned reader](#41-variable-replay-across-epochs) exposes usable
storage observations even while that step is open. Keep this distinction
when assessing [bootstrap inputs](bootstrap-lifecycle.md#2-bootstrap-inputs).
