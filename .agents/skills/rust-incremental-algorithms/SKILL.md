---
name: marketforge-incremental-algorithms
description: Design and optimize stateful Rust algorithms using incremental updates, selective recomputation, and efficient rolling calculations. Use when explicitly developing or optimizing incremental computation in MarketForge order books, microstructure features, statistical estimators, and live processing components.
---

# MarketForge — Incremental Algorithms

## Objective

Minimize redundant computation by updating existing algorithmic state using newly received information instead of recalculating complete results.

Prioritize incremental, event-driven computation where it preserves mathematical correctness and component semantics.

**Principle:** Update what changed; preserve what remains valid.

## 1. Scope

This skill covers:

- Incremental algorithms.
- Stateful event-driven computation.
- Rolling statistics.
- Sliding-window algorithms.
- Constant-time updates where achievable.
- Selective recomputation.
- Dependency-aware invalidation.
- Cached intermediate calculations.
- Efficient aggregate maintenance.
- Numerical stability.
- State initialization and recovery.
- Reference implementation equivalence.

### Related Skills

- **Preallocation:** Memory allocation, buffer reuse, borrowing, capacity.
- **Cache-Aware Structures:** Memory layout, locality, cache misses.
- **Static Pipelines:** Component composition, dispatch, scheduling.

Avoid duplicating their responsibilities.

## 2. Activation Policy

Apply when:

1. Incremental optimization is explicitly requested.
2. Profiling identifies repeated computation as a bottleneck.
3. A stateful feature or estimator requires an efficient update mechanism.
4. An existing reference algorithm is being optimized.
5. The component must satisfy a specified computational complexity target.

Do not automatically convert every algorithm into a stateful incremental implementation.

Prefer simpler implementations when performance requirements do not justify additional state complexity.

## 3. Core Rules

1. Avoid recomputing unchanged information.
2. Maintain only the state necessary for correct incremental updates.
3. Prefer O(1) updates when mathematically and practically achievable.
4. Distinguish worst-case, amortized, and average-case complexity.
5. Preserve mathematical and event-processing semantics.
6. Maintain explicit initialization and warm-up behavior.
7. Handle missing, duplicated, reordered, and invalid events correctly.
8. Define reset and recovery behavior.
9. Control numerical drift and accumulated error.
10. Avoid unnecessary full-state scans.
11. Preserve existing component contracts.
12. Compare incremental implementations against correctness-first references.
13. Measure actual performance improvements.
14. Avoid introducing state complexity without demonstrated benefits.

## 4. Full Recalculation vs Incremental Updates

### Full Recalculation

```rust
fn rolling_mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}
```

For a window of N observations:

- Each update scans N elements.
- Time complexity: O(N) per update.
- Repeated work increases with window size.

### Incremental Implementation

```rust
use std::collections::VecDeque;

struct RollingMean {
    values: VecDeque<f64>,
    sum: f64,
    window: usize,
}

impl RollingMean {
    fn new(window: usize) -> Self {
        assert!(window > 0);

        Self {
            values: VecDeque::with_capacity(window),
            sum: 0.0,
            window,
        }
    }

    fn update(&mut self, value: f64) -> f64 {
        if self.values.len() == self.window {
            let oldest = self.values.pop_front().unwrap();
            self.sum -= oldest;
        }

        self.values.push_back(value);
        self.sum += value;

        self.sum / self.values.len() as f64
    }
}
```

Assuming valid finite inputs:

- Maintains the rolling sum.
- Removes expired contributions.
- Adds new observations.
- Avoids rescanning the window.
- Uses constant-time deque operations in this bounded design.

The implementation must still account for floating-point drift and the chosen warm-up semantics.

### Mathematical Principle

    New State = Previous State - Expired Contribution + New Contribution

Not every algorithm supports this exact formula.

Determine the correct incremental relationship before implementing state updates.

## 5. Incremental Algorithm Categories

| Category | Examples | Optimization |
|---|---|---|
| Rolling aggregates | Mean, sum, count | Update previous aggregate |
| Rolling statistics | Variance, covariance | Maintain sufficient statistics |
| Exponential statistics | EMA, EWMA | Recursive updates |
| Market activity | Trade count, intensity | Update event counters/windows |
| Order-book metrics | Liquidity, imbalance | Process changed levels |
| Liquidity dynamics | Churn, replenishment | Update affected state |
| Market impact | Price response estimates | Maintain relevant observations |
| Feature dependencies | Shared intermediate statistics | Recompute affected outputs |
| Online models | Supported recursive estimators | Update model state incrementally |
| Regime estimation | HMM filtering | Update probabilities as observations arrive |

Incremental complexity depends on the specific algorithm.

Do not assume every statistical estimator supports O(1) updates.

## 6. Stateful Component Contracts

Incremental components must define:

| Contract | Requirement |
|---|---|
| Input | Accepted events and semantic requirements |
| State | Persisted values and invariants |
| Update | How new events modify state |
| Output | Current computed result |
| Trigger | When updates occur |
| Warm-up | When outputs become valid |
| Ordering | Required event sequence |
| Reset | How state is cleared |
| Recovery | Behavior after data gaps |
| Numerical policy | Precision and error tolerance |

### Conceptual Interface

```rust
trait IncrementalFeature {
    type Input;
    type Output;
    type Error;

    fn reset(&mut self);

    fn update(
        &mut self,
        input: &Self::Input,
    ) -> Result<(), Self::Error>;

    fn output(&self) -> Option<&Self::Output>;
}
```

This is an illustrative interface, not a mandatory universal trait.

Use existing MarketForge component contracts when available.

An implementation may expose output by value when that better suits its data representation.

## 7. Order-Book Incremental Processing

Order-book reconstruction is naturally incremental.

### Avoid

Rebuilding the entire book after every depth update.

### Prefer

    Incoming Book Delta
            |
            v
    Validate Sequence
            |
            v
    Identify Changed Levels
            |
            v
    Update Affected Book State
            |
            v
    Update Dependent Features
            |
            v
    Publish Current State

### Candidate Incremental Metrics

- Total bid/ask liquidity.
- Best bid/ask.
- Spread.
- Depth imbalance.
- Per-level liquidity changes.
- Liquidity replenishment.
- Near-touch churn.
- Level birth/death.
- Order-flow imbalance.

### Requirements

- Respect exchange-specific snapshot/delta semantics.
- Preserve correct event sequencing.
- Handle insertions and deletions.
- Maintain book-state invariants.
- Avoid partial-state corruption.
- Define recovery after sequence gaps.
- Invalidate dependent features when necessary.
- Reconstruct reference-equivalent state.

An update affecting one level may require updating several dependent aggregates.

Do not assume every book-derived feature can be updated in constant time.

## 8. Rolling Windows

Support rolling calculations without repeatedly scanning complete windows.

### Window Types

- Fixed observation count.
- Event-time duration.
- Receive-time duration.
- Volume-based window.
- Event-triggered window.

### Requirements

1. Define window inclusion/exclusion boundaries.
2. Maintain expiration state.
3. Remove expired contributions correctly.
4. Preserve timestamp semantics.
5. Handle multiple expirations per event.
6. Account for out-of-order timestamps.
7. Define warm-up and empty-window behavior.
8. Prevent unbounded state growth.

Time-window expiration may remove multiple observations in one update.

Such algorithms may provide amortized O(1) behavior while individual updates take longer.

Do not claim worst-case O(1) without proof.

## 9. Numerical Stability

Incremental calculations can accumulate numerical error.

Potential problems include:

- Floating-point cancellation.
- Accumulated rounding error.
- Overflow.
- Underflow.
- Catastrophic cancellation.
- Negative variance caused by rounding.
- Long-running state drift.

### Requirements

- Choose suitable numerical representations.
- Prefer numerically stable update formulas.
- Use fixed-point arithmetic where appropriate for exact financial quantities.
- Evaluate compensated summation when justified.
- Support controlled recalculation or state rebasing where necessary.
- Define accepted numerical tolerances.
- Test long-running update sequences.
- Validate extreme values and boundary conditions.

Do not sacrifice correctness for an O(1) update formula.

Some algorithms should retain periodic full recalculation to control drift.

## 10. Dependency-Aware Recalculation

A component graph may contain multiple features sharing intermediate calculations.

Example:

    Order Book
        |
        v
    Liquidity State
        |
        +── Depth Imbalance
        +── Liquidity Churn
        +── Absorption
        +── Market Impact

Avoid computing the same expensive intermediate state independently for each feature.

### Requirements

- Identify shared dependencies.
- Define ownership of shared computational state.
- Recompute only affected outputs.
- Preserve dependency ordering.
- Avoid unnecessary global invalidation.
- Track state freshness where necessary.
- Prevent stale dependencies from producing apparently valid outputs.

The Pipeline Builder may optimize shared computations when component contracts permit it.

Do not introduce a generic caching framework unless existing requirements justify it.

## 11. Event Ordering and Multiple Inputs

Some features depend on multiple event streams.

Example:

    Trades ─────┐
                ├── Absorption Detector
    Book Deltas ┘

Define:

- Which events trigger updates.
- Which state is retained between events.
- Whether event time or arrival time controls ordering.
- How missing or delayed inputs are handled.
- How stale state is detected.
- Whether synchronization or buffering is required.

Do not infer a total chronological ordering from timestamps unless the input contract guarantees it.

### Important

An incremental algorithm is only correct relative to its specified event semantics.

Trades and depth updates may arrive through separate feeds with different publication behavior.

Do not silently treat arrival order as exchange execution order.

## 12. Recovery and State Invalidation

Incremental algorithms depend on previous valid state.

A missing update may invalidate future results.

### Recovery Workflow

    Process Valid Events
            |
            v
    Detect Invalid Sequence / Gap
            |
            v
    Invalidate Affected State
            |
            v
    Restore Required Reference State
            |
            v
    Reinitialize Dependent Features
            |
            v
    Reestablish Validity / Warm-up
            |
            v
    Resume Incremental Updates

### Requirements

- Explicit state validity tracking.
- Defined reset semantics.
- Correct snapshot initialization.
- Dependency-aware invalidation.
- No silent continuation from corrupted state.
- Deterministic recovery where applicable.
- Tests covering repeated recovery cycles.

Not every feature requires complete reset after every gap.

Recovery requirements depend on the component's state dependencies and data guarantees.

## 13. Reference Implementations

Prefer maintaining a straightforward correctness-first implementation when practical.

Example:

    Feature Contract
          |
          +── Reference Implementation
          |
          +── Incremental Implementation
          |
          v
    Differential Testing
          |
          v
    Conformance Validation
          |
          v
    Performance Benchmarking

### Differential Testing

For identical valid inputs:

1. Run the reference implementation.
2. Run the incremental implementation.
3. Compare outputs at defined observation points.
4. Verify internal invariants where accessible.
5. Repeat across realistic and adversarial workloads.

Use exact equality where appropriate.

Use defined numerical tolerances where floating-point differences are expected.

## 14. Correctness Testing

Test:

- Empty state.
- First observation.
- Warm-up completion.
- Full rolling windows.
- Window expiration.
- Repeated identical updates.
- Large bursts.
- Missing events.
- Duplicate events.
- Out-of-order events.
- Sequence gaps.
- Snapshot initialization.
- Recovery and reset.
- Extreme numeric values.
- Long-running numerical drift.
- Multiple dependent feature updates.

Include randomized and property-based tests where beneficial.

Optimized state must remain consistent with the component's declared semantics.

## 15. Performance Validation

### Metrics

- CPU cycles per update.
- Instructions per update.
- Updates per second.
- p50/p99/p99.9 latency.
- Maximum observed latency.
- Memory usage.
- Allocation behavior.
- Cache misses where relevant.
- Initialization cost.
- Recovery cost.

### Benchmark Requirements

1. Establish reference performance.
2. Use identical input workloads.
3. Compare optimized release builds.
4. Separate initialization from steady-state measurements.
5. Test small and large state sizes.
6. Include realistic market-data bursts.
7. Test long-running execution.
8. Measure worst-case behavior where relevant.
9. Verify correctness before comparing performance.
10. Retain the optimization only when justified.

### Complexity Documentation

Document:

- Initialization complexity.
- Per-update worst-case complexity.
- Amortized complexity where applicable.
- Memory complexity.
- Recovery complexity.

Avoid unsupported claims of constant-time execution.

## 16. Component Architecture Integration

MarketForge may provide multiple implementations behind a common contract.

Example:

    RollingVariance Contract
             |
             +── ReferenceVariance
             +── IncrementalVariance
             |
             v
    Conformance Testing
             |
             v
    Performance Benchmarking
             |
             v
    Static Pipeline Builder

### Builder Responsibilities

- Resolve compatible implementations.
- Preserve execution and dependency semantics.
- Select validated implementations.
- Generate static component composition.
- Avoid redundant recomputation where contracts permit.
- Record implementation versions and parameters.

### Optuna Integration

When validated alternatives exist, Optuna may benchmark:

- Reference vs incremental implementations.
- Alternative incremental algorithms.
- Recalculation intervals used for numerical correction.
- Compatible update strategies.
- Shared intermediate computation strategies.

Optimization must preserve the intended feature definition.

Changing statistical lookback periods, event semantics, or model behavior is not a pure execution optimization.

## 17. Implementation Workflow

When activated:

1. Inspect the existing algorithm and component contract.
2. Identify repeated computation.
3. Establish a correctness-first reference.
4. Determine whether an equivalent incremental formulation exists.
5. Identify minimal sufficient state.
6. Define update, expiration, and reset behavior.
7. Analyze numerical stability.
8. Implement incremental updates.
9. Preserve existing public interfaces.
10. Add differential and property-based tests.
11. Validate gap handling and recovery.
12. Benchmark against the reference.
13. Document computational complexity.
14. Retain the implementation only when justified.

Prefer targeted algorithmic improvements over broad architectural rewrites.

## 18. Prohibited Patterns

Avoid:

- Recalculating complete windows unnecessarily.
- Maintaining redundant state without justification.
- Assuming all incremental updates are O(1).
- Ignoring numerical drift.
- Silently accepting missing sequence updates.
- Continuing computation from invalid state.
- Introducing unbounded historical state.
- Changing event-ordering semantics.
- Treating all quantity decreases as cancellations.
- Changing statistical definitions for speed.
- Introducing complex caching without measured benefits.
- Replacing clear reference implementations without correctness tests.
- Using unsafe Rust solely for algorithmic shortcuts.
- Optimizing synthetic workloads while degrading realistic performance.

## 19. Completion Criteria

An incremental optimization is complete when:

- The original component contract remains satisfied.
- The incremental formulation is documented.
- State invariants are defined.
- Warm-up and reset behavior are correct.
- Recovery semantics are preserved.
- Numerical stability has been evaluated.
- Differential tests pass.
- Computational complexity is documented.
- Performance is measured against the reference.
- Existing project conventions remain intact.

## Architectural Decision

Incremental algorithms are an **optional, demand-driven optimization capability** for MarketForge components.

Prefer incremental computation for high-frequency, stateful processing when it provides meaningful performance benefits without compromising correctness.

Maintain reference implementations where useful for numerical and behavioral validation.

The Component SDK should support explicit state, update, validity, and recovery contracts.

The static Pipeline Builder should compose validated incremental implementations without introducing unnecessary runtime dispatch or redundant computation.

**Goal:** Minimize work performed per market event by updating only affected computational state while preserving mathematical correctness and research-to-live consistency.

## References

- Rust Collections:
  https://doc.rust-lang.org/std/collections/

- Rust VecDeque:
  https://doc.rust-lang.org/std/collections/struct.VecDeque.html

- Rust Ownership and Borrowing:
  https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html

- Rust Numerical Operations:
  https://doc.rust-lang.org/std/primitive.f64.html

- Rust Conditional Compilation:
  https://doc.rust-lang.org/reference/conditional-compilation.html
