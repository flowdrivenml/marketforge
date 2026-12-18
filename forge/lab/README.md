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

Retain the original definition and digest independently. After restarting, load the definition, restore the objective and pass `resume_digest=digest`. Use `session.interrupted` to identify trials left running by interruption. Check each outcome before calling `session.fail_interrupted(number)` or completing it with native `session.study.tell`. A history of completed and unsuccessful trials survives restart. Internal sampler state does not. On resume the seeded sampler starts from the original seed plus the number of existing trials modulo 2³². This avoids replaying the initial random stream on every restart. It does not reproduce an uninterrupted optimizer state. If interrupted before SQLite publication, retry creation with the identical declaration and no resume digest.

* `sequential@1` uses Optuna SQLite under the study's `optuna/` directory on Linux. Only one cooperating session may own it. Keep the directory private and avoid editing the database or its identity attributes. Use `memory@1` for a disposable study without filesystem publication.
* The supported sampler references are `random@1` and `tpe@1` with the declared seed. A null pruner disables pruning. `median@1` uses Optuna defaults. Exact Optuna version, directions and pinned scientific declaration must match. Only a higher total trial ceiling may extend a study. The original declaration remains unchanged.
* Use the native `session.study` only within the context. Closing a persistent session retires its SQLite connection factory, so a retained handle cannot acquire a connection to another study. `session.optimize` enforces sequential execution and counts failed and pruned trials against the budget. Native `enqueue_trial` entries reserve one slot each. Optimization consumes queued entries before creating new trials. Keep native ask/tell, callbacks and enqueues within the declared ceiling. Excess entries block further managed optimization, selection, observation and resume. Explicitly select a completed trial by number for multiple objectives, preserving the objective order and applicable constraint outcomes.
* `forge.lab.optimization.baselines.discover(project)` lists declarations in bounded pages. The backend flag indicates a storage entry is present. The original ceiling stays in `baseline_ceiling`. An inaccessible or busy backend has no reported effective ceiling. For bounded read-only trial pages use `sessions.history(project, study.study_id, digest=digest, limit=25, offset=0)` after closing the writer.

The notebook owns temporal isolation, interpretation of declared references, independent holdout evaluation and selection methodology. Persistence alone cannot establish unbiased research results.

## Register and compare results

Core migration `0028_research.sql` is required on the selected registry. Registration is explicit. First use [snapshot publication](tracking/__init__.py) and retain the run UUID and snapshot digest. With a verified Forge database connection called `connection`, run the following in a notebook.

```python
from uuid import UUID, uuid4
from forge.lab.tracking import Metric, prepare, publish, registry

run = uuid4()
snapshot = publish(project, prepare(project, run, metrics={
    "error": Metric(value=1, meaning="Synthetic absolute error", unit="ticks")
}))
digest = snapshot.manifest["sha256"]
saved = await project.register_result(connection, run, digest=digest)
page = await registry.results(connection, UUID(project.project.id))
record = await registry.detail(connection, UUID(saved["result_id"]))
```

For a selected trial, also pass `selection=selected` from the study context. Supply only explicitly reviewed nonsecret version strings in `environment`. Preserve these arguments across retries. The selected parameters, trial number, objective values and `selection.completed` describe the time of selection. Close the writer before registration. First registration separately captures `trial_observation.completed` using the pinned local Optuna study. Memory, missing or busy storage and unavailable Optuna yield a null observation count. Subsequent retries preserve the original observation, including its absence on older records. The database stores an immutable copy of the declaration, including artifact fingerprints. Artifact bytes stay with the local run. Use `tracking.inspect` for current file integrity. Database inspection works independently of these files and never implies they still exist.

A retry rechecks the publication and returns the same registered identity when the declaration agrees. Changing a published run, its digest or the registration evidence cannot replace history. A caller-owned outer transaction must commit before other sessions can see the registration. The original snapshot stays unchanged and carries its local unregistered label. Only the PostgreSQL record establishes registration.

Call `await registry.compare(connection, first_id, second_id)` with result UUIDs for exact stored values, metric definitions, selections and provenance differences. `reproduced_from=first_id` on a later registration declares a separate attempt in the same project. An explicit link does not independently verify reproduction, equal inputs or financial correctness.

## Multi-file research templates

Use `mf template create starter --from path/to/project --include notebooks/first.ipynb --include src/helper.py` to import selected sources into `workspace/templates/research/projects/starter/`. Review each file for sensitive content first. The importer accepts direct Python helpers, notebooks in `notebooks/` or `templates/`, `config/*.example.toml` and `README.md`. It never recursively imports a project, follows links, copies the managed project descriptor or executes cells. Remove any project-bound Forge Data setup cell before import. Notebook execution state and outputs are stripped.

Use `mf template validate starter` to check the descriptor and contents. In Python, call `forge.lab.projects.bundles.generate(paths, "new", "starter", {})` to preview. Supply its `preview` digest as the fifth argument to publish. The new project receives a fresh UUID and independent files. If you declare parameters in `template.toml`, supply reviewed values in the fourth argument. Helpers and notebooks can read the validated typed values under `parameters` in the generated project's `generation.json`, along with the source fingerprint and generation time. Changed template bytes require a fresh preview.

## Time-aware evaluation

`forge.lab.evaluation.walk_forward(development, holdout, train_ns=..., validation_ns=..., horizon_ns=..., embargo_ns=...)` takes two chronological `Partition` values. It yields complete pairs of half-open training and validation intervals. Set `expanding=True` to keep the initial training start. Supply the largest forward label horizon. A sample at time *t* with horizon *h* uses observations through *t + h*. The last eligible training label must precede validation by the embargo, and the final eligible validation label must likewise precede the holdout. The held-out interval stays outside the optimizer's folds.

Apply `restrict(rows, partition)` to the original `ResearchRows` for each interval. The operation retains the selection's clock and narrows its predicates. Choose a clock consistent with information availability, fit state separately for every fold and use independently initialized validation paths. Include the exact partitions and a versioned method in the study definition. Any use of the final interval for selection must be disclosed in the evaluation method and requires another untouched interval for an independent claim.

## Inspect studies and compare results in Forge

Choose a project under Lab. **Studies** lists local declarations and available trial ceilings. Enter opens a declaration and ten trials at a time. Close the writer first. Missing Lab packages and damaged or busy storage can leave the ceiling unavailable. Refresh after resolving the issue. Browsing never creates or resumes a study.

**Results** queries the selected PostgreSQL registry. Enter opens stored evidence. From F2, pin a result, select another result in the same project and registry, then choose **Compare with pinned**. Read compatibility and missing evidence before comparing values. Use **Clear baseline** to remove the pin. Filters operate within the current page. Local Snapshots remain distinct from registered Results.
