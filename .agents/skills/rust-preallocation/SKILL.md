---
name: marketforge-preallocation
description: Optimize Rust components through memory preallocation, buffer reuse, borrowing, and bounded-capacity execution. Use when developing or optimizing latency-sensitive components, particularly order-book reconstruction, parsers, feature engines, and inference pipelines.
---

# MarketForge — Preallocation & Memory Optimization

## Objective

Minimize heap allocations, unnecessary copying, and unpredictable memory behavior in latency-sensitive Rust components.

Prefer allocating required memory during initialization and reusing it throughout steady-state execution.

Support stricter allocation policies through compile-time configuration without imposing unnecessary complexity on ordinary components.

**Principle:** Allocate early, reuse memory, borrow temporary data, own persistent state.

## 1. Core Rules

1. Prefer reusable allocations over repeated hot-path allocations.
2. Preallocate predictable state during component initialization.
3. Prefer borrowing over cloning or copying large objects.
4. Avoid unnecessary intermediate data representations.
5. Keep persistent state owned by the responsible component.
6. Use bounded storage when predictable memory usage is required.
7. Define explicit behavior for capacity exhaustion.
8. Never silently discard critical market data.
9. Preserve correctness, recovery, and event-ordering guarantees.
10. Avoid custom allocators unless profiling justifies them.
11. Measure allocations rather than assuming an implementation is allocation-free.
12. Apply advanced optimization only when required by the component's execution profile.

## 2. Memory Optimization Categories

| Optimization | Mechanism | Difficulty |
|---|---|---|
| Preallocation | `Vec::with_capacity()` and equivalent APIs | 1/10 |
| Buffer reuse | Clear and reuse existing allocations | 2/10 |
| Borrowed inputs | Pass slices/references instead of owned copies | 3/10 |
| Fixed-capacity storage | Enforce explicit capacity limits | 3/10 |
| Ring buffers | Reuse bounded rolling storage | 3/10 |
| Allocation-free processing | Avoid heap allocation during steady-state execution | 5–8/10 |
| Zero-copy dataflow | Borrow data across compatible components | 6/10 |
| Memory arenas | Allocate reusable memory regions | 8/10 |
| Cache-aware layout | Optimize locality, alignment, and access patterns | 7/10 |

Difficulty estimates are approximate and depend on component complexity.

## 3. Preallocation

### Avoid Repeated Allocation

```rust
fn process(update: &[PriceLevel]) {
    let mut levels = Vec::new();

    levels.extend_from_slice(update);

    process_levels(&levels);
}
```

The vector may allocate on every invocation.

### Prefer Reusable Storage

```rust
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
```

The existing allocation is reused while capacity remains sufficient.

`PriceLevel` must implement `Clone` for `extend_from_slice`.

### Important

- `clear()` preserves vector capacity.
- `Vec` can still reallocate when capacity is exceeded.
- Nested heap-backed fields may allocate independently.
- Preallocation does not eliminate copying.
- Never add scratch storage when borrowed processing is sufficient.

## 4. Borrowing and Ownership

Prefer:

```rust
fn process(&mut self, update: &[PriceLevel]) {
    self.book.apply(update);
    self.features.update(update, &self.book);
}
```

Avoid unnecessary ownership transfers:

```rust
fn process(&mut self, update: Vec<PriceLevel>) {
    self.book.apply(update.clone());
    self.features.update(update.clone(), &self.book);
}
```

### Ownership Policy

| Data | Preferred Ownership |
|---|---|
| Network receive buffers | Transport |
| Parsed temporary events | Borrowed where practical |
| Order-book state | Order-book component |
| Rolling feature state | Feature component |
| Model parameters | Model component |
| Temporary computation buffers | Reusable component scratch |
| Cross-thread messages | Explicit ownership or bounded transfer |

**Rule:** Borrow temporary inputs; own persistent state.

Components must not retain references to reusable buffers beyond their valid lifetimes.

## 5. Compile-Time Memory Policies

Support optional strict memory behavior through Cargo features where appropriate.

Example:

```toml
[features]
default = []

strict-prealloc = []
```

### Standard Mode

- Prefer preallocation and reuse.
- Permit controlled growth when necessary.
- Preserve flexibility for variable workloads.
- Handle allocation failures appropriately.

### Strict Mode

- Preallocate required hot-path storage.
- Reject operations exceeding declared capacity.
- Avoid unexpected hot-path growth.
- Require explicit overflow and recovery policies.
- Validate allocation behavior during steady-state execution.

Example:

```rust
fn prepare(
    &mut self,
    required: usize,
) -> Result<(), CapacityError> {
    #[cfg(feature = "strict-prealloc")]
    {
        if required > self.scratch.capacity() {
            return Err(CapacityError::Exceeded);
        }
    }

    #[cfg(not(feature = "strict-prealloc"))]
    {
        if required > self.scratch.capacity() {
            self.scratch
                .try_reserve(required - self.scratch.len())
                .map_err(|_| CapacityError::AllocationFailed)?;
        }
    }

    Ok(())
}
```

The example assumes `scratch` is empty before preparation.

### Feature Requirements

- Compile-time policies must not introduce unnecessary runtime checks.
- Cargo features are additive and unified across dependency paths.
- Verify resolved features for generated executables.
- Do not use features to disable correctness checks.
- Do not require strict preallocation for every component.
- Keep ordinary component implementations efficient by default.

**Important:** A strict feature flag does not prove that downstream libraries never allocate. Allocation behavior must be tested.

## 6. Order-Book Reconstruction

Order-book reconstruction is a primary optimization target.

### Candidate Preallocated Resources

- Price-level storage.
- Bid/ask indexing structures.
- Snapshot initialization buffers.
- Incremental update scratch memory.
- Sequence tracking.
- Temporary level operations.
- Recovery buffers.
- Reusable normalized event storage.

### Requirements

1. Allocate predictable storage during initialization.
2. Reuse temporary buffers.
3. Avoid rebuilding entire structures unnecessarily.
4. Prefer incremental state updates.
5. Minimize allocation during level modifications.
6. Preserve exchange-specific depth semantics.
7. Maintain correct sequence handling.
8. Explicitly handle capacity exhaustion.
9. Ensure failed updates cannot silently corrupt book state.
10. Verify reconstructed state against reference implementations.

### Capacity Exhaustion

    Incoming Book Update
            |
            v
    Validate Capacity
            |
       +----+----+
       |         |
       v         v
    Fits      Exceeded
       |         |
       v         v
    Apply     Reject / Recover
       |         |
       v         v
    Continue  Mark Invalid if Required
                 |
                 v
            Resynchronize

Do not silently discard critical depth events.

Where possible, validate capacity and update requirements before mutating persistent book state.

If partial mutation cannot be avoided, define rollback or invalidation behavior.

## 7. Feature Components

Apply the same principles to computational features.

Examples:

- Rolling variance.
- Order-flow imbalance.
- Liquidity churn.
- Absorption.
- Trade intensity.
- Hidden liquidity estimation.
- Spectral and statistical features.

### Preferred Patterns

- Incremental calculations.
- Fixed-capacity rolling windows.
- Reusable intermediate buffers.
- Preallocated feature vectors.
- Minimal temporary allocations.
- Borrowed market-event inputs.
- Explicit state initialization and reset.

Avoid recalculating entire windows when equivalent incremental algorithms are available.

Do not change statistical window lengths or algorithm semantics merely to reduce memory usage.

## 8. Bounded Queues

When cross-thread communication is necessary:

- Prefer bounded queues.
- Preallocate storage where supported.
- Define backpressure policies.
- Avoid unbounded growth.
- Measure queue contention.
- Avoid unnecessary serialization.
- Preserve ordering guarantees.

### Overflow Policies

| Data | Preferred Behavior |
|---|---|
| Critical book updates | Reject/stop affected stream and recover |
| Order execution events | Preserve required delivery and reconciliation guarantees |
| Optional telemetry | Drop with accounting when permitted |
| Replaceable snapshots | Coalesce only when semantics allow |
| Intermediate feature values | Apply explicitly defined freshness rules |

Never select overflow behavior based solely on performance.

## 9. Memory Arenas and Specialized Allocators

Do not introduce custom memory arenas or allocators by default.

Consider them only when:

- Standard reusable collections remain a measurable bottleneck.
- Allocation patterns are predictable.
- Ownership and reset semantics are well-defined.
- Capacity requirements can be validated.
- Benchmarks demonstrate meaningful improvement.

Specialized memory management must preserve Rust memory safety.

Avoid unnecessary `unsafe` code.

Any required `unsafe` implementation must document its invariants and receive focused correctness testing.

## 10. Component SDK Integration

Components may declare memory requirements:

- Expected initialization memory.
- Maximum configured capacity.
- Persistent state requirements.
- Temporary scratch requirements.
- Allocation policy.
- Overflow behavior.
- Recovery requirements.

The pipeline Builder may use these declarations for resource planning.

However:

**Memory metadata describes requirements; it does not establish allocation guarantees.**

Validate actual behavior through testing.

Avoid introducing mandatory generic allocation interfaces unless needed by existing architecture.

## 11. Validation

### Correctness

Test:

- Normal event processing.
- Maximum expected message size.
- Capacity boundaries.
- Burst traffic.
- Repeated buffer reuse.
- Snapshot initialization.
- Sequence gaps.
- Recovery and resynchronization.
- State reset.
- Deterministic replay.

### Memory

Measure:

- Allocations per event.
- Allocated bytes per event.
- Peak resident memory.
- Buffer growth.
- Capacity utilization.
- Memory fragmentation where relevant.
- Allocation behavior after warm-up.

### Performance

Measure:

- p50/p99/p99.9 processing latency.
- Maximum observed latency.
- Throughput.
- CPU cycles per event.
- Cache misses where relevant.
- Performance under burst workloads.

Use allocation instrumentation in tests or benchmarks without imposing measurement overhead on production hot paths.

Distinguish initialization, warm-up, steady-state, and recovery allocations.

## 12. Implementation Workflow

When this skill is activated:

1. Inspect the component's existing memory behavior.
2. Identify hot-path allocations and unnecessary copies.
3. Determine whether optimization is justified.
4. Preserve established component contracts.
5. Introduce reusable buffers where beneficial.
6. Apply borrowing where ownership permits.
7. Preallocate predictable persistent state.
8. Define capacity and overflow behavior.
9. Add strict compile-time policies when requested.
10. Verify correctness and recovery.
11. Measure allocation behavior.
12. Benchmark against the original implementation.
13. Retain changes only when correctness and maintainability are preserved.

Prefer targeted changes over broad rewrites.

## 13. Prohibited Patterns

Avoid:

- Allocating new vectors for every event when reuse is practical.
- Cloning large event structures unnecessarily.
- Unbounded queues in latency-critical paths without justification.
- Silent data loss on capacity exhaustion.
- Retaining references into recycled buffers.
- Heap allocation hidden behind unnecessary abstraction layers.
- Custom allocators without measured justification.
- Large stack allocations that risk stack exhaustion.
- Introducing `unsafe` solely to bypass borrowing constraints.
- Changing numerical or market-data semantics for performance.
- Claiming allocation-free operation without measurement.
- Forcing strict bounded-memory policies onto unrelated components.

## 14. Completion Criteria

An optimization is complete when:

- The component preserves its public contract.
- Correctness and recovery tests pass.
- Memory ownership is explicit.
- Allocations are reduced or bounded as intended.
- Capacity exhaustion is handled safely.
- Strict builds satisfy their declared memory policy.
- No unnecessary runtime abstractions are introduced.
- Performance is measured against the baseline.
- Existing project conventions remain intact.

## Architectural Decision

Preallocation and memory reuse are preferred implementation practices for MarketForge's Rust components.

Strict bounded-memory execution is an optional capability for latency-sensitive live pipelines.

The Component SDK and Builder should support these policies without requiring every component to implement specialized memory management.

**Goal:** Enable allocation-conscious and, where practical, allocation-free steady-state execution while preserving correctness, extensibility, and maintainability.

## References

- Rust Vec:
  https://doc.rust-lang.org/std/vec/struct.Vec.html

- Rust Ownership and Borrowing:
  https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html

- Rust Conditional Compilation:
  https://doc.rust-lang.org/reference/conditional-compilation.html

- Cargo Features:
  https://doc.rust-lang.org/cargo/reference/features.html
