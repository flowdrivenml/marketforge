# 03 — R02 Open projects and read exact notebook inputs

## Objective and dependencies

Expose `from forge.lab import Research` over [R01](../../../forge/lab/projects/__init__.py)
and existing dataset services. Own `forge/lab/__init__.py`, new
`forge/lab/research.py`, focused tests, the research Python API guide
and a trusted example. No dependency on template generation or TUI edits.

## References

- [Projects](../../design/lab/PROJECTS.md#9-notebook-project-and-input-identity)
  §§1–5, 8–9.1 and [implementation](../../design/lab/IMPLEMENTATION.md)
  §§4–5, 9.
- [Storage](../../design/workspace/STORAGE.md) §§4–6,
  [workspace](../../design/workspace/PROJECT_STRUCTURE.md) §§2–3 and
  [TUI](../../design/workspace/TUI.md) §§2–5.

## Skills

Use the [batch skills and boundaries](README.md#skills-and-boundaries)
with Python, exact numerical checks and dataset integration.

## Requirements

Implement `Research.open` and discovery with CLI-equivalent resolution.
Expose validated configuration, optional notebook metadata, project
and experiment paths. Add an exact input request through
[MarketData](../../../forge/datasets/catalog.py) and existing stream
and row APIs. Keep requested bounds effective for every exposed read.
Document unsupported inputs and optional dependencies. Exclude tracking,
result writes, optimization and the T03 handoff.

## Acceptance criteria

- [ ] Exercise explicit and enclosing roots, project and notebook working
  directories, data overrides, relocation, conflicting aliases and missing
  extras without writes, code execution or implicit database access.
- [ ] Use [local fixtures](../../../docs/content/examples/notebooks/dataset_fixtures.py)
  and [notebook controls](../../../forge/tests/unit/datasets/test_notebook.py).
  Check interleaved streams, matching IDs across namespaces, ambiguous
  membership, half-open endpoints, empty results, Decimal256 and integers
  above 2^53. Verify selected rows across projected, incremental reads.
- [ ] Stub the registry boundary for purpose or UUID mismatch, unavailable
  membership, missing IDs and incomplete converted references. Run the
  trusted example cells in the locked Lab group against isolated fixtures.
