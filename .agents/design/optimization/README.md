# MarketForge Optimization

[Local studies](STUDIES.md) support sequential Optuna research and
explicit Python objectives. The [Live adapter](../../../forge/lab/optimization/LIVE.md)
supports a separate controlled workflow. The domain and priority tables
describe architectural scope. They do not establish measured improvements
or readiness for remote execution.

## 1. Objective

Provide shared optimization infrastructure for financial research, machine learning, computational components, static Live compositions, compilation and deployment environments.

Use Optuna as the initial optimization backend.

Preserve independent scientific methodologies and evaluation contracts across optimization domains.

## 2. Optimization Domains

| Domain | Optimization dimensions |
|---|---|
| Research | Indicators, transformations, statistical parameters |
| Machine learning | Hyperparameters, architectures, feature selection |
| Backtesting | Signals, thresholds, portfolio configuration |
| Components | Implementations, representations, algorithms |
| Live | Runtime configuration, networking, execution topology |
| Compilation | Compiler profiles, target CPU, LTO, PGO |
| Host | CPU affinity, scheduling, NUMA, resource allocation |
| Network | Socket configuration, polling, interrupt moderation |

Support numerical, categorical, conditional and architectural optimization.

## 3. Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| Forge Lab Optimization | Study management, parameter selection, optimization orchestration |
| Forge Lab Evaluation | Scientific objectives and evaluation methodology |
| Workshop Registry | Component identities, capabilities and compatibility evidence |
| Workshop Conformance | Correctness verification |
| Workshop Benchmarking | Performance measurements and evidence |
| Workshop Builder | Composition resolution, specialization and compilation |
| Deployment Runner | Local and remote execution, host configuration and supervision |
| Live | Execution of selected computational compositions |

Keep optimization infrastructure outside continuous Live execution.

## 4. Implementation Organization

Use `forge/lab/optimization/` as the initial shared Python implementation location.

Potential internal responsibilities:

- Study management.
- Search-space construction.
- Objective integration.
- Constraint evaluation.
- Trial orchestration.
- Storage configuration.
- Result analysis.
- Optimization reporting.

Reuse existing domain-specific implementations for benchmarking, compilation, registration and deployment.

Avoid duplicating Optuna functionality.

## 5. Optimization Lifecycle

1. Define the optimization objective.
2. Establish evaluation and correctness requirements.
3. Resolve compatible search dimensions.
4. Establish baseline measurements.
5. Generate candidate configurations.
6. Resolve required executable artifacts.
7. Execute controlled trials.
8. Validate correctness and collect measurements.
9. Evaluate objectives.
10. Select promising candidates.
11. Validate candidates independently.
12. Register selected results or execution profiles.

## 6. Design Principles

- Preserve direct notebook interaction.
- Support programmatic execution independently of notebooks.
- Keep optimization optional.
- Preserve reproducible workload definitions.
- Avoid unnecessary recompilation.
- Reuse compatible immutable computational artifacts.
- Distinguish configuration compatibility from measured performance.
- Preserve unsuccessful experimental evidence.
- Require explicit promotion of selected configurations.
- Avoid mandatory external optimization services.

## 7. Implementation Priority

| Stage | Capability |
|---|---|
| O01 | Shared Optuna integration and persistent studies |
| O02 | Python research and Rust computational objectives |
| O03 | Controlled Live benchmark execution |
| O04 | Runtime and transport optimization |
| O05 | Component and compilation optimization |
| O06 | Linux host optimization |
| O07 | Remote optimization |
| O08 | Advanced networking optimization |
| O09 | Automated execution-profile generation |

Stages may progress independently where dependencies permit.

## 8. Related Specifications

- [Studies](STUDIES.md)
- [Search Space](SEARCH_SPACE.md)
- [Trial Execution](TRIAL_EXECUTION.md)
- [Evaluation](EVALUATION.md)
- [Artifact Caching](ARTIFACT_CACHING.md)
