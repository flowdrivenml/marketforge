# 03 — Validate pinned recordings and retention

## Objective and dependencies

Let a fresh reader check selected rows against its independently resolved
source. Use [01](01-source-binding.md) and its direct writer
fixtures. This work can proceed without the acquisition changes in 02.
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.1–1.2, 3.2, 4–4.1 and [recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§3–4.2, 8.
- [Trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 8 and [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md)
  §2 for the distinction between stored evidence and financial coverage.

## Skills

Use the [batch skills](README.md#skills) with Rust, replay, integration and
lifecycle verification.

## Requirements

Own the [reader](../../../engine/src/collector/src/loopback/variable/reader.rs),
[row checks](../../../engine/src/collector/src/loopback/variable/rows.rs),
[inventory](../../../engine/src/collector/src/replay.rs),
[retention](../../../engine/src/collector/src/retention.rs) and their focused
tests. Select the new mode explicitly. Resolve the expected source before
discovery and apply recording §4.2 to each operation.

Use the resolved ID, stream and time bounds for every selected row.
Preserve the existing schema, exact decimals, null pattern, clock checks,
ID endpoints and per-epoch uniqueness rules. Keep coordinates and evidence
associated with the ordered files while pinned. A reader needs no writer
outcome, peer trace or receipt sidecar.

## Acceptance criteria

- [ ] Use 01's independently valid controls against the original spool.
  Reject incompatible discovery, pinning and retirement. Separately change
  only a later manifest, both before and after discovery, while keeping
  the root intact. A bad last candidate prevents any moves.
- [ ] Rediscover after changing an interior event time to the excluded
  boundary while preserving counts and IDs. Pinning fails on decoded
  content, releases all pins and exposes no paths. Repeat with a different
  instrument ID in one row. A valid older recording remains readable
  after its terms expire.
- [ ] Reuse the [pin and gap cases](../../../engine/src/collector/src/loopback/variable/reader_tests.rs).
  Acquire every pin before decoding and release inventory during reads.
  Verify contested retention, stale selections, surviving positions and
  repeated IDs across epochs. Keep v1 single-epoch and multi-epoch behavior
  and the strict prefix oracle intact.
