# B10 — Shared measurement and Workshop benchmarking

## Objective and context

Establish reusable measurement primitives, component workloads and reproducible performance evidence. Preserve the existing historical benchmark commands, reports and consumers.

## References

[Benchmark design](../../design/workshop/benchmarking/DESIGN.md) §§2–11, [implementation](../../design/workshop/benchmarking/IMPLEMENTATION.md) §§1–9, [SDK integration](../../design/workshop/sdk/IMPLEMENTATION.md) §§6–7 and [Batch 02 samples](../02-connectivity-and-numerics/RESULT.md#workload-samples).

## Skills

`tasks` for planning only.

## Dependencies and ownership

A02 and B01. Own optional primitives under `engine/src/shared/measurement/`, `workshop/benchmarking/`, coordinated family benches and `workshop_benchmarking` evidence. Follow [batch coordination](README.md). Workloads can start independently of B07/B09. Comparative evidence requires applicable conformance.

## Requirements

- First inspect `engine/src/lab/normalize/benchmark/`, all three historical benchmark binaries, their consumers and tests, and the four component benches. Record reuse decisions and existing measurement boundaries before extracting shared code.
- Investigate Metabench before writing adapters. Assess Criterion, Divan, Gungraun, HdrHistogram and Linux perf per design §3 using current primary sources and focused compatibility checks. Record toolchain, platform, permissions, overhead and overlap. Select a justified statistical timing backend and suitable distribution support. Avoid redundant backends and custom measurement engines.
- Implement only demonstrated Shared primitives, independently selectable and usable locally without forced synchronization or Engine-wide dependencies. Workshop owns workloads, backend execution, comparisons and evidence. Reuse fixtures without runner coupling.
- Separate setup, reset, warm-up, sampling and reporting. Persist revision-scoped results with §9 provenance outside measured intervals. Keep profiles and large samples external. Distinguish timing, simulation and hardware counters.

## Acceptance criteria

- [ ] Run bounded B01 loopback distributions and equivalent C01 workloads across representations after exact correctness checks. Preserve HTTP fresh/reused and catalog initialization workloads. Verify counts, units, histogram bounds, failures and sample boundaries.
- [ ] Report repeated measurements and uncertainty. Refuse equivalent-performance comparisons with mismatched guarantees, workloads or missing correctness evidence. Round-trip historical results on the guarded test database without overwriting prior runs.
- [ ] Run `cargo test --locked -p marketforge-engine --features historical --test historical_normalize_benchmark` and smoke-check normalize, merge and convert benchmark entry points. Verify unaffected consumers and reports. Inspect uninstrumented builds for dependency isolation and disabled measurement code.
- [ ] Document reproducible commands, backend selection and unavailable optional profiling capabilities. No performance claim from smoke samples.

## Out of scope

Historical rewrites, operational observability, Builder optimization, extensive profiling and compulsory adoption of every candidate.
