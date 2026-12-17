# 05 — T02 Manage local projects in Forge

## Objective and dependencies

Append Lab → Projects and Notebooks using existing R01 and T01.
Own `forge/tui/` navigation, shell and new Lab views, launch and listing
helpers under `forge/lab/projects/` including its initializer, associated
tests and the Forge TUI workflow and developer guides. Preserve the CLI
and helpers used by 03 and 04. Use default R01 creation independently.

## References

- [Workspace TUI](../../design/workspace/TUI.md#17-local-lab-sessions)
  §§1–7, 13–17.1 and [projects](../../design/lab/PROJECTS.md) §§1–4, 8–8.2.
- [Navigation](../../../forge/tui/navigation.py), [launch windows](../../../forge/shared/terminal/window.py)
  and [project service](../../../forge/lab/projects/__init__.py).

## Skills

Use the [batch skills and boundaries](README.md#skills-and-boundaries)
with headless Textual, Python lifecycle and process-boundary cases.

## Requirements

Provide bounded local discovery, search, details, selection, project and
notebook creation with confirmation and explicit JupyterLab handoff.
Share validated launch preparation with the CLI. Keep its foreground
behavior and preserve exclusive writes. Offer actionable retry and CLI
fallback. Exclude template choice, Data handoff, results and studies.

## Acceptance criteria

- [ ] Exercise keyboard, mouse and palette at 80×24 and wide sizes.
  Check existing area IDs, dirty Configs guards, modal focus, operation
  ownership, no registry queries in either local view and a fresh probe
  on return to a connected area.
- [ ] Cover empty roots, malformed and copied projects, relocation,
  stale list and detail responses across project switches, unmanaged
  files, collision, cancellation and refreshed notebook visibility.
- [ ] Stub the window boundary and inspect arguments, cwd and released
  locks. Check missing support, launch failure and retry. Navigation,
  emergency stop and shutdown leave handed-off sessions independent.
  Start no server, kernel or terminal. Run the full offline TUI suite.
