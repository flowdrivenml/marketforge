Methodology documentation describes how spectra constructs, transforms, optimizes, and validates financial-machine-learning objects. It covers bars, features, labels, models, validation procedures, and the relationships between them.

These pages are written as **living scientific specifications**, not as university-style study reports. The traditional Abstract–Introduction–Methods–Results–Discussion structure remains suitable for reporting a completed experiment, but it is unnecessarily repetitive for permanent technical documentation.

Scientific quality should come from precise definitions, explicit assumptions, mathematical formulation, causal boundaries, reproducible procedures, validation criteria, and references—not from imitating the section names of an academic paper.

### Organization

Methodology is organized first by domain and then by method:

```text
methodology/
├── index.md
├── bars/
│   ├── index.md
│   ├── time-bars.md
│   ├── activity-bars.md
│   ├── imbalance-bars.md
│   ├── run-bars.md
│   └── optimization.md
├── features/
│   ├── index.md
│   ├── returns/
│   ├── volatility/
│   ├── order-flow/
│   ├── liquidity/
│   └── optimization.md
├── labels/
│   ├── index.md
│   ├── fixed-horizon.md
│   ├── triple-barrier.md
│   ├── volatility-targets.md
│   └── optimization.md
├── models/
│   ├── index.md
│   ├── predictive-probes.md
│   └── selection.md
└── validation/
    ├── causality.md
    ├── temporal-validation.md
    ├── candidate-validity.md
    ├── statistical-diagnostics.md
    └── economic-validation.md
```

A domain index explains the purpose, taxonomy, and relationships of its methods. Individual pages document substantial constructions or transformations. Optimization pages explain how alternative methods and parameter configurations are compared.

Shared validation procedures are documented once and referenced from bars, features, labels, and models.

### Common Document Structure

Every methodology page uses the following common spine where applicable:

```text
Summary
Purpose and scope
Formal definition
Inputs and assumptions
Method
Parameters and invariants
Causality and temporal semantics
Outputs and interpretation
Validation
Limitations and failure modes
Implementation
References
```

Sections that do not apply should be omitted rather than filled with artificial content.

#### Summary

State what the method does, why it exists, and where it belongs in the system. This replaces a formal abstract and should normally require only one or two paragraphs.

#### Purpose and Scope

Define the problem addressed by the method, its intended use, and its boundaries. Explicitly identify related problems that the method does not solve.

#### Formal Definition

Provide the mathematical or algorithmic definition using consistent notation. Define every nonstandard symbol and link shared terms to the glossary.

When several formulations exist, identify the exact formulation implemented by `mlfindgen`.

#### Inputs and Assumptions

Specify required data, units, sampling assumptions, ordering requirements, and market-state assumptions. Distinguish mathematical assumptions from practical implementation requirements.

#### Method

Describe the calculation or construction procedure in causal order. The method should be precise enough to reproduce independently without relying on the implementation source.

#### Parameters and Invariants

Separate configurable parameters from properties that must remain fixed.

For every important parameter, specify its role, domain, constraints, dependencies, and effect on the method. Exact types and defaults belong in the configuration reference and should not be duplicated unnecessarily.

#### Causality and Temporal Semantics

State what information is available at each calculation time, whether the method requires warm-up, when its output becomes observable, and how future information is excluded.

This section is required whenever the method operates on ordered market data.

#### Outputs and Interpretation

Define the produced values, their units, valid range, timestamp semantics, missing-value behaviour, and intended interpretation.

Describe what the output can support without overstating what it proves.

#### Validation

Explain how correctness and usefulness are evaluated. Depending on the method, validation may include:

```text
mechanical invariants
numerical tests
causality checks
structural requirements
statistical diagnostics
temporal evaluation
predictive evaluation
economic evaluation
baseline comparison
```

Shared protocols should be linked rather than repeated.

#### Limitations and Failure Modes

Document known weaknesses, unstable regimes, sensitivity to assumptions, degenerate cases, and conditions under which the output becomes unreliable.

This section should distinguish a genuine invalid state from an unusual but legitimate market condition.

#### Implementation

Link the methodology to its Rust and Python implementations, public configuration, result schemas, and relevant tests.

Implementation-specific optimization and performance details belong here only when they affect observable behaviour or reproducibility.

#### References

List the primary papers, books, standards, or empirical evidence supporting the method. References should justify concrete choices rather than serve as decoration.

### Optional Sections

Additional sections are included according to the document type.

A construction method may add:

```text
Algorithm
Initialization and warm-up
Numerical properties
Computational complexity
Worked example
```

An optimization method may add:

```text
Objective
Search space
Fixed study contract
Candidate-generation procedure
Validity requirements
Evaluation protocol
Selection procedure
Persisted evidence
```

A validation method may add:

```text
Threat model
Acceptance criteria
Diagnostic measurements
Uncertainty estimation
Decision rule
```

A completed empirical study may use:

```text
Research question
Experimental design
Data
Results
Discussion
Threats to validity
Conclusion
```

The empirical-report structure is reserved for reporting evidence. It should not become the default structure for permanent method definitions.

### Document Boundaries

Length alone is not a reason to divide a methodology page. A document should remain unified when its sections collectively define one coherent method or study protocol.

A separate document is appropriate when a section:

- defines an independently reusable method;
    
- serves a different reader objective;
    
- has its own inputs, outputs, and validation;
    
- evolves independently from the parent document;
    
- becomes shared across multiple domains; or
    
- is reference material rather than methodological explanation.
    

The resulting system should allow a reader to understand one method completely in one place while following links to shared terminology, metrics, configuration, validation protocols, and implementation details.
