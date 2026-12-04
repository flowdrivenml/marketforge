# Incremental Algorithms & Selective Computation

## 1. Objective

Minimize redundant computation by updating affected algorithmic state
instead of repeatedly recalculating complete results.

Preserve mathematical correctness, financial semantics, temporal
validity, and component contracts.

Update what changed; preserve what remains valid.

## 2. Algorithm Selection

| Algorithm Category | Incremental Approach |
|---|---|
| Rolling aggregates | Add new contributions and remove expired contributions |
| Rolling statistics | Maintain sufficient statistics |
| Exponential statistics | Apply recursive update equations |
| Order-book metrics | Update affected levels and dependent aggregates |
| Liquidity dynamics | Maintain level transitions and relevant history |
| Event intensity | Maintain rolling event populations |
| Extrema | Maintain appropriate monotonic or ordered structures |
| Feature dependencies | Recompute only affected intermediate values |
| Online estimation | Update estimator state recursively |
| Regime estimation | Incrementally update filtering probabilities |

Not every algorithm supports efficient incremental computation.

Prefer straightforward reference implementations when additional state
complexity is not justified.

## 3. Incremental Formulation

Establish the mathematical relationship between previous state,
new observations, expired observations, and resulting outputs.

For an additive rolling statistic:

\[
S_t = S_{t-1} + x_t - x_{t-N}
\]

This formulation applies after the window becomes full.

An illustrative fixed-count rolling mean:

~~~rust
use std::collections::VecDeque;
use std::num::NonZeroUsize;

struct RollingMean {
    values: VecDeque<f64>,
    sum: f64,
    window: NonZeroUsize,
}

impl RollingMean {
    fn new(window: NonZeroUsize) -> Self {
        Self {
            values: VecDeque::with_capacity(window.get()),
            sum: 0.0,
            window,
        }
    }

    fn update(&mut self, value: f64) -> Option<f64> {
        if self.values.len() == self.window.get() {
            if let Some(oldest) = self.values.pop_front() {
                self.sum -= oldest;
            }
        }

        self.values.push_back(value);
        self.sum += value;

        if self.values.len() == self.window.get() {
            Some(self.sum / self.window.get() as f64)
        } else {
            None
        }
    }
}
~~~

This example illustrates constant-time aggregate maintenance and
full-window warmup semantics.

It assumes validated inputs and arithmetic that remains finite.
It does not independently address accumulated numerical error,
allocation failure, invalidation, or recovery.

Production implementations must satisfy their actual numerical
and lifecycle contracts.

Do not assume that every statistical estimator supports additive
removal and insertion.

## 4. Computational Complexity

Document applicable complexity:

| Phase | Complexity |
|---|---|
| Initialization | Initial state construction |
| Update | Processing one observation or event |
| Expiration | Removal of outdated contributions |
| Output | Producing the current result |
| Recovery | Restoring valid computational state |
| Memory | Retained state and temporary storage |

Distinguish worst-case, amortized, and expected complexity.

For example, a time-window algorithm may expire multiple observations
during a single event. Its total expiration work may be amortized
constant time without providing worst-case constant-time updates.

Do not confuse constant-time lookup with constant-time processing.

Account for output construction, dependency updates, numerical
correction, and state maintenance when describing total complexity.

## 5. Stateful Component Contracts

Establish the minimum sufficient state required for equivalent
incremental computation.

| Contract | Required Definition |
|---|---|
| Input | Accepted observations and semantic requirements |
| State | Retained quantities and invariants |
| Trigger | Conditions causing an update |
| Update | State-transition procedure |
| Expiration | Removal of obsolete contributions |
| Output | Computed result and availability |
| Warmup | Conditions establishing valid output |
| Ordering | Required observation sequence |
| Reset | State initialization or invalidation |
| Recovery | Restoration following missing or invalid information |
| Numerical policy | Precision, stability, and permitted error |

Use existing component interfaces.

Do not introduce a universal incremental-computation trait,
generic state manager, or execution framework solely to apply
this reference.

Maintain only state required by the methodology and its guarantees.

## 6. Rolling Windows

Common window domains include:

- Observation count.
- Event-time duration.
- Reception-time duration.
- Executed volume.
- Event-triggered populations.

For each window, define:

- Inclusion and exclusion boundaries.
- Observation identity and ordering.
- Expiration conditions.
- Whether expiration requires incoming events or independent triggers.
- Warmup and empty-window behavior.
- Missing and delayed observation handling.
- Maximum retained population where required.
- Capacity exhaustion and recovery.

Do not silently substitute observation-count windows for time windows
or alter window populations to simplify implementation.

Use appropriate structures:

| Requirement | Candidate Structure |
|---|---|
| Fixed-count FIFO window | Ring buffer or `VecDeque` |
| Ordered time-window expiration | Deque |
| Rolling minimum or maximum | Monotonic deque |
| Arbitrary ordered insertion | Ordered structure |
| Rolling quantiles | Exact or explicitly approved approximate estimator |
| Recursive exponential statistics | Minimal sufficient recursive state |

A FIFO structure is appropriate only when the ordering contract
permits it.

Approximate estimators must not replace exact methods without
authorization of the changed numerical contract.

## 7. Order-Book Incremental Processing

Process accepted changes rather than reconstructing the entire
order book after every observation.

~~~text
Incoming depth event
        |
        v
Validate event and sequence
        |
        v
Identify affected levels
        |
        v
Update authoritative book state
        |
        v
Update affected aggregates
        |
        v
Evaluate dependent outputs
~~~

Candidate incremental quantities include:

- Total bid and ask liquidity.
- Best bid, best ask, and spread.
- Depth imbalance.
- Per-level quantity changes.
- Liquidity replenishment.
- Near-touch churn.
- Level birth and death.
- Order-flow imbalance.

Where an aggregate depends on level quantities, retain or obtain
the previous value before applying the accepted change.

Distinguish insertion, replacement, relative adjustment, and removal.

Do not interpret every quantity decrease as cancellation. Executions,
replacements, feed boundaries, and source-specific semantics may
produce similar observations.

### Moving Spatial Boundaries

Features defined relative to the best bid, best ask, midpoint,
or top-N levels may change even when most individual levels remain
untouched.

Account for:

- Changes to reference prices.
- Levels entering or leaving the selected population.
- Changes in level ordering.
- Shifting distance-based weights.
- Snapshot replacement and reconstruction boundaries.

A single level update may affect several aggregates or invalidate
a complete spatial calculation.

Do not claim constant-time feature updates without accounting for
these dependencies.

## 8. Numerical Stability

Incremental computation can accumulate numerical error over
long-running execution.

Relevant failure modes include:

- Floating-point cancellation.
- Accumulated rounding error.
- Overflow and underflow.
- Loss of significance.
- Negative variance caused by rounding.
- Recursive-state divergence.

Prefer numerically stable update formulas.

For rolling variance and covariance, evaluate stable insertion
and removal formulas rather than relying unconditionally on
differences of large squared quantities.

Welford-style insertion alone does not establish a correct
rolling-window removal algorithm.

Consider where justified:

- Compensated summation.
- Checked arithmetic.
- Suitable exact or fixed-point representations.
- Stable recursive estimators.
- Controlled full recalculation.
- Periodic numerical rebasing.

Define tolerances according to the computational contract.

Do not introduce arbitrary clipping, epsilon values, or silent
corrections to conceal numerical instability.

Periodic recalculation must preserve the observation population
and mathematical definition.

Account for its effect on tail latency.

## 9. Dependency-Aware Recalculation

Identify expensive intermediate computations shared by multiple
dependent outputs.

~~~text
Order-book state
       |
       v
Shared liquidity aggregate
       |
       +-- Depth imbalance
       +-- Liquidity distribution
       +-- Other compatible consumers
~~~

Reuse intermediate results only when their semantics are equivalent.

Verify agreement in:

- Observation population.
- Update triggers.
- Window definitions.
- Numerical representation.
- State validity.
- Output availability.
- Configuration parameters.

Similar feature names do not establish equivalent intermediate
computations.

Define authoritative ownership, freshness, and invalidation
behavior for shared state.

Recompute affected outputs only when their dependencies require it.

Do not introduce generic caching infrastructure or automatic graph
optimization without a concrete architectural requirement.

## 10. Multiple Inputs & Event Semantics

Incremental algorithms may consume several independent inputs.

~~~text
Trades --------+
               +--> Stateful feature
Depth updates -+
~~~

Define:

- Which input events trigger computation.
- Which state is retained between updates.
- Required ordering and synchronization.
- How delayed, duplicated, or missing observations are handled.
- How input freshness affects output validity.
- Whether buffering or temporal alignment is necessary.

Distinguish exchange event time, arrival order, and information
availability.

Do not silently interpret independent trade and depth arrival
sequences as an authoritative exchange execution sequence.

Batching, coalescing, or skipping intermediate updates is permitted
only when the resulting computation satisfies the original contract.

For example, preserving final book state does not necessarily
preserve liquidity churn, level lifetime, or event-intensity features.

## 11. Invalidation & Recovery

Incremental state depends on the validity of retained information.

~~~text
Detect invalid input or sequence gap
              |
              v
Invalidate affected state
              |
              v
Restore available authoritative state
              |
              v
Reinitialize affected calculations
              |
              v
Reestablish required warmup and validity
~~~

Determine recovery requirements from actual state dependencies.

Some features may recover immediately from a valid snapshot.
Others require additional historical observations or a new
warmup period.

A reconstructed book does not independently restore historical
feature state or missing market observations.

Preserve validity information throughout dependent computation.

Do not:

- Continue silently from corrupted state.
- Publish stale values as current valid outputs.
- Reset unaffected state unnecessarily.
- Assume every feature has identical recovery requirements.
- Treat missing input as zero without methodological justification.

Checkpoint restoration must preserve the relevant state,
configuration, and temporal boundary.

## 12. Reference Implementations

Maintain a straightforward correctness-first implementation
where practical.

~~~text
Approved mathematical contract
              |
       +------+------+
       |             |
       v             v
Full calculation   Incremental calculation
       |             |
       +------+------+
              |
              v
     Differential verification
~~~

The reference implementation should be sufficiently independent
to detect errors in the optimized formulation.

Do not reproduce the same potentially incorrect update logic
in both implementations.

Compare outputs at equivalent observation points, including
warmup, expiration, reset, invalidation, and recovery.

Use exact equality where required and justified numerical
tolerances where permitted.

Resolve disagreements against the approved methodology rather
than assuming either implementation is automatically correct.

## 13. Correctness Verification

Select relevant checks:

| Category | Verification |
|---|---|
| Initialization | Empty state and first observation |
| Warmup | Output availability before and after readiness |
| Windows | Inclusion boundaries and multiple expirations |
| State | Internal invariants and aggregate consistency |
| Ordering | Duplicate, delayed, and out-of-order observations |
| Spatial behavior | Changes to best prices and selected level populations |
| Numerical stability | Extreme values and long-running drift |
| Recovery | Gaps, snapshots, invalidation, and repeated resets |
| Differential tests | Reference-equivalent outputs |
| Dependency behavior | Shared-state freshness and affected outputs |

Use randomized and property-based tests where beneficial.

Test long sequences rather than only short isolated examples.

Where applicable, verify that deterministic replay produces
equivalent results across repeated executions and permitted
input chunking arrangements.

Only require chunking equivalence when batch boundaries are
not part of the mathematical semantics.

## 14. Performance Verification

Measure relevant:

- CPU cycles and instructions per update.
- Latency distribution, including p99 and p99.9.
- Maximum observed latency.
- Sustained throughput.
- Memory usage and allocation behavior.
- Initialization, correction, and recovery costs.
- Expiration and invalidation overhead.

Benchmark realistic event distributions, state sizes, and
burst conditions.

Include difficult cases such as:

- Large expiration batches.
- Rapid changes to spatial boundaries.
- Periodic numerical recalculation.
- Snapshot restoration.
- Simultaneous dependent-feature updates.

Compare equivalent mathematical behavior using comparable
release builds.

Do not report maximum observed latency as a proven worst-case bound.

An improvement in average processing cost is insufficient when
occasional expensive updates violate the required latency profile.

Follow mandatory testing requirements.

## 15. Component Integration & Autotuning

Where supported by Workshop, maintain independently validated
implementations behind compatible component contracts.

The Builder may select a compatible incremental implementation
during static pipeline construction.

Autotuning may compare:

- Alternative equivalent algorithms.
- State representations.
- Numerical recalculation intervals.
- Compatible shared-computation strategies.
- Equivalent update mechanisms.

Changing lookback windows, feature definitions, event populations,
or financial interpretation constitutes methodological optimization,
not merely execution optimization.

Only compare implementation alternatives preserving the intended
contract and numerical acceptance requirements.

Do not independently introduce new Builder, SDK, caching,
or tuning infrastructure.

## 16. References

- Rust collections: https://doc.rust-lang.org/std/collections/
- Rust `VecDeque`: https://doc.rust-lang.org/std/collections/struct.VecDeque.html
- Rust floating-point operations: https://doc.rust-lang.org/std/primitive.f64.html

## Core Principle

Maintain the minimum sufficient valid state, update only affected
quantities, and eliminate redundant computation without changing
the underlying mathematical methodology.

Evaluate computational efficiency together with numerical stability,
temporal correctness, recovery behavior, and tail latency.
