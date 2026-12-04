## Platform

`mlfindgen` documentation will use **Material for MkDocs** and be published through **GitHub Pages**.

Markdown files in the repository remain the source of truth. GitHub Actions rebuilds and publishes the website whenever documentation changes are merged. The generated website is the canonical reading experience; GitHub remains the location for source, review, issues, and development.

Documentation is organized around the system and the reader’s purpose—not around whether a component is implemented in Rust or Python.

## Information Architecture

|Section|Purpose|
|---|---|
|Get started|Installation, quickstart, and essential terminology|
|Architecture|Components, data flow, artifacts, and the Rust–Python boundary|
|Methodology|How bars, features, labels, and models are optimized and validated|
|Guides|Task-oriented instructions for using and extending the framework|
|Reference|Configuration, metrics, schemas, CLI, glossary, and public APIs|
|Development|Repository structure, testing, reproducibility, performance, and contribution|

```text
docs/
├── index.md
├── getting-started/
│   ├── installation.md
│   ├── quickstart.md
│   └── core-concepts.md
├── architecture/
│   ├── system-overview.md
│   ├── data-flow.md
│   ├── rust-python-boundary.md
│   └── artifact-lifecycle.md
├── methodology/
│   ├── evaluation-philosophy.md
│   ├── bar-optimization.md
│   ├── feature-optimization.md
│   ├── label-validation.md
│   ├── model-validation.md
│   ├── economic-validation.md
│   └── final-selection.md
├── guides/
│   ├── create-a-study.md
│   ├── configure-a-contract.md
│   ├── inspect-results.md
│   └── reproduce-an-experiment.md
├── reference/
│   ├── configuration.md
│   ├── metrics.md
│   ├── result-schemas.md
│   ├── glossary.md
│   ├── python-api.md
│   └── rust-api.md
├── development/
│   ├── repository-structure.md
│   ├── testing.md
│   ├── reproducibility.md
│   ├── performance.md
│   └── contributing.md
└── decisions/
    ├── frequency-is-a-contract.md
    ├── fixed-predictive-probes.md
    └── nested-candidate-selection.md
```

Pages and sections should be added only when content exists. The structure is a destination, not a requirement to create empty documentation.

## Documentation Responsibilities

Each type of information has one canonical owner.

|Information|Canonical source|
|---|---|
|Methodological rules and rationale|Methodology|
|Step-by-step usage|Guides|
|Parameter names, types, defaults, and constraints|Configuration reference|
|Metric definitions and aggregation|Metrics reference|
|Persisted result fields|Result schemas|
|Project terminology|Glossary|
|Python interfaces|`mkdocstrings`|
|Rust interfaces|`rustdoc`|
|Historical reasons for foundational choices|Decision records|

Other pages link to the canonical definition instead of reproducing it. This prevents terminology, parameters, and metrics from drifting between documents.

## Methodology Documents

Each major optimization domain receives one coherent, potentially long document. Length alone is not a reason to split it.

The existing note becomes:

```text
methodology/bar-optimization.md
```

It should contain the complete bar-selection narrative:

```text
Objective and scope
Deployment contract
Candidate space and calibration
Predictive probe
Optimization-study design
Candidate validity
Statistical diagnostics
Temporal evaluation and purging
Fold evaluation
Trial aggregation
Finalist selection
Limitations and references
```

A document should be split only when its sections serve different reader goals, evolve independently, or constitute reusable reference material.

## Progressive Disclosure

Documentation supports three levels of detail.

### Visible protocol

All information required to understand or implement the procedure remains visible:

- Contracts and invariants.
- Inputs and outputs.
- Required steps.
- Rejection conditions.
- Leakage controls.
- Optimization objectives.
- Aggregation and selection rules.

### Expandable explanation

Optional material is placed in collapsible sections:

- Worked examples.
- Derivations.
- Extended intuition.
- Scientific background.
- Alternatives and edge cases.
- Secondary implementation details.

```markdown
??? rationale "Why frequency is fixed"

    Optimizing frequency would confound bar construction with temporal
    aggregation. Alternative frequencies therefore define separate
    deployment contracts.
```

Binding requirements must never exist only inside collapsed content.

### Linked reference

Reusable definitions belong in reference pages:

```markdown
The primary classification objective is
[log loss](../reference/metrics.md#log-loss "Lower is better").
```

A term may provide a short tooltip and a link to its complete definition. Standard concepts are explained once, while methodology pages describe only their project-specific role.

## Rust and Python

Material for MkDocs provides the shared conceptual documentation.

Rust owns performance-critical event processing, bar construction, and mechanical checks. Python owns statistical validation, optimization orchestration, predictive probes, and analysis. This boundary is explained once in the architecture section.

Language-specific reference material is generated separately:

```text
Material for MkDocs → complete documentation website
mkdocstrings        → public Python API
rustdoc             → public Rust API
```

Only public interfaces are promoted into the main API navigation. Private helpers receive code-level documentation when necessary but do not create public documentation noise.

## Page Standard

Every page uses one H1 followed primarily by H2 and H3 headings. Methodology pages normally contain:

```text
Objective
Scope and non-goals
Definitions
Contracts or assumptions
Procedure
Validity requirements
Outputs
Limitations
References
```

Normative language remains consistent:

- **Must** — binding requirement.
- **Must not** — prohibited operation.
- **Should** — recommended default with justified exceptions.
- **May** — optional capability.

Code fences are reserved for executable code, configuration, commands, schemas, and output. Prose, short enumerations, and conceptual relationships use paragraphs, lists, tables, or diagrams.

## Decision Records

Foundational decisions receive short records containing:

```text
Status
Context
Decision
Consequences
```

Methodology states the current rule. Decision records preserve why it was adopted without interrupting the main procedure with historical discussion.

## Publication Workflow

```text
Edit Markdown
    ↓
Commit and push
    ↓
Build and validate in GitHub Actions
    ↓
Publish to GitHub Pages
```

The initial website can use:

```text
https://pavlovanat.github.io/mlfindgen/
```

A custom domain may be added later without changing the documentation structure.

## Initial Scope

The first version should contain only:

```text
docs/
├── index.md
├── architecture/
│   └── rust-python-boundary.md
├── methodology/
│   ├── index.md
│   └── bar-optimization.md
├── reference/
│   ├── metrics.md
│   ├── result-schemas.md
│   └── glossary.md
└── development/
    └── index.md
```

The bar-optimization page establishes the initial writing system: terminology, heading structure, callout types, reference links, citations, and visual style. Later documentation follows the same conventions.

## Core Principle

The main path remains dense, precise, and expert-oriented. Navigation, search, tooltips, expandable explanations, and canonical reference pages provide additional depth without weakening the methodological narrative.
