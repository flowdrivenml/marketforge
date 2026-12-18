# Research Optimization

The optional [session adapter](../../../forge/lab/optimization/sessions.py)
implements notebook objectives in memory or sequential SQLite. See
[the current Python and CLI examples](../../../docs/content/research/studies.md).
The shorthand in §§3 and 9 illustrates the intended workflow. The
implemented entry points are `open_study` and `Research.register_result`.

## 1. Objective

Provide persistent, reproducible parameter optimization directly from Jupyter notebooks.

Use Optuna as the initial optimization backend.

Preserve native Optuna functionality and permit direct interaction with its study and trial interfaces.

## 2. Ownership

| Component | Responsibility |
|---|---|
| Notebook | Objective function, scientific assumptions, execution and analysis |
| Forge Lab Optimization | Study creation, persistence configuration, compatibility and registration integration |
| Optuna | Sampling, trial management, pruning and optimization |
| Engine Lab | Applicable computational workloads |
| Research Tracking | Explicit registration of selected outcomes |

Do not implement an independent optimization engine.

Do not require objective functions to be registered as standalone scripts.

## 3. Notebook API

Illustrative interface:

```python
study = project.optimization.study(
    name="imbalance-window-v1",
    direction="maximize",
    seed=42,
    resume=True,
)
```

Objective functions remain ordinary notebook-defined Python functions.

```python
def objective(trial):
    window = trial.suggest_int(
        "window",
        10,
        500,
    )

    decay = trial.suggest_float(
        "decay",
        0.01,
        0.99,
    )

    return evaluate(
        window=window,
        decay=decay,
    )


study.optimize(
    objective,
    n_trials=1000,
)
```

Return a native Optuna study or an equivalent interface preserving access to native capabilities.

Permit users to supply compatible:

- Samplers.
- Pruners.
- Search spaces.
- Callbacks.
- Optimization directions.
- Stopping criteria.
- Multi-objective configurations.

Avoid duplicating Optuna's configuration language.

## 4. Study Persistence

Support:

| Backend | Intended usage |
|---|---|
| In-memory | Disposable exploratory optimization |
| SQLite | Local sequential persistent studies |
| PostgreSQL | Future concurrent and distributed studies |

Initially implement in-memory and local sequential persistence.

Store generated local optimization databases under:

```text
workspace/experiments/<project-id>/studies/<study-id>/
```

Optuna owns its internal database structure and trial history.

MarketForge stores study identity, scientific configuration, provenance and references required for registered results.

Do not replicate complete Optuna trial histories inside the MarketForge research schema.

Keep optimizer storage independently usable when MarketForge result tracking is unavailable.

## 5. Study Identity and Compatibility

Assign stable study identities within the research project.

Persist a versioned study definition containing applicable:

- Objective identity and revision.
- Objective directions.
- Dataset identities.
- Financial input selections.
- Feature definitions.
- Evaluation partitions.
- Evaluation metric definitions.
- Search-space configuration.
- Sampler and pruner configuration.
- Random seeds.
- Relevant implementation versions.

Require explicit scientific configuration where automatic inference is unreliable.

Before resuming optimization, validate compatibility with the persisted definition.

Reject incompatible resumption or require creation of a new study identity.

Increasing the trial budget must remain possible without invalidating an otherwise compatible study.

Preserve historical trials when creating a revised study.

## 6. Reproducibility

Distinguish:

- Persistence of completed trial history.
- Resumption of an existing optimization study.
- Exact continuation of optimizer internal state.
- Deterministic reproduction of parameter suggestions.

Record applicable sampler and pruner configuration, dependency versions, seeds and concurrency settings.

Persistent trial history alone does not establish deterministic continuation.

Do not claim deterministic reproducibility without sufficient optimizer-state and execution evidence.

## 7. Financial Evaluation

Support optimization against explicitly defined financial evaluation contracts.

Potential evaluation dimensions include:

- Predictive accuracy.
- Information coefficient.
- Forecast error.
- Risk-adjusted returns.
- Drawdown.
- Turnover.
- Transaction costs.
- Execution latency.
- Memory consumption.
- Feature computation cost.

Preserve metric names, definitions, units and optimization directions.

Support user-defined constraints and multi-objective optimization.

## 8. Temporal Validation

Financial optimization must respect temporal information availability.

Support applicable:

- Chronological train-validation-test partitions.
- Rolling evaluation.
- Expanding windows.
- Walk-forward validation.
- Purging and embargo intervals.
- Independent out-of-sample evaluation.

Preserve exact partition boundaries and evaluation methodology in registered results.

Prevent future observations from influencing earlier features, decisions or fitted transformations.

Distinguish optimization objectives from independent validation and final test metrics.

Repeated selection against a test interval must be reflected in the reported evaluation evidence.

Do not claim out-of-sample validity for intervals used during optimization.

## 9. Result Registration

Allow explicit registration of selected optimization outcomes.

```python
result = await project.register_result(
    name="imbalance-optimized-v1",
    study=study,
    trial=study.best_trial,
    datasets=[dataset],
    metrics=validation_metrics,
    artifacts={
        "equity_curve": equity_curve,
    },
)
```

Capture:

- Study identity and definition revision.
- Selected trial number.
- Selected parameter values.
- Objective values.
- Trial state.
- Completed trial count at registration.
- Independent evaluation metrics.
- Applicable constraints.
- Selection methodology.

For multi-objective optimization, support explicit selection of Pareto-optimal trials.

Snapshot selected values at registration. Preserve the selection-time
count in `selection.completed`. For a persistent study, first registration
uses its original declaration digest and an inactive, read-only Optuna
backend to check the selected values and count completed trials. Store
that count and pin separately in `trial_observation`. This is an observation
made during registration, before the PostgreSQL write. It does not imply
a distributed transaction between SQLite and PostgreSQL.

Record an unavailable count explicitly for memory studies, missing
dependencies, busy writers or inaccessible files. Reject incompatible
evidence. Retries reuse the original observation. Older records without
this field establish only the count at selection.

Later study execution must preserve previously registered outcomes.

## 10. Computational Efficiency

Avoid repeatedly loading identical financial datasets for every trial where compatible reuse is possible.

Permit notebook-managed reuse of:

- Immutable input data.
- Precomputed features independent of trial parameters.
- Compatible computational resources.
- Prepared Engine workloads.

Ensure independent mutable state for individual evaluations.

Prevent state leakage across trials and evaluation partitions.

Measure objective evaluation cost separately from optimizer overhead.

When parallel execution is introduced, account for nested parallelism, CPU allocation, memory consumption and contention with other MarketForge workloads.

## 11. Deferred Capabilities

- Distributed optimization.
- Remote optimization workers.
- Automated notebook execution.
- Dedicated optimization CLI execution.
- MLflow integration.
- Custom optimization algorithms.
- GPU scheduling.
- Automated model promotion.
