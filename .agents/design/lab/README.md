# MarketForge Research

The [local implementation](IMPLEMENTATION.md) includes research projects,
notebooks, exact data selection, snapshot publication, explicit registration,
local Optuna studies and comparisons. See [studies and registered results](../../../docs/content/research/studies.md)
for supported workflows. Section 6 lists future integrations.

## 1. Objective

Provide an integrated environment for financial research, feature development, statistical analysis, parameter optimization, strategy evaluation and future machine learning development.

Research must remain notebook-native, independently executable and compatible with existing MarketForge financial datasets.

## 2. Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| Workspace | User research projects, notebooks, experimental implementations |
| Forge Lab | Research management, Python APIs, optimization and result tracking |
| Engine Lab | Computationally intensive financial processing |
| Workshop | Reusable components, validation, registration and compilation |
| PostgreSQL | Registered research metadata, results and provenance |
| Parquet | Large structured experimental outputs |
| Optuna | Optimization studies and trial management |

Preserve the architectural boundaries established in [Repository Architecture](../platform/repository-structure.md).

## 3. Research Model

| Entity | Definition |
|---|---|
| Project | Persistent research investigation |
| Notebook | Interactive scientific document |
| Study | Defined investigation or optimization objective |
| Run | Individual execution of an experimental configuration |
| Trial | Individual parameter evaluation within an optimization study |
| Result | Immutable registered snapshot of an experimental outcome |
| Artifact | Persisted experimental output |

A project may contain multiple notebooks, studies and results.

A notebook may participate in multiple studies.

A study may continue across multiple notebook sessions.

A result may originate from an ordinary experiment without an associated optimization study.

Persistent identity must remain independent of notebook filenames, directory names and interactive kernel sessions.

## 4. Research Principles

- Keep scientific reasoning and experimentation inside Jupyter notebooks.
- Preserve direct access to Python libraries and native optimizer interfaces.
- Make research registration explicit.
- Permit local experimentation without PostgreSQL connectivity.
- Preserve exact financial semantics and dataset provenance.
- Separate interactive experimentation from verified reproducibility.
- Keep generated experimental outputs separate from maintained research source.
- Avoid mandatory tracking services and execution frameworks.
- Preserve existing research notebooks and workflows.

## 5. Research Lifecycle

1. Create a research project.
2. Formulate hypotheses and evaluation criteria.
3. Select financial datasets.
4. Develop and evaluate experimental implementations.
5. Perform optional parameter optimization.
6. Validate selected configurations.
7. Register significant results explicitly.
8. Promote reusable implementations through applicable Workshop workflows.

Research registration does not establish production readiness, financial correctness or suitability for Live deployment.

## 6. Future Integration

Potential future capabilities include:

- Machine learning training.
- Model registration.
- Distributed optimization.
- Automated experiment execution.
- MLflow integration.
- Research result visualization.
- Workshop component promotion.
- Reproducible notebook execution.

Defer these capabilities until concrete requirements justify implementation.

## 7. Related Specifications

- [Research Projects](PROJECTS.md)
- [Research tracking and immutable results](IMPLEMENTATION.md#61-local-publication-before-registration)
- [Optimization](OPTIMIZATION.md)
- [Implementation Plan](IMPLEMENTATION.md)
