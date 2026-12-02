# MD Writing Rule — Feature Specification Standard

This document defines the mandatory structure and formatting rules for all feature specification Markdown files.

The objective is:

- Structural consistency across layers
- Mathematical clarity
- Explicit state definition
- Deterministic documentation
- Zero ambiguity in implementation

---

# 0. Global Structure (Mandatory Order)

Every feature file must follow this exact section order:

0. Purpose  
1. Mathematical Specification  
2. Detection Logic (if applicable)  
3. Hyperparameters (if applicable)  
4. Production Configuration  
5. Structural Data  
6. Core Insight  
7. Output Variables  

If a section is not applicable, it may be omitted — but numbering must remain consistent.

No reordering is allowed.

---

# 1. Mathematical Specification (Segmentation Rules)

Section 1 is the only section allowed to use numeric hierarchical segmentation.

It must use:

- 1.1  
- 1.2  
- 1.3  
- 1.4  

Subsections are allowed:

- 1.2.1  
- 1.2.2  

No other section may use numeric subsection segmentation.

---

## 1.1 Required Content Discipline

Within Mathematical Specification:

- Every symbol must be defined before use.
- Constants (e.g., ε, τ) must be explicitly declared.
- Units must be declared (seconds, bars, ticks, etc.).
- If decay is used, half-life formulation must be explicitly written.
- No implicit assumptions.

---

# 2. Detection Logic

This section is only included if the feature performs classification, filtering, or event triggering.

It must:

- Describe qualitative behavior
- Define optional thresholds explicitly
- Describe failure modes

No new mathematical state may be introduced here.

---

# 3. Hyperparameters

This section must:

- List all tunable parameters explicitly.
- Provide symbol, meaning, and effect.
- Include expected value ranges.

No implicit hyperparameters allowed.

All decay constants must appear here if configurable.

---

# 4. Production Configuration

Must include:

- Required Inputs
- Update Frequency
- Warmup Requirements
- Numerical Guards
- Memory Complexity

No implementation details (code-level logic) allowed.

---

# 5. Structural Data

Must include a compatibility table listing structural sources.

Format:

| Structural Feature | Role | Notes |

Each row must classify input as:

- Primary
- Derived
- Context
- Not Used

No ambiguity allowed.

---

# 6. Core Insight

Must explain:

- What structural phenomenon is captured
- What rising values indicate
- What falling values indicate
- What extreme values imply

No formulas allowed here.

Conceptual clarity only.

---

# 7. Output Variables (Mandatory for State-Producing Features)

This section is required for all features that produce any stored state or derived output.

It must use a table format:

| Output Variable | Symbol | Type | Description |

Where:

- Type ∈ {Scalar, State, Field}
- Scalar = instantaneous value
- State = recursively updated persistent variable
- Field = price-bucket or grid-indexed structure

No equations allowed inside this section.

It must clearly define:

- What is stored
- Dimensionality
- Whether stateful or instantaneous

---

# 8. Separation of Concerns

Layer responsibilities must remain strict:

Layer A:
- Spatial aggregation only
- No detection logic
- No independent smoothing

Layer C:
- Temporal recursion
- Structural diagnostics
- State modeling

No cross-layer leakage allowed.

---

# 9. Prohibited Practices

The following are forbidden:

- Undocumented smoothing
- Implicit decay constants
- Mixed time/bar half-life definitions
- Hidden dependencies
- Detection logic inside spatial aggregation layers
- Introduction of new hyperparameters outside Section 3

---

# 10. Required Minimal Guarantees

Every feature specification must explicitly answer:

1. What are the strict inputs?
2. What is the mathematical transform?
3. What state (if any) is stored?
4. What are the tunable parameters?
5. What structural sources are consumed?
6. What are the exact output variables?

---

# 11. Naming and Namespacing

Namespace format: <layer>.<category>.<feature>[.<variant>]


Examples:

- lA.spatial.grid.absorption
- lC.flow.absorption.ewma
- lC.state.ewma.spread_depth

Namespace must reflect:

- Layer responsibility
- Functional category
- Specific feature behavior

---

# 12. Deterministic Specification Rule

A feature specification must be:

- Sufficient to implement without additional clarification
- Unambiguous in symbol usage
- Explicit in units and decay structure
- Self-contained within the defined structure

No implementation guesswork allowed.

---

This document defines the authoritative standard for all feature Markdown specifications.






Inline math in \(...\)

Display math in \[ ... \]

Clean symbolic layout

No $

No LaTeX environments

No ambiguity

Strict MD section order (0–7)
