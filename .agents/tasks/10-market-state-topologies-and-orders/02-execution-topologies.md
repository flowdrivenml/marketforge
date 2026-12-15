# E07 — Alternative execution topologies and communication

## Objective and dependencies

Evaluate the need for bounded worker handoffs against direct execution on one existing typed trade pipeline. Use [C04](../../../engine/src/live/live_trades.rs) and [C06 equivalence](../../../engine/src/live/tests/combined/generated.rs). Generated diagnostic output alone does not exercise a computational handoff. Apply the [shared prerequisites](README.md#tasks-and-ownership). No D13 or G03 dependency.

## References

[Execution topology](../../design/workshop/builder/execution-topology.md) §§1–6, 8–10, [Builder](../../design/workshop/builder/DESIGN.md) §§6, 8, 11, [representations](../../design/workshop/builder/representation-specialization.md) §3 and [benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§3–10.

## Skills

`tasks` for planning and revision only.

## Requirements

- Own reusable Workshop mechanisms, opt-in Live trade adapters, tests and workloads. Before measuring, specify representative message mix, bursts, consumer work, offered rates, operating objectives and decision thresholds. Measure inline borrowed synchronous consumption first. Separate network runtime placement from computational workers.
- Keep direct calls free of mandatory queues, synchronization, runtime dispatch, ownership conversion or Send/Sync bounds.
- Only if measurements establish a relevant blocking, latency or throughput limitation, implement a statically selected worker split with interchangeable bounded communication alternatives, for example a channel and a single-producer single-consumer ring. Otherwise retain direct execution, document the measurements and mark worker implementation and checks deferred. The following handoff requirements apply only when workers are justified.
- Transfer complete messages with owned or safely leased backing only where needed. Bound queued and in-flight counts and retained bytes including backing allocations. Apply Send and Sync only to values crossing or shared across threads.
- Preserve source order, subscription identity, batch atomicity, generation fences and [original availability](../../../workshop/components/ordering/README.md) independently of release time. Define the publication linearization point at atomic consumer commit, serialized against retirement and cancellation. Count delivery only at commit. Track attempted, admitted, completed, refused and unfinished messages separately, distinguishing pre-admission refusal from downstream refusal. Reconcile all attempts at exit.
- Specify overload, failure propagation, drain and cancellation ownership. Keep ACK and heartbeat progress independent of queue space. Fence stale work on generation change or sender loss, tolerate same-value notifications and prevent late commits. Assign an owner surviving future cancellation to signal stop, unblock waits and join workers within a declared bound. Require cooperative interruption or bounded consumer work.

## Out of scope

[Batch exclusions](README.md#out-of-scope), Builder topology search, global ordering, host tuning and general scheduling frameworks.

## Acceptance criteria

- [ ] Verify direct JSON/SBE multi-row outputs and metadata against C04/C06, compile a local non-Send consumer and record the measurement decision. For justified workers, verify equivalent outputs across alternatives and reject invalid borrowed or thread-unsafe transfers.
- [ ] With workers and `frame_limit=1`, enqueue successfully, delay worker refusal and leave the peer idle. Propagate failure without another frame and report zero committed deliveries.
- [ ] For workers, exercise saturated and empty queues, oversized backing, blocked or failed consumers, changed and unchanged generation notifications, sender loss, in-flight cancellation, dropped futures and shutdown. Verify ACK and heartbeat deadlines under saturation. Demonstrate bounded retention, no partial effects, silent loss, duplicate delivery or stale publication, and joined workers without deadlock.
- [ ] Use [B10](../../../workshop/benchmarking/README.md) and optional [E06](../../../workshop/components/observability/README.md) for isolated repeated runs. Hold inputs, financial work, consumer effects and offered load constant. Use open-loop scheduled arrivals even during stalls. Report arrival lateness, scheduled-to-completion distributions and incomplete attempts to expose coordinated omission. Measure through consumer completion including ownership transfer, queue wait, scheduling, allocations, retained memory, throughput and latency distributions. Record saturation, refusals, warm-up, worker placement, build identities, independent run UUIDs, uncertainty and limitations.
