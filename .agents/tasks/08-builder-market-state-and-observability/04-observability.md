# E06 — Optional operational measurement and observability

## Objective and dependencies

Provide statically selectable operational instrumentation for [C04](../../../engine/src/live/live_trades.rs) using B10 [Shared measurement primitives](../../../engine/src/shared/measurement/src/lib.rs). Start with C04 and deterministic inputs. Use [Workshop benchmarking](../../../workshop/benchmarking/README.md) only for development measurements.

## References

[Instrumentation](../../design/live/observability/instrumentation.md) §§1–9, [benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§2–10 and [SDK isolation](../../design/workshop/sdk/IMPLEMENTATION.md) §§1, 6–7.

## Skills

`tasks` for planning only.

## Requirements

- Provide independent counters, gauges, bounded preallocated distributions, sampled and full timing, and health observations. Select per instance, metric and operation. Specify units, sampling, aggregation, reporting intervals, overflow and empty summaries. Reuse `Latencies` and preserve existing B10 consumers.
- Separate local monotonic stage and end-to-end timing from exchange clocks. Distinguish connectivity, liveness, financial validity, degradation and progress. Keep collection separate from snapshots and reporting. Bound reporting work and define failure behavior. No hot-path formatting, blocking logging or synchronous external I/O.
- Separate C04's existing diagnostic clocks and counters from mandatory protocol timekeeping, receipt metadata and frame-limit enforcement. Preserve the explicit CLI diagnostic path. Use statically removable disabled policies. Keep histogram dependencies optional and benchmarking tools outside production.

## Acceptance criteria

- [ ] Verify exact counts, gauges, sampling boundaries, distribution bounds and summaries with deterministic inputs. Check health transitions on stalls, rejection, disconnect and recovery. Reporting failure cannot change financial outcomes or suppress mandatory checks.
- [ ] Compare equivalent C04 runs with no hooks, disabled hooks, individual metrics and combinations. Inspect optimized code and dependencies for elimination of disabled state, clock reads, branches, allocations, synchronization and reporting. Recheck default Live isolation.
- [ ] Measure incremental latency distributions, tail latency, throughput, memory and allocations for enabled alternatives against the same uninstrumented workload. Record build, configuration, workload, sampling, trials and uncertainty. Separate collection from reporting and peer delays.

## Out of scope

Runtime toggling, monitoring services, new benchmark engines and metrics for deferred subsystems. Apply [batch exclusions](README.md#out-of-scope).
