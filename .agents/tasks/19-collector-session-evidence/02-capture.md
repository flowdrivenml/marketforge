# 02 — Account for acquisition and publication

## Objective and dependencies

Expose the evidence from one awaited v2 run through fresh capture and
restart. Combine [01](01-confirmation.md) with the existing
[handoff and writer](../../../engine/src/collector/src/loopback.rs)
and [bound entry points](../../../engine/src/collector/src/loopback/variable.rs).
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.2, 2–3.2, 5.1 and [recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§4.1–4.3, 7.
- [Trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 7–8 and [instrumentation](../../design/live/observability/instrumentation.md)
  §§5–8.

## Skills

Use the [batch skills](README.md#skills) with Rust, lifecycle, fault
injection and integration verification.

## Requirements

Own the collector acquisition path, opt-in run evidence and focused
tests. Preserve the existing `Outcome.reason` precedence. Record the
observed acquisition termination and writer result separately as in
collector §2.1. Distinguish no acquisition, an observed stop, peer
Close, protocol failure and a callback refusal. Never synthesize a
source cause from a writer startup failure or a dropped generation sender.

Reuse C04's early and delivered counters and C07's actual decisions.
Associate the evidence with the resolved source, run and reservation.
Preserve the accepted receipt order, eight-event and 8192-byte combined
handoff limits and 32 accepted rows per run. Retain the peak and lag
measurements on failures.

Expose these observations to a caller that awaits the run. Keep a
stopped acquisition distinct from dropping the outer future, which
can forfeit the outcome. Preserve failure reporting if a submitted
worker cannot be joined.

For 03, retain a bounded prefix of accepted [original JSON messages](../../../workshop/components/parsing/trades/src/lib.rs)
from [the borrowed batch](../../../workshop/components/parsing/trades/src/normalize.rs)
with their positions and original C04 receipts. Follow recording §4.3.
Define and document the separate byte budget, include retained storage
in its accounting and check arithmetic before copying. Keep raw input
out of logs and manifests. Avoid additional parsing, filesystem work
and blocking waits in the callback. Ordinary capture should allocate
no verification storage.

## Acceptance criteria

- [ ] Repeat the [startup scenarios](../../../engine/src/collector/src/loopback/variable/startup.rs)
  and incompatible restart. Distinguish absence of a reservation from
  an empty reserved epoch. Verify the quiet cases from 01 through the
  collector and demonstrate that restart resets the observations.
- [ ] On confirmed data distinguish acceptance, exact suppression,
  conflicting content, an out-of-window execution and capacity refusal.
  Refusal consumes no accepted position or verification slot. Check
  the counts even when the acquisition future ends in error.
- [ ] Extend the [failed seal case](../../../engine/src/collector/src/loopback/variable/acquisition_tests.rs).
  Preserve `Binding` as the callback reason and `Sink` as the final
  reason. Six receipts correspond to six accepted rows, five published
  and one unpublished. Successful drain publishes all six.
- [ ] Exercise an exact byte fit and one byte short, followed by a
  smaller trade. Keep the evidence prefix intact and identify its first
  omission. Check admission decisions, counts and stored financial values
  against the same paced inputs with observation disabled. Compare
  receipt times against each run's own clocks.
