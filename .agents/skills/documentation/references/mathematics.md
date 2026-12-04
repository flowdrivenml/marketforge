# Mathematical Documentation

## 1. Purpose

Produce mathematically precise, reproducible, and compact specifications of financial methods, statistical models, algorithms, transformations, and numerical procedures.

A specification must provide sufficient information for a technically competent reader to understand, implement, and verify the method without guessing essential behavior.

## 2. Default Authoring Parameters

Use the following defaults, consistent with `authoring.md`.

~~~yaml
mode: create
document_kind: method
audience: technical
status: proposed

density: compact
mathematical_depth: rigorous
implementation_detail: moderate

prose_style: continuous
section_policy: adaptive

visual_density: low
collapsible_depth: low

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Infer document kind, status, and mode from the actual task. Never assign experimental or stable status without supporting information.

Assume familiarity with programming, mathematics, statistics, and machine learning. Explain standard concepts only when their specific interpretation matters.

Compactness must not remove information required for mathematical correctness or reproducibility.

## 3. Mathematical Formatting

- Use `\(...\)` for inline mathematics.
- Use `\[...\]` for display mathematics.
- Never use dollar-sign mathematical delimiters.
- Do not use LaTeX environments.
- Do not place mathematical expressions inside code fences in finished documentation.
- Use consistent, readable notation.
- Separate important equations from surrounding prose.
- Avoid unnecessary symbolic complexity and unsupported custom macros.

Example:

\[
\alpha_t = 1 - 2^{-\Delta t/h}
\]

Here, \(h > 0\) denotes the half-life and \(\Delta t \geq 0\) the elapsed time, expressed in the same units. The resulting coefficient \(\alpha_t\) is dimensionless.

Formatting examples are illustrative, not prescribed mathematical definitions.

## 4. Mathematical Composition

Use the reasoning sequence:

**Motivation → Definition → Interpretation → Consequences**

Introduce equations through concise technical prose. Explain their purpose, relationships, and operational meaning.

Do not present disconnected sequences of equations or repeat mathematical definitions in prose without adding interpretation.

Prefer compact parameter tables when several quantities require structured definitions.

## 5. Symbols, Units & Parameters

Define every non-obvious symbol, including applicable:

- Meaning, type, dimensionality, units, domain, and valid range.
- Temporal interpretation and relationship to other quantities.
- Whether it represents an input, constant, configurable parameter, derived quantity, persistent state, or output.

Preserve notation across related definitions.

Ensure dimensional consistency. Distinguish physical time, events, trades, bars, ticks, base quantities, quote notionals, and dimensionless quantities.

For normalization, define the denominator, resulting units, and relevant boundary conditions.

Document parameter effects, dependencies, constraints, and established defaults. Never invent defaults or present derived quantities as independently configurable parameters.

## 6. Inputs & Transformations

Specify:

- Required inputs, representations, preconditions, and dependencies.
- Temporal alignment and missing-input behavior.
- Exact transformations and their execution order.
- Intermediate quantities and state modifications.
- Boundary conditions and output definitions.

Define conditional and piecewise behavior explicitly. Threshold comparisons must distinguish strict from inclusive conditions.

Do not introduce hidden transformations, smoothing, dependencies, or numerical approximations.

Reference authoritative shared definitions instead of duplicating them.

## 7. State & Recursive Computation

For stateful methods, define:

- State contents and dimensionality.
- Initialization and update equations.
- Update triggers and execution order.
- Warmup requirements and output validity.
- Reset, invalidation, recovery, and persistence behavior.
- Missing, duplicated, delayed, or out-of-order observations where relevant.

Never assume zero initialization or unspecified state transitions.

Distinguish the mathematical state from its implementation representation.

## 8. Decay & Smoothing

Every decay or smoothing operation must establish its mathematical definition, controlling parameters, domain, initialization, update frequency, and missing-observation behavior.

Distinguish physical-time decay from event-count decay.

An illustrative elapsed-time formulation is:

\[
\alpha_t = 1 - 2^{-\Delta t/h}
\]

\[
m_t = (1-\alpha_t)m_{t-1}+\alpha_t x_t
\]

Where:

| Symbol | Definition |
|---|---|
| \(x_t\) | Current observation |
| \(m_t\) | Updated exponentially weighted mean |
| \(m_{t-1}\) | Previous state |
| \(h\) | Positive half-life |
| \(\Delta t\) | Non-negative elapsed time |
| \(\alpha_t\) | Dimensionless update coefficient |

Define the initial state, zero-interval behavior, and relevant numerical safeguards separately.

Do not impose this formulation on methods using different decay definitions.

## 9. Temporal & Causal Semantics

For time-dependent methods, distinguish:

- Event time.
- Observation or reception time.
- Information availability time.
- Processing time.
- Output availability time.

Establish which observations and state are available at each calculation.

Define temporal alignment across instruments, exchanges, streams, events, bars, features, labels, and evaluation periods.

Address warmup, parameter estimation, training boundaries, asynchronous updates, and delayed observations.

A causal method must not depend on information unavailable when its output is considered available.

Historical indices alone do not establish causality.

Explicitly identify look-ahead bias, information leakage, and unresolved temporal assumptions.

## 10. Numerical Behavior & Invariants

Specify relevant numerical precision, approximation, and stability requirements.

Address applicable:

- Division by zero and invalid logarithm arguments.
- Empty inputs, missing values, and non-finite quantities.
- Overflow, underflow, cancellation, and precision loss.
- Degenerate distributions and invalid parameter domains.
- Extreme intervals and numerical instability.

Distinguish rejection, recovery, clipping, approximation, and unavailable outputs.

Never introduce arbitrary epsilon values or hidden regularization. Define their value, units, purpose, and effect when used.

Document applicable mathematical invariants, including bounds, non-negativity, conservation, normalization, monotonicity, ordering, and state consistency.

Distinguish mathematical guarantees, implementation-enforced guarantees, conditional properties, and empirical observations.

## 11. Detection & Interpretation

For detection, classification, or event-triggering methods, define:

- Computed metrics.
- Decision conditions and thresholds.
- Equality and boundary behavior.
- Persistent detection state.
- Required information and failure conditions.

Distinguish the computed quantity, detection rule, classification result, and financial interpretation.

An observed pattern does not establish participant intent, causation, predictive usefulness, or profitability without supporting evidence.

## 12. Outputs

Define each output's mathematical expression, meaning, type, dimensionality, units, valid range, availability, and interpretation.

Distinguish instantaneous values, persistent state, and structured fields indexed by price, time, or another dimension.

Explain meaningful extreme values, zero values, and unavailable outputs.

Do not assign interpretations beyond what the mathematical definition and available evidence support.

## 13. Optimization & Statistical Methods

For optimization, define:

- Decision variables and search space.
- Objective function and optimization direction.
- Constraints and feasible domain.
- Parameter dependencies and trial validity.
- Optimization procedure and selection criteria.
- Evaluation metrics and robustness requirements.

Do not confuse optimization objectives with evaluation metrics.

For statistical methods, define:

- Target quantity or estimand.
- Model and distributional assumptions.
- Sampling procedure and estimation window.
- Estimator or inference procedure.
- Uncertainty and temporal dependencies.
- Validation methodology and limitations.

Distinguish mathematical properties from empirical performance.

## 14. Mathematical Verification

Select verification appropriate to the method rather than imposing a universal test suite.

Relevant verification may include:

| Verification | Purpose |
|---|---|
| Analytical verification | Confirm derivations, equations, and theoretical properties |
| Reference calculations | Compare against independently calculated expected values |
| Boundary cases | Verify behavior at parameter and input limits |
| Property-based tests | Verify mathematical invariants across valid inputs |
| Numerical stability | Evaluate precision, extreme values, and accumulated error |
| Recursive-state tests | Verify initialization, warmup, updates, and resets |
| Causality tests | Detect future-information dependencies and temporal leakage |
| Implementation equivalence | Compare code behavior against the specification |
| Empirical validation | Evaluate statistical or financial usefulness |

Define expected outcomes and justified numerical tolerances where applicable.

For proposed methods, distinguish planned verification from completed verification.

For implemented methods, verify correspondence between equations, representations, state, parameters, numerical guards, and actual code.

Do not claim verification succeeded without evidence.

## 15. Scientific Integrity

Never invent:

- Mathematical definitions or unresolved methodological decisions.
- Parameters, defaults, constants, or numerical safeguards.
- Mathematical guarantees or statistical significance.
- Experimental results, benchmark measurements, or scientific references.

Distinguish hypotheses, formal properties, implementation behavior, empirical observations, and conclusions.

When the implementation contradicts the intended mathematical specification, report the discrepancy rather than silently changing the mathematics.

Preserve unresolved information using `TBD` or an explicit limitation.

## 16. Final Review

Confirm that:

- Essential symbols, units, domains, and parameters are defined.
- Transformations, state, initialization, and outputs are reproducible.
- Mathematical and numerical behavior is internally consistent.
- Temporal dependencies and causal restrictions are explicit.
- Verification requirements are appropriate to the method.
- Interpretations do not exceed available evidence.
- Mathematical formatting matches the target renderer.
- Unresolved requirements remain visible.

When producing public Zensical documentation, rendering validation belongs to the applicable website reference.

This reference does not independently authorize additional reference loading, implementation changes, testing operations, or publication.

## Core Principle

Mathematical documentation must maximize precision and reproducibility per unit of explanation. Include everything required to understand and implement the method, but nothing that merely increases its apparent sophistication.
