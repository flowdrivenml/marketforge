# Jupyter notebooks

Launch JupyterLab from the [research environment](getting-started.md). Download a notebook, save it inside your MarketForge checkout, and open it with that environment's kernel. Each notebook uses existing data and asks you to select the exact publication or file to read.

| Notebook | Existing input | What it demonstrates |
| --- | --- | --- |
| [Normalized trades and depth](../examples/notebooks/normalized.ipynb) | A normalized trade or L2 depth file | Find files by event kind, inspect the schema, preview projected time-filtered rows |
| [Merged trades and depth](../examples/notebooks/merged.ipynb) | A combined merge such as the Bybit Quick Start output | Inspect logical streams, filter events, preview one partition, and use a projected lazy scan |
| [Converted valuations](../examples/notebooks/converted.ipynb) | A committed converted publication | Find outputs by quote currency, inspect valuation evidence, and preview exact values |

If you prefer an example with tiny synthetic files, use the existing [dataset inspection notebook](../examples/notebooks/dataset_inspection.ipynb) and save the adjacent [fixture builder](../examples/notebooks/dataset_fixtures.py) in the same directory. That notebook creates temporary fixtures. The three notebooks above read existing MarketForge datasets.

For integer nanosecond bounds, Decimal256, and projected scans, see [Arrow and Polars](arrow-polars.md). For the available selectors and reader options, see the [Python API reference](python-api.md).

## Open a project

After [creating a project](getting-started.md#start-a-local-research-project),
run the interactive command with the locked Lab group from the checkout.

```bash
uv run --project forge --locked --no-default-groups --group lab mf research open liquidity
```

This launches JupyterLab on loopback with the selected directory as its
server root. Use the normal Jupyter authentication flow and keep access
URLs private. Open `notebooks/exploration.ipynb` and choose the Python 3
kernel. The generated notebook starts with a Markdown prompt and an
empty code cell. Creation runs no code. If launch fails, the notebook
remains available to retry in an environment with JupyterLab installed.

The interactive command uses the terminal for the server session.
Use `--json` for non-interactive commands, including [study history and registered results](studies.md).

## Reuse a notebook template

Use the locked [Lab environment](getting-started.md) for import, validation
and generation. The original `mf research notebook PROJECT NAME` command
still creates an empty notebook without Lab dependencies. From the checkout
with the Forge environment active, preview a built-in notebook for the
`liquidity` project.

```bash
mf template list --project liquidity
mf template show builtin:exploration
mf template validate builtin:exploration
mf --json research notebook liquidity study --template builtin:exploration --preview
```

Check the destination, template reference, fingerprint and cell count.
Copy the `preview` digest from the JSON response into the confirmation
command in place of `DIGEST`.

```bash
mf research notebook liquidity study --template builtin:exploration --confirm DIGEST
```

Preview writes nothing. Confirmation renders again and checks the same
project, path, source and inputs. Preview again after a change. Choose a
new name if the destination exists. The new notebook records the template
reference, fingerprint and resolved parameters under `metadata.marketforge`.
It remains editable even if the original template disappears.

### Import and select

```bash
mf template create flow --from ./analysis.ipynb
mf template create flow --from ./analysis.ipynb --project liquidity
mf template show project:research/notebooks/flow@1.0.0 --project liquidity
```

The first import copies a notebook into `workspace/templates/research/notebooks/`.
The second uses the selected project's `templates/` directory. Plain
`.ipynb` files in either directory use their filename stem and version
`1.0.0`. Use a unique name, a scoped name like `workspace:flow`, or a
fully qualified reference. Multiple versions require an explicit version.
Repair duplicate identities before selection.

Import and generation preserve cell order, source, attachments, kernel
and language metadata, tags and slideshow settings. They remove saved
outputs, counters, widget state and transient metadata from the copy.
Review code before running it. These commands do not execute cells,
install packages or remove secrets embedded in source text.

### Declare inputs

For a versioned template, put one notebook under `flow-v2/files/` and
the following `flow-v2/template.toml` in the same template root.

```toml
schema_version = 1

[template]
name = "flow"
version = "2.0.0"
category = "research/notebooks"

[parameters.symbol]
type = "string"
required = true

[parameters.window]
type = "integer"
minimum = 1
maximum = 100
default = 10
```

```bash
mf research notebook liquidity study2 --template workspace:flow@2.0.0 --param 'symbol="BTCUSDT"' --preview
```

Supply the same arguments on confirmation. Each `--param NAME=JSON`
sets one non-secret value. Types are `string`, `integer`, `float`,
`boolean` and `enum` (strings with an `allowed` list). Numeric bounds
are inclusive. Optional inputs without defaults are omitted. Parameters
generate a new leading Python cell named `forge-inputs` using literal
assignments. Reserve this cell ID in a Python template. Existing cells
remain unchanged.

Use simple names starting with an ASCII letter or digit and containing
letters, digits, hyphens or underscores. Parameter identifiers start
with an ASCII letter and follow Python naming rules. Use notebook format
4 through minor version 5. Each template file is limited to 8 MiB.
Discovery accepts up to 256 entries per root and 32 MiB in total.

## Read a selection from Data

In Forge, select normalized, merged or converted data and choose
**Use in Research**. Review the project, Python template, members, file
coverage and interval before confirming. The displayed observed range
does not impose a time filter. The requested start is inclusive and
the end exclusive, in integer nanoseconds on the selected clock.

Review the generated notebook before running it. Its first cell
(`forge-data`) reopens the project by UUID and checks every input
against the reviewed registry and environment. Use the Lab environment
in the same checkout with access to that registry and its files.
The notebook stores the references and checks, without copying data
or connection credentials. Preview and creation do not execute cells.

After running the setup cell, `research_project` is the
[local project](python-api.md#open-a-research-project). Each entry of
`research_inputs` corresponds to one reviewed row in selection order.
For example, to inspect the first row's files individually, run

```python
for rows in research_inputs[0]:
    print(rows.request, rows.membership)
    display(rows.head(5, columns=["instrument_id"]))
```

A normalized row retains its selected primary file IDs in order.
Merged and converted entries each open the selected stream through
one publication or indexed output. No global ordering across files
is implied. If an input disappears, changes membership or cannot be
resolved unambiguously, reopening fails. Each registry read uses its
own transaction. Restart the kernel before retrying to avoid reusing
variables from an earlier successful run.

Reserve the cell ID `forge-data` and parameter names `research_project`
and `research_inputs` for this workflow. The optional `forge-inputs`
parameter cell follows the setup cell. Raw archives are unsupported.

## Compare study definitions offline

Use `forge.lab.optimization` to check a proposed change before opening
study storage. This example declares a synthetic trades selection and a
held-out interval for the existing `liquidity` project. Generate the
study UUID once and keep the exported definition for later comparisons.

```python
from uuid import UUID, uuid4
from forge.lab import Research, StreamRequest
from forge.lab.optimization import Input, Objective, Partition, StudyDefinition, compare

project = Research.open("liquidity")
start = 1793059200000000001
selection = StreamRequest(
    stream_id="example.spot.X.trades", kind="trades",
    start=start, end=start + 1000,
)
study = StudyDefinition(
    schema_version=1, project_id=UUID(project.project.id), study_id=uuid4(), revision=1,
    objectives=(Objective(name="error", revision="1", meaning="Mean absolute price error",
                          unit="USD", direction="minimize"),),
    inputs=(Input(name="trades", dataset="synthetic@1", selection=selection),),
    partitions=(Partition(name="holdout", start_ns=start + 800, end_ns=start + 1000),),
    workload="forecast@1", implementation="baseline@1", evaluation="held-out@1",
    environment="research@3", search_space="windows@2", constraints=None,
    sampler="random@1", pruner=None, seed=7, concurrency=1, storage="sequential@1",
    trial_ceiling=20,
)
saved = StudyDefinition.load(study.export())
requested = study.model_copy(update={"trial_ceiling": 30})
print(compare(saved, requested))
```

The expected outcome is `extension` with only `trial_ceiling` changed.
The ceiling counts total trials. Versioned references use `name@revision`
with letters, digits, dots, underscores or hyphens on each side.
Supply new references whenever the underlying definitions change.
Include software versions and policy settings in those referenced
definitions. The comparison reads no referenced files or backend.
Use exact integer nanoseconds and half-open intervals. Keep objectives,
inputs and partitions in order. The SHA-256 `digest` covers the entire
export, including the budget.

A different project or study gives `foreign`, a new definition revision
gives `revision`, and an identical declaration gives `equal`. Other
changes give `incompatible`, including a smaller budget. The
`differences` tuple lists changed fields. Invalid declarations raise
validation errors. This check provides no evidence of trial history,
optimizer state, scientific validity or deterministic continuation.

### Reopen a pinned study definition

To keep the declaration from the previous example, publish it once on
Linux. The file is the canonical export, up to 4 MiB, under
`workspace/experiments/<project UUID>/studies/<study UUID>/definition.json`.
Publication requires exclusive directory rename. Retrying the identical
declaration is safe. A conflicting declaration or unexpected directory
contents cause an error.

```python
from forge.lab.optimization import baselines

digest = baselines.create(project, study)
project_id = project.project.id
study_id = str(study.study_id)
print(project_id, study_id, digest)
```

Record these three values independently in your research notes. After
restart, restore them as strings. Use the retained digest to detect
changes even when the file contains a different valid declaration.

```python
from uuid import UUID
from forge.lab import Research
from forge.lab.optimization import baselines

project = Research.open(project_id)
original = baselines.reopen(project, UUID(study_id), digest=digest)
proposal = original.model_copy(update={"trial_ceiling": 30})
decision = baselines.preflight(project, UUID(study_id), proposal, digest=digest)
print(decision.outcome)
```

This example prints `extension`. Both reads leave the original ceiling
at 20. They create no trial database and run no objectives.

## Inspect studies and registered results

In the workspace, select a project in **Lab → Projects**. **Studies**
lists its local declarations. **Results** reads the selected registry and
requires a connection. Filter the current page, press Enter to inspect a
record, or use F2 to choose a comparison baseline and another result.
Switching projects clears the baseline. A saved local snapshot appears
under **Snapshots** even when it has never been registered.
