# 04 — T06.3 Compare recorded assessments in Forge

## Objective and dependencies

Explain differences between two historical builds without reconstructing
the environment. T01, C05, C06 and T06.1–2 already provide navigation,
validated assessment keys and details. Start with existing receipts and
local fixtures for the proposed formats.

## References

- [Workspace TUI](../../design/workspace/TUI.md#165-comparing-recorded-builds)
  §§6–7, 10, 13–16.5 and [Storage](../../design/workspace/STORAGE.md) §§3–7.
- [Builder](../../design/workshop/builder/DESIGN.md) §§10–11,
  [paired stores](../../design/workshop/builder/depth-integrity-composition.md#64-role-specific-stores)
  §6.4 and [trade dispatch](../../design/workshop/builder/dispatch-specialization.md#4-explicit-shared-trio) §4.

## Skills and ownership

Use the [batch skills](README.md#skills) with Python, asynchronous and
headless interaction checks. Own Forge [inventory](../../../forge/tui/build_inventory.py),
[views](../../../forge/tui/build_views.py), app integration, TUI tests and
workflow guidance.

## Requirements

Implement §16.5 with explicit baseline, compare and clear actions.
Keep historical single-record inspection usable. Use typed validated
details and preserve read limits. Exclude executable access, builds,
database queries, live verification and recommendations.

## Acceptance criteria

- [ ] Show assessment-only changes separately from changed artifacts.
  Exercise shared, hybrid and dedicated groups, uniform and mixed pairs,
  output limits, repeated node identities, changed findings and older
  summaries. Distinguish missing detail from removed roles.
- [ ] Reject identical keys, mixed kinds, swapped roots, malformed
  overrides and contradictory counts. Exercise replacement, disappearance,
  damaged manifests and late replies after navigation or repinning.
- [ ] Check keyboard and mouse at 80×24 and wide layout, including
  paging, back navigation and focus. Assert read-only behavior with
  metadata alone. Repeat inventory, detail and navigation regressions.
