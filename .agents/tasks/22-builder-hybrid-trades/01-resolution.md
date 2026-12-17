# 01 — Resolve and export the hybrid partition

## Objective and dependencies

Extend [C05](../../../workshop/builder/plan.py) so a caller can isolate
one of three ordered symbols while retaining one specification, plan and
assessment. Use the existing [typed adapter](../../../workshop/components/declarations/examples/registry/trades.rs)
for each connection. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Builder](../../design/workshop/builder/DESIGN.md) §§2.3, 3.6,
  4.3–4.6, 4.10–4.11, [6.2.1–6.2.2](../../design/workshop/builder/DESIGN.md#621-resolving-a-fixed-subscription-set),
  10.2–10.3 and 11.10–11.11.
- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#13-hybrid-trade-diagnostics)
  §1.3, [parsing composition](../../design/workshop/builder/parsing-composition.md)
  §§3–4 and [subscription](../../design/live/networking/subscription-protocol.md)
  §§3–6.1.

## Skills

Use the [batch skills](README.md#skills) with Python test design and
integration across the real Rust exporter.

## Requirements

Own `workshop/builder/plan.py`, [allocation cases](../../../workshop/builder/test_allocation.py)
and [plan tests](../../../workshop/builder/test_plan.py). Keep the existing
allocation field. Add an explicit structured hybrid value with a strict
integer position. Check the full selection on resolution, including
unvalidated copies. Keep one authoritative mapping for owner-local
exports, roles, wiring, validation and [generation](02-generation.md).
Expose each projection's local-to-logical mapping in the resolved plan.

Use the same [build inputs](../../../workshop/builder/inputs.py) across
both exports. Preserve occurrence-level proof checks, exact failure
vetoes and matching capability claims for reused identities. Errors
must identify the affected owner or logical setting when known.

Resolve a related discrepancy at this boundary. In the baseline
`test_registry_required_cases_and_vetoes`, the trade branch passes
`allocation` through [Inventory](../../../workshop/registry/catalog.py)
to a Rust input with `deny_unknown_fields`. Production discovery omits
it. Batch 21 excluded these database cases. Reproduce the input mismatch
before any database step with a focused offline exporter case. Reuse
the same projection for discovery and the fixture's trade inventory.
Keep the guarded transaction and all evidence assertions intact.

## Acceptance criteria

- [ ] Isolating positions 0, 1 and 2 yields `((1,2),(0,))`,
  `((0,2),(1,))` and `((0,1),(2,))` respectively. Check the actual
  argument order, endpoint, fixed counts, clock settings, SBE-only
  classifiers and every logical feed and decoder link. Vary revisions,
  scales and size domains independently.
- [ ] Reject missing, boolean, fractional, textual, negative or out-of-range
  positions, unsupported counts and feeds, duplicate identities within
  and across groups even with different terms, mixed field types and
  invalid local bindings. Preserve both older modes' validation.
- [ ] A reordered inventory yields the same snapshot. Reordering symbols
  or changing only the isolated position changes selection identity.
  Fresh imports round-trip. Edited, stale or differently grouped snapshots
  fail. No new fields appear in existing allocation snapshots.
- [ ] Exercise inconsistent inputs between exports, conflicting or
  ambiguous declarations, missing mandatory proof and an exact current
  failure on either owner. Each blocks construction. Missing optional proof leaves
  the plan experimental. Verify the corrected fixture export and both
  hybrid exports through the strict adapter offline.
