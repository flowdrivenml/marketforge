# 06 — H05.1 Reuse exact paired verification cases

## Objective and dependencies

Consume [01](01-book-choice.md)'s revalidated decision and C06 artifacts
to answer which specific paired checks remain applicable. Own new
`workshop/builder/verification.py`, Conformance case support, focused tests
and factoring of the [paired driver](../../../workshop/builder/test_depth_pair.py).
Preserve driver entry points for 02 and existing tests. No CPU dependency.

## References

- [Paired verification](../../design/workshop/builder/depth-integrity-composition.md#7-reusing-paired-verification)
  §§6–7.2 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§10.2–10.8, 11.1–11.7, 11.10–11.14.
- [Conformance](../../design/workshop/conformance/DESIGN.md) §§9–14,
  [evidence types](../../../workshop/conformance/evidence.py) and
  [profile cases](../../../workshop/builder/test_profiles.py).

## Skills

Use the [batch skills and boundaries](README.md#skills-and-boundaries)
with conformance, differential, lifecycle and generated Rust integration.

## Requirements

Accept only supported decisions selecting the existing synthetic OKX
BTree prefix pair. Require its exact fixture, settings and ordered owners.
Extract the reusable oracle without importing pytest into production
modules. Provide explicit run and reuse operations with per-case scope,
outcome, missing coverage and invalidation reasons. Keep session evidence
in Conformance. Exclude new persistence, automatic trials and promotion.

## Acceptance criteria

- [ ] Exercise ordinary-first and RPI-first against both single controls
  and independently expected observations. Check wrong acknowledgement,
  gap and checksum refusal prefixes under both portable profiles.
- [ ] Count invocations to demonstrate exact hits and selective misses.
  Reassess changed choices, ceilings, proof, controls, fixture, driver,
  configuration, profile and bytes. Reject unsupported winners and stale
  imports before execution. Distinguish same bytes under different recipes.
- [ ] Cover contradictory rerun, interruption, unexpected exit, missing
  controls, mid-run drift, optimized Python and historical success-only
  records. Verify no false pass or mutation of original C06 receipts.
  Demonstrate the ordinary construction path still works independently.
