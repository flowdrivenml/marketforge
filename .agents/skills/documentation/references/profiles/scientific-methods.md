# Scientific Methods — Documentation Profile

## Purpose

Define scientific, mathematical, statistical, and financial methodologies
with sufficient precision for independent implementation, verification,
and interpretation.

Scientific method documentation establishes the methodology itself,
independently of a particular software implementation or experiment.

## Default Authoring Parameters

~~~yaml
document_kind: method
audience: technical

density: compact
mathematical_depth: rigorous
implementation_detail: moderate

prose_style: continuous
section_policy: adaptive

visual_density: moderate
collapsible_depth: moderate

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Use `optimization` or `validation` when the document primarily defines
an optimization problem or evaluation methodology.

Infer operation mode and documentation status from available evidence.

Apply `mathematics.md` when assigned or selected by the parent skill.

## Document Categories

| Category | Purpose |
|---|---|
| Financial features | Define measurable market properties and transformations |
| Statistical estimators | Define estimation procedures and assumptions |
| Signal processing | Define filtering, smoothing, decomposition, and transformations |
| Detection methods | Define event detection and classification criteria |
| Sampling methods | Define observation selection, aggregation, and bar construction |
| Optimization | Define objectives, constraints, search spaces, and selection |
| Model methodologies | Define learning, estimation, adaptation, and inference |
| Validation | Define evaluation procedures, diagnostics, and acceptance criteria |

## Recommended Structure

1. Motivation and scope.
2. Formal definition.
3. Inputs and assumptions.
4. Methodology.
5. Parameters and constraints.
6. State and temporal semantics.
7. Outputs and interpretation.
8. Validation methodology.
9. Limitations and failure conditions.
10. Implementation relationship and references.

Adapt the structure to the methodology.

Do not create empty sections or impose irrelevant mathematical requirements.

## Composition

Continuous technical prose should establish the reasoning connecting
the mathematical definitions.

Prefer:

**Phenomenon → Representation → Transformation → Interpretation → Validation**

- Identify the phenomenon or technical problem being addressed.
- Explain why the selected representation is appropriate.
- Establish the mathematical transformation precisely.
- Connect methodological decisions to their consequences.
- Explain what the resulting quantities represent.
- Identify assumptions required for valid interpretation.
- Distinguish methodological requirements from implementation choices.
- Explain significant trade-offs without unnecessary background.
- Reference established definitions instead of reproducing them.

Assume familiarity with mathematics, statistics, programming,
machine learning, and relevant financial fundamentals.

## Formal Specification

A method must be sufficiently defined for independent reproduction.

Establish applicable:

- Exact inputs and information dependencies.
- Mathematical definitions and transformation sequence.
- Parameters, constants, domains, and units.
- State, initialization, warmup, and update behavior.
- Temporal alignment and information availability.
- Numerical constraints and validity conditions.
- Output definitions and interpretation.
- Mathematical invariants and failure behavior.

Follow the mathematical reference for detailed notation,
numerical requirements, and formal specification rules.

Do not duplicate those rules here.

## Financial Methodologies

Distinguish observable market behavior from inferred mechanisms.

For market microstructure methodologies, establish applicable:

- Observation population and available market depth.
- Instrument, venue, and market-specific assumptions.
- Trade and order-book semantics.
- Event frequency and temporal resolution.
- Native and canonical quantity representations.
- Measurement horizon and aggregation domain.
- Data-quality and reconstruction requirements.

Distinguish a mathematical representation of market behavior from
a claim about participant intent or economic causation.

A cancellation pattern, for example, may indicate abnormal liquidity
withdrawal without establishing intentional spoofing.

Do not imply universal applicability across instruments, exchanges,
market regimes, or time horizons without supporting evidence.

## Methodological Decisions

Explain significant decisions affecting the method.

Examples include:

- Choice of observable variables.
- Mathematical representation.
- Normalization and scaling.
- Sampling frequency.
- Smoothing and adaptation.
- Threshold construction.
- Estimation horizon.
- State retention.
- Numerical approximations.

Distinguish:

| Decision Type | Meaning |
|---|---|
| Fixed requirement | Necessary property of the methodology |
| Configurable parameter | User-controlled methodological choice |
| Derived quantity | Determined by other inputs or parameters |
| Implementation choice | Computational mechanism preserving the method |
| Research hypothesis | Unverified assumption requiring investigation |

Do not silently convert an unresolved research decision into a
fixed methodological requirement.

## Optimization Methodologies

Define the optimization problem before describing its solution procedure.

Establish:

- Decision variables and search space.
- Objective and optimization direction.
- Constraints and feasible configurations.
- Trial validity and rejection conditions.
- Optimization procedure.
- Candidate selection criteria.
- Independent evaluation methodology.

Distinguish the objective optimized during search from the metrics
used to evaluate the selected result.

Do not present the best observed trial as an established global optimum
without sufficient justification.

## Validation Methodologies

Define how the method's correctness and usefulness will be evaluated.

Distinguish:

| Validation Layer | Purpose |
|---|---|
| Mathematical | Verify formal definitions and properties |
| Numerical | Verify stability, precision, and boundary behavior |
| Computational | Verify implementation equivalence |
| Temporal | Verify causality and information availability |
| Empirical | Evaluate behavior on representative observations |
| Financial | Evaluate economic relevance and practical usefulness |

Select only applicable validation layers.

For statistical and financial research, address relevant estimation
windows, sampling assumptions, temporal splits, leakage controls,
uncertainty, robustness, and generalization.

Define acceptance criteria where justified.

Do not invent universal thresholds or performance targets.

## Methodology & Empirical Evidence

Keep the following distinct:

- What the methodology mathematically defines.
- What its assumptions imply.
- What the implementation actually computes.
- What experiments have established.
- What remains an unverified hypothesis.

A mathematically correct feature is not necessarily informative.
An informative feature is not necessarily predictive.
A predictive feature does not independently establish profitability.

Do not present proposed validation procedures as completed experiments.

Completed investigations and their results belong to empirical-study
documentation or explicitly identified empirical sections.

## Relationship to Implementation

The scientific specification should remain independent of unnecessary
implementation details.

Document computational requirements when they affect:

- Mathematical equivalence.
- Numerical precision.
- Temporal correctness.
- State transitions.
- Information availability.
- Output validity.
- Computational feasibility.

Distinguish the formal method from its Python, Rust, historical,
or streaming implementation.

Do not introduce a particular data structure, execution topology,
or optimization as a mathematical requirement unless necessary.

Where several implementations satisfy the same methodology,
document their shared semantics and relevant differences.

## Presentation

| Element | Usage |
|---|---|
| Prose | Motivation, reasoning, decisions, interpretation |
| Equations | Formal definitions, transformations, and constraints |
| Tables | Symbols, parameters, assumptions, and outputs |
| Diagrams | Methodological stages, dependencies, and temporal relationships |
| Plots | Observed behavior, mathematical illustrations, and diagnostics |
| Code blocks | Concise algorithmic examples when necessary |
| Admonitions | Critical validity conditions, leakage risks, and limitations |
| Collapsible sections | Extended derivations, proofs, and supplementary examples |
| Footnotes | Scientific references and implementation traceability |

Keep principal equations, assumptions, causal restrictions,
validity conditions, and material limitations visible.

Use plots and diagrams only when they materially improve understanding.

Clearly distinguish theoretical illustrations from empirical results.

## Verification

Select verification appropriate to the methodology.

Relevant checks include:

- Mathematical consistency.
- Dimensional consistency.
- Numerical stability.
- Boundary behavior.
- Recursive-state correctness.
- Causality and information leakage.
- Independently calculated reference values.
- Implementation equivalence.
- Sensitivity to parameters and assumptions.
- Empirical robustness across representative conditions.

Distinguish planned verification from completed verification.

Report unresolved definitions, unsupported assumptions, and
unavailable evidence explicitly.

## Anti-Patterns

Avoid:

- Mathematical notation used merely to imply sophistication.
- Equations without interpretation.
- Hidden assumptions, state, parameters, or transformations.
- Arbitrary defaults and unexplained numerical constants.
- Treating observed market patterns as proof of participant intent.
- Confusing mathematical correctness with predictive usefulness.
- Confusing optimization performance with independent validation.
- Presenting speculative relationships as established findings.
- Excessive implementation detail obscuring the methodology.
- Duplicating complete mathematical definitions from related documents.
- Inventing research results or scientific references.

## Core Principle

A scientific specification must establish exactly what a method computes,
why that representation is meaningful, under which conditions it remains
valid, and how its mathematical correctness and empirical usefulness
can be independently evaluated.
