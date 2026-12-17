# 05 — T03 Resolve and render reviewed inputs

## Objective and dependencies

Bridge the [Data inventory](../../../forge/datasets/workspace_inventory.py)
to exact [R02 reads](../../../forge/lab/research.py) through
[W01 templates](../../../forge/lab/projects/templates.py). Start independently.
Publish the service contract early for 06.

## References

- [Projects](../../design/lab/PROJECTS.md#10-reviewed-data-selections)
  §§8–10.2, [templates](../../design/workspace/TEMPLATES.md#17-data-bound-notebooks)
  §§6–7, 16–17 and [storage](../../design/workspace/STORAGE.md) §§4–6.
- [TUI](../../design/workspace/TUI.md#18-data-to-research) §§2–5, 17–18.

## Skills

Use the [batch skills](README.md#skills-and-boundaries) with Python,
integration, notebook validation, exact numerical and lifecycle checks.

## Requirements

Own the Lab handoff service, necessary R02 and notebook renderer changes,
focused tests and [notebook guidance](../../../docs/content/research/notebooks.md).
Keep the API independent of Textual. Agree the [shared contract](README.md#integration-contracts)
with 06. Resolve exact membership through the [registered reader](../../../forge/datasets/query.py),
return explicit choices where supported and use one deterministic preview
and publication path. Reopen the approved inputs through the same service
when the user runs the setup cell. Exclude Raw, new readers, registry
writes and collection of credentials.

## Acceptance criteria

- [ ] Use SQL-shaped rows and stubbed registry access over [synthetic data](../../../docs/content/examples/notebooks/dataset_fixtures.py).
  Exercise normalized file subsets, multi-instrument publications, merged
  members, full converted references, precision, namespace collisions,
  repeated ranks, partial metadata and unavailable files.
- [ ] Check membership, purpose, registry, publication, file and output
  mismatch at preview, confirmation and execution. Preserve order and
  clock across projected reads, half-open endpoints and empty results.
  No fallback or partial selection. Reject unsupported restrictions.
- [ ] Validate notebooks with locked Lab support. Run only trusted maintained
  example cells in isolation. Show literal handling of hostile labels,
  reserved-name and kernel rejection, stale inputs, template replacement,
  relocation and collision refusal. Repeat default and parameterized CLI
  generation, missing extras and write-free preview checks.
