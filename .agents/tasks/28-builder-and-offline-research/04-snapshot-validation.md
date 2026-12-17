# 04 — R03.3 Validate saved result declarations

## Objective and dependencies

Ensure an intact checksum cannot make malformed scientific metadata
look valid. R02, R03.1 and R03.2 supply exact input selection, immutable
publication and restart discovery. The v1 reader still accepts open
nested dictionaries for metrics and inputs. No new service is required.

## References

- [Lab implementation](../../design/lab/IMPLEMENTATION.md#64-validating-saved-declarations)
  §§2–3, 6–6.4, 9 and [projects](../../design/lab/PROJECTS.md) §§1–3, 8–9.1.
- [Workspace storage](../../design/workspace/STORAGE.md) §§4–7, 9–12.

## Skills and ownership

Use the [batch skills](README.md#skills) with Python, exact scalars,
CLI and filesystem lifecycle checks. Own [tracking validation](../../../forge/lab/tracking/__init__.py),
snapshot and research CLI tests and the research Python API guide.
Preserve public signatures, file primitives and CLI envelopes.

## Requirements

Enforce §6.4 on every path including manually supplied Prepared content.
Reuse the writer's representations, R02 models and actual membership
variants. Keep valid v1 manifests byte-compatible. Exclude new metadata
versions, data scans on listing, automatic repair, registration or comparison.

## Acceptance criteria

- [ ] Publish and retry valid v1 fixtures across restart and project
  relocation. Include local and stubbed registered sources, trades,
  depth, ordered inputs, nullable fields, clock choice and exact bounds.
  Compare existing bytes, fingerprints and tags before and after.
- [ ] Recompute valid outer hashes around invalid tag/value pairs,
  nonfinite numbers, missing units, Boolean metrics, malformed requests,
  conflicting sources, unsafe paths and inconsistent membership.
  Preserve distinct string, Boolean, large integer, signed zero and
  Decimal values. Reject invalid prepared bytes before publication.
- [ ] Discovery reports one issue per damaged neighbor without hashing
  artifacts or querying a registry. Python detail and human and JSON CLI
  fail cleanly for corrupt runs. Preserve drift reporting, artifact
  checks, concurrent publication and conflict behavior. Repeat with
  and without Lab extras.
