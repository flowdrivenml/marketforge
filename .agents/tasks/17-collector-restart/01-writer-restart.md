# 01 — Explicit variable writer restart

## Objective and dependencies

Allow a caller to start another independent variable acquisition in a
matching spool. Reuse the [E04.2 lifecycle](../14-trade-collector/02-spool-lifecycle.md)
and [variable capture](../../../engine/src/collector/src/loopback/variable.rs).
The [blocking writer](../../../engine/src/collector/src/storage.rs) already
accepts a start mode. The [handoff](../../../engine/src/collector/src/loopback.rs)
currently always selects `Start::Fresh` and signals readiness without an epoch.

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1–3, especially [§3.1](../../design/live/infrastructure/collector-implementation.md#31-restart-of-a-variable-fixture).
- [Recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§2–4.1, [subscriptions](../../design/live/networking/subscription-protocol.md)
  §§3, 6 and [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§4.4, 7–8.

## Skills

Use the [batch skills](README.md#skills) with Rust, lifecycle and integration
verification.

## Requirements

Own the variable capture entry point, handoff, necessary writer and spool
changes and their focused tests. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).
Thread an explicit restart choice through the existing startup path.
Associate outcomes with the writer's actual reservation, including empty
runs. Keep stop, sender loss and sink failure distinguishable. Use the
existing C04 subscription, C07 admission, rotation and drain paths.

## Acceptance criteria

- [ ] Fresh capture still refuses a populated spool. Invalid units, declaration,
  peer or binding prevent a connection, as does writer contention. Exercise
  the staging and reservation failures in §3.1 with the old files intact.
  Refuse restart on a root with no prior reservation.
- [ ] After a normal stop, a restart produces a higher epoch beginning at
  ordinal and position one. Verify a second restart after an empty epoch.
  Compare the original committed files and lock identities before and after.
- [ ] Exercise [startup cancellation](../../../engine/src/collector/src/loopback/variable/startup.rs)
  before submission, while queued and after reservation. Verify lease
  release, cooperative writer completion and no reuse of a reserved number.
- [ ] A previously seen ID can be admitted in a new run. Within that run
  suppress an exact duplicate and refuse a conflict. Exercise stale input,
  saturation, the 32-row limit, quiet rotation and a failing final seal.
  Check retirement reason, accepted and committed counts, receipts and
  queue peaks per run, including a failed tail.
