# Optimization Studies

The [offline definition check](#9-offline-comparison-of-declared-definitions) is implemented. Storage integration and study execution remain planned.

## 1. Study Model

A study represents a persistent optimization problem with a defined objective, search space, execution environment and evaluation methodology.

Support:

- Interactive notebook studies.
- Programmatic Python studies.
- Local executable studies.
- Remote executable studies.
- Hardware-specific studies.

Use stable identities independent of notebook filenames and process lifetimes.

## 2. Study Definition

Preserve applicable:

| Property | Responsibility |
|---|---|
| Study identity | Persistent identification |
| Revision | Scientific or technical definition revision |
| Domain | Research, ML, Live, compilation or deployment |
| Objectives | Metrics and optimization directions |
| Search space | Parameters and permissible combinations |
| Constraints | Compatibility and acceptance requirements |
| Inputs | Datasets, workloads and fixtures |
| Environment | Applicable hardware and software requirements |
| Sampler | Parameter selection policy |
| Pruner | Early termination policy |
| Evaluation | Measurement methodology |
| Budget | Trials, duration, resources or expenditure |
| Storage | Persistent optimization backend |

Allow domain-specific extensions.

## 3. Python API

Illustrative interface:

```python
from forge.lab.optimization import Study

study = Study.open(
    name="tokio-latency-v1",
    direction="minimize",
    seed=42,
    resume=True,
)
```

Support ordinary Optuna objective functions.

```python
def objective(trial):
    interval = trial.suggest_int(
        "event_interval",
        8,
        256,
    )

    result = runner.evaluate(
        event_interval=interval,
    )

    return result.latency.p99


study.optimize(objective, n_trials=100)
```

Support native Optuna ask-and-tell execution for externally controlled trials.

```python
trial = study.ask()

configuration = resolve_candidate(trial)

result = runner.evaluate(configuration)

study.tell(trial, result.score)
```

Production implementations must handle unsuccessful trials, cancellation and interrupted execution explicitly.

Preserve access to native Optuna capabilities.

## 4. Storage

| Backend | Application |
|---|---|
| In-memory | Disposable experiments |
| SQLite | Local sequential persistent studies |
| PostgreSQL | Concurrent and distributed optimization |

Optuna owns its internal study and trial representation.

MarketForge owns scientific definitions, workload identities, executable references, verification evidence and registered outcomes.

Avoid duplicating complete optimizer histories across storage systems.

If PostgreSQL is selected, isolate Optuna-managed tables from Forge-managed migration ownership.

## 5. Study Compatibility

Validate compatibility before resuming existing studies.

Account for applicable changes to:

- Objectives and measurement boundaries.
- Financial semantics.
- Dataset identities.
- Experimental partitions.
- Workload definitions.
- Component implementations.
- Execution environment.
- Search-space semantics.
- Constraints.
- Sampling and pruning configuration.

Permit compatible extensions such as increasing the trial budget.

Require explicit revision or creation of another study when changes invalidate historical comparability.

## 6. Reproducibility

Distinguish:

- Persistent trial history.
- Study continuation.
- Optimizer internal-state continuation.
- Deterministic parameter suggestion reproduction.

Record relevant versions, seeds, concurrency settings and optimizer configuration.

Preserve applicable sampler and pruner state when exact continuation is required and supported.

## 7. Result Promotion

Selected configurations must preserve:

- Study identity and revision.
- Trial identity.
- Parameter values.
- Objective values.
- Constraint outcomes.
- Artifact identities.
- Environment requirements.
- Independent validation evidence.

Subsequent optimization must preserve previously promoted results.

Promotion remains explicit.

## 8. Verification

Verify:

- Study creation and discovery.
- Persistence across process restarts.
- Compatible resumption.
- Incompatible configuration rejection.
- Failed and pruned trial handling.
- Interrupted trial reconciliation.
- Multi-objective studies.
- Reproducible selected-result snapshots.

## 9. Offline comparison of declared definitions

**Implemented O01.1.** Before storage integration, let a researcher compare
two declared definitions of the same study in a fresh Python process.
This is the definition check in §5. A matching declaration cannot prove
that a backend contains the expected history or authorize a resume.

Use an explicit schema version, stable study identity and definition
revision. For research include the project UUID. Bind ordered objective
identities, meanings, units and directions, workload and implementation
revisions, input identities and selections, evaluation partitions and
method, applicable environment, search space and constraints, sampler,
pruner, versions, seeds, concurrency and storage policy. Use explicit
absence where permitted. Reject incomplete declarations. Reference
versioned domain definitions or content digests for complex policies.
Keep distribution construction and trial state with Optuna. Do not
derive scientific identity from a filename, callable representation,
transient path or an ambient environment dump.

Define deterministic, versioned serialization and comparison. Preserve
exact scalar types, ordered sequences and objective priority. Reject
duplicate keys, ambiguous values, nonfinite numbers and unknown versions.
Compare validated content and report stable field differences without
dumping private input data. Distinguish invalid input, a different
study or revision, incompatible changes, equality and a compatible
extension. For this first scope only an increase in the positive integer
total trial ceiling with all other terms fixed qualifies as an extension.
Retain the full budget in the record. A larger ceiling cannot mask a
change in objective, data split or sampler. Comparison never mutates
either side, suggests parameters or claims deterministic continuation.
