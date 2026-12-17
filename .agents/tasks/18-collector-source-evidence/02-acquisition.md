# 02 — Check terms before trade admission

## Objective and dependencies

Use [01](01-source-binding.md) for fresh and restarted variable acquisition.
Keep the configured specification valid for every accepted row. Reuse
[C04](../../../engine/src/live/live_trades.rs), the [projection](../../../engine/src/live/collector/projection.rs)
and [C07](../../../workshop/components/admission/src/trades.rs).
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1–3.2, 5.1 and [recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§2, 4–4.2.
- [Subscriptions](../../design/live/networking/subscription-protocol.md)
  §§3, 6 and [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 7–8.

## Skills

Use the [batch skills](README.md#skills) with Rust, lifecycle and integration
verification.

## Requirements

Own the [variable acquisition entry points](../../../engine/src/collector/src/loopback/variable.rs),
[handoff](../../../engine/src/collector/src/loopback.rs) and focused
acquisition tests. Add an explicit opt-in under `loopback`. Keep the old
declaration check and the distinction between fresh and restart.

Resolve evidence and validate the peer before writer submission. Require a
nonzero port on a literal loopback address. Wait for successful reservation
and writer readiness before connecting. Pass the same resolved instrument
and revision to normalization, projection, admission and storage.

Check applicability and available capacity before C07 mutation. Use the
existing callback and blocking writer. Preserve the eight-event and
8192-byte combined queue and in-flight limits and 32 accepted rows per
run. Keep evidence outside the queue when it is invariant for the run.
Preserve stop, cancellation, sink failure and reservation reporting.

## Acceptance criteria

- [ ] Missing, mismatched or unsupported evidence and invalid or absent
  peers cause no spool creation or connection. A foreign existing binding
  prevents reservation and connection. Exercise the [startup cases](../../../engine/src/collector/src/loopback/variable/startup.rs).
- [ ] Only confirmed trades reach admission. Accept the inclusive lower
  bound. Refuse a trade below it or at the exclusive upper bound even if
  other clocks fall inside. Allow a valid trade whose transmit time falls
  outside. Check timestamp conversion overflow and stale generations.
- [ ] In a focused gate check, an out-of-range execution consumes no
  position, receipt slot, capacity or ID history. A valid row with its ID
  remains admissible. Check the time bound on a repeated ID too.
  In a running session, retire on refusal and seal only the prior accepted
  prefix. Report a failed final seal as a sink failure with separate counts.
- [ ] Preserve duplicate suppression, conflict refusal, bounded saturation
  and successful restart under unchanged evidence. Do not retry or select
  another revision automatically.
