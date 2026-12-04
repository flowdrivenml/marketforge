# Generative Testing

## 1. Purpose

Discover correctness defects through systematically generated inputs,
operation sequences, and malformed observations.

Use generative testing to explore behavior beyond manually selected
examples while preserving reproducibility and meaningful assertions.

Generated input volume is not a substitute for verification quality.

## 2. Testing Techniques

| Technique | Purpose |
|---|---|
| Generated example testing | Explore representative input combinations |
| Property-based testing | Verify invariants across generated inputs |
| Differential generation | Discover divergence between implementations |
| Stateful generation | Explore sequences of dependent operations |
| Fuzz testing | Discover crashes, hangs, and invalid input handling |
| Shrinking | Reduce failures to minimal reproducible examples |

Select techniques according to the affected behavior and risk.

Do not require every technique for every component.

## 3. Input Domains

Establish the authoritative input domain before generating cases.

Identify applicable:

- Supported types and schemas.
- Numerical ranges.
- Parameter constraints.
- Valid state transitions.
- Ordering requirements.
- Protocol restrictions.
- Resource limits.
- Invalid input categories.

Distinguish valid-input generation from invalid-input generation.

Valid generated inputs should satisfy the component's preconditions.

Invalid generated inputs should deliberately violate identifiable
requirements rather than introduce arbitrary inconsistencies.

## 4. Generated Example Testing

Generate multiple representative cases around independently
established expected behavior.

Illustrative Rust example:

~~~rust
#[test]
fn absolute_updates_replace_quantities() {
    for initial in [1, 10, 100, 1_000] {
        for replacement in [1, 5, 50, 500] {
            let mut book = test_book();

            book.apply_bid(100, initial).unwrap();
            book.apply_bid(100, replacement).unwrap();

            assert_eq!(
                book.bid_quantity(100),
                Some(replacement),
                "initial={initial}, replacement={replacement}",
            );
        }
    }
}
~~~

This example assumes absolute update semantics.

Ordinary loops and deterministic combinations are sufficient for
many generated tests.

Do not introduce a property-testing dependency when simple language
constructs establish the required guarantee.

## 5. Property-Based Testing

Define properties that must hold across the applicable input domain.

Examples:

| Component | Possible Property |
|---|---|
| Order book | Bid and ask levels remain correctly ordered |
| Absolute update processor | Repeating an accepted update preserves level state |
| Serializer | Supported values survive serialization and deserialization |
| Rolling mean | Result remains within the current window's numerical bounds |
| Event merger | Output contains all accepted events exactly once |
| Configuration validator | Accepted configurations satisfy declared constraints |
| Price converter | Identity conversion preserves the authoritative value |

Properties must follow from the actual contract.

Do not assume universal properties that may be incompatible with
particular component definitions.

For example, order-book updates are generally not commutative.

Changing update order may legitimately change the resulting state.

## 6. Property-Based Testing Pattern

Use established testing tools when available and justified.

Illustrative Rust example using `proptest`:

~~~rust
proptest! {
    #[test]
    fn replacement_preserves_latest_quantity(
        initial in 1_u64..1_000_000,
        replacement in 1_u64..1_000_000,
    ) {
        let mut book = test_book();

        book.apply_bid(100, initial).unwrap();
        book.apply_bid(100, replacement).unwrap();

        prop_assert_eq!(
            book.bid_quantity(100),
            Some(replacement),
        );
    }
}
~~~

Illustrative Python example using Hypothesis:

~~~python
from hypothesis import given
from hypothesis import strategies as st


@given(
    initial=st.integers(min_value=1, max_value=1_000_000),
    replacement=st.integers(min_value=1, max_value=1_000_000),
)
def test_replacement_preserves_latest_quantity(
    initial: int,
    replacement: int,
):
    book = make_test_book()

    book.apply_bid(100, initial)
    book.apply_bid(100, replacement)

    assert book.bid_quantity(100) == replacement
~~~

These examples illustrate methodology rather than established
MarketForge dependencies or component APIs.

Inspect existing testing dependencies before introducing new tools.

## 7. Generator Design

Prefer generators that produce meaningful inputs directly.

For market-data components, applicable generated dimensions include:

- Prices and quantities.
- Tick and lot sizes.
- Timestamps.
- Sequence identifiers.
- Instrument identities.
- Event types.
- Snapshot and update combinations.
- Window lengths.
- Component capacities.
- Partition boundaries.

Include representative boundary values deliberately.

Uniform randomness alone may rarely produce important cases such as:

- Zero values.
- Maximum supported values.
- Numerical overflow boundaries.
- Equal timestamps.
- Empty inputs.
- Repeated updates.
- Sequence gaps.
- Capacity exhaustion.

Combine ordinary values with targeted boundary cases.

Avoid excessive filtering of generated inputs when their
constraints can be represented directly by the generator.

## 8. Invalid Input Generation

Construct invalid inputs by deliberately violating selected
requirements.

Prefer starting from a valid observation and introducing
a controlled mutation.

Examples:

| Valid Input | Mutation |
|---|---|
| JSON exchange message | Remove a required field |
| Decimal quantity | Introduce unsupported precision |
| Ordered event sequence | Introduce a timestamp regression |
| Valid snapshot | Introduce an invalid price level |
| Valid configuration | Exceed a declared capacity |
| Complete binary record | Truncate its final bytes |

Verify applicable:

- Correct rejection.
- Meaningful error classification.
- Absence of unintended outputs.
- State preservation or explicit invalidation.
- Resource cleanup.
- Subsequent recovery behavior.

An invalid input is not required to produce a particular error
unless that error is part of the authoritative contract.

## 9. Generated Differential Testing

Apply identical generated inputs to independently implemented
reference and candidate algorithms.

~~~text
Generated input sequence
           |
     +-----+-----+
     |           |
     v           v
 Reference    Candidate
     |           |
     +-----+-----+
           |
    Compare behavior
~~~

Useful applications include:

- Reference versus optimized parsers.
- Sparse versus dense order books.
- Full versus incremental calculations.
- Sequential versus parallel processing.
- Historical versus streaming feature implementations.

Compare at relevant observation boundaries.

Preserve applicable numerical tolerances, ordering semantics,
and lifecycle assumptions.

Record the first meaningful divergence.

Agreement between implementations does not prove that their
shared behavior is correct.

## 10. Stateful Generation

Generate sequences of operations when correctness depends on
previous state.

Illustrative order-book operations:

~~~text
Initialize snapshot
Insert bid
Insert ask
Replace quantity
Remove level
Apply sequence gap
Recover snapshot
Reset
~~~

Generate valid transitions according to the component's lifecycle.

Introduce invalid transitions deliberately in separate cases
when testing rejection behavior.

Verify applicable invariants after each operation.

Do not rely exclusively on final-state comparisons.

Where practical, maintain an independent simplified state model
and compare observable component behavior against it.

Keep the reference model simpler than the production implementation.

## 11. Metamorphic Generation

Apply controlled transformations to generated inputs and verify
the expected relationship between resulting outputs.

Examples:

- Translate numerical observations.
- Scale quantities within supported ranges.
- Change input chunk boundaries.
- Change supported partition counts.
- Permute order-independent observations.
- Append future observations to causal input sequences.

Verify only transformations permitted by the mathematical
and behavioral contract.

Preserve valid units, numerical ranges, timestamps, and state
dependencies.

Metamorphic properties may supplement independently calculated
expected outputs but should not replace them entirely.

## 12. Fuzz Testing

Use fuzz testing for input boundaries where malformed or unusual
inputs may expose implementation defects.

Priority candidates include:

- Specialized byte-oriented parsers.
- Exchange message decoders.
- Binary serialization formats.
- Archive and compressed-data readers.
- Configuration loaders.
- Numerical parsing.
- Unsafe Rust code and foreign-function boundaries.

Fuzz targets should be small, isolated, and inexpensive.

Useful failure conditions include:

- Unexpected panic or crash.
- Invalid memory access.
- Unexpected nontermination.
- Uncontrolled resource consumption.
- Violated parser invariants.
- Acceptance of explicitly prohibited inputs.
- Incorrect outputs for otherwise valid inputs.

Returning an ordinary parsing error is not itself a fuzzing failure.

Fuzzing cannot establish the absence of all defects.

## 13. Fuzzing Scope

Prefer in-process computational targets.

Avoid real network connections, production databases,
persistent production files, or external services.

Bound applicable:

- Input size.
- Allocation size.
- Execution duration.
- Recursion depth.
- Generated sequence length.
- Output volume.

Run sustained fuzzing campaigns only when explicitly requested
or justified by the authorized verification scope.

Do not add fuzzing infrastructure to every ordinary component.

Use tools such as `cargo-fuzz` only when appropriate to the
target, platform, and existing development environment.

Do not introduce mandatory nightly Rust or sanitizer
requirements into ordinary development without authorization.

## 14. Corpus Design

Maintain small representative seed corpora when useful.

For exchange parsers, representative corpus inputs may include:

- Trade messages.
- Initial snapshots.
- Incremental depth updates.
- Subscription acknowledgments.
- Heartbeats.
- Error responses.
- Previously observed malformed messages.

Prefer minimal, sanitized examples.

Do not retain credentials, private configuration, or unnecessary
large market-data recordings.

Preserve important discovered failure inputs as regression cases.

Avoid indefinitely accumulating redundant generated corpus entries.

## 15. Reproducibility

Generated testing must preserve sufficient information to reproduce
meaningful failures.

Record applicable:

- Random seed or framework replay identifier.
- Generated input.
- Generator configuration.
- Component parameters.
- Implementation revision.
- Numerical assumptions.
- Operation sequence.
- First failing observation.

A seed alone may be insufficient when generators, dependencies,
or execution environments change.

Retain the concrete failing input whenever practical.

Do not use uncontrolled randomness in ordinary deterministic tests.

Do not repeatedly change seeds until a failing test passes.

## 16. Shrinking & Failure Reduction

Reduce generated failures to the smallest useful reproducing case.

For numerical inputs, reduce applicable:

- Observation count.
- Numerical magnitude.
- Number of distinct values.
- Parameter complexity.

For stateful sequences, reduce applicable:

- Number of operations.
- Number of instruments.
- Number of price levels.
- Number of transitions.
- Unnecessary initialization steps.

For malformed messages, reduce applicable:

- Message size.
- Number of fields.
- Nested structures.
- Unnecessary byte sequences.

Preserve the condition responsible for the original failure.

Shrinking must not accidentally violate unrelated preconditions
or transform the failure into a different defect.

Use existing framework shrinking facilities when sufficient.

Do not build a dedicated shrinking framework without demonstrated need.

## 17. Failure Investigation

When generated testing discovers a defect:

1. Preserve the failing input and relevant environment.
2. Reproduce the failure.
3. Reduce the input where practical.
4. Identify the violated contract.
5. Determine whether the implementation, generator, or property
   is incorrect.
6. Correct the authorized implementation.
7. Add a focused regression case.
8. Repeat relevant generated verification.

Do not weaken a valid property merely because the implementation
violates it.

Incorrect properties should be corrected according to the
authoritative contract.

A discovered failure should remain reproducible independently
of the original randomized campaign whenever practical.

## 18. Verification Depth

| Scope | Appropriate Execution |
|---|---|
| Focused | Small deterministic generated cases |
| Standard | Bounded property and differential tests |
| Full | Broader applicable portable generated verification |
| Extended | Explicit fuzzing or large generated campaigns |

Select workloads according to risk, execution cost, and
the guarantees required.

Do not prescribe universal generation counts.

A hundred meaningful boundary cases may provide more value
than a million poorly constrained random inputs.

Use native test execution by default.

Introduce specialized execution infrastructure only when actual
requirements justify it.

## 19. Dependency Policy

Prefer existing project dependencies and standard language tools.

Potential specialized tools include:

| Environment | Tool | Purpose |
|---|---|---|
| Rust | `proptest` | Property-based testing and shrinking |
| Rust | `cargo-fuzz` | Coverage-guided fuzzing |
| Rust | `arbitrary` | Structured generated fuzz inputs |
| Python | Hypothesis | Property-based testing and shrinking |

These are optional tools, not mandatory project dependencies.

Keep testing dependencies separate from production dependencies
where supported.

Follow existing dependency management and compatibility policies.

Do not introduce multiple tools providing equivalent functionality
without a justified requirement.

## 20. Reporting

Report relevant:

- Testing technique.
- Input domain and generator configuration.
- Properties or comparison guarantees.
- Executed cases or campaign duration.
- Reproduction information.
- Detected failures.
- Preserved regression cases.
- Unverified conditions.

Do not report generated case counts as proof of correctness.

Reuse existing task reports instead of introducing a separate
generative-testing reporting system.

## Core Principle

Generate meaningful inputs to discover behavior that ordinary
examples may overlook.

Preserve independent correctness criteria, reproducible failures,
and bounded execution costs.

Use sophisticated generation machinery only when simpler
verification methods are insufficient.
