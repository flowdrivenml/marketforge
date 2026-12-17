# Batch 14 — Collector review

## E04.6 independent review

**ACCEPTABLE for offline replay.** Two independent read-only reviewers
inspected the supplied implementation against `135deb4a` and rechecked
tree `98f88d00b9708f76bb03208aa06d6458cc093ab3` before final verification.
That tree is the implementation in `7f44fc76785d7f0534981ff901fb2ce36d3a977e`.
The coordinator ran the regressions and [full verification](RESULT.md).
No outstanding blocking or required corrections.

### Findings and resolution

- **E046-R1, resolved.** The row reviewer found that a complete read could
  accept a shifted row-group boundary. Lab uses group lengths for range
  offsets. A [regression](../../../engine/src/collector/src/loopback/variable/oracle.rs)
  changed 2/2/1 to 3/1/1 in the footer while preserving five rows, data
  pages and ID endpoints. The original candidate returned paths.
  [Replay](../../../engine/src/collector/src/replay.rs) now checks each flat
  column count and each group's decoded count against the footer, bounding
  both by the remaining manifest rows. It reuses the loaded Arrow metadata.
- **E046-R2, resolved.** The process reviewer flagged that shared retention
  accepted reversed variable candidates. The coordinator reproduced the
  removal in a private spool. The [variable reader](../../../engine/src/collector/src/loopback/variable/reader.rs)
  now validates discovery order before retirement. The test checks that
  rejection leaves the inventory intact. The fixed API is unchanged.
- **Process and failure evidence.** The fresh reader receives pristine
  writer output. Corruption now runs only in its dedicated test.
  [Lock checks](../../../engine/src/collector/src/loopback/variable/reader_tests.rs)
  acquired inventory exclusively at the first decoder callback and
  observed contention on all three original pins. Injecting an error
  released all three. Discovery, pin and retirement rejected a changed
  writer binding and an extra epoch. The child deadline and explicit
  success code prevent a zero-test child from counting as a pass.
- **Financial evidence.** The row reviewer checked the schema, exact
  conversion, nulls, units, side, clocks, IDs and dependency scope.
  Added direct rejection cases for invalid stored strings, unsigned
  overflow, a negative receipt, zero quantity and an unrepresentable
  positive Decimal256. Independent Lab readback uses the same paths
  verified by the peer oracle, retaining the structural reader's pins.

The supplied candidate passed 15 selected variable tests in debug with
B04 ignored. With the new reproductions,
`cargo test --frozen -p marketforge-collector --features loopback --lib -- reject_inconsistent_row_groups variable_selection_is_revalidated`
exited 101 with both assertions failing. After correction it exited 0
with two passed. A first invocation placed both filters before `--` and
exited 1 without running tests. It contributes no test evidence.

### References and limits

Used tasks (architecture, execution, review, revision and artifacts),
standard testing (Rust, design, integration, lifecycle, replay and resource
checks), local Git (branching and commits) and documentation (authoring,
Development and Zensical). Applied the [collector design](../../design/live/infrastructure/collector-implementation.md)
§§1, 3–5, [recording contract](../../design/live/infrastructure/recording-bootstrap.md)
§§3–4, 8 and [normalization](../../design/live/normalization/trade-normalization.md)
§§3, 6, with [spool lifecycle](02-spool-lifecycle.md),
[variable capture](04-variable-loopback.md) and [archive replay](05-archive-replay.md).
The [assignment](06-independent-replay.md) covers private cooperating
spools. These checks do not establish native coverage or crash durability.

## E04.5 independent review

**Accepted for offline replay.** Reviewed implementation `1db3aaab0f690410a6edea0124c1b489d7aa9f5b`.
[Reproduction and measurements](RESULT.md) supersede the partial candidate
review below. The coordinator applied the tests separately, integrated
the patch and serialized Cargo validation. Two read-only reviewers
independently checked provenance and startup / reader ownership.

- **Confirmed startup defect.** The previous stop selection began after
  writer readiness. The pre-signalled test observed a created root.
  The queued test observed an open producer after polling stop. Selection
  now spans submission through acquisition, with the submitted handle
  retained for joining and sink failure taking precedence. Extended the
  queued case to sender loss. Both reasons close the producer before pool
  release, wait for the worker and leave the spool and peer untouched.
  Once initialization starts, a reserved epoch can remain. Dropping the
  caller still forfeits the joined result.
- **Pins and schedules.** The reviewer confirmed the explicit layouts
  and first-file row groups. Added exclusive-lock refusal on every held
  pin to complement successful exclusive reacquisition after altered,
  reordered, short, extra and missing tails. The full Lab check remains
  independent of the admission trace.
- **Provenance.** Independent Python verification found 12 records,
  1,426 payload bytes and ten unique confirmed trades. Agreed with the
  Rust replay on the selected source. Matrix and index describe the
  same request but differ in observation detail. Compare the selected
  fields and retain the independent hash checks. Added explicit upgrade
  status, accepted state, request, variant and untruncated hit checks.
  The portable archive now exercises a filtered Ping, inconsistent
  heartbeat annotation, wrong selection and duplicate confirmed ID.
  Review caught a negative control that could also fail for an empty
  confirmed prefix. Moving the contradiction to the early row keeps a
  confirmed trade available. A distinct second ID passes before the
  duplicate fails. Repeated affected verification after these changes.

No outstanding blocking findings. Design and workflow references follow
[the assignment](05-archive-replay.md#scope) and [E04.3](RESULT.md#workflow-and-reference-resolution),
including collector §5, B04 native evidence and fixture format v1.
Used task execution, architecture, review and artifacts, standard Rust
lifecycle, integration, replay and resource checks, local Git branching
and commits, and documentation authoring, Development and Zensical.
No live capture or evidence of cross-connection continuity.

## E04.5 pre-integration review

Reviewed [E04.4](04-variable-loopback.md) at `2bb217b0` and its
[report](RESULT.md) at `b4701350`. The synthetic results support the
declared scope. [E04.5](05-archive-replay.md) extends two boundaries.

- **Startup stop.** Cooperative stop was first polled after writer
  initialization. With a pre-signalled receiver, dropped sender or
  queued stop, an isolated Tokio probe observed an unwanted epoch.
  The revised selection includes startup and joins submitted work.
  With the real spool and stand-ins at the storage and acquisition
  boundaries, the original passed one of five controls and the change
  passed five of five at both optimization levels. The original dropped
  future case passed throughout. A stop racing an already started
  initialization can still leave a reservation.
- **Replay.** Ten rows alone do not establish an idle rotation. The
  peer now selects the expected segment layout explicitly. Corruption
  controls also try exclusive reacquisition of every segment pin.
  These checks await the full collector build.
- **Archive.** Independent review checked the source of the B04 route,
  manifest and subscription. The Binance endpoint appends `/ws` to
  the catalogue base. Portable controls also reject a substituted
  manifest with a valid local sidecar. The peer sends the original
  strings. The independent expectations use trade time T and exact
  decimals. The source archive has yet to be verified locally.

## E04.4 independent review

**Accepted for synthetic loopback only.** Reviewed implementation
`2bb217b0ea9d28d73ce3ca216565e3acebb255bc`. See [measurements and matrix](RESULT.md).
The coordinator checked patch applicability, owned the shared binding,
handoff, integration and all builds. Independent read-only tracks covered
shutdown and catalogue/admission semantics. A separate worker developed
the [Lab oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs)
against agreed peer observations and C04 receipt evidence. The integrated
copy matched the worker file byte for byte.

- **Confirmed queued cancellation defect.** Applying the test first and
  running the real collector loopback library filtered by
  `abandoned_before_writer_start` failed in debug with exit 101.
  The root existed after cancellation behind a busy blocking worker.
  The supplied receiver check now prevents queued initialization and
  passed both profiles. Cancellation during initialization still cannot
  undo a reserved epoch. Dropping the caller loses the join result.
- **Shutdown.** Cooperative stop drops acquisition, closes the producer,
  wakes and joins the writer. Tests observed Pong progress while held,
  bounded refusal and successful drain. Occupying the final staging
  destination established that sink failure wins over stop. Added a
  separate lost-sender control to distinguish that retirement from stop.
- **Authority and limits.** Catalogue key and units plus an independent
  declaration precede any socket or spool effects. Unusable peers and
  missing or incompatible inputs failed closed. Reviewer requests for
  explicit variable-generation and evidence bounds are covered by
  rejection of generations 6 and 8, valid admission at 7 and refusal
  of row 33 with spare queue capacity. The charged byte limit excludes
  fixed storage and encoder memory. It does not bound process RSS.
- **Replay.** The inventory lock protects selection until all pins are
  held. The independent reader checked manifest policy, intervals, row
  counts, exact scale-28 coefficients, side, nulls and both clocks.
  Stale receipt and changed expectations failed. Rewriting the last
  file with altered, reordered, short or extra data and removing it
  each prevented a prefix result. Restoring it restored replay.
  No blocking review findings remain within this scope.

### Reference resolution

Used tasks execution, testing standard, Git local and documentation
Development guidance with the unchanged [E04.3 references](RESULT.md#workflow-and-reference-resolution).
The [assignment](04-variable-loopback.md#scope-and-references) adds
canonical representations §§1–2. Checked Shared catalogue and historical
mapping against the implementation. Catalogue schema version and historical
row identity provide no terms authority. Collector §5 step 3 remains gated.
No external service, database, credential or deployment was needed.

## Follow-up review of c6308e68

The [E04.3 assignment](03-loopback-handoff.md) covers a fixed offline
trace. Independent review of the handoff and replay found no blocking
issue within that scope. A dropped caller has a separate lifecycle risk.

In [run_with](../../../engine/src/collector/src/loopback.rs), a queued
blocking task could initialize the spool after its caller dropped the
start receiver. The proposed guard checks receiver closure before opening
the writer. The send check remains necessary for cancellation during
initialization. An epoch already reserved must never be rolled back.
After admission, dropping the future relinquishes the join result and
receipt evidence. [E04.4](04-variable-loopback.md) requires an explicit
stop that awaits the writer and preserves its outcome.

The [catalogue](../../../engine/src/shared/domain/instrument/catalog.rs)
contains the instrument key and currencies. The caller must independently
supply applicable canonical ID and terms revision. The offline resolver
checks consistency only. The new vectors confer no native authority.

## E04.3 independent review

**Accepted for offline loopback.** The coordinator reviewed the supplied
patch, integrated the C04 composition and serialized all Cargo work.
Separate tracks reviewed protocol and writer ownership, and financial
replay. The latter prepared the independent Lab oracle in an isolated
worktree. The coordinator transferred the source, verified it with the
integrated reader and shared only the test-side financial assertions
between the old and new fixtures. The worker branch carried no commits
and was removed along with its worktree. No external service was used.

### Findings and disposition

1. **Unreplayable valid trade.** The protocol reviewer observed that a
   syntactically valid but unexpected first ID could enter the writer.
   The new control reproduced acceptance of ID 99. New rows must now
   extend the prescribed ID, side, event-time, price and base-size trace
   before C07 mutation. Previously retained identities still pass through
   the content-aware gate. Wrong IDs, order, side, price, quantity and time
   fail without consuming the next valid proof. Independent re-review
   confirmed the correction.
2. **Receipt evidence.** The financial reviewer identified dependence on
   the projected timestamp. Receipt evidence now comes from the borrowed
   C04 batch with a checked conversion and equality check before admission.
   An altered receipt and a freshly rewritten wrong-side row each fail
   complete pinned replay. The fixed fixture rejects the loopback binding
   and vice versa. The independent Lab oracle checks the literal 18-field
   schema, all nulls, units, scale-28 coefficients, both clocks and exact
   ordered IDs after counting every file. No manifest supplies expected
   financial values.
3. **Concurrency.** Queue ownership and the failure latch change under one
   short mutex. A claimed row remains charged through append. No encoding
   or filesystem operation holds this mutex. The held-writer peer verifies
   the exact Pong before either capacity refusal. The active-generation
   watch wakes an idle connection after sink failure. The writer returns
   the committed frontier even when the tail fails.
4. **Earlier pending regressions.** The process test now requires SIGKILL
   and successful reaping at reader and writer interruption. The Lab range
   at offset 1 reads IDs 2–5 across groups 2, 2 and 1 and verifies exact
   decimal coefficients. Both passed here with cached dependencies.

### Limits

The public library entry point accepts only literal loopback peers.
Its seven-position test trace, receipt evidence and clock controls do
not establish arbitrary live replay. An interrupted or failed write can
leave an accepted tail outside the committed prefix. No cross-generation
coverage, crash durability, external acquisition or performance claim.
The supplied earlier review below records the state before this run.

## E04.2 follow-up at 851b769f

Scoped review of the [offline assignment](02-spool-lifecycle.md) found
no blocking defect under the documented private Linux fixture assumptions.
The writer and retention code use inventory before segment pins. Replay
validates original manifest bytes and releases incomplete selections.

Two test gaps remain pending integrated verification. The interruption
test discarded termination results, so an unrelated exit could stand in
for the intended interruption. Check SIGKILL and successful reaping at
both interruption points. The existing 2, 2, 1 row-group test counted
Arrow rows. Also check the Lab range starting at offset 1 through the
tail, with IDs 2–5 and exact price and base coefficients.

The [next assignment](03-loopback-handoff.md) addresses a separate
integration boundary. The five-position replay contract assumes fixed
receipt times. C04 supplies actual receive timestamps. Preserve both
semantics when integrating the writer.

## E04.2 spool lifecycle

Independent tracks audited the supplied writer, strict manifest reader,
retention and Lab oracle. The coordinator integrated the shared interfaces,
implemented coordinated selection and process barriers, and serialized
builds. Writer and oracle reviewers rechecked the assembled code. No
blocking finding remains under the private Linux fixture assumptions.

### Findings and disposition

- The patch accepted a nonempty inventory lock. A new staged-sentinel
  regression failed at restart before correction. Restart and publication
  now reject damaged lock contents through the same locked check as
  discovery, replay and retention. Incomplete binding, missing reservations,
  lock aliases, malformed staging and occupied destinations fail closed.
- The reviewer identified a possible transient extension of exclusive
  retention locks across fork. Exclusive and shared locks now use the same
  explicit unlock-on-drop lease. A child holding the second pin forces
  shared acquisition to fail after the first. The first is immediately
  available for exclusive acquisition.
- A stale snapshot could hide an ineffective payload check. Negative
  controls now repeat after fresh discovery for changed sides, reordered
  rows, zero or extra rows and truncation. Both snapshot and content
  rejection paths pass. Changed manifest bytes, replacement pins, wrong
  bindings, duplicate keys, positional objects, symlinks, hard links,
  unexpected members and overlapping positions are rejected.
- The production fixture check reconstructs the configured trace through
  the common projection. The independent Lab oracle declares its own
  schema, raw decimal values, clocks, nulls and native IDs. It counts
  complete files before range reads and verifies exact epoch paths
  because identical financial values alone cannot distinguish restarts.
  A separate writer test verified three row groups of sizes 2, 2 and 1.

### Process evidence and limits

The [synchronized test](../../../engine/src/collector/src/process_tests.rs)
uses child readiness markers and bounded waits. Two reader processes
reopened protected rows after concurrent publication and retirement of
siblings. Killing one left the other protected. Closing the survivor
allowed retirement. Holding inventory across finalization exposed a
closed staged segment but no committed directory. Killing the blocked
writer left that segment for quarantine on restart.

The [retention controls](../../../engine/src/collector/src/retention.rs)
distinguish contention from occupied trash and cleanup I/O errors.
An injected cleanup denial checked that inventory was already unlocked.
A child exited after detachment and before deletion. Restart preserved
the detached directory without rediscovering it. Queue refusal, terminal
sink failure and final drain controls still pass.

Only the five-position synthetic format is admitted. Manifest reads are
bounded to 64 KiB and replay payloads to 1 MiB per file. Inventory scans
scale with retained entries and epoch reservations. Each selected segment
uses a descriptor. Locks are advisory and participants must keep pins
alive until readers close. There is no hostile filesystem protection,
automatic garbage collection, transactional rollback of multiple renames,
power-loss durability or financial completeness claim.

## E04.1 review

Independent work covered financial admission, the staged writer and an
independent Lab oracle. The coordinator audited the patch, integrated the
interfaces, reviewed the final diff and serialized Cargo runs. The financial
reviewer revisited the assembled collector. No open blocking findings for
the [offline assignment](README.md).

## Supplied patch

The public test origin override is task-local and compiled only for tests.
The send boundary asserts literal loopback. The shell runner rejects
arguments and uses frozen builds. Withheld body, truncated time and
truncated listing exercise cold and request timing, suppression of the
second route, partial evidence and replay. No production transport policy
changed. The optional Live feature selects Engine solely for the projection
test. Generated source and the default Live executable need no collector.

## Financial and capacity checks

The [projection](../../../engine/src/live/collector/projection.rs) checks
route, terms, granularity, metadata and timestamp range. Stream and numeric
instrument identity are external to the frame. The collector checks them,
revision and generation before the gate. The fixture uses local receipt,
native T and exact base units. Different E or receipt and equivalent price
spelling suppress the retained ID. Changed side, event time, quantity or
price fail without replacing the proof. Malformed, excessive precision,
oversized and invalid receipt cases leave the next valid ID available.

An owned slot plus string capacities is charged through writer completion.
Separate saturation controls hold one claimed and one queued row, refuse
the third, then admit it after drain. A blocked or invalid frame never
advances accepted position. The review identified a reporting gap on
failure. The fixture now includes both positions on trace errors.
A forced sink failure leaves accepted 2, committed 1 and stops admission.
The FIFO protects 64 retained proofs. No lifetime uniqueness is implied.

## Publication and independent readback

Time rotation at the exact idle deadline, nonmonotonic time rejection,
size overshoot at complete frames, empty ticks and shutdown were tested.
Obstacles at the Parquet, pin and manifest paths force real filesystem
failures. Only the successful prefix appears under committed. Single-owner
rename provides visibility within an isolated spool. No power-loss test
or multi-process exclusion is implied.

The [readback oracle](../../../engine/src/collector/tests/readback.rs)
declares its own schema, IDs, financial coefficients, clocks, null map and
manifest expectations. It checks full-file decoded counts and footers
before Lab range selection. Independent Arrow rewrites exercise zero and
extra rows, a changed side, swapped payloads and missing membership.
Changed stream, instrument, revision, generation and file order also fail.
No production replay service or adversarial manifest parser was added.

## Disposition

Keep G05 and G08 native acceptance deferred. The next E04 evidence needs
exclusive writers, restart epochs, process-held pins, retention races and
interruption tests before native capture or bootstrap reliance.
