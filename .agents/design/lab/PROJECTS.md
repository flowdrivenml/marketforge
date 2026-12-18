# Research Projects

The [implementation](IMPLEMENTATION.md) supports local projects, notebook
data selection, optional study history and explicit result registration.
[Study and registry workflows](../../../docs/content/research/studies.md)
distinguish local evidence from registered results.

## 1. Workspace Organization

Research projects reside under `workspace/research/`.

```text
workspace/
├── research/
│   └── liquidity-imbalance/
│       ├── project.toml
│       ├── notebooks/
│       │   ├── 01-exploration.ipynb
│       │   ├── 02-features.ipynb
│       │   ├── 03-optimization.ipynb
│       │   └── 04-validation.ipynb
│       └── src/
├── experiments/
│   └── <project-id>/
│       ├── studies/
│       └── runs/
│           └── <run-id>/
│               ├── manifest.json
│               └── artifacts/
└── models/
```

Notebook names and numerical prefixes are illustrative.

Create optional directories only when required.

Preserve existing notebooks and research directories without requiring migration into managed projects.

## 2. Project Configuration

Use a versioned `project.toml` descriptor.

Illustrative configuration:

```toml
schema_version = 1

[project]
id = "f31f55c0-3604-4c48-bb56-dde9d63bda90"
name = "liquidity-imbalance"
title = "Liquidity Imbalance Research"
description = "Investigate predictive properties of order-book imbalance."
created_at = "2026-01-01T00:00:00Z"
tags = ["microstructure", "order-book", "spectra"]
```

Requirements:

- Generate a stable UUID during project creation.
- Require unique discoverable project identities.
- Preserve identity across project renaming and relocation.
- Detect duplicate identities resulting from copied projects.
- Validate configuration before project operations.
- Reject unsupported schema versions explicitly.
- Keep credentials and machine-specific absolute paths outside project descriptors.
- Resolve paths through existing Forge path infrastructure.

Keep scientific parameters and experimental configurations within notebooks or explicitly maintained configuration files.

Avoid mandatory project-level configuration for datasets, optimizers or tracking.

## 3. Forge CLI

Expose research management through the existing `mf` entry point.

| Command | Responsibility |
|---|---|
| `mf research init <name>` | Scaffold a research project |
| `mf research list` | Discover local projects |
| `mf research show <project>` | Inspect project metadata |
| `mf research notebook <project> <name>` | Create a notebook from a template |
| `mf research open <project>` | Launch JupyterLab |
| `mf research snapshots <project> [run]` | List or verify local snapshots |
| `mf research studies <project>` | List local declarations and storage availability |
| `mf research trials <project> <study> --digest <digest>` | Inspect an inactive study using the retained definition digest |
| `mf research results <project>` | Query registered results |
| `mf research result <id>` | Inspect one registered result |
| `mf research compare <id> <id>` | Compare registered results |

Support existing global CLI conventions, including machine-readable JSON output where applicable.

Project creation, discovery and notebook management must operate without database initialization.

Project creation must reject conflicting paths and preserve existing files.

Resolve projects by UUID or unambiguous project name.

## 4. Notebook Architecture

Jupyter notebooks are the primary scientific interface.

Keep the following within notebooks:

- Research hypotheses.
- Mathematical derivations.
- Dataset selection.
- Exploratory analysis.
- Feature engineering.
- Experimental configurations.
- Objective functions.
- Optimization execution.
- Statistical evaluation.
- Visualizations.
- Conclusions.

Support notebook templates for:

- General research.
- Dataset exploration.
- Feature development.
- Optimization.
- Validation.

Implement additional templates incrementally according to actual requirements.

Templates must remain ordinary Jupyter notebooks editable without custom extensions.

## 5. Python API

Expose research functionality through `forge.lab`.

Illustrative interface:

```python
from forge.lab import Research
from forge.datasets import MarketData

project = Research.open("liquidity-imbalance")

market = MarketData()

dataset = await market.open_registered(
    publication_id=42,
)
```

Preserve existing dataset discovery, inspection, selection and querying interfaces.

Reuse:

- `MarketData.open`
- `MarketData.discover`
- `MarketData.find_registered`
- `MarketData.open_registered`

Avoid introducing competing dataset abstractions or automatically materializing complete financial datasets.

Support direct interaction with applicable Arrow, Polars, NumPy and scientific Python interfaces.

## 6. Python Source Organization

Allow project-local reusable Python functions under `src/`.

Extract reusable functions when required by:

- Multiple notebooks.
- Computational complexity.
- Independent testing.
- Reproducibility.
- Future promotion.

Do not require research studies or optimization objectives to be implemented as standalone Python applications.

Reusable financial components intended for broader MarketForge consumption follow Workshop development and registration procedures.

## 7. Version Control

Maintain in Git where appropriate:

- Project descriptors.
- Research notebooks.
- Reusable Python source.
- Experimental configuration definitions.

Exclude generated artifacts by default:

- Jupyter checkpoints.
- Optimizer storage files.
- Temporary datasets.
- Generated experimental outputs.
- Local environment files.
- Credentials.
- Large model artifacts.

Preserve existing tracked research materials.

Do not introduce mandatory notebook output stripping or modify existing notebooks automatically.

## 8. Local project operations

**Implemented R01 contract.** Resolve `workspace/research/` under the
selected [Forge project root](../../../forge/shared/paths.py). A data
storage override has no effect on user notebooks. Read only direct child
project descriptors. A missing root is an empty inventory. Leave unmanaged
directories untouched. Report malformed and unsupported descriptors by
location alongside usable results. Do not execute project code to
discover metadata.

### 8.1 Identity and safe publication

Use the version, UUID and project name in §2 as the required identity
fields. A directory move within the discovery root preserves identity.
Resolve UUIDs exactly and names only when unambiguous. Surface every
location of a duplicate UUID and refuse operations through any alias
until the conflict is resolved. Never regenerate a copied UUID implicitly.
Recheck the target before creating a notebook or launching Lab.

Use a documented single-component naming rule for new paths. Refuse
traversal, absolute paths and symlink escapes, including descriptor and
notebook parents. Never adopt an existing unmanaged directory during
initialization. Publish complete files with exclusive creation semantics
even for concurrent attempts. On interruption clean up only files known
to belong to the failed operation. Avoid rewriting an existing descriptor
or notebook as part of an unrelated operation.

### 8.2 Notebook and launch boundaries

One general-purpose template produces an ordinary unexecuted notebook
with no saved outputs or credentials. Resolve optional Lab support only
for operations that use it. Explicit opening uses the selected project's
directory and an argument vector in the chosen environment. Keep the
server local, preserve authentication and avoid logging launch secrets.
Creation never launches a server. Missing Lab support or launch failure
leaves the notebook intact. Release write locks before starting a child.
Keep structured command output separate from interactive server output.

## 9. Notebook project and input identity

**Implemented R02.** Resolve `Research.open` through §8 from an explicit
checkout or an enclosing project or notebook directory. Use the same
descriptor and UUID ambiguity rules as the CLI. Keep discovery and open
read-only and independent of optional scientific packages. A relocated
project keeps its UUID and `workspace/experiments/<UUID>/` destination.
Expose validated project paths separately from the data root. A kernel's
working directory does not identify a notebook. Accept explicit notebook
metadata only within the validated project.

### 9.1 Exact selection through MarketData

Represent the requested scope independently of display labels and search
results. Resolve exactly one local committed source or one registered
file, publication or full indexed output reference through [MarketData](../../../forge/datasets/catalog.py).
For registered access require an explicit environment and expected
registry UUID. Use [pinned_registry](../../../forge/shared/database/connection.py)
during opening and check the returned `registry_context`. Never replace
a missing reference with another publication or infer registry identity
from a numeric ID. No registry connection during local inspection.

A discovery match can describe a whole multi-member publication.
Enforce the chosen member and logical stream on actual reads. Preserve
instrument namespace, stream kind and relevant fingerprint. Reject
ambiguous or unverifiable membership, including metadata-only results
that lack sufficient identity. Apply the requested clock and half-open
nanosecond interval to [row reads](../../../forge/datasets/dataset.py)
even when projecting away predicate columns. A bare dataset query does
not enforce those bounds. A valid interval can return no rows. Preserve
ordering, integer precision and Arrow decimals. Keep previews bounded
and larger reads incremental. Leave ownership of file parsing, physical
predicates and registry transactions with the existing dataset services.

## 10. Reviewed Data selections

**Implemented T03.** A Data row can summarize several files or several
streams. Transfer an ordered list of exact inputs. Preserve the grouping
by reviewed row. Every input carries the registry UUID and environment,
one [registered source](../../../forge/lab/research.py), the expected
publication where applicable, a stream request and the membership
evidence that made the selection unambiguous. Include applicable
fingerprints and the explicit clock and interval. Validate the complete
list before exposing any of it. Never silently omit an unavailable row.

### 10.1 Inventory to reader

| [Inventory](../../../forge/datasets/workspace_inventory.py) | Resolution through §9.1 |
|---|---|
| Normalized | Preserve the publication and exact ordered primary file IDs for the member. Open by file ID and check its publication separately. Require the selected namespace, instrument, exchange, stream and kind on each file. |
| Merged | Open by publication ID. Resolve one eligible logical member per selection, respecting any existing narrowing. |
| Converted | Retain the complete indexed output reference, never its displayed abbreviation or the upstream publication as a substitute. Check the expected conversion and member. |
| Raw | Decline until a reader can reproduce the archive request. |

Use the [inventory vocabulary](../../../forge/datasets/inventory.py).
Convert decimal instrument ID text exactly. Reject floats, bools and
missing required identifiers. Normalize kinds with the [dataset vocabulary](../../../forge/datasets/metadata.py).
Combined describes a container. Require a reproducible trades or depth
request. Distinguish observed bounds from the requested half-open
nanosecond interval. Make unbounded ends explicit. Reject unsupported
filters and check existing bounds before accepting further narrowing.
Do not infer a total timeline across files. Preserve the reader's ordering
within each input.

### 10.2 Reopening

Use the [registered reader](../../../forge/datasets/query.py) under the
expected registry at preview, confirmation and explicit notebook use.
It can return metadata with incomplete membership. Refuse cases where
the reader cannot prove scope, including indistinguishable ranks. Ask
for a choice among distinct reproducible members. Compare the newly
resolved scope with the approved one before returning bounded R02
handles. Separate opens provide no cross-file transaction or promise
that the registry will remain available. No database use during project
discovery or local notebook browsing.
