# D11 — Comparative order-book verification and benchmarking

## Objective and dependencies

Evaluate [D03–D05](../../../workshop/components/books/README.md) using [D06 cases](../../../workshop/conformance/README.md#book-cases) and [D07 workloads](../../../workshop/benchmarking/README.md#book-workloads). Own development-only comparison checks, experiments and a reproducible evaluation report.

## References

[Order book](../../design/live/market-state/order-book.md) §§3–6, 11–12, [benchmark design](../../design/workshop/benchmarking/DESIGN.md) §§3–10, [implementation](../../design/workshop/benchmarking/IMPLEMENTATION.md) §§2–8 and [conformance](../../design/workshop/conformance/DESIGN.md) §§8–12.

## Skills

`tasks` for planning only.

## Requirements

- Audit the [Batch 05 manifest](../05-decoding-and-order-books/RESULT.md#local-measurement-evidence) and referenced files. Recompute digests and metrics. Reconcile source, lockfile, toolchain, environment, builds, feature flags, declarations, trace identities and case settings. Treat prior runs as historical evidence. Reverify each measured configuration. Extend conformance before admitting the ten i32 probes or exclude them explicitly.
- Preserve [D07 repeat validation](../../../workshop/benchmarking/verify_books.py). Add a distinct cross-policy eligibility check retaining both exact identities. Vary only the declared experimental factors. Match logical input, initial and final states, retained coverage, numerical units, permitted operations, failure guarantees, emission and instrumentation. Justify a common admissible domain for different physical capacities or report separate groups.
- Exercise BTree, linear and bitmap dense, linear and binary vector policies. Extend the existing two depth/stride profiles with controlled sweeps separating depth, span, occupancy, batch size, representation and read/write mix where feasible. Include shallow, sparse, dense and boundary cases. Refine near observed crossovers.
- Run repeated independent, bounded trials under controlled conditions. Separate construction plus first image, warmed validated commits, queries and mixed cycles. Reuse Criterion, Shared HDR and separate allocation probes. Preserve timing boundaries and consume complete results.

## Acceptance criteria

- [ ] Reject corrupted artifacts, duplicate runs, stale verification, mismatched profiles, partial coverage and inequivalent work. Verify independent state and read expectations before timing. Retain exclusions and their reasons.
- [ ] Deliver reproducible commands, configuration matrix, environment, raw artifact references and hashes. Report throughput, latency distributions and uncertainty, initialization, retained heap, inline size, capacity and temporary allocation traffic with explicit units.
- [ ] Identify supported applicability and crossover regions by workload. Report inconclusive or unobserved crossovers explicitly. Avoid extrapolation, universal rankings, automatic selection or Registry promotion.
