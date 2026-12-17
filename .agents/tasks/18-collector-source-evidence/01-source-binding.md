# 01 — Resolve and persist one source binding

## Objective and dependencies

Give the writer and reader the same way to resolve a requested spot
source against independent fixture evidence. Extend the E04.7 storage
boundary so that equal IDs in different namespaces cannot alias.
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1–1.2, 3–3.2 and [recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§3–4.2.
- [Canonical representations](../../design/live/normalization/canonical-representations.md)
  §§1–2 and [normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 5–6.

## Skills

Use the [batch skills](README.md#skills) with Rust, test design and
storage integration.

## Requirements

Own the collector's source resolution, shared identity contract,
[writer](../../../engine/src/collector/src/storage.rs),
[spool](../../../engine/src/collector/src/spool.rs),
[manifest validation](../../../engine/src/collector/src/manifest.rs)
and focused tests. Provide 02 and 03 with the resolved binding, the
execution-time check and a way to write controlled segments directly.

1. Use the existing [catalogue fixture](../../../engine/src/live/tests/support/collector-spot.json),
   [resolver](../../../engine/src/live/collector/spot.rs) and typed settings.
   Keep the expected fixture mapping and exact terms independent of the
   request, peer and spool. Include a positive case with an ID and revision
   different from the v1 constants. Follow collector §1.2 for identity,
   provenance, units and interval checks. Follow [Forge naming conventions](../../../forge/historical/normalization/mapping.py)
   without importing historical authority.
2. Resolve a single immutable binding. Bound inputs and reject invalid
   values and lossy conversions. A typed fixture supplied by the offline
   composition suffices. No new registry or configuration service is needed.
3. Implement collector §3.2 through the existing writer lease, staging and
   publication path. Validate the full expected binding when reading the
   new format. Preserve v1 encoding and strict parsing. Document the version
   discriminator, compared fields, bounds and compatibility rules for 02–04.

## Acceptance criteria

- [ ] Refuse missing evidence, wrong key, feed, units or stream, invalid
  IDs or revisions, contract sizing, conflicting terms, inferred validity
  and a current observation alone. Reject changed provenance or definition
  even with matching numbers and, where used, a recomputed fingerprint.
- [ ] Supply separate valid controls for 02–04. Keep ID, revision, stream
  and generation constant while varying only the namespace, only the terms
  or only the requested interval within validity. Each control must resolve
  and work on its own fresh spool before testing incompatible reuse.
- [ ] Accept exact interval containment. Refuse empty, inverted, overflowing
  or partially covered intervals. Check one missing nanosecond at each end.
- [ ] Direct writer tests verify the root and every rotated manifest.
  Reject unknown versions, duplicate or omitted required fields, excess
  input and cross-format reuse. A mismatched restart leaves the writer
  locks, prior staging, reservations and committed files intact.
