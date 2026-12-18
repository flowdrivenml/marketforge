# Studies and registered results

Use the [Lab environment](getting-started.md) on Linux. Project files, study
history and saved snapshots live in the workspace. Registered results live
in a selected PostgreSQL registry. Only registration and registered reads
in this workflow require a database.

## Start from a reviewed project

To reuse selected project files, review their contents for secrets and
untrusted code first. In the example, `starter` is a directory containing
a README and a helper module. Choose a new destination name.

```bash
mf template create starter --from ./starter --include README.md --include src/helper.py
mf template validate starter
mf --json research init copy --template starter --preview
mf research init copy --template starter --confirm DIGEST
```

Replace `DIGEST` with the preview's `preview` field after checking the
reference, fingerprint, destination and files. If the template declares
parameters, repeat the same `--param NAME=JSON` arguments on both calls.
Changes require a new preview. The copy gets a fresh UUID and records
the resolved parameters and source fingerprint in `generation.json`.

A bundle accepts `README.md`, Python helpers directly in `src/`, example
TOML files ending in `.example.toml` directly in `config/` and notebooks
directly in `notebooks/` or `templates/`. Import strips notebook execution
state and outputs. Both source and cleaned files must fit the 8 MiB
per-file limit. Names of notebooks in `templates/` must start with an
ASCII letter or digit and use at most 96 letters, digits, underscores
or hyphens before the extension. Renaming a bundle directory does not
change its declared name or version. Duplicate identities and imports
that exceed the inventory limits are rejected.

Remove project-specific Forge Data setup cells before
import. Review the copied code before running it.

In the TUI, open **Lab → Projects** or **Lab → Notebooks** and create
an item. Supply a reference from `mf template list` and optional parameters
as a JSON object. Check the preview before choosing **Create**. Leave the
template field empty for ordinary creation.

## Run and reopen a local study

Start with the [synthetic declaration](notebooks.md#compare-study-definitions-offline)
in a `liquidity` project. This demonstration forecasts a constant price
for a tiny synthetic series. It searches only the first eight samples.
The final two samples stay outside the objective. Run the following once
in the same notebook.

```python
from uuid import uuid4
from forge.lab.optimization.sessions import open_study

prices = (1, 2, 1, 3, 5, 6, 4, 3, 8, 9)
def error(trial):
    estimate = trial.suggest_int("constant", 1, 9)
    return sum(abs(value - estimate) for value in prices[:8]) / 8

demo = study.model_copy(update={
    "study_id": uuid4(), "workload": "synthetic-constant@1",
    "implementation": "python-constant@1", "search_space": "constant@1",
    "evaluation": "first-eight@1",
})
digest = demo.digest
print(demo.export(), digest)
with open_study(project, demo) as session:
    session.optimize(error, n_trials=2)
```

Retain the export, digest, source, data and software versions independently.
On restart, restore `demo` with `StudyDefinition.load(export)`, restore
`digest` and reopen the same project. Restore the objective and its inputs.
Keep the same Optuna version. Run this block once to add two trials and
capture the selected values.

```python
with open_study(project, demo, resume_digest=digest) as session:
    session.optimize(error, n_trials=2)
    selected = session.selection(session.study.best_trial.number, method="minimum error")
print(selected)
```

Close the writer before inspecting history. Substitute the retained study
UUID and digest in the last command.

```bash
mf --json research studies liquidity
mf --json research trials liquidity STUDY_UUID --digest DIGEST --limit 2 --offset 2
```

Listings use a default page size of 25, with a maximum of 100. Follow
`next_offset` for studies and trials. A truncated inventory reached the
directory scan limit. A missing effective ceiling can indicate unavailable
dependencies, storage damage or a busy study. Check `issues` and close any
writer before retrying. In **Lab → Studies**, press Enter for trial pages
and the declaration.

Persistent `sequential@1` studies use local SQLite and one writer.
A higher total trial ceiling is the only supported extension. Keep using
the original digest. Failed and pruned trials count toward the ceiling.
A trial queued with `session.study.enqueue_trial` reserves a slot. The
next call to `session.optimize` consumes queued slots first, including on
resume. For example, with one trial left, queue one candidate and request
`n_trials=1`. Native Optuna operations can exceed the ceiling. Keep them
within budget to preserve managed resume and selection.
The seeded sampler restarts with the seed plus the stored trial count
modulo 2³². A resumed sequence may differ from uninterrupted execution.

If initial creation stopped before storage publication, retry the same
declaration without a resume digest. After an abrupt SQLite writer exit,
keep `trials.db` and `trials.db-journal` together. Read-only inspection may
be unavailable until recovery. Close all writers and resume the original
study with its saved digest. After verifying the declaration and file
identities, the exclusive session lets SQLite roll back any unfinished
transaction before checking the Optuna backend. Never delete the journal
to force a restart.

If trials remain unresolved, inspect
`session.interrupted` before optimizing again. Reconcile each trial with
its actual outcome or use `session.fail_interrupted(number)` to mark a
failed attempt. Use native Optuna handles only inside the session.

## Register a selected result

Registration is explicit. First publish a snapshot. Preserve the run
UUID, digest and selection for a possible retry.

```python
from forge.lab.tracking import Metric, prepare, publish

run = uuid4()
snapshot = publish(project, prepare(project, run, metrics={
    "error": Metric(value=selected.objectives[0], unit="USD", meaning="Mean absolute price error"),
}))
snapshot_digest = snapshot.manifest["sha256"]
print(run, snapshot_digest)
```

On an already configured testing registry with core migration
`0028_research.sql`, the following notebook cell writes one result.
Check the target before running it. Supply only nonsecret version strings.

```python
import optuna
from forge.shared.database.connection import database_connection, database_dsn

dsn = database_dsn(project.paths.root, testing=True)
async with database_connection(dsn, testing=True) as connection:
    record = await project.register_result(
        connection, run, digest=snapshot_digest, selection=selected,
        environment={"optuna": optuna.__version__},
    )
print(record["result_id"])
```

Close the study before registering. `record["payload"]["selection"]["completed"]`
counts completed trials at selection. The separate `trial_observation`
in the payload records the baseline digest and completed count observed
during first registration. Failed and pruned trials stay outside this
count. For in-memory studies, busy or missing storage, or missing Optuna,
the observation is unavailable and its count is null. A mismatched study
or trial fails verification. Older records can lack this observation.
Comparisons flag missing registration counts in `missing_evidence`.

An identical retry returns the same registered identity and observation,
even after later trials. Conflicting
evidence for the same project and run is rejected. Artifact files remain
local. `mf research snapshots liquidity RUN_UUID` verifies local files.
The local snapshot keeps its original unregistered label after registration.
CLI inspection masks credential-like field names in text and JSON. This
changes only the display. Never save credentials in a snapshot.

## Compare registered results

Substitute result UUIDs from the testing registry. Use `--offset` and
`--limit` to page through results. Keep the environment selector explicit.
The CLI defaults to production for registry commands.

```bash
mf --json research results liquidity --testing
mf --json research result RESULT_UUID --testing
mf --json research compare RESULT_UUID OTHER_UUID --testing
```

When you start in Lab, the first successful Results page pins the verified
registry identity for this session. A later page from another registry
fails. Check the environment before opening a fresh session. The monitor
shows the most recent connection state. A pending status check from an
earlier environment cannot replace the verified Lab connection. Local study and snapshot browsing
requires no connection.

Inspection verifies the stored registration, snapshot digest and typed
values before presenting them. It cannot verify current artifact bytes.
Confirm the registry identity and compare input fingerprints, metric
definitions, evaluation methods and missing evidence before interpreting
differences. The comparison separates run parameters from selected trial
parameters, constraint outcomes and study definition changes. A missing
trial parameter differs from a recorded null value. Boolean, integer and
floating-point values retain distinct types. The CLI and TUI mask fields
with credential-like names.
Use **Lab → Results**, F2, **Pin result**, then **Compare with pinned**
on another result in the same project and registry.

For an intentional repeat, start a separate run and pass
`reproduced_from=UUID(previous_result_id)` at registration. This records
the relationship. The comparison shows each side's `reproduced_from`
and whether either directly names the other in `directly_related`.
Independent reproduction still requires separate
verification of code, data, execution and outputs.

## Review template requirements

A managed project or notebook template can declare requirements in
`template.toml`. Each list permits up to 32 short descriptions of at
most 160 characters each. Use nonsecret declarations only.

```toml
[dependencies]
python = ["polars>=1"]
rust = ["serde 1"]
capabilities = ["normalized trades"]
project_types = ["research"]
minimum_schema = 1
```

Preview shows the requirements and resolved parameters, including defaults.
Only template schema 1 is supported. Review compatibility yourself. Forge
does not check the environment, import modules or install dependencies
from these declarations. Changing requirements invalidates confirmation.

Import, validation and generation reject a notebook with a reserved
`forge-data` setup cell. Make a separate copy, remove that project-bound
cell yourself and review the remaining code before importing. To attach
a new selection, use **Use in Research** from Data.
