# 02 — H03.5 Isolate all three trade subscriptions

## Objective and dependencies

Support three independent allowances where any two subscriptions must
be isolated. Start from the existing C06 loopback releases, B04 controls,
[hybrids](../22-builder-hybrid-trades/RESULT.md) and H03.4 choice service.
No dependency on other Batch 27 implementations.

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#3-three-independent-trade-allowances)
  §§1–1.4, 2–3 and [compatibility](../../design/workshop/builder/COMPATIBILITY.md) §§1, 2.2, 3.
- [Builder](../../design/workshop/builder/DESIGN.md) §§6.2–6.2.2, 8.2–8.5, 8.8, 10.2–10.8, 11.4–11.8.

## Skills and ownership

Use the [batch skills](README.md#skills-and-boundaries) with Rust,
Python, lifecycle and differential checks. Own Builder
[plan](../../../workshop/builder/plan.py), trade choice, compatibility,
[trade generation](../../../workshop/builder/generate.py), required
artifact command adjustments, focused Python tests and the Live
[generated test entry](../../../engine/src/live/tests/combined/generated.rs)
with its new handwritten control.

## Requirements

Carry the §3 allocation through pinned and authorized selection, discovery,
static dispatch, owner reports and fresh cache validation. Reuse
[dedicated controls](../../../engine/src/live/tests/combined/dedicated.rs)
where applicable. Exercise actual generated executables. Preserve existing
arity errors and specialized source for all prior layouts. Exclude general
partition search, new venues, production dialing and changes to H05.2 coverage.

## Acceptance criteria

- [ ] With two required isolated positions and the trio authorized, refuse
  two sockets and admit three. Removing the trio still refuses. Check
  ties, proof, duplicate symbols, conflicting representations, foreign
  layouts, malformed nested copies and stale losing decisions.
- [ ] Verify three distinct owner exports, charges, mapped occurrences
  and singleton calls. Direct and selected construction agree. No shared
  classifier or runtime routing table appears. Preserve literal loopback
  checks and distinguish hybrid and trio assessments on warm caches.
- [ ] Compare JSON and SBE with Decimal and distinct fixed scales against
  three C04 controls. Vary peer order, early rows, bursts and completion.
  Verify per-owner caps, local zero indices, logical labels and summaries.
- [ ] Exercise rejection and timeout at different positions, foreign
  messages, malformed input, stalled siblings, closed and blocked output.
  Verify cause, cancellation, bounded cleanup and failure status. Repeat
  all prior trade layouts and the exact hybrid driver.
