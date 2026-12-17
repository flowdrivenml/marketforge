# 03 — H05.4 Retire active observations before cancellation escapes

## Objective and dependencies

H05.1–3 and H08.1–3 provide existing loopback observations.
[Ledger](../../../workshop/conformance/observations.py) currently awaits
a thread directly. Recovery alone adds a local lock and event, with an
interruptible wait during cleanup. Ready independently.

## References

[Conformance](../../design/workshop/conformance/DESIGN.md#91-ownership-of-local-verification-peers)
§§7–12, 14, [depth integrity](../../design/workshop/builder/depth-integrity-composition.md)
§§7–10, [dispatch](../../design/workshop/builder/dispatch-specialization.md)
§§2–3.1 and [Builder](../../design/workshop/builder/DESIGN.md) §11.

## Skills and ownership

Use [batch skills](README.md#skills) with deterministic synchronization
and process lifecycle controls. Own Ledger and paired, trade and recovery
case runners plus focused cancellation tests until handoff to 04.

## Requirements

Implement §9.1 for every observation path. Reuse the bounded worker
ownership pattern in [construction](../../../workshop/builder/artifact.py)
where applicable. Consolidate recovery cleanup without losing its stop
check between binaries. Preserve deadlines, outcome classification,
optimized-interpreter guards and harness fingerprints.

## Acceptance criteria

- [x] Coordinate queued, running and partially completed observations
  with barriers. Cancel twice while blocked, then release. Verify no
  later pair control, recovery prefix, trade scenario or queued child
  starts after cancellation. Independent sessions can still proceed.
- [x] Observe retirement before cancellation returns, including during
  runner shutdown. Confirm closed listeners, reaped children, no late
  history changes and successful subsequent use. Cover worker error
  during cancellation and cancellation at final recheck.
- [x] Run focused paired, hybrid, trio and recovery cancellation tests
  and the existing stalled recovery interrupt regression. Use controlled
  peers for races and one bounded real subprocess smoke. Avoid sleep-based
  synchronization and a new process management service.
