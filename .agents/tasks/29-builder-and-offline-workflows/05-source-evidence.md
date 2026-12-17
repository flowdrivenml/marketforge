# 05 — R03.4 Record selected project source fingerprints

## Objective and dependencies

Let a researcher notice drift in local helpers used alongside a notebook.
R02 and R03.1–3 supply project identity, publication and inspection.
[Preparation](../../../forge/lab/tracking/__init__.py) already fingerprints
project configuration, the selected notebook and local data. Start independently.

## References

- [Lab implementation](../../design/lab/IMPLEMENTATION.md#65-selected-project-source-evidence)
  §§6.1–6.5 and [Projects](../../design/lab/PROJECTS.md) §§1, 6, 8–9.
- [Storage](../../design/workspace/STORAGE.md) §§5–10.

## Skills and ownership

Use the [batch skills](README.md#skills) with filesystem, Python and
integration checks. Own Lab tracking, [snapshot tests](../../../forge/tests/unit/lab/test_snapshots.py),
research CLI regression cases and the Python API guide.

## Requirements

Add optional explicit source selection at preparation per §6.5.
Keep the existing v1 schema, generic inspection and registration status.
Exclude discovery of imports, source copying, code execution, registry
resolution and automatic project edits.

## Acceptance criteria

- [x] Demonstrate legacy byte equality, stable ordering and relocation
  with nested files. Verify multiple sources, zero-byte files, changed
  selection and unchanged behavior for edits to unselected siblings.
- [x] Reject noncanonical paths, directory and leaf links, hard links,
  special files, mid-read changes, missing helpers at preparation and
  stale or duplicate project identities. Show no partial publication.
- [x] Change or remove a helper after preparation and after publication.
  Check stored fingerprints, identical retries, conflicting new preparation
  under the same ID and explicit drift on inspection. Listing must avoid
  source reads. Repeat snapshot and research CLI controls with and
  without optional Lab dependencies.
