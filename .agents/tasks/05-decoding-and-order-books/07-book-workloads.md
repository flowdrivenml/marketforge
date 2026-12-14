# D07 — Shared order-book benchmark workloads

## Objective and dependencies

Extend [B10](../../../workshop/benchmarking/README.md) under `workshop/benchmarking/` with D01 workloads. Start from deterministic inputs and independent expected outputs. Bind D03–D05 as available. Require matching D06 verification before admitting comparative evidence.

## References

[Order book](../../design/live/market-state/order-book.md) §12, [benchmark design](../../design/workshop/benchmarking/DESIGN.md) §§3–10, [implementation](../../design/workshop/benchmarking/IMPLEMENTATION.md) §§2–8 and [common book requirements](README.md#book-requirements).

## Skills

`tasks` for planning only.

## Requirements

- Define reproducible initial states and ordered operations for snapshot replacement, optional differencing, single and batched absolute and relative mutation, best/exact, ordered, top-N, range and mixed reads/writes. Vary depth, price span, occupancy distribution, batch size, numeric representation and applicable metadata or change policies.
- Validate expected outputs outside timing and consume measured results. Keep input generation, initialization, resets and steady-state work distinct. Reuse Criterion for repeated timing and throughput, bounded HdrHistogram for latency distributions and Shared measurement primitives. Isolate allocation count/bytes and retained memory measurements from timing. State methodology, overhead and histogram limits.
- Match logical work, initial state, coverage, capacity guarantees, instrumentation and environment. Record configuration, revisions, seed or trace digest, operation counts, units, build identity, uncertainty and reproducible artifact hashes through existing evidence mechanisms.

## Acceptance criteria

- [ ] Run bounded release samples on each store and both alternative policies. Report latency including tails, throughput, memory and allocation behavior for representative mutation, traversal and mixed workloads. Verify equivalent final states and query results against independent expectations.
- [ ] Demonstrate that rejected work, incorrect results, stale verification and inequivalent configurations cannot enter equivalent comparisons. Verify development-only dependencies. Leave rankings, selection and final comparative evaluation to D11.
