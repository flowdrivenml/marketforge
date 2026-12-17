# 03 — R01 Manage local research projects

## Objective and dependencies

Give researchers a local project and notebook workflow using existing
[Forge paths](../../../forge/shared/paths.py) and [CLI](../../../forge/cli/main.py).
Own `forge/lab/projects/`, `forge/cli/commands/research.py`, parser and
help registration, related tests and research getting-started and notebook
pages. Independent of navigation. Apply the [batch boundaries](README.md#shared-exclusions).

## References

- [Projects](../../design/lab/PROJECTS.md#8-local-project-operations)
  §§1–4, 7–8.2 and [Lab](../../design/lab/IMPLEMENTATION.md) §§2–4.
- [Project structure](../../design/workspace/PROJECT_STRUCTURE.md)
  §§2, 10–11, [storage](../../design/workspace/STORAGE.md) §5 and
  [templates](../../design/workspace/TEMPLATES.md) §§7, 10, 13.

## Skills

Use the [batch skills](README.md#references-and-skills) with Python
filesystem, CLI integration and locked Lab environment checks.

## Requirements

Expose typed operations separate from presentation. Implement the §3
`mf research` commands `init`, `list`, `show`, `notebook` and `open`.
Follow existing global options, error and help conventions. Provide
structured results for noninteractive commands. Reject JSON for interactive
launch before spawning. Preserve the existing TUI entry point.

Validate versioned descriptors, identity and destination on each operation
as specified in §8. Generate one general notebook. Keep optional Lab
imports lazy. Document root selection, ambiguity, conflicts, prerequisites
and launch behavior. Exclude results, comparisons, W01 and T02.

## Acceptance criteria

- [ ] Run CLI and service cases without database or scientific extras.
  Verify empty discovery, relocation, duplicate UUIDs, ambiguous names,
  malformed or future descriptors, unmanaged neighbors and root overrides.
- [ ] Exercise traversal, symlinks, existing files, concurrent creation
  and interrupted writes. Show user content and unrelated paths survive.
- [ ] Validate an unexecuted notebook in the locked Lab group. Stub the
  launcher and inspect arguments, directory, local binding and failure
  handling including absent support. Start no server or kernel.
- [ ] Check text, JSON, exit status, help inventory and public examples.
