# Bootstrap Lifecycle and Steady-State Execution

The [offline Live command](../../../../engine/src/live/README.md#offline-bootstrap)
implements a bounded instance of this lifecycle. The synthetic publisher
supplies exact trade membership. Independent recorder and Live subscriptions
overlap, a temporary worker reads pinned segments and the final executor
admits frames through handover. The command checks a Spectra bar that spans
the transition against uninterrupted computation and checks a separate
synthetic depth reconstruction. It does not establish native coverage,
arbitrary multi-input continuation, generated topology selection or the
performance acceptance criteria in §9.

## 1. Architecture

Maintain two independently compiled instances:

| Instance | Responsibility |
|---|---|
| Recorder | Continuous acquisition and rolling Parquet persistence. |
| Live | Computational state initialization and subsequent live execution. |

Bootstrap is a temporary initialization subsystem within the Live executable, not an independently executing service.

Live discovers and pins committed Parquet segments through the filesystem contract in [Recording and State Initialization](recording-bootstrap.md). The collector rotates independently. Live waits for eligible commits within its startup budget.

## 2. Bootstrap Inputs

Compose three observation sources:

- Historical exchange datasets.
- Committed recorder datasets.
- Incoming live observations.

Determine required historical coverage and validity criteria from downstream component initialization requirements. Start Live admission on its final executor and buffer incoming observations before selecting the replay splice.

### Financial reconciliation

Validate Historical-to-recorder and recorder-to-Live continuity independently for each input. Check identity scope, event granularity, ordering, canonical financial equivalence, required coverage, and applicable reconstruction rules. Recorder positions and Live admission positions belong to independent acquisition sessions. Use native feed semantics for the join.

Matching overlap proves agreement on common observations. Exact initialization also requires evidence of completeness across the required interval from the feed contract or verified backfill. Timestamp proximity, identity equality, or numeric adjacency alone cannot establish that evidence. Reuse the applicable [integrity](../integrity/trade-liquidation-integrity.md) and [recovery](../recovery/recovery.md) policies. Reject conflicting identities.

Once the recorder-to-Live join is verified, fix a per-input financial cut `C`. Replay committed recorder data through `C` and apply the Live suffix after `C`. Treat overlapping observations as duplicates only under the verified join. Before removing startup reconciliation, establish that a late observation at or before `C` is excluded by the feed's ordering contract or handled by ordinary feed integrity.

## 3. Lifecycle Specialization

Builder generates two distinct concrete compositions:

```rust
BootstrapInstance → initialize(self) → LiveInstance
```

### Bootstrap Composition

Owns applicable:

- Historical and recorder readers.
- Replay implementations.
- Temporary live-observation buffers.
- Reconciliation policies.
- Temporary processing workers.
- Market-state and indicator initialization machinery.

### Steady-State Composition

Owns only components required for ordinary live processing, including initialized computational state and live connectivity.

Transfer required component ownership during handover.

Release all initialization-specific resources before entering steady-state execution.

## 4. Bootstrap Execution Topology

Bootstrap and steady-state execution topologies are independently selectable.

Support:

| Strategy | Behavior |
|---|---|
| Single-threaded | Interleave bounded historical replay and live acquisition. |
| Temporary concurrency | Concurrent replay and live acquisition during initialization. |
| Parallel replay | Process independent initialization workloads concurrently where dependencies permit. |

Prefer temporary concurrency where it reduces initialization latency without compromising steady-state specialization.

Preserve applicable ordering, causality and state ownership requirements.

Catch-up processing must sustain throughput greater than incoming live observation throughput.

Bound temporary buffers by bytes and event count. Size them for acquisition during historical replay, collector commit delay, overlap verification, and catch-up. Track peak backlog, effective replay rate, and the attempt deadline.

## 5. Runtime Affinity

Do not assume active connections or initialized components can move between threads or asynchronous runtimes.

Where networking implementations require runtime affinity, initialize connectivity on its final execution thread and temporarily parallelize compatible replay workloads.

Impose `Send`, `Sync` and ownership requirements only where actual initialization or execution boundaries require them.

Do not weaken steady-state specialization merely to accommodate bootstrap concurrency.

## 6. Handover Requirements

A single serialized Live admission owner controls the change from startup buffering to ordinary delivery. This is a Live-local transition. It requires no collector seal request or shutdown signal.

1. Establish required coverage and complete both financial joins. Apply replay and catch-up to the state instance that will continue in Live.
2. Near the end of catch-up, capture boundary `H` in Live admission order. Retain all later admissions in order under the same owner.
3. Account for every admission through `H` as applied or a verified replay duplicate. Establish the consumer's readiness. Drain the later admissions in order while strategy effects remain gated.
4. At a serialized owner turn with the startup backlog empty, switch to ordinary delivery at the first unapplied admission. Keep connectivity on its final executor and transfer initialized state into the steady-state composition.
5. Join initialization workers and release replay pins, readers, buffers, and initialization-only synchronization. Keep filesystem work and blocking worker cleanup off the admission path. Enable strategy and execution effects after handover and cleanup.

Fail the attempt before activation on unproven required coverage, conflicting data, incompatible generation changes, buffer exhaustion, or timeout. Fence in-flight results by attempt and generation. Retry from clean state with verified recovery, or use extended warm-up or approximate initialization only when the consumer contract permits it. Report the splice evidence, buffer peak, catch-up rate, and failure reason.

## 7. Zero Steady-State Bootstrap Overhead

Bootstrap functionality must not introduce mandatory steady-state:

- Runtime mode checks.
- Conditional initialization branches.
- Additional threads or tasks.
- Communication channels.
- Temporary buffers.
- Synchronization.
- Historical readers.
- Reconciliation machinery.
- Dynamic dispatch.

The steady-state composition must remain independently optimizable.

Static specialization must permit a fully single-threaded, directly composed execution path regardless of initialization topology.

## 8. Builder Responsibilities

Independently resolve:

- Bootstrap input representations.
- Replay implementations.
- Initialization execution topology.
- Temporary concurrency.
- Buffer capacities.
- Component ownership transitions.
- Runtime affinity constraints.
- Steady-state execution topology.

Generate concrete initialization and steady-state compositions without a universal runtime bootstrap controller.

## 9. Acceptance Criteria

Start with one verified trade feed, independent collector and Live acquisitions, and one stateful consumer. Compare the full applied event trace and final state against an uninterrupted reference. Verify depth reconstruction and multi-input or Derived continuation before enabling those paths.

Cover delayed commitment, interrupted writes, restart and generation changes, concurrent replay and retention, reader exit, valid sparse identities, a gap missed by both feeds, conflicting duplicates, late observations, buffer exhaustion, stale completions, and arrivals at the activation boundary. Assert that failed attempts keep strategy effects gated and that successful handover releases initialization resources.

Compare otherwise equivalent steady-state instances initialized with and without bootstrap.

Use compiled-code inspection and comparative benchmarks to verify:

- No additional bootstrap-related hot-path instructions.
- No additional steady-state allocations.
- No retained initialization-specific synchronization or workers.
- Equivalent steady-state latency and throughput within measurement uncertainty.

Bootstrap duration and temporary resource consumption must be measured independently of steady-state performance.
