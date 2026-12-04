# Differential Testing

## 1. Purpose

Verify behavioral equivalence between implementations, algorithms,
or execution strategies satisfying the same authoritative contract.

Use differential testing when an independently implemented reference
can establish expected behavior more effectively than manually
enumerating individual outputs.

Differential agreement does not independently prove correctness.

## 2. Applicable Scenarios

| Reference | Candidate |
|---|---|
| Straightforward parser | Specialized byte-oriented parser |
| Tree-based order book | Dense or hybrid order book |
| Full mathematical recalculation | Incremental algorithm |
| Sequential processing | Parallel processing |
| Batch feature calculation | Streaming feature calculation |
| Existing implementation | Refactored implementation |
| Single-threaded pipeline | Multi-threaded pipeline |
| High-precision calculation | Optimized floating-point calculation |

Compare implementations only when their contracts and applicable
assumptions are compatible.

## 3. Reference Implementation

Prefer a reference implementation that is:

- Simple to understand.
- Independently implemented.
- Explicit about mathematical and behavioral assumptions.
- Validated against independently established expectations.
- Free from unnecessary optimization.
- Suitable for small, deterministic workloads.

The reference implementation does not need production-level
computational efficiency.

Avoid sharing the algorithm under verification between the
reference and candidate.

Shared data types and unrelated infrastructure are acceptable
when they do not compromise reference independence.

Do not automatically treat the existing implementation as correct.

An existing implementation may serve as a regression baseline,
but preserving its behavior does not establish mathematical
or contractual correctness.

## 4. Verification Model

~~~text
               Identical inputs
                      |
           +----------+----------+
           |                     |
           v                     v
       Reference              Candidate
           |                     |
           v                     v
      Observations           Observations
           |                     |
           +----------+----------+
                      |
                      v
              Compare behavior
~~~

Both implementations receive equivalent:

- Input observations.
- Initial state.
- Parameters.
- Numerical assumptions.
- Timestamp semantics.
- Applicable lifecycle operations.

Compare behavior through authoritative observable interfaces.

## 5. Comparison Dimensions

Select dimensions required by the contract.

| Dimension | Comparison |
|---|---|
| Values | Exact or appropriately bounded numerical equivalence |
| State | Equivalent observable component state |
| Events | Equivalent emitted observations |
| Ordering | Required event and output ordering |
| Identity | Preserved instrument, stream, and event identities |
| Timing | Equivalent logical timestamp and triggering semantics |
| Errors | Compatible rejection and failure behavior |
| Validity | Equivalent initialized, unavailable, or invalid states |
| Lifecycle | Equivalent supported state transitions |
| Completeness | No unexpected missing or additional outputs |

Do not require identical internal representations.

Compare resource consumption separately unless it is an explicit
behavioral contract.

## 6. Event-Level Equivalence

For stateful components, compare observations after each relevant
input event or logical transaction.

Do not rely exclusively on final-state comparisons.

Two implementations may reach the same final state despite
producing different intermediate outputs.

This is particularly dangerous when intermediate outputs are
consumed by features, strategies, or execution components.

Illustrative Rust example:

~~~rust
#[test]
fn optimized_book_matches_reference() {
    let events = representative_book_events();

    let mut reference = ReferenceBook::new();
    let mut candidate = OptimizedBook::new();

    for (index, event) in events.iter().enumerate() {
        let expected = reference.apply(event).unwrap();
        let actual = candidate.apply(event).unwrap();

        assert_eq!(
            actual,
            expected,
            "output divergence at event {index}",
        );

        assert_eq!(
            candidate.best_bid(),
            reference.best_bid(),
            "best-bid divergence at event {index}",
        );

        assert_eq!(
            candidate.best_ask(),
            reference.best_ask(),
            "best-ask divergence at event {index}",
        );

        assert_eq!(
            candidate.snapshot(),
            reference.snapshot(),
            "state divergence at event {index}",
        );
    }
}
~~~

Adapt comparisons to the actual component contract.

For large workloads, compare inexpensive observations continuously
and perform complete state comparisons at meaningful checkpoints
when sufficient for the required guarantee.

## 7. Numerical Differential Testing

Compare numerical implementations using the guarantees established
by their mathematical contracts.

Use exact equality for exact representations.

For approximate floating-point results, use justified absolute,
relative, or domain-specific error bounds.

Illustrative comparison:

~~~text
absolute_error = |actual - expected|

allowed_error = absolute_tolerance
              + relative_tolerance * |expected|
~~~

The tolerance policy must be appropriate for the numerical method
and the downstream use of its outputs.

Handle non-finite values, missing observations, and invalid
numerical states explicitly.

Do not silently treat NaN, infinity, or unavailable values
as ordinary numerical differences.

Do not increase tolerances merely to accommodate failing tests.

Where applicable, evaluate:

- Maximum observed error.
- Accumulated numerical drift.
- Error distribution.
- Stability across different input magnitudes.
- Behavior near zero.
- Behavior near numerical limits.

## 8. Incremental Algorithm Verification

Compare incremental algorithms against straightforward
recalculation over the authoritative input history.

Examples:

| Incremental Algorithm | Reference |
|---|---|
| Rolling mean | Sum of the current window divided by its size |
| Rolling variance | Independent variance calculation over the window |
| Order-flow imbalance | Direct calculation over relevant observations |
| Rolling entropy | Reconstructed distribution and entropy calculation |
| Incremental order book | Straightforward map-based reconstruction |

Illustrative Python example:

~~~python
def test_incremental_rolling_mean():
    values = [10.0, 12.0, 8.0, 15.0, 9.0, 11.0]
    window_size = 3

    candidate = RollingMean(window_size)

    for index, value in enumerate(values):
        actual = candidate.update(value)

        if index + 1 < window_size:
            assert actual is None
            continue

        window = values[index + 1 - window_size : index + 1]
        expected = math.fsum(window) / window_size

        assert math.isclose(
            actual,
            expected,
            rel_tol=1e-12,
            abs_tol=1e-12,
        ), f"divergence at observation {index}"
~~~

This example assumes that the component emits no value until
the complete window is available.

The tolerance is illustrative and must be justified for the
actual numerical contract.

Include relevant initialization, eviction, reset, and long-running
stability cases.

## 9. Historical & Streaming Equivalence

When batch and streaming implementations represent the same
mathematical or processing definition, verify equivalent outputs
under equivalent information availability.

Control:

- Input ordering.
- Event timestamps and availability timestamps.
- Window boundaries.
- Warm-up requirements.
- Bootstrap state.
- Missing observations.
- Output triggering conditions.
- Reset and recovery behavior.

A historical implementation must not consume future observations
that would be unavailable to the streaming implementation.

Do not introduce sorting, interpolation, or complete-dataset
statistics that violate the applicable causal contract.

Align outputs by their authoritative observation identities
and triggering boundaries.

Do not compare outputs solely by array position when their
emission schedules may differ.

Differences caused by unavailable exchange latency information
must be identified rather than silently interpreted as
implementation defects or equivalence.

## 10. Sequential & Parallel Equivalence

Verify that supported execution strategies preserve the
required observable behavior.

Useful comparisons include:

- Single worker versus multiple workers.
- Sequential versus partitioned processing.
- Different partition boundaries.
- Different batch sizes.
- Different supported execution topologies.

Verify applicable:

- Event ordering.
- Event completeness.
- Duplicate prevention.
- Partition continuity.
- Stateful reconstruction.
- Causal correctness.
- Numerical equivalence.
- Error propagation.

Do not require byte-identical physical output when the contract
permits different file layouts, compression, or partitioning.

Compare logical data separately from physical representation.

Differences in floating-point reduction order must satisfy
the numerical contract rather than being ignored.

## 11. Input Selection

Begin with small, deterministic examples.

Expand coverage using representative:

- Empty inputs.
- Single observations.
- Repeated values.
- Boundary values.
- State transitions.
- Irregular event arrival patterns.
- Equal timestamps.
- Missing and invalid observations.
- Numerical extremes.
- Previously observed defects.

Use generated or recorded sequences when ordinary examples
cannot establish sufficient confidence.

Do not introduce large replay workloads merely because
differential testing supports them.

## 12. Generated Differential Testing

Generated inputs can expose divergences that manually constructed
cases fail to anticipate.

When using generated sequences:

- Preserve applicable input constraints.
- Record reproducible seeds.
- Compare observable behavior at relevant boundaries.
- Retain the smallest useful failing input.
- Convert important discovered defects into regression cases.

Prefer bounded generated workloads during ordinary verification.

Sustained randomized campaigns require a justified verification
scope.

## 13. Failure & Error Equivalence

Compare invalid-input behavior when both implementations claim
the same rejection and recovery guarantees.

Verify whether:

- The operation succeeds or fails.
- The error category satisfies the contract.
- Invalid input produces prohibited outputs.
- State remains valid or becomes explicitly invalid.
- Subsequent valid operations behave correctly.

Do not require identical error wording or internal failure
mechanisms unless explicitly required.

A candidate must not silently accept invalid input merely
because the resulting output resembles the reference.

## 14. Divergence Investigation

When implementations disagree:

1. Identify the first meaningful divergence.
2. Record the input and preceding state.
3. Establish whether both implementations received equivalent inputs.
4. Reduce the sequence to a minimal reproducible case.
5. Consult the authoritative contract.
6. Determine which implementation is incorrect.
7. Correct the authorized implementation.
8. Preserve a focused regression test.

Do not assume the candidate is always responsible.

Do not modify the reference or comparison mechanism solely
to obtain passing results.

If disagreement reveals an ambiguous contract, report the
ambiguity rather than selecting behavior arbitrarily.

## 15. Performance Relationship

Establish behavioral correctness before comparing performance.

~~~text
Reference correctness
          |
Candidate conformance
          |
Differential equivalence
          |
Performance comparison
~~~

Differential test execution time is not a reliable benchmark.

Assertions, state extraction, diagnostic output, and reference
execution may dominate the measured duration.

Use dedicated performance verification to establish latency,
throughput, allocation, and resource improvements.

Do not introduce differential comparison machinery into production
hot paths unless explicitly required.

## 16. Test Infrastructure

Prefer ordinary language constructs:

- Shared test functions.
- Generic functions.
- Parameterized inputs.
- Small reference implementations.
- Explicit comparison helpers.

Keep reference algorithms in test or research code unless they
have an independently justified production responsibility.

Do not introduce dynamic dispatch, runtime component registries,
or additional production interfaces solely to support differential
testing.

Introduce broader comparison infrastructure only when actual
repeated use justifies it.

## 17. Reporting

Report the relevant comparison scope:

- Reference and candidate identities.
- Implementation revisions.
- Tested parameters and configurations.
- Input scenarios or observation counts.
- Comparison dimensions.
- Numerical tolerance policy, where applicable.
- Detected divergences.
- Unverified behavior.

Distinguish behavioral equivalence from independently established
correctness.

Reuse existing task reports instead of creating a separate
differential-testing reporting system.

## Core Principle

Compare optimized implementations against understandable,
independently validated references.

Preserve observable behavior while allowing internal algorithms,
representations, and execution strategies to evolve freely.
