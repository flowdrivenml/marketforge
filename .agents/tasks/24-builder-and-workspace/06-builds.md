# 06 — T06.1 Inspect recorded builds in Forge

## Objective and dependencies

After [04](04-navigation.md) and [05](05-assessments.md), the shell
owner registers Instances → Builds. Own shell integration, view code,
headless tests, [workflow](../../../docs/content/workflows/forge-tui.md)
and [developer](../../../docs/content/development/forge-tui.md) guides.
Do not wait for 01–03. Apply the [batch boundaries](README.md#shared-exclusions).

## References

- [Workspace TUI](../../design/workspace/TUI.md#163-inspection-lifecycle)
  §§1, 4–7, 10–16.3 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§10.2, 10.7–10.8 and 11.13.

## Skills

Use the [batch skills](README.md#references-and-skills) with headless
Textual interaction, delayed response and offline integration cases.

## Requirements

Append the new area using 04. Read only through 05. Support filtering,
paging, selection, explicit refresh and details without blocking input.
Expose store, assessment, selection, build and executable identities,
recorded roles, limits where available, compiler and composition findings.
Distinguish unknown fields, historical verification gaps and current
read errors. Keep displayed values literal and bounded.

Document default stores, freshness and the limits of metadata checks.
Exclude pre-build refusals, current eligibility decisions, construction,
execution, cleanup, remote inspection and deployment.

## Acceptance criteria

- [ ] Exercise keyboard, mouse and palette at narrow and wide sizes.
  Inspect trade and paired depth fixtures, including shared binaries,
  distinct profiles, absent optional settings and markup-like text.
- [ ] Restore retained keys across reload and reorder. Remove stale
  details on filtering out a row, root switch, corruption or deletion.
  Deliver older list and detail replies last, including after re-entry.
- [ ] Show empty, inaccessible and incomplete inventories distinctly.
  Verify responsive navigation, unchanged legacy IDs, existing run
  controls and no disk mutation, service launch or database requirement
  for inspection. Run the combined offline TUI suite.
