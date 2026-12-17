# 03 — Process integration and Lab verification

## Objective and dependencies

Prove that a reader starting after the writers exit can recover the
committed rows of independent runs. Prepare expectations from the
[Batch 14 trace](../14-trade-collector/RESULT.md#replay-and-retention).
Integrate [01](01-writer-restart.md) and [02](02-epoch-replay.md) for
the process scenarios. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector restart §3.1](../../design/live/infrastructure/collector-implementation.md#31-restart-of-a-variable-fixture),
  [pinned replay §§4–4.1](../../design/live/infrastructure/collector-implementation.md#41-variable-replay-across-epochs)
  and [verification §5](../../design/live/infrastructure/collector-implementation.md#5-verify-in-order) steps 1–2.
- [Recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§3–4.1, 7–8, [normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 6 and [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md) §2.

## Skills

Use the [batch skills](README.md#skills) with Rust, integration, lifecycle
and replay verification and the Development documentation profile.

## Requirements and acceptance criteria

Own the combined process tests, [independent Lab checks](../../../engine/src/collector/src/loopback/variable/oracle.rs),
collector guidance and execution evidence. Reuse the [interruption fixture](../../../engine/src/collector/src/loopback/variable/tests.rs).
Use explicit synchronization, bounded child lifetimes, checked child
outcomes and cleanup on failure.

- [ ] Interrupt epoch 1 after six admissions and five committed rows.
  Hold its committed segment pinned during restart. Publish the controlled
  ten-row trace in epoch 2 with segments of 5, 3 and 2 rows. Verify that
  the old pin remains readable and the unpublished sixth row from epoch 1
  never appears, even though its ID occurs in epoch 2.
- [ ] Before retention, compare Lab rows with independent peer values and
  original C04 receipts by epoch and position. Verify identity, side, event
  time, exact price and base size, null fields and physical order. Reject
  changed receipt or financial evidence in the oracle. Keep test evidence
  separate from the spool supplied to the reader.
- [ ] After both writers and peers exit, give a fresh reader only the spool
  path. Have it resolve its own catalogue and declaration and read 15 rows under pins,
  preserving both copies of the first five IDs. Show retention blocked
  across both epochs, then release the reader and retire epoch 2 segment 2.
  Reject stale selections. Rediscover and read exactly 12 rows at epoch 1
  positions 1–5 and epoch 2 positions 1–5 and 9–10.
- [ ] Exercise reader death and another restart after retiring all segments
  of an epoch. Verify lock release, preserved reservations and no resurrection.

## Integrated verification

Run focused cases first. On integrated local `main`, serialize builds
sharing Cargo targets. Use the [Batch 14 matrix](../14-trade-collector/RESULT.md#verification-on-the-reviewed-tree)
for the following checks, with cached dependencies and frozen resolution.

- Run default and `loopback` collector tests, including the fixed fixture,
  process, portable archive, Parquet and Lab readback cases, in debug and
  release. Exercise the Live collector projection. Check the existing
  [pinned B04 replay](../../../engine/src/collector/README.md#archived-spot-replay)
  explicitly in both profiles when available. Record missing local evidence
  separately and never fetch a replacement.
- Check formatting, scoped Clippy with warnings denied, Rustdoc, offline
  startup and normal/build dependency trees. WebSocket stays optional,
  Engine historical stays test-only in the collector, and ordinary Live
  builds exclude the collector, Engine, Arrow and Parquet.
- Update the [collector guide](../../../engine/src/collector/README.md)
  and implemented status in the affected designs. Validate changed links.
  Record revisions, commands, actual pass and skip counts, per-epoch
  admission, publication and readback results, limitations and the
  cumulative implementation diff under the batch's execution workflow.
