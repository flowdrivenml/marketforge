# Workspace Structure

Status: Planned architecture.

## 1. Directory Layout

```text
workspace/
├── research/
├── experiments/
├── components/
├── pipelines/
├── models/
├── templates/
├── instances/
├── deployments/
└── benchmarks/
```

This layout defines ownership and discovery boundaries.

Create individual directories only when their functionality is required.

## 2. Research

Location: `workspace/research/`

Contains:

- Research projects.
- Jupyter notebooks.
- Scientific investigations.
- Mathematical derivations.
- Project-local Python source.
- Research-specific templates.
- Experimental methodology.

Illustrative structure:

```text
research/
└── liquidity-imbalance/
    ├── project.toml
    ├── notebooks/
    ├── templates/
    └── src/
```

Preserve existing unmanaged research directories.

Research project management follows the applicable Lab research specifications.

## 3. Experiments

Location: `workspace/experiments/`

Contains:

- Experimental configuration snapshots.
- Optimization studies.
- Optuna storage.
- Experimental runs.
- Evaluation results.
- Generated figures.
- Predictions.
- Research artifacts.

Illustrative structure:

```text
experiments/
└── <project-id>/
    ├── studies/
    └── runs/
        └── <run-id>/
            ├── manifest.json
            └── artifacts/
```

Associate managed experiments with stable project identities.

Allow unregistered local experiments.

Preserve immutable registered results independently of subsequent experimentation.

## 4. Components

Location: `workspace/components/`

Contains user-developed implementations compatible with applicable Workshop contracts.

Potential categories include:

- Connectivity.
- Data processing.
- Market state.
- Analytics.
- Inference.
- Decision.
- Execution.
- Infrastructure.

Illustrative structure:

```text
components/
└── analytics/
    └── custom-imbalance/
        ├── component.toml
        ├── Cargo.toml
        ├── src/
        └── tests/
```

Component-specific structure follows Workshop development contracts.

Support:

- Component scaffolding.
- Local compilation.
- Contract compatibility validation.
- Conformance testing.
- Benchmarking.
- Explicit registration.

Custom components must remain independently editable before registration.

Do not automatically add every experimental Rust project to the repository Cargo workspace.

Resolve Cargo workspace membership according to existing build and isolation requirements.

Registered components follow Workshop Registry ownership and versioning contracts.

## 5. Pipelines

Location: `workspace/pipelines/`

Contains reusable processing specifications.

Potential workloads include:

- Historical acquisition.
- Financial normalization.
- Merge and Convert processing.
- Feature computation.
- Research preprocessing.
- Model evaluation.
- Data preparation.

Pipeline specifications may reference registered components, datasets and applicable user-developed implementations.

Preserve existing pipeline execution and validation contracts.

Avoid introducing competing pipeline definition formats where existing representations are sufficient.

## 6. Models

Location: `workspace/models/`

Contains:

- Model architecture definitions.
- Training configurations.
- Feature specifications.
- Preprocessing definitions.
- Model checkpoints.
- Evaluation artifacts.
- Exported inference artifacts.

Illustrative structure:

```text
models/
└── liquidity-forecast/
    ├── model.toml
    ├── src/
    ├── configurations/
    ├── checkpoints/
    └── exports/
```

Maintain explicit relationships between model versions, training datasets, preprocessing requirements and feature schemas.

Defer detailed model lifecycle contracts to future ML design specifications.

## 7. Instances

Location: `workspace/instances/`

Contains user-defined executable compositions.

Support future instance categories:

- Live market-data processing.
- Recording collectors.
- Analytical instances.
- Inference instances.
- Trading instances.

Illustrative structure:

```text
instances/
├── btc-collector/
│   └── instance.toml
└── btc-strategy/
    └── instance.toml
```

Instance definitions may specify:

- Financial inputs.
- Component implementations.
- Processing graphs.
- Numerical representations.
- Initialization requirements.
- Execution topology.
- Resource requirements.
- Compilation settings.

Workshop Builder owns composition resolution, compatibility validation and executable generation.

Keep deployment-specific information independently configurable.

## 8. Deployments

Location: `workspace/deployments/`

Contains reusable deployment definitions.

Illustrative structure:

```text
deployments/
├── targets/
│   ├── local-vm.toml
│   └── remote-linux.toml
└── profiles/
    ├── development.toml
    └── low-latency.toml
```

Potential responsibilities:

- Remote host aliases.
- Target architecture.
- CPU compatibility requirements.
- Runtime placement.
- Resource allocation.
- Service configuration.
- Deployment policies.

Reference instance definitions independently.

Allow the same logical instance to target multiple compatible deployment environments.

Resolve secrets through existing credential infrastructure.

## 9. Benchmarks

Location: `workspace/benchmarks/`

Contains custom benchmark definitions, workloads and experimental performance investigations.

Support:

- Component-specific benchmarks.
- Composition benchmarks.
- Alternative implementation comparisons.
- Hardware-specific experiments.
- Numerical representation comparisons.
- End-to-end workload measurements.

Reuse Workshop benchmarking infrastructure where applicable.

Formal performance evidence submitted to Workshop follows its independent validation and registration requirements.

Preserve existing research benchmarks in their current locations until explicitly migrated.

## 10. Workspace Discovery

Forge should progressively support:

```text
mf workspace list
mf workspace show
mf workspace inspect
```

Exact command contracts remain subject to CLI design.

Discover supported managed artifacts through explicit descriptors and applicable directory conventions.

Requirements:

- Avoid recursively scanning large datasets and generated artifact directories.
- Detect conflicting managed identities.
- Preserve unknown files.
- Report malformed descriptors explicitly.
- Permit independent use of individual Workspace domains.
- Avoid mandatory global Workspace initialization.

## 11. Implementation Constraints

Directory structures and descriptor names are illustrative unless established by an owning subsystem.

Do not create speculative parsers, registries or configuration schemas solely to populate this structure.

Preserve existing user content and functioning workflows.
