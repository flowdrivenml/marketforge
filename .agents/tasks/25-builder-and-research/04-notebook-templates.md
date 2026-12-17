# 04 — W01.1 Preview and instantiate notebook templates

## Objective and dependencies

Give R01 callers a choice of built-in, workspace and project-local
notebooks. Own `forge/shared/templates/`, a new adapter under
`forge/lab/projects/`, template and research CLI commands, parser and help
registration, related tests and the research notebook guide. Use existing
R01 project checks and exclusive publication. Leave the project package
initializer to 05. No R02 dependency.

## References

- [Templates](../../design/workspace/TEMPLATES.md#16-single-notebook-preview-and-publication)
  §§2–7, 9–16.2, [workspace](../../design/workspace/PROJECT_STRUCTURE.md)
  §§2, 10–11 and [projects](../../design/lab/PROJECTS.md) §§4, 7–8.2.
- [CLI entry](../../../forge/cli/main.py) and [publication](../../../forge/lab/projects/__init__.py).

## Skills

Use the [batch skills and boundaries](README.md#skills-and-boundaries)
with Python filesystem, lifecycle, CLI and notebook integration tests.

## Requirements

Implement the §9 template list, show, validate and create-from-file
operations for single notebooks. Add explicit selection and typed inputs
to `mf research notebook` with a write-free preview and a way to publish
against that preview. Support text, JSON and help. Preserve default R01
output. Keep domain rendering separate from generic resolution. Exclude
multi-file project scaffolds, retained outputs and dependency installation.

## Acceptance criteria

- [ ] Resolve all scopes and versions including descriptor-free notebooks.
  Exercise duplicate names, invalid descriptors, defaults, required inputs,
  bounds, enums, quoting and incorrect types. Check packaged built-ins.
- [ ] Reject changed inputs since preview, symlinks, traversal, collisions
  and concurrent replacement. Fault injection leaves unrelated files intact.
- [ ] Validate with locked Lab `nbformat`. Verify preserved source, math,
  kernel and order, stripped transient state, provenance and independence
  after source removal. Imported code remains inert. Test absent extras,
  CLI errors and unchanged default generation.
