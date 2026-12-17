# Batch 14 — Collector review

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
