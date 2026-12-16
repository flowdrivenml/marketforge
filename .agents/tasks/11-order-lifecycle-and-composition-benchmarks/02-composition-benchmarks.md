# E08 — Comparative end-to-end composition benchmarking

## Objective and dependencies

Compare the cost of equivalent handwritten and generated trade and
depth pipelines under reproducible load. Identify which comparisons
are valid, where time and storage are spent and whether any measured
difference is decision-relevant. Independent of G04.

Skill `tasks` for planning. Apply [shared constraints](README.md),
[benchmark design](../../design/workshop/benchmarking/DESIGN.md) §§3–10,
[implementation](../../design/workshop/benchmarking/IMPLEMENTATION.md)
§§2–8, [execution topology](../../design/workshop/builder/execution-topology.md)
§§1–6, 8–10 and [representation specialization](../../design/workshop/builder/representation-specialization.md) §3.

Required inputs exist at the planning baseline.

- [E07](../10-market-state-topologies-and-orders/E07.md) supplies a
  direct borrowed consumer and offered-load decision contract. There is
  no accepted worker variant. Compare direct compositions only.
- [D13](../10-market-state-topologies-and-orders/D13.md) supplies selectable
  generated depth paths, executable peers and exclusion controls.
  [C06 differential driver](../../../engine/src/live/tests/combined/generated.rs)
  and [depth peers](../../../workshop/builder/depth_peers.py) establish
  correctness cases. Existing diagnostic output and E07's turnover
  consumer perform different work. Do not rank their raw timings together.
- [Workshop benchmarking](../../../workshop/benchmarking/README.md)
  owns pipeline workloads. Reuse shared measurement, [evidence records](../../../workshop/benchmarking/evidence.py),
  conformance, Builder provenance and public Live code.
  Coordinate narrowly scoped benchmark-only generation hooks before
  modifying shared Builder files. Keep normal generated artifacts unchanged.

## Requirements

1. **Declare comparisons before measurement.** Record the concrete
   bindings, revisions, representation, storage, analytics, topology,
   transport, workload hash, burst schedule, warmup, sample count,
   measurement boundaries, correctness oracle, stopping rule and intended
   decision for each cell. Specify practical comparison criteria before
   seeing results. Unmatched configurations remain descriptive.
2. **Exercise production compositions.** Compare C04/C06 Bitget two-row
   JSON and SBE with identical exact turnover work. Compare D10/D13 on
   matching Bybit reconstructed depth and at least one supported linked
   reset or recovery route with the same store and consumer. Measure
   observation separately from reconstruction. Compare direct and prefix
   analytics only on equivalent query and update traces with exact matching
   outputs. Keep wire format, transport and implementation factors distinct.
3. **Prove equivalence before timing.** Use real generated release
   executables and the corresponding handwritten implementations. Match
   input frames, control schedule, consumer work, availability, batching
   and termination. Avoid serialization or logging on just one side.
   Check independent expected outputs, errors, invalidations, ordinals,
   recovery and final state. A digest may summarize a verified trace but
   cannot replace its correctness oracle. Separate build, cold start,
   upgrade, subscription and steady-state costs. Verify fresh and reused
   artifacts and preserve failure vetoes.
4. **Control measurement.** Retain E07's absolute bursts of 16, 1024
   warmup and 32768 measured frames per cell, three isolated independent
   runs, 10k/50k operating points and 500k stress for the matching trade
   workload. Define depth rates from its own update, query and recovery
   costs. Run matched plaintext loopback compositions. The existing
   [trade](../../../engine/src/live/live_trades.rs#L172) and
   [depth](../../../engine/src/live/live_depth.rs#L223) peer overrides
   produce ws:// URLs. Never select the external catalog path. Use the
   [10.3 harness](../../../workshop/components/connectivity/websocket/examples/wss.rs)
   for small and coalesced WSS record controls with synthetic loopback
   peers. Report these as transport-only measurements. Do not extrapolate
   them to encrypted composition latency or introduce a new endpoint mode.
5. **Account for all work.** Use absolute arrivals through stalls, count
   offered, admitted, committed, refused and unfinished work, and track
   source lateness, receipt, consumer time and scheduled completion.
   Record throughput, latency distributions and maxima, CPU placement,
   allocations, peak and retained backing, failure and cancellation.
   Exercise delayed consumers, terminal Close, reset and recovery separately
   from steady-state samples. Detect coordinated omission. Interleave
   comparison order and retain outliers and failed trials.
6. **Keep evidence attributable.** Link exact implementation, compiler,
   flags, graph, binary, host, workload, fixture and successful conformance
   identities to each result. Keep raw samples and checksums outside the
   source tree. Use existing guarded benchmarking persistence for compatible
   results and test stale scope, corruption, failed correctness, duplicate
   publication and retry behavior. Preserve unsupported metrics as explicit
   limitations. Never invent confidence bounds or promote a synthetic
   comparison to venue or general Builder eligibility.

## Acceptance criteria

- [ ] Both pairs execute identical consumer contracts with independent
  correctness checks. Deliberately change a binding, output, receipt or
  terminal outcome and show the affected comparison becomes ineligible.
  No dropped frames, mixed units or unequal work hidden by averages.
- [ ] Repeat the E07 direct decision unaltered. Through 50k, require every
  frame committed, scheduled completion p99 under 5 ms and throughput
  at least 95% of offered. Report stress separately. Investigate every
  miss and separate source and consumer delay. Preserve worker deferral
  even if new findings motivate a later proposal.
- [ ] Report paired results and uncertainty for the declared depth and
  trade cells. Quantify timing and instrumentation overhead. Check release
  symbols, disassembly, allocation traces and normal/build graphs for
  disabled recovery, heartbeat, change tracking, analytics and execution.
  No mandatory benchmark, database, queue or observer in unselected builds.
- [ ] Verify deterministic fixture replay, guarded evidence round trips,
  immutable history and artifact hashes. Run affected Rust and Python
  tests and repeat combined checks on the final source. Report unavailable
  cases separately. A measured tie is a valid result.

## Out of scope

Workers, new transport or storage implementations, trading operations,
production tuning, automatic selection, H-stage optimization, recorder,
bootstrap and external venue measurements.
