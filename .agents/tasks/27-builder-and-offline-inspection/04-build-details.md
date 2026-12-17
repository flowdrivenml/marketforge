# 04 — T06.2 Inspect recorded topology and evidence

## Objective and dependencies

Explain a compiled assessment from Instances → Builds using only saved
metadata. [T06.1](../24-builder-and-workspace/RESULT.md) lists roles and
status gaps. C05 and C06 already record enough detail for a richer
inspection. Start against current receipts, including legacy shapes.
The proposed trio has a fixed mapping in §3 and needs no live dependency
on task 02. Use its real receipt at integration.

## References

- [Workspace TUI](../../design/workspace/TUI.md#164-recorded-topology-and-evidence)
  §§6–7, 13–16.4 and [Builder](../../design/workshop/builder/DESIGN.md) §§10.2–10.8, 11.10–11.13.
- [Compatibility](../../design/workshop/builder/COMPATIBILITY.md) §§1, 3,
  [dispatch](../../design/workshop/builder/dispatch-specialization.md) §§1–1.4, 3
  and [output](../../design/workshop/builder/execution-topology.md) §11.

## Skills and ownership

Use the [batch skills](README.md#skills-and-boundaries) with filesystem
and headless Textual checks. Own [inventory](../../../forge/tui/build_inventory.py),
[presentation](../../../forge/tui/build_views.py), their focused tests
and [workflow guide](../../../docs/content/workflows/forge-tui.md).

## Requirements

Extend the existing detail route per §16.4. Present ownership, allowances,
execution, available wiring and role findings from validated fields.
Distinguish derived mappings and unavailable data. Preserve bounded
read-only scans and stale response guards. Exclude shell redesign,
Builder imports, live eligibility queries, execution and binary verification.

## Acceptance criteria

- [ ] Cover shared and dedicated pairs, all hybrid positions, the explicit
  trio, inline and writer singles and ordinary/RPI pairs. Repeated node
  identities preserve distinct roles. Display recorded proof gaps separately
  from metadata errors and missing optional information.
- [ ] Exercise reduced legacy receipts, unknown layouts, incorrect arity,
  malformed rehashed fields, duplicate keys, unsafe paths, oversized and
  literal markup-like text. A broken record cannot suppress valid neighbors.
- [ ] At 80×24 and wide size exercise scrolling, filter and selection,
  replacement, deletion and stale replies. Verify stable full keys, no
  side effects and no dependency on generated executables or a registry.
  Repeat inventory, build views and navigation regressions.
