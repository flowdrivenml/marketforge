# Mathematical & Numerical Testing

## 1. Purpose

Verify mathematical correctness, numerical accuracy, stability,
and causal behavior of computational components.

Distinguish mathematical correctness from implementation
correctness and empirical usefulness.

A correctly implemented financial feature is not necessarily
predictive or economically useful.

## 2. Mathematical Specification

Before designing tests, establish the applicable mathematical
definition and its assumptions.

Identify:

- Input and output domains.
- Mathematical formula.
- Units and dimensions.
- Parameter constraints.
- Initialization requirements.
- Window and boundary semantics.
- Missing-value behavior.
- Numerical representation.
- Precision and rounding guarantees.
- Output availability and triggering conditions.

Do not infer mathematical definitions solely from existing code.

When multiple legitimate definitions exist, verify the one
declared by the authoritative component contract.

Examples include:

- Population versus sample variance.
- Arithmetic versus logarithmic returns.
- Adjusted versus recursive exponential moving averages.
- Count-based versus time-based windows.
- Base-quantity versus quote-quantity imbalance.
- Event-time versus observation-time calculations.

Do not silently substitute one definition for another.

## 3. Mathematical Correctness

Derive expected results independently of the implementation.

Prefer:

- Hand-calculated examples.
- Exact arithmetic.
- Mathematical identities.
- Independently implemented reference algorithms.
- Validated scientific reference implementations.
- High-precision calculations.

Avoid using the production implementation to generate its
own expected results.

Illustrative population variance:

~~~text
Observations: [2, 4, 6]

Mean:
    (2 + 4 + 6) / 3 = 4

Population variance:
    ((2 - 4)^2 + (4 - 4)^2 + (6 - 4)^2) / 3
    = 8 / 3

Sample variance:
    ((2 - 4)^2 + (4 - 4)^2 + (6 - 4)^2) / 2
    = 4
~~~

Both variance definitions are legitimate.

The expected result depends on the declared contract.

## 4. Numerical Representations

Select comparisons according to the numerical representation
and mathematical requirements.

| Representation | Typical Verification |
|---|---|
| Integer | Exact equality and overflow behavior |
| Fixed-point | Exact scaled values and rounding |
| Decimal | Exact representable values and declared precision |
| Rational | Exact mathematical relationships |
| Floating-point | Justified numerical error bounds |
| Quantized | Quantization error and supported ranges |

Do not introduce floating-point tolerances into contracts
requiring exact representation.

Decimal arithmetic does not imply that every mathematical
result is exactly representable.

Division, rounding, rescaling, and overflow must follow
the authoritative numerical policy.

## 5. Financial Numerical Correctness

Financial calculations require particular attention to:

- Price precision.
- Quantity precision.
- Tick and lot sizes.
- Currency denominations.
- Contract multipliers.
- Linear and inverse instruments.
- Base and quote asset conversions.
- Fee calculations.
- Rounding direction.
- Numerical overflow.
- Signed quantities and accounting conventions.

Illustrative conversion:

~~~text
Price:         62,500 USDT/BTC
Base quantity: 0.004 BTC

Quote quantity:
    62,500 * 0.004 = 250 USDT
~~~

Verify both the numerical value and its denomination.

Do not treat quantities with different financial meanings
as interchangeable merely because their numerical values agree.

Use exact comparisons wherever the financial contract
requires exact arithmetic.

## 6. Floating-Point Comparisons

Floating-point algorithms may produce small numerical differences
because of representation, operation ordering, or approximation.

Use tolerances appropriate to the mathematical contract.

A common comparison is:

~~~text
|actual - expected| <= atol + rtol * |expected|
~~~

Where:

- `atol` is the absolute tolerance.
- `rtol` is the relative tolerance.
- `expected` is the authoritative reference value.

Absolute tolerance is particularly important near zero.

Relative tolerance accounts for changing numerical magnitude.

Neither tolerance should be selected arbitrarily.

Derive acceptable error from applicable:

- Numerical precision.
- Expected input magnitudes.
- Algorithmic error bounds.
- Accumulation behavior.
- Scientific requirements.
- Downstream decision sensitivity.

Do not establish one universal tolerance for all components.

Do not increase tolerances merely to accommodate failing tests.

Explicitly handle NaN, infinity, signed zero, and unavailable
values according to the contract.

## 7. High-Precision Reference Calculations

Use higher-precision or exact arithmetic when ordinary
floating-point expectations are insufficient.

Possible reference mechanisms include:

- Python `decimal.Decimal`.
- Python `fractions.Fraction`.
- Arbitrary-precision arithmetic.
- Independently validated scientific implementations.
- Analytically derived values.

Illustrative exact population variance:

~~~python
from fractions import Fraction


def reference_variance(values: list[Fraction]) -> Fraction:
    mean = sum(values) / len(values)

    return sum(
        (value - mean) ** 2
        for value in values
    ) / len(values)


def test_reference_variance():
    values = [
        Fraction(2),
        Fraction(4),
        Fraction(6),
    ]

    assert reference_variance(values) == Fraction(8, 3)
~~~

This reference assumes a nonempty population.

Use such implementations to establish independently validated
expectations for production algorithms.

Higher precision does not automatically make a reference correct.

## 8. Mathematical Invariants

Verify relationships that must hold under the applicable
mathematical assumptions.

| Calculation | Example Invariant |
|---|---|
| Mean | Lies between minimum and maximum observations |
| Variance | Nonnegative |
| Standard deviation | Nonnegative |
| Probability distribution | Probabilities sum to one |
| Normalized imbalance | Lies within its declared bounds |
| Entropy | Nonnegative for a discrete probability distribution |
| Covariance matrix | Symmetric and positive semidefinite |
| Absolute spread | Nonnegative when the book is not crossed |
| Euclidean distance | Nonnegative and symmetric |

Apply invariants only when their assumptions hold.

For approximate numerical algorithms, account for justified
floating-point error when evaluating invariants.

Do not silently clamp invalid results merely to satisfy tests.

## 9. Metamorphic Testing

Verify how mathematical outputs respond to controlled
transformations of their inputs.

Metamorphic testing is useful when exact expected outputs
are difficult to calculate independently.

| Transformation | Expected Relationship |
|---|---|
| Add constant `c` to observations | Mean increases by `c` |
| Add constant `c` to observations | Variance remains unchanged |
| Multiply observations by `a` | Mean scales by `a` |
| Multiply observations by `a` | Variance scales by `a²` |
| Multiply observations by `a` | Standard deviation scales by `abs(a)` |
| Shift bid and ask prices equally | Absolute spread remains unchanged |
| Scale all quantities positively | Normalized imbalance remains unchanged |
| Permute observations | Order-independent statistics remain unchanged |
| Change input chunk boundaries | Logical outputs remain equivalent |
| Change supported worker count | Results remain contractually equivalent |

Each relationship requires applicable mathematical
and numerical assumptions.

Illustrative Python example:

~~~python
def test_variance_translation_invariance():
    values = [2.0, 4.0, 6.0, 8.0]
    translated = [value + 100.0 for value in values]

    original = calculate_variance(values)
    shifted = calculate_variance(translated)

    assert math.isclose(
        original,
        shifted,
        rel_tol=VARIANCE_REL_TOL,
        abs_tol=VARIANCE_ABS_TOL,
    )
~~~

Tolerance constants must be established by the actual
numerical contract.

Do not apply order-independent invariants to path-dependent
or order-sensitive algorithms.

Avoid transformations that violate input constraints,
tick sizes, capacity limits, or supported numerical ranges.

## 10. Numerical Stability

Mathematically equivalent formulas may behave differently
under finite-precision arithmetic.

Verify stability under representative difficult conditions:

- Large values with small differences.
- Very small values.
- Mixed numerical magnitudes.
- Nearly identical observations.
- Long accumulation sequences.
- Repeated subtraction.
- Near-zero denominators.
- Cancellation.
- Overflow and underflow.
- Accumulated rounding error.

A variance algorithm may be mathematically valid but
numerically unstable when calculating:

~~~text
E[X²] - E[X]²
~~~

For observations concentrated around a large mean,
subtracting two nearly equal large quantities may destroy
significant numerical information.

Include cases where straightforward implementations are
particularly susceptible to numerical instability.

## 11. Incremental Mathematical Algorithms

Verify incremental calculations against independently
implemented full recalculation.

Applicable algorithms include:

- Rolling sums and means.
- Rolling variance and covariance.
- Moving averages.
- Rolling extrema.
- Entropy estimators.
- Frequency distributions.
- Order-flow statistics.
- Incrementally maintained financial features.

Verify relevant:

- Initialization.
- Warm-up.
- Observation insertion.
- Observation eviction.
- Window advancement.
- Reset.
- Missing observations.
- Long-running numerical drift.

Compare outputs at every relevant observation boundary
for small workloads.

For longer workloads, evaluate error across the sequence
and at meaningful checkpoints.

Do not verify only the final result.

## 12. Long-Running Numerical Stability

Stateful incremental algorithms may accumulate numerical
error even when short sequences pass verification.

Use bounded representative workloads to investigate:

- Accumulated error.
- Error growth over time.
- Repeated insertion and eviction.
- Changes in input magnitude.
- Numerical drift after prolonged operation.
- Recovery after reset or recomputation.

Where applicable, record:

- Maximum absolute error.
- Maximum relative error.
- Mean absolute error.
- Root mean squared error.
- Error quantiles.
- Worst-case observation and corresponding state.

Select measurements relevant to the mathematical contract.

Do not allow aggregate statistics to conceal individual
violations of required numerical bounds.

Extended numerical stability workloads should be
proportional to the component's actual operating requirements.

## 13. Window Semantics

Window-based algorithms require explicit boundary verification.

Distinguish:

- Count-based windows.
- Time-based windows.
- Volume-based windows.
- Event-driven windows.
- Expanding windows.
- Custom financial sampling boundaries.

Verify:

- Empty window behavior.
- Partially populated windows.
- First complete window.
- Observation eviction.
- Exact time boundaries.
- Equal timestamps.
- Irregular observation intervals.
- Gaps and missing observations.
- Reset and bootstrap behavior.

Do not assume that every window includes or excludes
its endpoints identically.

For time-based windows, explicitly verify the declared
interval convention.

Example:

~~~text
Window: (t - duration, t]

An observation at t - duration is excluded.
An observation at t is included.
~~~

This convention is illustrative, not universal.

## 14. Causal Correctness

Financial and streaming calculations must respect the
information available at the time an output becomes available.

Verify applicable:

- Event ordering.
- Observation availability.
- Reference-data freshness.
- Historical bootstrap boundaries.
- Feature warm-up.
- Output publication timestamps.
- Delayed observations.
- Out-of-order observations.

Do not allow future observations to influence an already
finalized causal output.

### Prefix Invariance

For a deterministic causal calculation, appending future
observations should not change outputs already finalized
from the original input prefix.

~~~text
Original input:  [A, B, C]

Extended input:  [A, B, C, D, E]

Finalized outputs associated with A, B, and C must remain
equivalent under the applicable causal contract.
~~~

This requirement applies only when the added observations
were unavailable at the original output boundaries and
the contract does not permit retrospective corrections.

Account for explicitly delayed emission, late-data handling,
and other declared revision semantics.

Prefix invariance is particularly useful for detecting
look-ahead bias in historical feature calculations.

## 15. Historical & Live Mathematical Equivalence

When historical and live components implement the same
mathematical definition, verify equivalent results under
equivalent information availability.

Control:

- Initialization state.
- Observation sequence.
- Event and availability timestamps.
- Sampling boundaries.
- Window definitions.
- Missing-value policy.
- Numerical representation.
- Output triggering conditions.

Do not assume historical archive timestamps reproduce
actual live observation availability.

If historical latency or arrival information is unavailable,
identify the resulting equivalence limitation.

Mathematical equivalence does not independently establish
equivalent live trading performance.

## 16. Financial Feature Verification

Financial features should be verified at several distinct levels.

| Level | Responsibility |
|---|---|
| Mathematical | Correct implementation of the defined formula |
| Numerical | Precision, stability, and error behavior |
| Temporal | Correct windows and causal information usage |
| Semantic | Correct interpretation of market observations |
| Differential | Equivalence across compatible implementations |
| Empirical | Statistical and economic usefulness |

Ordinary implementation tests should establish the
applicable mathematical, numerical, temporal, and semantic
guarantees.

Empirical usefulness requires a separate research methodology.

A feature may be mathematically correct while failing
to provide predictive information.

Do not use favorable backtest performance as evidence
that a feature implementation is correct.

## 17. Feature-Specific Examples

Select test cases according to the feature definition.

| Feature | Important Verification |
|---|---|
| Order-flow imbalance | Side conventions, event ordering, normalization |
| Rolling entropy | Probability construction, zero probabilities, support |
| Absorption | Executed volume, replenishment, temporal association |
| Liquidity withdrawal | Cancellation semantics, execution distinction |
| Arrival intensity | Time units, empty intervals, irregular observations |
| Market impact | Reference-price selection, horizon, causal boundaries |
| Liquidity imbalance | Quantity units, empty sides, denominator behavior |
| Realized volatility | Return definition, sampling, annualization |

Do not treat these examples as authoritative feature definitions.

Each feature must establish its own mathematical and
market-data semantics.

## 18. Undefined & Invalid Numerical States

Verify behavior when a mathematical calculation is undefined
or its required inputs are unavailable.

Examples:

- Division by zero.
- Empty sample.
- Insufficient sample size.
- Missing reference price.
- Invalid logarithm domain.
- Non-finite observation.
- Invalid probability distribution.
- Degenerate covariance matrix.
- Unsupported precision.

Distinguish:

- Valid numerical zero.
- Unavailable result.
- Undefined result.
- Invalid input.
- Numerical failure.

Do not silently replace unavailable or undefined values
with zero unless explicitly required.

Downstream components must be able to interpret the
declared result semantics correctly.

## 19. Test Case Selection

Begin with inexpensive independently verifiable examples.

Expand coverage according to numerical and mathematical risk.

| Risk | Preferred Technique |
|---|---|
| Incorrect formula | Exact example-based testing |
| Incorrect units | Dimensional and semantic assertions |
| Boundary errors | Table-driven testing |
| Numerical instability | High-precision differential comparison |
| Accumulated error | Long-sequence differential testing |
| Hidden mathematical defects | Invariant and metamorphic testing |
| Look-ahead bias | Prefix invariance and causal replay |
| Optimized implementation divergence | Reference-driven differential testing |

Combine techniques when they establish distinct guarantees.

Do not require every mathematical component to implement
every technique.

## 20. Reporting

Report the relevant:

- Mathematical definition.
- Tested implementation revision.
- Input domain and configurations.
- Reference calculation.
- Numerical representation.
- Tolerance policy and justification.
- Tested invariants.
- Observed numerical errors.
- Causal assumptions.
- Unverified conditions.

Distinguish mathematical correctness, numerical equivalence,
and empirical usefulness.

Reuse existing task reports rather than introducing a
separate mathematical-testing reporting system.

## Core Principle

Verify the mathematics independently of its implementation.

Preserve numerical meaning, financial semantics, and causal
correctness while allowing algorithms to become faster and
more computationally efficient.
