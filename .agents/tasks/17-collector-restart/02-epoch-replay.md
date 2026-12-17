# 02 — Pinned replay and retention across epochs

## Objective and dependencies

Extend [E04.6](../14-trade-collector/06-independent-replay.md) with an
explicit way to select committed variable segments across writer epochs.
The [inventory](../../../engine/src/collector/src/replay.rs) already orders
segments within epochs and coordinates pins with [retention](../../../engine/src/collector/src/retention.rs).
Use the existing storage writer to construct local test spools independently
of task 01.

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.1, 3–4, especially [§4.1](../../design/live/infrastructure/collector-implementation.md#41-variable-replay-across-epochs).
- [Recording §4.1](../../design/live/infrastructure/recording-bootstrap.md#41-reading-across-writer-epochs),
  [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 8 and [normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 6.

## Skills

Use the [batch skills](README.md#skills) with Rust, replay and lifecycle
verification.

## Requirements

Own inventory, the [reader](../../../engine/src/collector/src/loopback/variable/reader.rs),
[row checks](../../../engine/src/collector/src/loopback/variable/rows.rs),
any necessary manifest accessors, retention and focused tests. Apply the
[batch boundaries](README.md#shared-constraints-and-exclusions). Reuse
the current parser and snapshot checks. Preserve the mapping from ordered
selections to their pinned payloads. Scope bounded duplicate tracking to
the current selected epoch. Document inventory and pin costs separately
from the per-run row limit.

## Acceptance criteria

- [ ] Discover and pin an ordered subset spanning empty and nonempty
  reservations. Include more than 32 rows in total across valid epochs.
  Reject a position beyond 32 in any epoch, even after prefix removal.
  Check numeric ordering, skipped ordinals and invalid interval arithmetic.
- [ ] Reject an interior duplicate across nonadjacent selected segments
  of one epoch with intact endpoints. Preserve both observations when IDs
  recur in different epochs, including differing content. Include equal
  times and nonmonotone IDs.
- [ ] Exercise foreign bindings, duplicate and reordered candidates,
  stale snapshots, busy pins and a corrupt last payload. Verify all pins
  precede the first decode, inventory is free during decoding and a failed
  selection exposes no paths or lingering locks.
- [ ] A stale final candidate prevents any retirement. Distinguish blocked
  and removed segments from I/O failures. Preserve reservations and surviving
  coordinates after deletion. Verify detached trash stays invisible.
- [ ] Retain [single-epoch refusal](../../../engine/src/collector/src/loopback/variable/reader_tests.rs)
  for discovery, pin and retirement even with an empty second epoch.
  Preserve the strict peer prefix oracle and fixed fixture bindings.
