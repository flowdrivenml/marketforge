# Lifecycle, Concurrency & Failure Testing

## 1. Purpose

Verify stateful behavior, lifecycle transitions, concurrent operations,
failure handling, recovery, and resource ownership.

Establish correctness during both successful execution and
interrupted or degraded operation.

A component must not merely produce correct outputs under ideal
conditions. It must preserve its declared guarantees when failures
occur.

## 2. Lifecycle Specification

Before designing tests, establish the authoritative lifecycle.

Identify:

- Supported states.
- Permitted transitions.
- Transition preconditions.
- Observable transition effects.
- State ownership.
- Resource acquisition and release.
- Failure and recovery semantics.
- Cancellation behavior.
- Output validity requirements.

Do not impose a universal lifecycle on every component.

A stateless numerical transformation does not require the same
lifecycle verification as a WebSocket connection manager.

## 3. State-Machine Testing

Represent lifecycle behavior through states and transitions.

Illustrative connection lifecycle:

~~~text
Disconnected
     |
     v
Connecting
     |
     v
Connected
     |
     v
Subscribing
     |
     v
Active
     |
     v
Recovering
     |
     v
Active
     |
     v
Stopping
     |
     v
Stopped
~~~

The actual lifecycle must follow the authoritative component
contract.

Verify applicable:

- Valid transitions.
- Invalid transitions.
- Repeated operations.
- Interrupted transitions.
- Failure transitions.
- Recovery transitions.
- Terminal states.
- State-dependent output behavior.

Do not require every implementation to expose its internal
state representation.

Verify observable lifecycle guarantees.

## 4. Transition Verification

For each important transition, establish:

| Dimension | Verification |
|---|---|
| Preconditions | Operation is permitted in the current state |
| Result | Expected transition occurs |
| State | Resulting observable state is correct |
| Outputs | Required outputs are emitted or suppressed |
| Resources | Ownership changes correctly |
| Failure | Rejected transitions preserve declared guarantees |
| Recovery | Subsequent operations remain valid where supported |

An operation returning success does not independently establish
that the lifecycle transition completed correctly.

## 5. Component Lifecycle

Select tests according to the supported component lifecycle.

Potential operations include:

- Initialization.
- Bootstrap.
- Warm-up.
- Execution.
- Reset.
- Recovery.
- Cancellation.
- Shutdown.

Verify that components do not emit valid-looking outputs before
their required state becomes available.

For mathematical components, verify the distinction between
initialized state and sufficient warm-up.

For market-data components, verify the distinction between
transport connectivity and valid reconstructed market state.

## 6. Scenario-Based Lifecycle Testing

Use short deterministic scenarios for important transition paths.

Illustrative order-book recovery scenario:

~~~text
Receive initial snapshot
    |
Verify valid state
    |
Apply incremental update
    |
Verify updated state
    |
Observe sequence gap
    |
Verify invalidated state
    |
Receive subsequent incremental update
    |
Verify prohibited output remains suppressed
    |
Receive authoritative recovery snapshot
    |
Verify reconstructed valid state
~~~

Assert meaningful intermediate states.

Do not rely exclusively on successful final recovery.

A component may recover correctly while emitting invalid
intermediate outputs.

## 7. State Invalidation

Stateful financial components must distinguish valid state
from unavailable, incomplete, stale, or invalid state.

Verify applicable invalidation conditions:

- Missing initialization.
- Sequence gaps.
- Corrupted observations.
- Incompatible snapshots.
- Reference-data expiration.
- Transport interruption.
- Failed bootstrap.
- Configuration replacement.
- Unrecoverable numerical failure.

Verify the propagation of state validity across component
boundaries where required.

For example, an invalid order book must not silently produce
features presented as valid current market observations.

The exact invalidation and propagation policy belongs to
the authoritative component contract.

## 8. Fault Injection

Introduce controlled failures at meaningful execution boundaries.

| Boundary | Example Failure |
|---|---|
| Network | Disconnect or incomplete response |
| Parser | Malformed message |
| Order book | Missing sequence update |
| Filesystem | Failed write |
| Database | Transaction failure |
| Queue | Capacity exhaustion |
| Component | Initialization failure |
| Pipeline | Downstream consumer failure |
| Builder | Compilation failure |
| Runner | Unexpected process termination |

Prefer targeted failures with independently established expected
outcomes.

Avoid injecting failures into arbitrary internal operations
that have no meaningful contractual consequences.

## 9. Fault-Injection Mechanisms

Prefer simple mechanisms:

- Controlled input sequences.
- Local mock services.
- Test-owned transports.
- Explicit error-producing implementations.
- Temporary filesystem resources.
- Existing dependency injection boundaries.
- Deterministic synchronization primitives.

Illustrative Rust example:

~~~rust
#[test]
fn failed_source_does_not_publish_partial_output() {
    let source = FailingSource::after_events(3);
    let mut sink = RecordingSink::new();

    let result = execute_transaction(source, &mut sink);

    assert!(result.is_err());
    assert!(sink.committed_events().is_empty());
}
~~~

This example assumes an atomic publication contract.

Do not impose transactional behavior on streaming components
that legitimately emit accepted observations before a failure.

Adapt the test to the actual execution semantics.

## 10. Recovery Testing

Verify recovery independently from initial execution.

Recovery scenarios may include:

- Reconnection.
- Resubscription.
- Snapshot reconstruction.
- Checkpoint restoration.
- Component reset.
- Historical bootstrap.
- Interrupted publication cleanup.
- Process restart.

Establish:

- Which state is preserved.
- Which state is discarded.
- Which resources are reacquired.
- Whether recovery requires external information.
- When valid processing resumes.
- Whether duplicate or missing outputs are permitted.

Recovery success must not conceal data loss, invalid state,
or violated ordering guarantees.

## 11. Repeated & Interrupted Recovery

Where applicable, verify failures occurring during recovery itself.

Illustrative scenarios:

~~~text
Connect -> Fail -> Reconnect -> Fail -> Reconnect -> Active

Snapshot -> Gap -> Recovery snapshot -> Gap -> Recovery snapshot

Initialize -> Cancel -> Initialize -> Active
~~~

Verify that repeated recovery does not introduce:

- Duplicate subscriptions.
- Stale resources.
- Unbounded retained state.
- Incorrect generation identifiers.
- Duplicate event delivery.
- Invalid output publication.

Use bounded representative scenarios rather than arbitrarily
large repetition counts.

## 12. Cancellation Testing

Cancellation must follow explicitly defined semantics.

Distinguish:

- Cancelling an operation before execution begins.
- Cancelling an operation while it is in progress.
- Cancelling a caller waiting for an operation.
- Cancelling an entire component.
- Cancelling a complete pipeline.

Caller cancellation does not necessarily imply that an
authoritative operation should be interrupted.

For each relevant cancellation boundary, verify:

- Whether the operation completes or aborts.
- Whether state mutation is committed.
- Whether resources are released.
- Whether pending operations remain consistent.
- Whether subsequent execution remains possible.

Identify the point after which cancellation cannot safely
reverse the operation.

Do not assume universal rollback semantics.

## 13. Concurrent Operations

Test concurrent behavior only where the implementation
actually supports or performs concurrency.

Potential scenarios include:

- Concurrent initialization requests.
- Concurrent subscription changes.
- Cancellation during execution.
- Reconnection during subscription mutation.
- Shutdown while work remains pending.
- Multiple producers or consumers.
- Concurrent resource acquisition.
- Parallel processing completion.

Verify the declared ownership, ordering, and synchronization
guarantees.

Do not introduce concurrency abstractions into synchronous
components solely for testing purposes.

## 14. Deterministic Concurrency Testing

Prefer explicitly controlled execution ordering.

Use applicable:

- Barriers.
- Channels.
- Notifications.
- Controlled clocks.
- Explicit synchronization points.
- Test-owned executors.
- Paused asynchronous time, where supported.

Avoid relying on arbitrary sleeps to establish operation ordering.

Weak pattern:

~~~text
Start operation A
Sleep for 100 milliseconds
Assume operation A reached the desired state
Start operation B
~~~

Preferred pattern:

~~~text
Start operation A
Wait for explicit synchronization at the relevant boundary
Start operation B
Release operation A
Verify the resulting state
~~~

Timeouts may prevent tests from hanging.

A timeout is not a substitute for synchronization or a
deterministic correctness assertion.

## 15. Concurrent State Consistency

Verify invariants that must hold across supported operation
interleavings.

Examples:

- Resources have one authoritative owner.
- Subscription identities remain unique.
- Retired connection generations cannot mutate current state.
- Completed operations are not applied twice.
- Invalidated state cannot become valid without recovery.
- Queue capacity remains within its declared bounds.
- Shutdown prevents prohibited new operations.

Verify consistency through authoritative interfaces.

Use internal synchronization observations only when necessary
to exercise specific race conditions.

## 16. State Generations & Stale Operations

Components that reconnect, restart, or replace state may
require generation-aware verification.

Illustrative scenario:

~~~text
Generation 1 starts operation
Generation 1 disconnects

Generation 2 initializes
Generation 2 becomes authoritative

Delayed completion from generation 1 arrives

Generation 2 remains unchanged
~~~

Verify applicable:

- Stale response rejection.
- Stale completion handling.
- Resource ownership transfer.
- Generation replacement.
- Cleanup of retired resources.
- Prevention of stale state publication.

Do not introduce generation identifiers where the execution
model does not require them.

## 17. Backpressure & Queue Capacity

For bounded asynchronous or multi-threaded boundaries,
verify behavior when downstream processing cannot keep up.

Applicable policies may include:

- Blocking producers.
- Rejecting new messages.
- Dropping permitted observations.
- Disconnecting.
- Invalidating state.
- Recovering from a fresh snapshot.

The authoritative contract defines the permitted behavior.

Verify:

- Capacity boundaries.
- Accepted and rejected observations.
- Ordering guarantees.
- Data-loss accounting.
- Consumer recovery.
- Producer resumption.
- Cancellation while waiting.
- Shutdown while queues contain pending work.

Do not silently introduce unbounded buffering to make
capacity tests pass.

Do not require queue testing for synchronous pipelines
that contain no queue boundary.

## 18. Resource Ownership

Verify resource acquisition, transfer, and release where
the component owns meaningful resources.

Potential resources include:

- Network connections.
- File handles.
- Memory buffers.
- Worker threads.
- Async tasks.
- Database connections.
- Temporary publications.
- Shared execution slots.

Verify relevant:

- Failed initialization cleanup.
- Repeated initialization.
- Cancellation cleanup.
- Ownership transfer.
- Failed recovery cleanup.
- Normal shutdown.
- Idempotent release, where required.

Prefer deterministic resource accounting and ownership
assertions over indirect process-wide measurements.

Use dedicated performance verification for long-running
memory and resource-consumption investigations.

## 19. Shutdown Testing

Verify the declared shutdown behavior.

Potential shutdown policies include:

- Immediate termination.
- Graceful draining.
- Completion of active operations.
- Cancellation of pending operations.
- Final state persistence.
- Partial publication cleanup.

Verify applicable:

- New work is accepted or rejected correctly.
- Pending work follows the shutdown policy.
- Workers terminate.
- Network connections close.
- Resources are released.
- Final state is valid or explicitly unavailable.
- Repeated shutdown is handled according to the contract.

Test shutdown from meaningful lifecycle states, including
failed startup and recovery when applicable.

Do not require a graceful-draining mechanism where immediate
termination is the intended behavior.

## 20. Time-Dependent Behavior

Control time explicitly when verifying:

- Heartbeats.
- Retry delays.
- Reconnection backoff.
- Subscription deadlines.
- Reference-data expiration.
- Feature warm-up.
- Time-based windows.
- Shutdown deadlines.

Prefer injected or controllable clocks when the architecture
already supports them or their introduction is justified.

For asynchronous code, use virtual time facilities where
compatible with the operations being tested.

Do not assume advancing a virtual runtime clock also advances
wall-clock time, operating-system I/O, or external services.

Verify exact boundary semantics.

Do not use real multi-minute waiting periods for behavior
that can be established using controlled time.

## 21. Systematic Concurrency Exploration

Specialized tools may help investigate complex synchronization
or memory-ordering behavior.

Potential Rust tools include:

| Tool | Purpose |
|---|---|
| Loom | Explore supported concurrent execution interleavings |
| Shuttle | Controlled scheduling and concurrency exploration |
| Miri | Detect certain undefined-behavior violations |

These tools provide different guarantees.

They do not establish complete concurrency correctness.

Use them selectively for complex synchronization, custom queues,
unsafe code, atomics, or other justified risk areas.

Inspect existing tooling and compatibility requirements before
introducing new dependencies.

Do not make specialized concurrency tooling mandatory for
ordinary component development.

## 22. Test Hooks

Introduce test hooks only when important failure or concurrency
conditions cannot be exercised reliably through existing interfaces.

Test hooks must:

- Have a clearly justified purpose.
- Preserve production behavior.
- Avoid changing synchronization semantics under verification.
- Remain isolated from ordinary production execution.
- Avoid production hot-path overhead unless explicitly accepted.

Prefer test-only configuration or compile-time exclusion
where appropriate.

Ensure that the exercised code path remains representative
of the production implementation.

Do not introduce a generalized test-hook framework in
anticipation of future requirements.

## 23. Verification Depth

| Scope | Appropriate Verification |
|---|---|
| Focused | Changed transitions and relevant regression cases |
| Standard | Applicable lifecycle, failure, and recovery scenarios |
| Full | Broader portable lifecycle and concurrency verification |
| Extended | Systematic scheduling, stress, soak, and external recovery tests |

Select scenarios according to actual implementation risks.

Use deterministic controlled execution for ordinary verification.

Sustained concurrency campaigns, prolonged network interruption
tests, and resource-intensive stress testing require a justified
and authorized scope.

## 24. Failure Investigation

When lifecycle or concurrency verification fails:

1. Identify the first violated transition or invariant.
2. Preserve relevant operations and execution ordering.
3. Reproduce the failure deterministically where practical.
4. Identify the authoritative state and resource ownership.
5. Establish whether the implementation or test is incorrect.
6. Correct the authorized implementation.
7. Preserve a focused regression scenario.
8. Repeat affected verification.

Do not repeatedly rerun a race-sensitive test until it passes.

Do not increase delays or timeouts merely to conceal incorrect
synchronization.

Distinguish environment-dependent timing failures from actual
contract violations.

## 25. Reporting

Report relevant:

- Lifecycle states and transitions tested.
- Injected failure conditions.
- Cancellation boundaries.
- Recovery outcomes.
- Concurrent operation scenarios.
- Synchronization mechanisms.
- Resource ownership assertions.
- Detected defects.
- Unverified execution interleavings.
- Remaining limitations.

Reuse existing task reports instead of introducing a separate
lifecycle-testing reporting system.

## Core Principle

Verify that stateful components preserve their contracts
through successful execution, failure, cancellation, recovery,
concurrent operation, and shutdown.

Use deterministic scenarios and explicit synchronization,
introducing specialized testing machinery only when actual
correctness risks justify it.
