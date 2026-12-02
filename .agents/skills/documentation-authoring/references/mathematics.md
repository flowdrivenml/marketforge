# Mathematical Documentation Standard

## 1. Purpose

This document defines the mathematical writing requirements for
MarketForge technical and scientific documentation.

The objective is to ensure:

- Mathematical precision.
- Consistent notation.
- Explicit definitions.
- Reproducible mathematical specifications.
- Clear temporal semantics.
- Explicit state and initialization.
- Well-defined numerical behavior.
- Unambiguous implementation requirements.

Mathematical documentation must be sufficiently precise for a
technically competent reader to understand and reproduce the
described method.

This standard governs mathematical content, not document structure,
feature naming, namespaces, or architectural responsibilities.

It applies whenever documentation contains mathematical definitions,
algorithms, statistical models, transformations, optimization objectives,
or numerical procedures.

---

## 2. Mathematical Formatting

### Inline Mathematics

Use:

```text
\( ... \)
```

Example:

```text
The half-life \(h > 0\) controls the adaptation rate.
```

### Display Mathematics

Use:

```text
\[
...
\]
```

Example:

```text
\[
\alpha = 1 - 2^{-1/h}
\]
```

### Mandatory Formatting Rules

- Use `\(...\)` for inline mathematics.
- Use `\[...\]` for display mathematics.
- Never use dollar-sign mathematical delimiters.
- Do not use LaTeX environments.
- Do not wrap mathematical expressions in Markdown code fences
  in finished mathematical documentation.
- Keep symbolic expressions visually clean.
- Use consistent notation throughout related documentation.
- Separate important equations from surrounding prose.
- Avoid unnecessarily complicated notation.
- Prefer readable mathematical expressions over dense symbolic shorthand.

For multi-step derivations, use separate display equations when
this improves clarity.

Do not introduce custom mathematical macros unless they are supported
by the documentation renderer and genuinely improve readability.

### Renderer Compatibility

Before publishing mathematical documentation, verify that Zensical
supports the selected mathematical delimiters.

The documentation renderer must correctly process:

- Inline mathematics.
- Display mathematics.
- Subscripts and superscripts.
- Fractions.
- Summations.
- Greek symbols.
- Mathematical operators.

A successful Markdown build does not necessarily establish that
mathematics renders correctly in the browser.

Inspect rendered equations when introducing or modifying
mathematical content.

---

## 3. Mathematical Presentation

Mathematics must be introduced and explained through technical prose.

For every important equation:

1. Explain why the equation is needed.
2. Introduce the quantities involved.
3. Present the mathematical definition.
4. Define every non-obvious symbol.
5. Explain the operational interpretation.
6. State relevant assumptions and boundary conditions.
7. Explain important numerical limitations.

Prefer:

**Motivation → Definition → Interpretation → Consequences**

Do not present disconnected sequences of equations without
explaining their relationships.

Mathematics should support the explanation rather than replace it.

Do not introduce equations merely to make a document appear rigorous.

---

## 4. Symbol Definitions

Every important mathematical symbol must have an explicit meaning.

### Requirements

For each symbol, define the relevant:

- Meaning.
- Type.
- Units.
- Domain.
- Valid range.
- Temporal interpretation.
- Relationship to other quantities.

Distinguish between:

- Input variables.
- Fixed constants.
- Configurable parameters.
- Derived quantities.
- Persistent state.
- Output variables.

Do not use the same symbol for unrelated concepts within
the same mathematical context.

### Example

Consider:

\[
m_t = (1-\alpha)m_{t-1}+\alpha x_t
\]

Where:

- \(x_t\) is the new observation.
- \(m_t\) is the updated exponentially weighted mean.
- \(m_{t-1}\) is the previous mean.
- \(\alpha\) is the smoothing coefficient.
- \(t\) identifies the update step.

The specification must also establish how \(\alpha\) is determined
and how the initial state is defined.

### Symbol Consistency

Once a symbol is introduced, preserve its meaning.

Do not silently change:

- Units.
- Time domains.
- Index meanings.
- Parameter interpretations.
- Normalization conventions.

When multiple methods share notation, prefer consistent symbols
where their meanings are equivalent.

---

## 5. Units and Dimensions

All quantities with physical or financial dimensions must have
explicit units.

Examples include:

- Seconds.
- Nanoseconds.
- Events.
- Trades.
- Bars.
- Price ticks.
- Base-asset quantity.
- Quote-currency notional.
- Dimensionless ratios.

### Dimensional Consistency

Mathematical expressions must be dimensionally valid.

Do not combine quantities with incompatible units without
an explicit transformation.

For example, a time-based half-life cannot be applied directly
to an event-count interval without defining the relationship.

### Normalization

When quantities are normalized, explain:

- The original units.
- The normalization denominator.
- The resulting units.
- Relevant edge cases.
- Whether the normalization changes interpretation.

Do not assume normalized outputs are dimensionless without
verifying the transformation.

---

## 6. Parameters and Constants

All tunable mathematical parameters must be explicitly defined.

For each parameter, specify:

- Symbol.
- Meaning.
- Valid domain.
- Expected range when known.
- Effect on behavior.
- Units.
- Default value when applicable.

Distinguish tunable parameters from internally derived quantities.

Do not present a derived value as independently configurable
unless the implementation supports that configuration.

### Constants

Fixed mathematical constants must be defined when their role
is not immediately obvious.

Examples include:

- Numerical tolerances.
- Regularization constants.
- Minimum thresholds.
- Stability guards.
- Decay parameters.

Do not introduce arbitrary constants without explaining
their purpose.

### Parameter Dependencies

When parameters interact, explain their relationship.

Do not leave hidden dependencies between configuration values.

---

## 7. Decay and Smoothing

Any smoothing or decay operation must be mathematically explicit.

### Requirements

Document:

- The smoothing method.
- Its mathematical definition.
- Its controlling parameters.
- The time or event domain.
- Initialization.
- Update frequency.
- Numerical behavior.
- Missing-observation behavior.

Do not introduce undocumented smoothing.

### Half-Life

When using exponential decay, specify the half-life formulation.

For elapsed physical time:

\[
\alpha_t = 1 - 2^{-\Delta t/h}
\]

Where:

- \(h > 0\) is the half-life in seconds.
- \(\Delta t \geq 0\) is the elapsed time in seconds.
- \(\alpha_t\) is the dimensionless update coefficient.

A corresponding recursive update may be:

\[
m_t = (1-\alpha_t)m_{t-1}+\alpha_t x_t
\]

The document must define the initial state and behavior
for zero or missing elapsed time.

This formulation is illustrative and must not be imposed on
methods using different decay definitions.

### Different Time Domains

Distinguish between decay measured in:

- Physical time.
- Events.
- Trades.
- Bars.
- Observations.

Do not mix these definitions implicitly.

If a method supports multiple decay domains, specify the
mathematical behavior of each.

### Numerical Stability

For decay calculations, consider relevant:

- Extremely small intervals.
- Extremely large intervals.
- Near-zero coefficients.
- Floating-point precision.
- Underflow.
- Invalid parameter values.

Document the actual numerical safeguards used by
the implementation.

---

## 8. State and Recursive Computation

Stateful mathematical methods must explicitly define their state.

### State Definition

Specify:

- What information is stored.
- State dimensionality.
- Initial values.
- Update equations.
- Update frequency.
- Reset conditions.
- Persistence requirements.
- Dependency on previous observations.

Do not introduce hidden recursive state.

### Initialization

Recursive methods must define the initial condition.

For example:

\[
m_0 = x_0
\]

This is one possible initialization policy.

The documented initialization must match the intended
method or actual implementation.

Do not silently assume zero initialization.

### Warmup

When a method requires warmup, explain:

- The warmup condition.
- Required observations or elapsed time.
- State validity during warmup.
- Whether outputs are emitted.
- How incomplete state affects interpretation.

### State Transitions

All important state transitions must be defined.

If updates depend on conditions, specify those conditions.

Avoid ambiguous instructions such as:

"Update the state when appropriate."

---

## 9. Inputs and Dependencies

Mathematical specifications must identify their required inputs.

For each important input, define:

- Meaning.
- Mathematical representation.
- Data type where relevant.
- Units.
- Temporal alignment.
- Preconditions.
- Missing-value behavior.
- Relationship to other inputs.

Distinguish required inputs from optional contextual information.

Do not introduce hidden dependencies.

If an equation consumes a derived quantity, define that
quantity or link to its authoritative specification.

Do not duplicate extensive mathematical definitions already
maintained elsewhere.

---

## 10. Mathematical Transformations

Every transformation must be defined precisely enough to reproduce.

Explain:

1. Input quantities.
2. Transformation equations.
3. Relevant parameters.
4. Boundary conditions.
5. Output quantities.
6. Numerical behavior.

### Piecewise Behavior

When a method behaves differently under different conditions,
define each case explicitly.

For example:

\[
f(x)=
\begin{cases}
x, & x > 0 \\
0, & x \leq 0
\end{cases}
\]

Explain the meaning of each condition.

Do not rely exclusively on prose when mathematical
branching requires precision.

### Sequential Transformations

For multi-stage methods:

- Describe the order of transformations.
- Define intermediate quantities.
- Explain dependencies.
- Identify where state changes.
- Avoid implicit transformations.

The mathematical sequence must agree with the documented
operational sequence.

---

## 11. Detection and Decision Rules

When a method performs classification, detection, or event triggering,
define the decision logic explicitly.

Document relevant:

- Thresholds.
- Comparison operators.
- Required conditions.
- Optional conditions.
- Boundary behavior.
- Failure modes.
- Missing-information behavior.

### Thresholds

Specify whether comparisons are:

- Strict.
- Inclusive.
- One-sided.
- Two-sided.

Do not leave equality behavior ambiguous.

### Detection State

If detection requires persistent state, define that state
mathematically.

Do not introduce new mathematical state exclusively inside
an informal explanation of detection logic.

### Interpretation

Distinguish:

- A computed metric.
- A detection condition.
- A classification result.
- An interpretation of the result.

A high metric value does not automatically imply a particular
market event unless the detection rule defines that relationship.

---

## 12. Outputs

Mathematical outputs must be explicitly defined.

For each output, describe:

- Meaning.
- Mathematical definition.
- Type.
- Units.
- Dimensionality.
- Valid range where known.
- Whether it is instantaneous or stateful.
- Interpretation.
- Relevant limitations.

### Output Categories

Useful categories include:

**Scalar**

An instantaneous scalar value.

**State**

A persistent value updated recursively.

**Field**

A structured quantity indexed by another dimension,
such as price, time, or spatial position.

These categories are descriptive rather than mandatory
implementation types.

### Interpretation

Explain what output values represent.

Where meaningful, describe:

- Rising values.
- Falling values.
- Extreme values.
- Zero values.
- Undefined or unavailable values.

Do not assign interpretations that the mathematics or
available evidence cannot support.

---

## 13. Numerical Guards

Numerical specifications must explicitly identify relevant
stability and validity conditions.

Examples include:

- Division by zero.
- Empty inputs.
- Non-finite values.
- Invalid logarithm arguments.
- Overflow.
- Underflow.
- Precision loss.
- Degenerate distributions.
- Invalid parameter domains.

### Requirements

For each relevant condition:

1. Identify the mathematical problem.
2. Explain when it occurs.
3. Define the intended behavior.
4. Distinguish rejection from recovery.
5. Document any approximation or numerical safeguard.

Do not silently introduce arbitrary epsilon values.

If an epsilon is used, define its value, units, and purpose.

Do not describe numerical guards that the implementation
does not actually provide.

---

## 14. Temporal and Causal Semantics

For time-dependent methods, define the temporal interpretation
of inputs, state, and outputs.

Distinguish:

- Event time.
- Observation time.
- Processing time.
- Information availability time.
- Output availability time.

### Causality

A causal transformation must not use information unavailable
at the time its output is considered available.

For every relevant calculation, establish:

- Which observations are accessible.
- Which historical state is retained.
- Whether future data is required.
- When the result becomes valid.
- Whether initialization or estimation introduces leakage.

Do not assume a method is causal merely because its equations
use historical indices.

### Temporal Alignment

Explicitly document alignment between:

- Instruments.
- Markets.
- Events.
- Bars.
- Features.
- Labels.
- Validation periods.

Different update frequencies must not be treated as equivalent
without defining their relationship.

---

## 15. Mathematical Invariants

Methods may have mathematical properties that must always hold.

Examples include:

- Non-negativity.
- Conservation relationships.
- Probability normalization.
- Monotonicity.
- Bounded outputs.
- Ordering constraints.
- State consistency.

Document invariants that are important to the method.

Distinguish:

- Properties guaranteed by the mathematical definition.
- Properties enforced by the implementation.
- Properties expected under specific assumptions.
- Empirical observations.

Do not claim an invariant without establishing the conditions
under which it holds.

---

## 16. Optimization and Statistical Models

For mathematical optimization, explicitly define:

- Decision variables.
- Objective function.
- Optimization direction.
- Constraints.
- Feasible domain.
- Relevant parameters.
- Validity conditions.
- Selection criteria.

Do not confuse an optimization objective with an evaluation metric.

For statistical methods, define relevant:

- Estimands.
- Model assumptions.
- Sampling procedure.
- Estimation window.
- Uncertainty.
- Validation methodology.
- Temporal dependencies.

Do not invent empirical results or statistical guarantees.

---

## 17. Mathematical Interpretation

Equations define behavior.

Prose explains its meaning.

Both are required when documenting nontrivial mathematical methods.

Explain:

- What phenomenon is represented.
- Why the transformation is useful.
- How parameters affect behavior.
- What outputs indicate.
- What assumptions support interpretation.
- What limitations apply.

Avoid interpreting mathematical results beyond what
the available evidence supports.

Do not present a mathematical definition as proof of
predictive or financial usefulness.

---

## 18. Implementation Relationship

When documenting implemented mathematics, verify correspondence
between the mathematical specification and the code.

Review relevant:

- Data representations.
- Input transformations.
- Parameter handling.
- State initialization.
- Update equations.
- Numerical guards.
- Output construction.
- Tests.

Do not modify mathematical definitions merely to make
incorrect implementation behavior appear valid.

If the implementation differs from the intended methodology,
identify the discrepancy.

Distinguish:

- Mathematical specification.
- Implementation-specific approximations.
- Numerical optimizations.
- Empirical validation.

Do not confuse implementation details with mathematical requirements.

---

## 19. Prohibited Practices

Do not introduce:

- Undefined mathematical symbols.
- Implicit units.
- Undocumented smoothing.
- Hidden decay constants.
- Mixed time and event domains.
- Hidden input dependencies.
- Unspecified recursive initialization.
- Ambiguous threshold comparisons.
- Unexplained numerical safeguards.
- Arbitrary parameter defaults.
- Unverified mathematical guarantees.
- Unsupported scientific conclusions.
- Formulas that contradict the described algorithm.
- Inconsistent mathematical notation.
- Dollar-sign mathematical delimiters.
- LaTeX environments.

Do not use mathematics as decoration.

Every mathematical expression must contribute to the
technical explanation.

---

## 20. Mathematical Consistency Review

Before finalizing mathematical documentation, verify:

### Definitions

- [ ] Every important symbol is defined.
- [ ] Constants are explicitly declared.
- [ ] Units are consistent.
- [ ] Parameter domains are specified.
- [ ] Inputs and outputs are unambiguous.

### Equations

- [ ] Equations are mathematically consistent.
- [ ] Transformations are defined completely.
- [ ] Boundary conditions are explicit.
- [ ] Mathematical notation is consistent.
- [ ] Equations agree with the surrounding explanation.

### State

- [ ] Persistent state is defined.
- [ ] Initialization is specified.
- [ ] Update behavior is explicit.
- [ ] Warmup requirements are defined.
- [ ] Reset and missing-input behavior are addressed.

### Numerical Behavior

- [ ] Relevant numerical guards are documented.
- [ ] Invalid inputs are handled explicitly.
- [ ] Precision assumptions are stated.
- [ ] No hidden constants or approximations are introduced.

### Temporal Correctness

- [ ] Time domains are explicit.
- [ ] Information availability is defined where relevant.
- [ ] Causal assumptions are verified.
- [ ] Temporal alignment is documented.
- [ ] No unsupported look-ahead behavior is implied.

### Outputs

- [ ] Output variables are explicitly defined.
- [ ] Output dimensionality is clear.
- [ ] Units and ranges are documented where applicable.
- [ ] Stateful and instantaneous outputs are distinguished.
- [ ] Interpretation does not exceed available evidence.

### Presentation

- [ ] Inline mathematics uses `\(...\)`.
- [ ] Display mathematics uses `\[...\]`.
- [ ] No dollar-sign mathematical delimiters are used.
- [ ] No LaTeX environments are used.
- [ ] Equations are introduced and interpreted through prose.
- [ ] Mathematical rendering has been verified where applicable.

---

## 21. Required Mathematical Guarantees

A complete mathematical specification must answer the
questions relevant to its method:

1. What are the exact inputs?
2. What mathematical transformation is performed?
3. Which parameters control the transformation?
4. What assumptions are required?
5. What state, if any, is retained?
6. How is that state initialized and updated?
7. What temporal semantics apply?
8. What numerical guards are required?
9. What outputs are produced?
10. How should the outputs be interpreted?
11. Under which conditions is the method invalid?
12. How can the behavior be verified?

A mathematical specification must not require the implementer
to guess essential algorithmic behavior.

When information is missing, preserve the uncertainty and
identify the unresolved requirement rather than inventing
an answer.

This standard governs mathematical precision and presentation.

Document structure, naming, and architecture are governed
by their respective documentation standards.
