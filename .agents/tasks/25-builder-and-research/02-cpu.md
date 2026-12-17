# 02 — H06.2 Gate a local CPU-specialized release

## Objective and dependencies

Extend C06 and H06.1 independently of 01. Own the
[compiler](../../../workshop/builder/compile.py), [artifact boundary](../../../workshop/builder/artifact.py),
a private capability probe and dedicated tests. Preserve both portable
profiles and the E08 build consumer.

## References

- [Compiler tuning](../../design/workshop/builder/compiler-tuning.md#2-explicit-local-cpu-requirements)
  §§1–2 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§9.2–9.6, 9.8–9.11, 10.2–10.8 and 11.8–11.12.
- [Portable controls](../../../workshop/builder/test_profiles.py)
  and [E08 construction](../../../workshop/benchmarking/composition/build.py).

## Skills

Use the [batch skills and boundaries](README.md#skills-and-boundaries)
with Python cache lifecycle, Rust build integration and differential cases.

## Requirements

Expose one closed explicit CPU choice per §2. Establish the compiler
requirement and a portable runtime capability check before specialization.
Carry requirements through preparation, compilation, reuse and command
construction. Keep flags private and bind effective settings to identity.
Leave target deployment, native flags, performance claims and PGO outside scope.

## Acceptance criteria

- [ ] Cover absent, conflicting and partial evidence, mixed processors,
  unsupported tools or triples, affinity drift and stale cache hits.
  Never execute a specialized probe to determine its own safety.
- [ ] On a proven host inspect clean verbose target and host invocations.
  Check recipe, cache and manifest isolation, corrupt entries, equal bytes
  across different recipes and failure without fallback. Verify unchanged
  default and Thin LTO behavior and E08 construction.
- [ ] Run fixed Bitget and paired OKX prefix successes and refusals on
  exact specialized and baseline releases. If host eligibility cannot
  be proved, verify refusal and record native positives as blocked.
  Synthetic capability data cannot authorize actual execution.
