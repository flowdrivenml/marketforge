# Optimization Trial Execution

The [local Runner](../../../forge/deployment/RUNNER.md) stages pinned
workloads once, persists attempt state and distinguishes configuration,
engine, correctness and resource failures. The
[host fixture](../../../forge/deployment/HOST.md) verifies ownership,
restoration and drift handling on supplied facts. The
[Live study adapter](../../../forge/lab/optimization/LIVE.md) evaluates
retained controlled evidence separately from research trials. These
implementations cover local execution and isolated substitutes. The
remote transport, effective host measurements and representative
campaigns in this design still require target-specific verification.

## 1. Execution Modes

| Mode | Application |
|---|---|
| Python function | Research and ML objectives |
| Native Python extension | Repeated in-memory Rust computation |
| Local executable | Independent Rust workload |
| Remote executable | Target-specific execution |
| Controlled Live instance | Runtime and deployment benchmarking |

Select execution mode according to workload requirements.

## 2. Trial Lifecycle

1. Allocate trial identity and attempt identity.
2. Resolve candidate parameters.
3. Validate compatibility.
4. Resolve input artifacts.
5. Resolve or build executable artifacts.
6. Prepare execution environment.
7. Apply applicable runtime and host configuration.
8. Verify effective configuration.
9. Initialize execution.
10. Perform warm-up.
11. Execute measured workload.
12. Collect measurements and outputs.
13. Validate correctness.
14. Restore temporary environment changes.
15. Persist evidence.
16. Complete the optimizer trial.

Exclude orchestration overhead from computational measurements unless explicitly included in the objective.

## 3. Execution Isolation

Each trial must own its applicable mutable computational state.

Reusable immutable resources may include:

- Financial datasets.
- Prepared input arrays.
- Benchmark workloads.
- Compiled executables.
- Immutable model artifacts.
- Validated component definitions.

Prevent mutable state contamination between trials.

For system-level benchmarking, prefer fresh isolated processes and controlled repetitions.

## 4. Local Execution

Support direct invocation of previously compiled Rust executables.

Avoid invoking Cargo for each trial when compatible executable artifacts already exist.

Use structured configuration and machine-readable execution reports.

Keep human-readable logs separate from authoritative measurement results.

## 5. Remote Execution

Use the Deployment Runner.

Transfer compatible executable and workload artifacts once.

Transmit subsequent trial configurations independently.

Collect:

- Effective host configuration.
- Execution status.
- Measurement results.
- Resource consumption.
- Correctness evidence.
- Applicable diagnostic artifacts.

Remote trials must remain identifiable after workstation disconnection.

Support status inspection, cancellation and interrupted attempt reconciliation.

## 6. Concurrency

Allow concurrent trials where execution independence permits.

Account for:

- Worker processes.
- CPU resources.
- Memory consumption.
- Disk bandwidth.
- GPU resources.
- Nested model parallelism.
- Native computational threads.

Execute latency-sensitive host optimization trials sequentially within the affected resource domain.

Concurrent execution on independent hosts remains permissible.

## 7. Failure Handling

Distinguish:

- Invalid configuration.
- Compilation failure.
- Correctness failure.
- Resource exhaustion.
- Timeout.
- Application failure.
- Infrastructure failure.
- Optimizer pruning.
- User cancellation.

Preserve failure reasons and applicable diagnostic evidence.

Do not convert infrastructure failures into valid objective measurements.

Retry recoverable failures using explicit attempt identities.

Ensure repeated completion reporting cannot finalize an optimizer trial inconsistently.

## 8. Pruning

Support early termination where intermediate evidence provides meaningful information.

Examples:

- Training convergence.
- Validation performance.
- Resource exhaustion.
- Sustained throughput insufficiency.

Avoid pruning latency studies using insufficient tail samples.

Never classify correctness failures as successful optimization outcomes.

## 9. Resource Cleanup

Release applicable:

- Child processes.
- Temporary files.
- Runtime workers.
- Resource reservations.
- Temporary host settings.
- Benchmark service units.

Preserve committed evidence and reusable artifacts.

Verify effective host restoration before subsequent incompatible trials.
