# 02 — Retire acquisition and await publication

## Objective and dependencies

Offer an opt-in bounded v2 capture for fresh and restarted acquisitions.
Prepare startup and shutdown against the E04.9 [observed entry points](../../../engine/src/collector/src/loopback/capture.rs).
Use [01](01-input.md) for message accounting and in-loop deadline checks.
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.2, 2–3.2, 5.1, especially [limits and shutdown §§2.2–2.3](../../design/live/infrastructure/collector-implementation.md#22-limits-for-one-acquisition).
- [Recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§4.1–4.3, 7, [subscription](../../design/live/networking/subscription-protocol.md)
  §6.1 and [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 7–8.

## Skills

Use the [batch skills](README.md#skills) with Rust, lifecycle, fault
injection and integration verification.

## Requirements

Own collector entry points, the [shared session](../../../engine/src/collector/src/loopback.rs)
and focused lifecycle cases. Preserve the current observed and ordinary
APIs. Validate limits before side effects. Keep the optional JSON copy
budget separately selectable, including zero. Expose configured limits,
usage, any refused payload length and the specific reason for retirement
alongside the original capture facts. Give 03 access to these results.

Reuse writer readiness, the one-shot stop receiver, admission gate,
bounded handoff and common shutdown. Interrupt startup or pending C04
work on expiry, including a stalled upgrade. Preserve initialization
errors and worker join errors. Keep blocking I/O outside acquisition
and outside the handoff lock. Avoid detached timers, automatic retries,
new writer modes and on-disk changes.

## Acceptance criteria

- [ ] Invalid peers, zero operational limits or an unrepresentable
  deadline fail before spool mutation or connection. Pre-stop and
  sender loss keep their distinct outcomes.
- [ ] Extend the [startup scenarios](../../../engine/src/collector/src/loopback/variable/startup.rs).
  Force expiry while queued and after reservation before readiness.
  Check no connection, correct epoch and staging state, writer exit,
  lease release and successful subsequent fresh start or restart.
- [ ] With no caller stop, expire during upgrade, pending confirmation,
  quiet confirmation and continuing duplicate or control traffic.
  Prove the intended state before advancing time. Report confirmation
  only for a processed acceptance. Check simultaneous stop and expiry.
- [ ] Use a test barrier that survives producer close. The existing
  handoff hold ends on close. Observe expiry while the caller still
  waits for the writer. Release the barrier and check the final seal.
  Repeat with an injected seal failure. Preserve the acquisition cause
  and report accepted and committed positions separately. A later
  deadline during drain cannot relabel a prior refusal or Close.
- [ ] Restart with repeated IDs under the same binding and new limits.
  Verify fresh usage, receipts, confirmation and admission state.
  Recheck capacity, conflict, binding refusal and idle writer failure
  against the [E04.9 cases](../../../engine/src/collector/src/loopback/variable/tests/observed.rs).
