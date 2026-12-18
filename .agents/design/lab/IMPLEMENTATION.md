# MarketForge Research — Implementation Plan

R01–R02 provide local [projects](../../../forge/lab/projects/__init__.py)
and the [notebook API](../../../forge/lab/research.py). R03 publishes
[local snapshots](../../../forge/lab/tracking/__init__.py) independently
of explicit [PostgreSQL registration](../../../forge/lab/tracking/registry.py).
R04 supports optional [sequential Optuna studies](../../../forge/lab/optimization/sessions.py).
R05 compares declared evidence and flags missing provenance. See the
[executable workflows](../../../docs/content/research/studies.md) for
supported commands and limits. Independent reproduction still requires
additional evidence.

## 1. Development Contract

Follow `AGENTS.md` and applicable repository standards.

Read:

- [Research Architecture](README.md)
- [Research Projects](PROJECTS.md)
- [Research Tracking](TRACKING.md)
- [Optimization](OPTIMIZATION.md)
- [Repository Architecture](../platform/repository-structure.md)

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

### 6.1 Local publication before registration

**Implemented R03.1.** Make artifact publication independently usable from
a notebook. An explicit local snapshot is **unregistered**. PostgreSQL
retains sole authority for registered identities, results and relationships.
A complete directory can support a later registration retry. No implicit
tracking, background upload, database fallback or local registration index.

Use the [project run layout](PROJECTS.md#1-workspace-organization) under
the experiments root, keyed by stable project and run UUIDs. A request
must carry a stable run identity across retries. Capture a versioned
manifest that binds declared parameters, named scalar metrics with their
meaning and units, project configuration and applicable source fingerprints,
exact [R02 inputs](PROJECTS.md#91-exact-selection-through-marketdata)
and artifact names, sizes and content digests. Preserve integer and decimal
values without binary-float conversion. Reject nonfinite or ambiguous
values. Distinguish declared provenance from observed reader evidence.
A path or a notebook filename cannot identify content. Identify missing
evidence explicitly. Never silently fingerprint a later revision as the
one used. Avoid implicit capture of environment variables, credentials,
notebook outputs or entire financial datasets.

### 6.2 Atomic visibility and retries

Apply [storage publication](../workspace/STORAGE.md#9-artifact-publication)
within one validated filesystem. Bind the project UUID again before
writing. Stage owned copies under controlled names, verify exactly the
bytes committed and publish exclusively. Define a single visibility
point after all required content is durable. Readers ignore staging
and report incomplete or altered snapshots. Reject links, traversal,
special files, duplicate names and destination replacement. Cleanup
must affect only owned staging files.

An identical retry verifies the complete existing snapshot and returns
the same identity. Preserve original creation metadata across retries.
A conflicting payload for the same run, a corrupt artifact or an unrelated
occupant cannot be repaired by overwriting it. Inspect the snapshot
independently of the current notebook. Report missing or changed external
evidence separately from corruption of the published files. Local integrity
does not establish reproducibility or financial correctness.

### 6.3 Finding local snapshots

**Implemented R03.2.** A user who retained the project UUID but lost a
notebook session needs a way to find the run UUID required by
[inspection](../../../forge/lab/tracking/__init__.py). Resolve a unique
current project before reading its §6.1 run directory. Treat a missing
store as empty for enumeration. No read initializes it.

Separate a bounded inventory from explicit verification. Enumerate
canonical run UUID directories without following links. Ignore private
staging and report unsafe, unreadable or damaged candidates individually.
Order by stable identity within a scan. Bound directory work, manifest
bytes and results, disclose partial coverage and provide continuation
when paging. Never rely on modification time for identity or imply a
transactionally stable directory across pages.

For each summary validate the versioned envelope, content digest,
project and run IDs and selected metadata. Preserve exact scalar tags.
Do not read artifact contents or fingerprint datasets while listing.
Summary integrity makes no claim about the corresponding files.
On explicit selection reopen by project and run UUID and apply the full
§6.2 checks even after a valid listing. Reject malformed or unknown
evidence roots before path resolution. Distinguish invalid committed
contents from changed, missing or unavailable external evidence and
registered inputs that were never rechecked. Never silently substitute
another run. Local results remain unregistered.

Use `mf research snapshots` for local inspection without database
access, scientific extras, a notebook or a running kernel. The separate
[registered results and comparison commands](PROJECTS.md#3-forge-cli)
use one verified registry. Registration leaves the local label and
snapshot bytes unchanged.

### 6.4 Validating saved declarations

**Implemented R03.3.** A self-consistent manifest digest detects accidental
changes but cannot establish that the nested declarations describe a
possible result. The [v1 reader](../../../forge/lab/tracking/__init__.py)
checks the envelope, tagged scalars, metric fields and input membership.
Apply one semantic contract to preparation, publication
including supplied prepared bytes, retry, discovery and inspection.
Keep the existing canonical representation for valid v1 data.

Require exact tagged scalar fields and the spelling produced by the
writer. Integer, Boolean, string, finite float and finite Decimal are
distinct even when ordinary equality would equate their values. Preserve
Decimal exponents and signed zeros. Reject malformed, nonfinite or
noncanonical conversions without evaluating expressions or expanding
exponents into fixed-point strings. Metric values admit only the numeric
tags supported by Metric and require meaning and unit. Preserve the
existing name, byte and file constraints.

Each ordered input carries a complete [stream request](../../../forge/lab/research.py),
one local or registered source and its recorded [membership](../../../forge/datasets/dataset.py).
Validate exact serialized types including optional fields, source
exclusivity, safe rooted relative names and consistency with the
selected stream wherever recorded. Respect the actual membership
variants, including nullable observations and depth reconstruction
counts. Observed file coverage need not coincide with a requested
half-open window. Do not infer omitted identities or derive a count
for that window from whole-stream evidence.

Check structure without opening referenced datasets or contacting a
registry. A malformed entry is an inventory issue and fails explicit
detail. External drift on a structurally valid result remains a separate
finding. Reject invalid prepared content before exposing a destination.
No repair, migration or claim of provenance authenticity follows.

### 6.5 Selected project source evidence

**Implemented R03.4.** A notebook can depend on helpers outside the
notebook file. Allow the caller of [prepare](../../../forge/lab/tracking/__init__.py)
to name an explicit set of source files relative to the project,
strictly beneath `src/`. Accept canonical relative slash-separated
names only. Reject duplicates, absolute names, traversal, backslashes,
empty segments, links, special files and ambiguous or stale project
bindings. Reuse [file fingerprinting](../../../forge/lab/tracking/files.py)
including directory safety and change detection. Never walk the source
tree, import helpers or infer a dependency closure.

Record each digest and size in v1 `evidence_at_preparation` under
`project/src/...`. Order is immaterial. Omission or an empty selection
preserves the original payload. A different selection or changed bytes
on fresh preparation affect identity. Publishing a prepared result keeps
its original evidence even if the helper later disappears. Distinguish
an identical retry from a new payload under an occupied run ID.

Use the current project root at inspection. Report changed, missing and
unavailable evidence separately from snapshot integrity. Listing reads
no helper contents. Fingerprints establish the bytes observed at
preparation only. They neither archive code nor establish what executed.
Keep local results unregistered.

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

Preserve native Optuna study access. The current session adapter
provides it inside the study context. Register a captured selection after
closing the writer so [registration](OPTIMIZATION.md#9-result-registration)
can independently observe the completed count.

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

The [registry reader](../../../forge/lab/tracking/registry.py) verifies
canonical registration bytes, nested §6.4 declarations and the original
snapshot digest before comparison. Preserve per-result reproduction
references independently of any direct relationship between the pair.
A valid digest alone cannot establish semantic validity.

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
