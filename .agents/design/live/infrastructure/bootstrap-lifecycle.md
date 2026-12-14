# Bootstrap Lifecycle and Steady-State Execution

## 1. Architecture

Maintain two independently compiled instances:

| Instance | Responsibility |
|---|---|
| Recorder | Continuous acquisition and rolling Parquet persistence. |
| Live | Computational state initialization and subsequent live execution. |

Bootstrap is a temporary initialization subsystem within the Live executable, not an independently executing service.

Recorder and Live communicate indirectly through committed Parquet segments and coverage manifests.

## 2. Bootstrap Inputs

Compose three observation sources:

- Historical exchange datasets.
- Committed recorder datasets.
- Incoming live observations.

Reconcile historical-to-recorder and recorder-to-live boundaries according to applicable financial identity, ordering, coverage and reconstruction contracts.

Determine required historical coverage from downstream component initialization requirements.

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

Bound temporary buffers and handle capacity exhaustion explicitly.

## 5. Runtime Affinity

Do not assume active connections or initialized components can move between threads or asynchronous runtimes.

Where networking implementations require runtime affinity, initialize connectivity on its final execution thread and temporarily parallelize compatible replay workloads.

Impose `Send`, `Sync` and ownership requirements only where actual initialization or execution boundaries require them.

Do not weaken steady-state specialization merely to accommodate bootstrap concurrency.

## 6. Handover Requirements

Before transitioning into steady-state execution:

1. Establish required historical coverage.
2. Complete historical-to-recorder reconciliation.
3. Complete recorder-to-live reconciliation.
4. Process buffered observations without loss or duplicate admission.
5. Establish required market-state and indicator validity.
6. Transfer ownership of initialized components.
7. Terminate initialization-specific workers.
8. Release initialization-specific buffers, readers and synchronization resources.
9. Enable strategy and execution components.

Do not expose partially initialized state as ready.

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

Verify initialization correctness, historical continuity, live handover, resource cleanup and ownership compatibility.

Compare otherwise equivalent steady-state instances initialized with and without bootstrap.

Use compiled-code inspection and comparative benchmarks to verify:

- No additional bootstrap-related hot-path instructions.
- No additional steady-state allocations.
- No retained initialization-specific synchronization or workers.
- Equivalent steady-state latency and throughput within measurement uncertainty.

Bootstrap duration and temporary resource consumption must be measured independently of steady-state performance.
