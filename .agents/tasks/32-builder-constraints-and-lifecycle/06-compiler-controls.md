# 06 — H06/H07 · Compare portable profile controls and assess PGO readiness

**Status: verified on local main.** See the [execution result](RESULT.md).

## Scope and ownership

C06, B10, H06.1–2 and the Batch 31 shared-trio oracle exist. The earlier
[profile controls](../../../workshop/builder/test_profiles.py) cover a
singleton and a depth pair. Batch 31 also optimized the independent test
driver. Here vary the **generated executable's** profile while keeping
the driver fixed. Deliver a repeatable comparison and evidence record
for one shared fixed-SBE trio, plus a PGO prerequisite assessment.
Own a focused profile control/report, tests and the evaluation notes.
Reuse the public build and verification paths. Leave compiler profiles,
CPU contracts, shared-case definitions and evidence schemas intact.

Use [batch skills](README.md#execution-contract) and Rust performance
guidance for compiler settings and evidence interpretation. See
[compiler tuning](../../design/workshop/builder/compiler-tuning.md)
§§1.1–2, [Builder](../../design/workshop/builder/DESIGN.md)
§§9.4–9.11, 10.2–10.8, 11.8–11.12,
[PGO](../../design/workshop/builder/profile-guided-optimization.md) §§2, 5–9
and [Benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§5–10.

## Acceptance

- [x] Fix one current plan, toolchain, target, dependency graph,
  release semantics, driver, harness, environment and invocation.
  Compare ordinary release and portable Thin LTO only. Pin the
  actual manifest compiler settings, recipe, executable digest and byte
  length, assessment, exact case identities and outcomes per arm.
  Reuse the established effective-rustc controls. A profile label by
  itself cannot identify the compiled subject.
- [x] Use the same handwritten C04 oracle for `Accepted` and
  `Exhausted` on both artifacts at limit three and 10,000 ms. Require
  the expected native refusal in the latter. Verify both releases
  through separate fresh assessments. Permit identical executable bytes
  under distinct verified recipes. Refuse swapped assessments, altered
  executable, wrong profile/driver or input drift. Preserve failures
  and missing observations in the report. Record byte sizes without
  ranking latency or selecting a default.
- [x] Reuse at most two generated subjects and one driver for the new
  comparison. Run relevant `test_profiles.py::test_profile_inputs`,
  `test_profile_publication`, and the exact shared fixture from
  `test_shared_trio_verification.py`. Use cheap fixtures for mismatches.
  Never substitute a portable fallback for an ineligible CPU request.
- [x] Supply D and a readiness table for H07. Identify the selected
  static release and controls that exist. For a future trial identify
  workload provenance and representativeness, nonoverlapping training
  and holdout identities, coverage of the actual code paths, compatible
  rustc/LLVM profile tools, compiler/source/flags/profile identities,
  ordinary release comparator, correctness checks, metric and budget.
  Mark missing or unverified inputs explicitly. The E08 instrumented
  sink and loopback oracle cannot establish training or held-out gains.
  No tool installation, acquisition, profiling flags, profile merge,
  timing, trial or PGO integration belongs to this task.
