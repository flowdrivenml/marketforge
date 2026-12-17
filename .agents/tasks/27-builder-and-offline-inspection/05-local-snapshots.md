# 05 — R03.2 Find and inspect unregistered snapshots

## Objective and dependencies

Let a researcher recover a run UUID after a notebook session ends and
explicitly verify the saved result. [R03.1](../26-builder-and-research/04-result-snapshots.md)
publishes and inspects a known run. R01 and R02 already resolve the
project and experiment directory. Start independently of study work.

## References

- [Lab implementation](../../design/lab/IMPLEMENTATION.md#63-finding-local-snapshots)
  §§2–3, 6–6.3, 9 and [projects](../../design/lab/PROJECTS.md) §§1–3, 8–9.1.
- [Storage](../../design/workspace/STORAGE.md) §§3–7, 9–12.

## Skills and ownership

Use the [batch skills](README.md#skills-and-boundaries) with Python,
exact scalar, CLI and filesystem lifecycle checks. Own
[tracking](../../../forge/lab/tracking/__init__.py),
[research commands](../../../forge/cli/commands/research.py), focused
Lab and CLI cases and the research getting-started and Python API guides.

## Requirements

Expose bounded local discovery through Python and
`mf research snapshots <project> [<run-uuid>]`. Support human and versioned
JSON output, paging, issue reporting and explicit detail verification.
Reuse project resolution, canonical manifest validation and safe file
access. Preserve publication bytes and retry semantics. Exclude database
registration, comparison, artifact export, new indexes and notebook launch.

## Acceptance criteria

- [ ] Locate several real snapshots by project name and UUID across
  restart and relocation. Reject ambiguous projects, malformed or foreign
  UUIDs. Missing inventory stays empty and uncreated. Explicit missing or
  corrupt detail fails clearly with nonzero CLI status.
- [ ] Verify deterministic paging on a stable directory, visible scan
  limits, ignored staging and individual issues for disappearing, linked,
  oversized, malformed or inconsistent entries. Listing never hashes
  artifact or dataset bytes. Confirm no writes or registry calls.
- [ ] Alter artifacts after listing. Check that detail detects corruption
  separately from missing or modified external files and unchecked
  registered inputs. Reject a rehashed unknown evidence root without
  leaking a lookup exception. Preserve large integers and Decimal tags.
- [ ] Run existing snapshot, project and research CLI regressions with
  and without Lab extras. Check help, literal output and JSON parity.
