# 05 — T04.1 Inspect local snapshots in Forge

## Objective and dependencies

Find and verify local experimental results without leaving Forge.
T01, T02 and R03.2 already expose navigation, projects, summaries,
issues and explicit inspection. Start against the current service.
Registered Results remain reserved under TUI §4.

## References

- [Workspace TUI](../../design/workspace/TUI.md#172-local-snapshots)
  §§4–7, 13–16.1, 17–17.2.
- [Lab implementation](../../design/lab/IMPLEMENTATION.md) §§6.1–6.3
  and [projects](../../design/lab/PROJECTS.md) §§1, 8–9.1.

## Skills and ownership

Use the [batch skills](README.md#skills) with Python, filesystem and
headless Textual checks. Own [Lab views](../../../forge/tui/lab.py),
navigation and app integration, focused TUI tests and the Forge TUI
workflow guide. Leave tracking and CLI interfaces untouched.

## Requirements

Implement §17.2 using the Python service and existing local navigation.
Offer explicit selection, paging, refresh and verified detail. Display
project and run identity, status, metrics and parameters, inputs,
artifact inventory and verification findings. Keep long values usable
without markup interpretation. Exclude editing, launching, exporting,
database access, comparisons and registered history.

## Acceptance criteria

- [ ] At 80×24 and wide size use keyboard and mouse to reach a real
  published run. Exercise issue-only pages with continuation, scan
  truncation, stable keys, empty inventory, back navigation and refresh.
  No artifact hashes before explicit verification.
- [ ] Show exact tagged values, meaning, units and literal labels.
  Distinguish changed external evidence, unchecked registered inputs
  and artifact corruption. Reject deleted or replaced runs and duplicate
  projects. Reopen after relocation by UUID.
- [ ] Delay responses across navigation, revisits, selection and root
  changes. Never show stale details. Check shortcuts, context menus
  and toolbar actions cannot create or launch from Snapshots.
  Preserve Projects → Notebooks, existing Data handoff and Builds.
  Prove no writes, registry probes or terminal launches.
