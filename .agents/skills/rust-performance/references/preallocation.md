# Preallocation & Memory Optimization

## 1. Objective

Minimize heap allocations, unnecessary copying, and unpredictable memory
consumption in performance-sensitive Rust components.

Allocate predictable resources during initialization, reuse memory during
execution, borrow temporary inputs, and explicitly own persistent state.

Strict allocation policies are optional capabilities, not universal
component requirements.

## 2. Optimization Techniques

| Technique | Purpose |
|---|---|
| Preallocation | Reserve predictable storage before processing |
| Buffer reuse | Retain allocations across operations |
| Borrowing | Avoid unnecessary ownership transfers and copies |
| Fixed-capacity storage | Enforce explicit resource bounds |
| Ring buffers | Reuse storage for rolling state |
| Object pools | Reuse frequently allocated objects |
| Arenas | Group allocations with compatible lifetimes |
| Allocation-free execution | Eliminate heap allocation within a defined execution phase |

Prefer standard Rust collections and ownership mechanisms before
introducing specialized memory infrastructure.

## 3. Preallocation & Buffer Reuse

Avoid creating temporary heap-backed collections for every event when
their storage can be reused.

~~~rust
struct Processor {
    scratch: Vec<PriceLevel>,
}

impl Processor {
    fn new(capacity: usize) -> Self {
        Self {
            scratch: Vec::with_capacity(capacity),
        }
    }

    fn process(&mut self, update: &[PriceLevel]) {
        self.scratch.clear();
        self.scratch.extend_from_slice(update);

        process_levels(&self.scratch);
    }
}
~~~

This illustrative implementation reuses the vector allocation while its
capacity remains sufficient. `PriceLevel` must implement `Clone`.

Important distinctions:

- `clear()` preserves vector capacity but drops its elements.
- `with_capacity()` reserves storage; it does not initialize elements.
- Reserved capacity is not necessarily a logical resource limit.
- Collections may still grow when capacity is exceeded.
- Nested heap-backed fields may allocate independently.
- Preallocation does not eliminate copying.
- Reallocation may introduce unpredictable latency.
- Retained capacity consumes memory even when storage is empty.

Do not introduce scratch buffers when processing borrowed inputs directly
is sufficient.

## 4. Borrowing & Ownership

Prefer borrowed inputs when processing does not require persistent ownership.

~~~rust
fn process(&mut self, update: &[PriceLevel]) {
    self.book.apply(update);
    self.features.update(update, &self.book);
}
~~~

| Resource | Preferred Owner |
|---|---|
| Network receive buffers | Transport |
| Temporary parsed observations | Borrowed from valid input storage |
| Order-book state | Order-book component |
| Rolling state | Feature component |
| Model parameters | Model component |
| Temporary computation storage | Responsible component |
| Cross-thread messages | Explicit ownership or controlled shared storage |

Avoid cloning large events merely to satisfy poorly designed interfaces.

Never retain references into recycled buffers beyond their valid lifetime.

Shared ownership may avoid copying but introduces reference-counting,
lifetime, and potentially synchronization costs.

Zero-copy processing is not automatically preferable when copying a
small representation simplifies ownership or improves locality.

## 5. Capacity Planning

Derive capacity from actual component requirements.

Consider:

- Maximum accepted message or batch size.
- Supported order-book depth and price range.
- Rolling-window population.
- Concurrent or in-flight operations.
- Scratch storage requirements.
- Recovery and snapshot initialization.
- Queue capacities and retained output.

Distinguish logical capacity, allocated capacity, initialized elements,
and total memory consumption.

Account for nested allocations, collection overhead, alignment,
concurrent buffers, and temporary recovery state where relevant.

Do not size time-based rolling windows using an assumed event rate
unless the resulting capacity and overflow semantics are explicit.

Use checked arithmetic when deriving capacities from configuration.

## 6. Allocation Policies

### Standard Policy

- Preallocate predictable storage.
- Reuse allocations during steady-state processing.
- Permit controlled growth where the component contract allows it.
- Use fallible reservation where allocation failure must be recoverable.

### Strict Policy

- Declare resource bounds before processing.
- Allocate required storage during initialization.
- Prevent unexpected growth within the declared execution phase.
- Define capacity exhaustion and recovery behavior.
- Verify actual allocation behavior.

An optional compile-time policy may be appropriate:

~~~toml
[features]
strict-prealloc = []
~~~

Illustrative capacity preparation:

~~~rust
fn prepare(&mut self, required: usize) -> Result<(), CapacityError> {
    #[cfg(feature = "strict-prealloc")]
    {
        if required > self.max_items
            || required > self.scratch.capacity()
        {
            return Err(CapacityError::Exceeded);
        }
    }

    #[cfg(not(feature = "strict-prealloc"))]
    {
        self.scratch
            .try_reserve(required.saturating_sub(self.scratch.len()))
            .map_err(|_| CapacityError::AllocationFailed)?;
    }

    self.scratch.clear();
    Ok(())
}
~~~

The example assumes `max_items` is the declared strict capacity and
initialization has reserved the corresponding storage.

`try_reserve()` receives additional capacity relative to the current
length, not the desired total capacity.

Preserve any independent semantic or resource limits in both policies.

Cargo features are additive and may be unified across dependency paths.
Verify the resolved configuration of generated executables.

Do not introduce a strict feature flag unless the architecture or
assigned task requires it.

A strict policy does not prove that dependencies, destructors, error
paths, or nested data structures never allocate.

## 7. Capacity Exhaustion

Capacity exhaustion is an explicit operational condition.

| Data | Appropriate Policy |
|---|---|
| Critical market updates | Reject or stop affected processing and recover |
| Execution events | Preserve required delivery and reconciliation |
| Optional telemetry | Drop with accounting when permitted |
| Replaceable snapshots | Coalesce only when semantics permit |
| Intermediate feature outputs | Apply the defined freshness contract |

Validate resource requirements before mutating authoritative state
where practical.

If an operation can fail after partial mutation, establish rollback,
invalidation, or recovery behavior.

Never silently discard required observations or expose corrupted
state as valid.

## 8. Order-Book Optimization

Candidate reusable resources include:

- Price-level storage and indexing structures.
- Snapshot initialization and recovery buffers.
- Incremental update scratch storage.
- Temporary level operations.
- Sequence and reconstruction metadata.
- Canonical event storage.

Avoid rebuilding complete structures for individual level changes.

Preserve exchange-specific depth semantics, update ordering, sequence
continuity, and reconstruction guarantees.

A capacity failure must not silently produce a valid-looking but
incorrect book.

Select memory layouts according to actual access patterns and book
requirements rather than imposing one representation on every component.

## 9. Feature & Inference Components

Prefer:

- Reusable rolling-window storage.
- Preallocated feature vectors and inference buffers.
- Borrowed event inputs.
- Reusable intermediate numerical storage.
- Explicit initialization, warmup, and reset behavior.

Do not change window definitions, observation populations, numerical
precision, or model semantics merely to reduce memory consumption.

Avoid retaining complete historical observations when sufficient
algorithmic state can preserve the required computation.

## 10. Queues & Cross-Thread Storage

When cross-thread communication is necessary:

- Prefer bounded queues with explicit ownership transfer.
- Preallocate queue storage where supported.
- Define backpressure and overflow behavior.
- Preserve ordering and delivery requirements.
- Account for heap-backed message contents.
- Measure contention and copying costs.

A bounded queue limits queued items; it does not independently establish
a bound on total memory consumption.

Do not introduce communication boundaries solely to reuse storage.

## 11. Specialized Memory Management

Consider object pools, arenas, or custom allocators only when standard
reusable collections remain insufficient for the required workload.

Establish:

- Allocation and deallocation patterns.
- Ownership and lifetime boundaries.
- Capacity and reset semantics.
- Memory retention and fragmentation.
- Measured performance benefits.

Avoid large stack allocations, unnecessary unsafe code, and custom
allocator infrastructure without demonstrated requirements.

Any required unsafe implementation must document its safety invariants
and receive focused verification.

## 12. Component Integration

Where supported by existing component contracts, distinguish:

| Memory Requirement | Meaning |
|---|---|
| Initialization memory | Storage required before execution |
| Persistent state | Memory retained across operations |
| Scratch memory | Reusable temporary storage |
| Logical capacity | Maximum supported population or workload |
| Allocation policy | Permitted allocation behavior by execution phase |
| Overflow policy | Behavior when capacity is exhausted |
| Recovery memory | Additional storage required during recovery |

These declarations may support Builder validation and resource planning.

Memory metadata describes requirements; it does not establish actual
allocation guarantees.

Do not introduce mandatory allocator interfaces, resource planners,
or new SDK contracts solely to apply this reference.

## 13. Verification

Select checks appropriate to the component and declared memory policy.

| Category | Relevant Checks |
|---|---|
| Correctness | Equivalent outputs, deterministic replay, event ordering |
| Capacity | Empty, exact-capacity, oversized, and burst inputs |
| Lifecycle | Initialization, repeated reuse, reset, recovery |
| Allocation | Allocation count, allocated bytes, reallocations |
| Memory | Peak usage, retained capacity, utilization, fragmentation |
| Performance | Latency distribution, throughput, CPU cost |

Measure initialization, warmup, steady-state, and recovery separately.

For allocation-free claims, define the exact execution phase, workload,
thread scope, and allocation operations being measured.

Account for dependencies and worker threads within that scope.

Use allocation instrumentation in dedicated tests or benchmark builds.
Measure latency separately when instrumentation affects timing.

Compare equivalent workloads and correctness guarantees.

Follow mandatory testing requirements.

## 14. References

- Rust `Vec`: https://doc.rust-lang.org/std/vec/struct.Vec.html
- Rust `VecDeque`: https://doc.rust-lang.org/std/collections/struct.VecDeque.html
- Rust ownership: https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
- Cargo features: https://doc.rust-lang.org/cargo/reference/features.html

## Core Principle

Allocate early where predictable, reuse storage where beneficial, borrow
temporary inputs, explicitly own persistent state, and enforce resource
bounds according to the actual component contract.

Measure allocation behavior instead of assuming it.
