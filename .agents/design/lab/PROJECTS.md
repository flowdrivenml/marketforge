# Research Projects

Status: Planned architecture.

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
| `mf research results <project>` | Query registered results |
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
