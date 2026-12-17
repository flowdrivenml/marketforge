# MarketForge Research — Implementation Plan

R01 is implemented in [Forge](../../../forge/lab/projects/__init__.py). R02 is available through the [notebook API](../../../forge/lab/research.py). Result registration and tracking remain planned.

## 1. Development Contract

Follow `AGENTS.md` and applicable repository standards.

Read:

- [Research Architecture](README.md)
- [Research Projects](PROJECTS.md)
- [Research Tracking](TRACKING.md)
- [Optimization](OPTIMIZATION.md)
- [Repository Architecture](../../platform/repository-structure.md)

Inspect current implementations before development.

Preserve existing research notebooks, dataset APIs, historical processing, database infrastructure and CLI behavior.

Implement incrementally through explicitly assigned stages.

## 2. Implementation Locations

Proposed organization:

```text
forge/
├── cli/
│   └── commands/
│       └── research.py
├── lab/
│   ├── __init__.py
│   ├── projects/
│   ├── inspection/
│   ├── optimization/
│   ├── tracking/
│   ├── evaluation/
│   └── training/
└── shared/
    └── database/
        └── sql/
            └── core/
```

Use existing package boundaries where compatible.

Keep CLI handlers thin.

Place reusable research operations behind Python APIs callable independently of the CLI.

Avoid creating unused modules and speculative interfaces.

## 3. Existing Infrastructure

Inspect and reuse applicable implementations under:

- `forge/cli/main.py`
- `forge/cli/commands/`
- `forge/startup/`
- `forge/lab/`
- `forge/datasets/`
- `forge/storage/`
- `forge/shared/database/`
- `forge/pyproject.toml`
- `workspace/research/`
- `docs/content/research/`

Preserve existing `MarketData` interfaces.

Use existing Forge path resolution, application context, error handling, environment selection and JSON output conventions.

Do not introduce another financial dataset registry.

## 4. R01 — Research Project Management

Implement:

- Versioned project descriptor.
- Stable project UUID.
- Project creation.
- Local discovery.
- Configuration validation.
- Project resolution.
- Notebook scaffolding.
- JupyterLab launch.
- Applicable CLI help and documentation.

Commands:

```text
mf research init <name>
mf research list
mf research show <project>
mf research notebook <project> <name>
mf research open <project>
```

Start with one general-purpose notebook template.

Acceptance criteria:

- Project initialization works from a clean checkout.
- Project operations require no PostgreSQL connection.
- Repeated initialization preserves existing files.
- Invalid names and conflicting identities are rejected.
- Project identity survives relocation.
- Existing unmanaged research directories remain usable.
- Generated notebooks open with the existing Lab environment.
- Machine-readable CLI operations support global JSON output.

## 5. R02 — Notebook Python API

Implement:

```python
from forge.lab import Research

project = Research.open("example")
```

Expose:

- Project identity.
- Validated configuration.
- Project-relative paths.
- Experimental output paths.
- Applicable notebook metadata.
- Local project discovery.

Integrate existing dataset APIs through notebook examples and templates.

Acceptance criteria:

- Python and CLI project resolution produce equivalent identities.
- Notebook operations work from supported project-relative locations.
- Local filesystem dataset inspection remains independent of PostgreSQL.
- Registered dataset access preserves existing environment semantics.
- Notebook templates execute against isolated financial fixtures.
- Ordinary research imports do not initialize tracking or optimization backends.

## 6. R03 — Explicit Result Registration

Implement the minimum research schema through existing transactional migrations.

Implement:

- Project registration.
- Run identity.
- Immutable result registration.
- Scalar metrics.
- Dataset provenance.
- Artifact publication.
- Registration retry handling.
- Result discovery.
- Result inspection.

Expose:

```python
await project.register_result(...)
```

Add:

```text
mf research results <project>
```

Acceptance criteria:

- Interactive experiments can execute without registration.
- Explicit registration persists the complete declared result.
- Duplicate retries do not create duplicate outcomes.
- Conflicting immutable results are rejected.
- Partial artifact publication is never reported as successful.
- Failed database registration can be retried safely.
- Previously registered results survive source changes.
- Missing input and artifact evidence is reported explicitly.
- Database integration tests use existing isolated testing infrastructure.

## 7. R04 — Optuna Integration

Add Optuna through an appropriate optional research dependency group.

Implement:

- In-memory studies.
- Persistent sequential SQLite studies.
- Stable study identity.
- Scientific configuration compatibility checks.
- Study continuation.
- Native notebook-defined objectives.
- Explicit registration of selected trials.

Preserve native Optuna study access.

Acceptance criteria:

- Optimization works without MarketForge PostgreSQL tracking.
- Existing studies resume after kernel restart.
- Historical trials remain accessible.
- Incompatible study definitions cannot silently reuse trial history.
- Increasing the trial budget preserves compatible studies.
- Failed and pruned trials retain their authoritative states.
- Selected trial registration captures immutable parameter and objective values.
- Subsequent optimization cannot modify previous registered results.
- Missing optional optimization dependencies produce actionable errors.

## 8. R05 — Comparison and Reproducibility

Implement:

- Registered result filtering.
- Parameter comparison.
- Metric comparison.
- Dataset and partition compatibility inspection.
- Artifact inspection.
- Source and environment provenance inspection.
- Reproducibility classification.

Add:

```text
mf research compare <result-id> <result-id>
```

Acceptance criteria:

- Compatible results can be compared deterministically.
- Incompatible metric definitions and evaluation intervals are visible.
- Missing provenance does not produce false reproducibility claims.
- Interactive and independently reproduced results remain distinguishable.
- Historical registration evidence remains immutable.

## 9. Verification

Use existing repository testing conventions.

Cover:

- Configuration parsing.
- Filesystem isolation.
- Project identity and relocation.
- CLI integration.
- Notebook execution.
- Optional dependency isolation.
- PostgreSQL migrations.
- Transactional registration.
- Interrupted artifact publication.
- Optimization persistence.
- Research result immutability.
- Temporal evaluation correctness.

Execute applicable:

- pytest.
- Ruff formatting.
- Ruff linting.
- Strict Pyright.
- Documentation validation.
- Real database integration tests where applicable.

Test existing research workflows for regressions.

Report unavailable and skipped verification explicitly.

## 10. Deferred Development

The following require separate implementation assignments:

- Distributed Optuna execution.
- Remote research workers.
- Machine learning training infrastructure.
- Model registry.
- MLflow integration.
- Automated research scheduling.
- Research dashboards.
- Research-to-Live deployment.
- General notebook execution infrastructure.

## 11. Completion Principle

Each implementation stage must produce an independently usable capability.

R01 and R02 must support useful scientific work before tracking exists.

R03 must support ordinary experimental results independently of Optuna.

R04 must preserve optimization functionality independently of PostgreSQL research registration.

No research capability may introduce mandatory dependencies into ordinary Live execution.
