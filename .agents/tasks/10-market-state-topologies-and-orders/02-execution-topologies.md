# E07 — Alternative execution topologies and communication

## Objective and dependencies

Compare direct execution and bounded worker handoffs on one existing typed trade pipeline. Use [C04](../../../engine/src/live/live_trades.rs) and [C06 equivalence](../../../engine/src/live/tests/combined/generated.rs). Generated diagnostic output alone does not exercise a computational handoff. No D13 or G03 dependency.

## References

[Execution topology](../../design/workshop/builder/execution-topology.md) §§1–6, 8–10, [Builder](../../design/workshop/builder/DESIGN.md) §§6, 8, 11, [representations](../../design/workshop/builder/representation-specialization.md) §3 and [benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§3–10.

## Skills

`tasks` for planning only.

## Requirements

- Own reusable Workshop mechanisms, opt-in Live trade adapters, tests and workloads. Measure inline borrowed synchronous consumption first. Identify a blocking, latency or throughput limitation under a representative load. Separate network runtime placement from computational workers.
- Implement a statically selected worker split with interchangeable bounded communication alternatives, for example a channel and a single-producer single-consumer ring. Keep direct calls free of mandatory queues, synchronization, runtime dispatch, ownership conversion or thread-safety bounds.
- Transfer complete messages with owned or safely leased backing only where needed. Bound queued and in-flight counts and retained bytes including backing allocations. Apply Send and Sync only to values crossing or shared across threads.
- Preserve source order, subscription identity, batch atomicity, generation fences and [original availability](../../../workshop/components/ordering/README.md) independently of release time. Specify admission, completion, overload, cancellation, failure, drain and shutdown. Fence stale work even under saturation. Report accepted but unfinished work explicitly.

## Out of scope

[Batch exclusions](README.md#out-of-scope), Builder topology search, global ordering, host tuning and general scheduling frameworks.

## Acceptance criteria

- [ ] Verify equivalent ordered outputs and metadata across direct and transferred JSON/SBE multi-row workloads using C04/C06 expectations. Compile a local non-Send consumer and reject invalid borrowed or thread-unsafe transfers.
- [ ] Deterministically exercise full and empty boundaries, oversized backing, slow or failed consumers, generation change, cancellation and shutdown. Demonstrate bounded retention, no partial effects, silent loss, duplicate delivery or stale publication, and joined workers without deadlock.
- [ ] Use [B10](../../../workshop/benchmarking/README.md) and optional [E06](../../../workshop/components/observability/README.md) for isolated repeated runs. Hold inputs, financial work, consumer effects and offered load constant. Measure through consumer completion including ownership transfer, queue wait, scheduling, allocations, retained memory, throughput and latency distributions. Record saturation, refusals, warm-up, worker placement, build identities, uncertainty and limitations.
