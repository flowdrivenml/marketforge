# 04 — T01 Isolate built-in navigation

## Objective and dependencies

Separate destination registration from [shell](../../../forge/tui/app.py)
effects. Own navigation code under `forge/tui/`, existing shell and
navigation tests and the [developer guide](../../../docs/content/development/forge-tui.md).
Use the current TUI alone. Hand off to [06](06-builds.md) after verification.
Apply the [batch boundaries](README.md#shared-exclusions).

## References

- [Workspace TUI](../../design/workspace/TUI.md#161-navigation-contract)
  §§1, 4–7, 8–15 and 16.1. Preserve existing domain view inventories
  in `workspace_dashboard`, `catalogue` and configuration modules.

## Skills

Use the [batch skills](README.md#references-and-skills) with Python
state-transition cases and headless Textual integration.

## Requirements

Derive existing entry points and dispatch from ordered built-in
registrations. Preserve existing area and view imports, labels, widget
IDs, startup arguments, fallback and tab order. Define how a new view
registers its destination, refresh and state handling. Exercise extension
with a test destination only. Keep the CLI unchanged.

Apply §16.1 to all input methods. Keep navigation resolution pure and
retain guards and query ownership in the shell. Preserve scope-specific
selections and draft behavior. Exclude a plugin system or domain rewrite.

## Acceptance criteria

- [ ] Verify Overview, Workflows, Data, Markets, Catalogue, Runs and
  Configs by keyboard, mouse, palette and initial destination at 80×24
  and wide sizes. Retain `#area-5` for Runs. Reject duplicate destinations.
- [ ] Check modal focus, dirty Configs cancel and confirm, Raw recorded
  versus complete selections, environment resets and return navigation.
- [ ] Deliver delayed responses out of order across a round trip. Preserve
  independent Overview updates, run monitoring, stop controls and active
  operation ownership. Run the existing offline TUI suite.
