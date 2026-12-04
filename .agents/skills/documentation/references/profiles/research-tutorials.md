# Research Tutorials — Documentation Profile

## Purpose

Guide technical readers through reproducible market-data exploration,
financial analysis, feature experimentation, and model-development workflows.

Research tutorials connect methodological understanding with practical
execution without replacing formal scientific specifications.

## Default Authoring Parameters

~~~yaml
document_kind: workflow
audience: technical

density: compact
mathematical_depth: standard
implementation_detail: moderate

prose_style: continuous
section_policy: adaptive

visual_density: moderate
collapsible_depth: moderate

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Use `empirical-study` when documenting a completed investigation rather
than demonstrating an analytical procedure.

Infer operation mode and documentation status from available evidence.

## Document Categories

| Category | Purpose |
|---|---|
| Data discovery | Locate datasets, instruments, streams, and partitions |
| Data exploration | Inspect schemas, distributions, coverage, and observations |
| Data preparation | Construct suitable inputs for research |
| Feature exploration | Calculate and inspect financial features |
| Statistical analysis | Investigate distributions, dependencies, and relationships |
| Model experimentation | Demonstrate training and evaluation procedures |
| Visualization | Interpret market-data structures and analytical results |
| Notebook tutorial | Present an executable, reproducible investigation |

## Recommended Structure

1. Research objective.
2. Required data and environment.
3. Data selection and preparation.
4. Analytical procedure.
5. Results and visualization.
6. Interpretation.
7. Validation and limitations.
8. Related methodologies and references.

Adapt the structure to the investigation.

A simple dataset-access tutorial may require only a few explanatory
paragraphs and executable examples.

## Composition

- Begin with a concrete analytical question or research objective.
- Explain the purpose of each significant transformation.
- Present code and technical reasoning together.
- Introduce mathematical definitions when necessary for interpretation.
- Reference formal methodology specifications instead of repeating them.
- Explain why particular data, parameters, and analytical methods are selected.
- Connect observations to subsequent analytical decisions.
- Preserve uncertainty and methodological limitations.
- Avoid teaching unrelated programming or statistical fundamentals.

Prefer the reasoning sequence:

**Question → Data → Method → Observation → Interpretation**

Assume familiarity with Python, numerical computing, statistics,
and relevant machine-learning fundamentals.

## Data Selection & Preparation

Establish applicable:

- Dataset identity, provider, instrument, venue, and market category.
- Observation types, timestamp semantics, and quantity units.
- Requested interval and actual coverage.
- Schema, precision, and data-quality constraints.
- Stream selection, temporal alignment, and ordering.
- Filtering, sampling, aggregation, and missing-value handling.
- Transformations applied before analysis.

Distinguish raw observations from processed data and derived features.

Preserve exact financial representations where required. Explain
any conversion to approximate numerical representations.

Do not silently remove observations, alter temporal ordering,
or change financial semantics.

## Code & Notebooks

- Use established public research interfaces and project conventions.
- Include necessary imports, dependencies, and initialization.
- Organize examples into coherent analytical stages.
- Make notebook execution order and state dependencies explicit.
- Avoid hidden state from previously executed notebook cells.
- Prefer bounded queries and representative data selections.
- Use explicit random seeds when stochastic reproducibility matters.
- Explain non-obvious transformations alongside their implementation.
- Link reusable notebooks or scripts instead of duplicating extensive code.

A notebook should be understandable and reproducible from its declared
starting environment.

Distinguish executable examples from pseudocode and methodological
illustrations.

## Temporal Correctness

For time-dependent financial research, establish:

- Event and information availability timestamps.
- Temporal alignment across instruments, streams, features, and labels.
- Feature initialization and warmup.
- Rolling estimation and normalization windows.
- Training, validation, and testing boundaries.
- Parameter estimation periods.
- Look-ahead and information leakage controls.

Do not treat chronological sorting alone as proof of causality.

Transformations fitted using historical samples must respect the
information available within the relevant evaluation period.

Follow the assigned mathematical reference for formal temporal definitions.

## Visualization

Use visualization to investigate and interpret meaningful properties,
not merely to decorate documentation.

| Visualization | Application |
|---|---|
| Time series | Temporal behavior, feature evolution, market regimes |
| Histograms and densities | Empirical distributions and dispersion |
| Scatter plots | Relationships between variables |
| Heatmaps | Spatial liquidity, correlations, conditional behavior |
| Event-aligned plots | Responses surrounding selected market events |
| Diagnostic plots | Residuals, model errors, calibration, instability |
| Comparative plots | Differences between methods, configurations, or instruments |

Define axis meanings, units, observation populations, and relevant
transformations.

Distinguish raw, normalized, aggregated, and estimated quantities.

Use consistent scales for meaningful comparisons. Explain material
filtering or selection effects.

Do not infer causation, profitability, or predictive usefulness from
visual patterns alone.

## Results & Interpretation

Distinguish:

- Illustrative examples.
- Descriptive observations.
- Statistical estimates.
- Validated empirical findings.
- Hypotheses requiring further investigation.

Explain what each result establishes and what remains uncertain.

Report relevant sample sizes, estimation conditions, and limitations.

Avoid interpreting correlations as causal relationships or in-sample
performance as evidence of out-of-sample generalization.

Do not fabricate measurements, plots, statistical significance,
or experimental conclusions.

## Presentation

| Element | Usage |
|---|---|
| Prose | Analytical reasoning, decisions, interpretation |
| Code blocks | Reproducible research operations |
| Equations | Relevant definitions and transformations |
| Tables | Dataset properties, parameters, metrics, comparisons |
| Plots | Empirical behavior, relationships, and diagnostics |
| Admonitions | Leakage risks, numerical constraints, validity conditions |
| Collapsible sections | Extended code, supplementary results, alternative methods |

Keep the principal methodology, material assumptions, and limitations visible.

Use moderate visual density when it improves analytical understanding.

## Verification & Reproducibility

Select verification appropriate to the tutorial.

Relevant checks include:

- Dataset and fixture availability.
- Executable code and API compatibility.
- Schema and numerical correctness.
- Deterministic transformations where required.
- Temporal alignment and leakage controls.
- Notebook execution from a clean environment.
- Reproducibility of reported results and figures.
- Consistency between conclusions and available evidence.

For completed experiments, identify the implementation revision,
input data, configuration, and relevant execution environment.

Report unexecuted examples and unavailable dependencies explicitly.

A successful tutorial execution does not independently establish
scientific validity or model generalization.

## Relationships to Other Documentation

Research tutorials demonstrate practical analytical procedures.

- Concepts establish shared financial and technical semantics.
- References define exact interfaces and data contracts.
- Scientific methods establish formal mathematical methodologies.
- Development documentation explains implementation architecture.
- Empirical studies document completed investigations and evidence.

Link to authoritative definitions rather than duplicating them.

## Anti-Patterns

Avoid:

- Long notebooks without a clear research objective.
- Code blocks disconnected from technical reasoning.
- Hidden data dependencies and notebook state.
- Unbounded dataset loading for small demonstrations.
- Silent precision loss or undocumented transformations.
- Data leakage through preprocessing or parameter estimation.
- Unexplained plots and misleading visual comparisons.
- Presenting exploratory observations as validated findings.
- Inventing successful execution or experimental results.
- Duplicating complete mathematical specifications.

## Core Principle

A research tutorial should enable a technical reader to reproduce
an analytical procedure, understand its methodological decisions,
interpret its results, and recognize the boundaries of its conclusions.
