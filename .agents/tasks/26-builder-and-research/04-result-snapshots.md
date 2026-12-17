# 04 — R03.1 Publish an unregistered experiment snapshot

## Objective and dependencies

Give an R02 notebook an explicit way to preserve one declared result
and its artifacts for later registration. Use existing project and row
handles. No dependency on Data handoff, a live registry or a new schema.

## References

- [Research](../../design/lab/README.md) §§2–5,
  [implementation](../../design/lab/IMPLEMENTATION.md#61-local-publication-before-registration)
  §§2–3, 6–6.2, 9, 11 and [projects](../../design/lab/PROJECTS.md) §§1, 8–9.1.
- [Workspace structure](../../design/workspace/PROJECT_STRUCTURE.md) §§2–3
  and [storage](../../design/workspace/STORAGE.md) §§3–7, 9–12.

## Skills

Use the [batch skills](README.md#skills-and-boundaries) with Python,
exact numerical checks, filesystem lifecycle and notebook integration.

## Requirements

Own `forge/lab/tracking/`, its focused tests and a section in the
[Python guide](../../../docs/content/research/python-api.md).
Expose explicit preparation, publication and inspection functions taking
[Research and ResearchRows](../../../forge/lab/research.py) where applicable.
Use [project validation](../../../forge/lab/projects/__init__.py) and the
existing experiments destination. Preserve declared inputs, observable
evidence and copied artifacts per §§6.1–6.2. Report local state as
unregistered. Exclude automatic capture, new database or CLI operations,
comparison, Optuna and changes to the R02 or T03 interfaces.

## Acceptance criteria

- [ ] Prepare and inspect without writes. Explicitly publish a trusted
  example with multiple artifacts, parameters, metric semantics, exact
  decimals and integers above 2^53. Verify digests independently. Reject
  ambiguous names and nonfinite values. Check imports without Lab extras.
- [ ] Use local synthetic rows and stubbed registered provenance. Change
  the project path, notebook, configuration and source data. Distinguish
  recorded evidence, missing inputs and modified artifacts. Preserve the
  committed result and refuse ambiguous UUIDs.
- [ ] Inject competing writers, alias attacks and interruption before
  and after publication. No incomplete success or unrelated cleanup.
  Identical retries converge. Conflicting or corrupt destinations remain
  intact. No implicit registry or notebook execution.
