# 02 — H06.1 Compare portable release profiles

## Objective and dependencies

Use C06 and B10 to compare release builds of the same accepted plan.
Own [compilation](../../../workshop/builder/compile.py),
[publication](../../../workshop/builder/artifact.py) and new profile tests.
Use existing plans without waiting for 01. Apply the
[batch boundaries](README.md#shared-exclusions).

## References

- [Compiler tuning](../../design/workshop/builder/compiler-tuning.md#1-portable-candidate-evaluation)
  §§1–1.2 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§9.2–9.6, 9.8–9.11, 10.2–10.8 and 11.8–11.11.
- Preserve the [E08 build consumer](../../../workshop/benchmarking/composition/build.py)
  and the [trade](../../../workshop/builder/test_artifact.py) and
  [paired depth](../../../workshop/builder/test_depth_pair.py) controls.

## Skills

Use the [batch skills](README.md#references-and-skills) with Python
cache lifecycle and differential generated Rust integration cases.

## Requirements

Add an explicit portable Thin LTO choice alongside unchanged default
release construction. Keep existing prepare, compile and build calls.
Change only the private workspace profile. Carry the profile through
recipe generation, cache isolation, publication and reuse checks.
Expose enough recorded information to reproduce each choice.

Provide a repeatable correctness comparison using the existing peer
drivers. Record both recipes, receipts, cases and outcomes. Exclude
timings, profile ranking, native tuning, PGO and deployment decisions.

## Acceptance criteria

- [ ] Inspect clean verbose Cargo invocations through the final target.
  Confirm the intended LTO difference, generic CPU and shared inputs.
  Reject unknown or conflicting options and prevent ambient flag leakage.
- [ ] Build each profile first and second in isolated stores. Demonstrate
  distinct build identities even when executable digests coincide.
  Exercise reuse, corrupted metadata or bytes and failed candidate builds
  without fallback, partial publication or damage to the baseline.
- [ ] Compare fixed Bitget and paired OKX successes and refusal prefixes
  under both exact executables against independent expected outcomes.
  Check default recipe compatibility and E08 construction without timing.
