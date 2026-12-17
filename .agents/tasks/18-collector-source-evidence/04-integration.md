# 04 — Verify source evidence across collector processes

## Objective and dependencies

Prove that the source resolved by [01](01-source-binding.md) governs
both [acquisition](02-acquisition.md) and [replay](03-replay.md).
Prepare independent inputs immediately. Run the combined scenarios once
02 and 03 are available. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.2, 2–5.1 and [recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§3–4.2, 7–8.
- [Trade normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 6 and [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md)
  §2.

## Skills

Use the [batch skills](README.md#skills) with Rust, integration, lifecycle
and replay verification, Development documentation and independent
review of evidence handling and format compatibility.

## Process scenario and acceptance criteria

Own the combined process cases, [Lab oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs),
guidance and execution evidence. Reuse the [epoch harness](../../../engine/src/collector/src/loopback/variable/tests/epochs.rs)
with bounded child lifetimes, explicit synchronization and cleanup.
Keep expectations independent of collector resolution and persisted bytes.

Use the [ten peer rows](../../../engine/src/collector/src/loopback/variable/tests.rs)
and a fixture with a different canonical ID from v1. Set the requested
execution interval to `[1700000000000, 1700000000005)` Unix milliseconds,
converted exactly to nanoseconds. The ten executions occupy offsets
0–4 ms in pairs. Their transmit times lie outside the interval.

- [ ] In epoch 1 send the first six confirmed rows. Wait for the writer
  to drain them, then send a seventh with `T` at the excluded endpoint.
  Expect retirement, six accepted and six committed on successful final
  seal. Check the original six receipts and absence of the refused row.
- [ ] Attempt restart with each independently valid control from 01.
  Confirm refusal at the spool with no connection or new reservation.
  Restart under the original evidence in epoch 2, send all ten valid rows
  and stop cooperatively. Record early and suppressed rows separately.
- [ ] After writer exit, give a fresh reader process the spool and independent
  source inputs only. Read 16 rows through Lab under pins, preserving both
  copies of the six recurring IDs. In a separate oracle check, compare
  every committed row with peer values and C04 receipts by epoch and
  position. Verify exact price, base size, side, event time, identity,
  nulls and order. Altered expectations must fail the oracle.
- [ ] In a separate control, match the v1 variable stream, ID 4, revision 23
  and generation 7 in the new format. Verify each spool works in its own
  mode and refuses restart, discovery, pinning and retention in the other.
- [ ] Show retention blocked while pinned and successful after release.
  Repeat the [Batch 17 interruption regression](../17-collector-restart/RESULT.md#process-observations)
  on the original v1 path. No uncommitted tail becomes visible.

## Integrated verification

Use the [Batch 17 verification matrix](../17-collector-restart/RESULT.md#verification)
on the integrated revision with cached dependencies and frozen resolution.
Serialize builds sharing targets.

- Run default and `loopback` collector tests, Live `collector-projection`
  and affected Parquet and Lab checks in debug and release. Include
  portable replay and the [pinned B04 regression](../../../engine/src/collector/README.md#archived-spot-replay)
  explicitly when available. Report missing evidence without replacing it.
- Check formatting, scoped Clippy with warnings denied, Rustdoc, offline
  startup and normal/build feature trees. Preserve optional WebSocket,
  test-only Lab dependencies and ordinary Live isolation from collector,
  Engine, Arrow and Parquet.
- Update the collector guide and implemented status in the designs.
  Validate changed links. Record revisions, commands, actual counts,
  refusal reasons, queue peaks, commit lag and accepted, committed and
  read-back positions per epoch. Record review findings, remaining limits
  and the cumulative implementation diff under the execution workflow.
