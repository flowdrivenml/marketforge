# Local research sessions

Open a [research project](../../docs/content/research/notebooks.md) and declare the exact study as in that guide. Install Forge's locked `lab` group to run Optuna. Declaration comparison, project management and snapshot inspection still work without Optuna or a database connection.

## Sequential optimization

Use a fresh study UUID for the following small objective. Set the workload, input, metric and search space references in your definition to match your actual notebook before running it.

```python
from forge.lab.optimization.sessions import open_study

def objective(trial):
    return abs(trial.suggest_int("x", 0, 10) - 5)

digest = study.digest
with open_study(project, study) as session:
    session.optimize(objective, n_trials=2)
    selected = session.selection(session.study.best_trial.number, method="minimum error")
```

Retain the original definition and digest independently. After restarting, load the definition, restore the objective and pass `resume_digest=digest`. Use `session.interrupted` to identify trials left running by interruption. Check each outcome before calling `session.fail_interrupted(number)` or completing it with native `session.study.tell`. A history of completed and unsuccessful trials survives restart. Internal sampler state does not. Reopening with a fixed seed may repeat suggestions.

* `sequential@1` uses Optuna SQLite under the study's `optuna/` directory on Linux. Only one cooperating session may own it. Keep the directory private and avoid editing the database or its identity attributes. Use `memory@1` for a disposable study without filesystem publication.
* The supported sampler references are `random@1` and `tpe@1` with the declared seed. A null pruner disables pruning. `median@1` uses Optuna defaults. Exact Optuna version, directions and pinned scientific declaration must match. Only a higher total trial ceiling may extend a study. The original declaration remains unchanged.
* Use the native `session.study` only within the context. `session.optimize` enforces sequential execution and counts failed and pruned trials against the budget. Native ask/tell and callbacks remain the notebook author's responsibility. Explicitly select a completed trial by number for multiple objectives, preserving the objective order and applicable constraint outcomes.
* `forge.lab.optimization.baselines.discover(project)` lists declarations in bounded pages. The backend flag indicates a storage file is present. It supplies no independent digest or validation of history.

The notebook owns temporal isolation, interpretation of declared references, independent holdout evaluation and selection methodology. Persistence alone cannot establish unbiased research results.
