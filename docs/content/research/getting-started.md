# Getting started with Python

Start with an existing publication, such as the merge from the [Quick Start](../getting-started/quickstart.md). From the checkout, install the locked research dependencies and start JupyterLab:

```bash
uv sync --project forge --locked --no-default-groups --group lab
uv run --project forge --locked --no-default-groups --group lab jupyter lab
```

This creates or updates the uv environment under `forge/.venv` by default. The standard installer has its own runtime environment. In JupyterLab choose the Python 3 kernel from the lab you just launched. If you connect from an existing Jupyter server, register the research kernel first and select **MarketForge Research**:

```bash
uv run --project forge --locked --no-default-groups --group lab python -m ipykernel install --user --name marketforge-research --display-name "MarketForge Research"
```

In a notebook under the checkout, Forge finds the project root by searching upward. To work elsewhere, set `MARKETFORGE_PROJECT_ROOT` or pass `MarketData(root=...)`. The default data root is `data` relative to the checkout. If your Forge workspace uses another storage root, pass it explicitly as `data_root`. A relative data root or path passed to `open()` resolves against the project root.

```python
from forge.datasets import MarketData

market = MarketData()
matches = market.discover(metadata_only=True).find(
    operation="merge", exchange="bybit", symbol="BTCUSDT"
)
display(matches.summary())
```

Match the listing to the publication from your run. If needed, open **Data → Merged** in Forge and inspect the corresponding publication's manifest path. Use the directory containing that manifest.

```python
publication = market.open(input("Merged publication directory: ").strip())
display(publication.info())
display(publication.query(data_type="trades").head(5, input_rows=100_000))
```

The preview reads at most the requested input prefix and may return fewer than five matching rows. Continue with [Jupyter examples](notebooks.md), [dataset discovery](discovery.md), or [stream selection](streams.md).

## Start a local research project

To keep a question and its notebooks together, create a project from
the checkout. These commands use the ordinary Forge environment and
work without a database or Jupyter installation.

```bash
mf research init liquidity
mf research notebook liquidity exploration
mf research list
mf --json research show liquidity
```

Forge creates `workspace/research/liquidity/project.toml` and
`notebooks/exploration.ipynb` inside the project. Set `--project-root`
before `research` to select another checkout. A data root override leaves
project discovery unchanged. Use ASCII letters, digits, underscores and
hyphens for names, starting with a letter or digit. UUIDs are reserved.
Supply notebook names without the extension. Existing directories and
notebooks are preserved on conflicts.

Discovery checks direct child directories with a version 1 descriptor.
It leaves unmanaged directories alone and reports unreadable, invalid
or unsupported entries alongside valid projects. Use the listed UUID in
place of a project name if several projects share that name. Moving a
directory within the research root preserves its identity. If a copy
has the same UUID, move the extra directory outside the discovery root
before continuing. For an independent project, initialize a new one and
copy only the research materials into it.

See [opening a project](notebooks.md#open-a-project) to edit the notebook.

## Find a saved result

If you [saved a snapshot](python-api.md#preserve-a-local-experiment-result)
and lost its run UUID, list the local results for your project.

```bash
mf research snapshots liquidity
mf --json research snapshots liquidity --limit 10
```

Copy a run UUID from the listing and replace `RUN_UUID` below to check
the manifest and all saved artifact bytes.

```bash
mf research snapshots liquidity RUN_UUID
```

The listing checks metadata only. Follow the displayed offset for another
page. A scan limit warning means some runs may be missing from the list.
You can still inspect a known UUID directly. A damaged snapshot fails
verification. Changes to outside files appear separately. Both commands
work offline without JupyterLab and leave results unregistered.
