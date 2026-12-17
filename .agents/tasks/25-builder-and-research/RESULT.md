# Batch 25 — Builder selection, verification and notebook workflows

**Verified locally. All six tasks passed.**

## Identity and scope

[Assignment](README.md) on local main from `f5a6be273f2b0eec0e46109b6c1690c382ede796`.
Integrated code at `519e31d3550be32766f1b1294582f341e7b25db2`.
The [Builder guide](../../../workshop/builder/README.md#choose-a-reconstructed-store)
and design status updates bring the implementation to
`7428b880ebb1b29d966303e56fa8000650b00c0a`. Only documentation changed
between these revisions. Four isolated implementers worked concurrently
on 01, 02, 04 and 05. The coordinator owned 03 and combined acceptance.
The resolver owner continued with 06 after 01. The template and notebook
work reused the first project service commit from 05.

| Task | Local commit | Acceptance evidence |
|---|---|---|
| [01 H01.2 and H02.1](01-book-choice.md) | `2e7cb911` | [Choice tests](../../../workshop/builder/test_choice.py) resolve all five stores, check grid and capacity constraints, shared limits, ordering, ambiguity, proof and stale decisions. The winner keeps its concrete plan. |
| [02 H06.2](02-cpu.md) | `bb7378e3` | [CPU controls](../../../workshop/builder/test_cpu.py) check compiler features, online processors, affinity, publication, cache hits, loss of eligibility and command preflight. Existing [portable checks](../../../workshop/builder/test_profiles.py) cover E08 construction. |
| [03 R02](03-research.md) | `22468130` | [Notebook API](../../../forge/tests/unit/lab/test_research.py) checks CLI identity, relocated roots, metadata, optional imports, interleaved rows, same numeric ID across namespaces, half-open intervals, projected reads, Decimal256, integers above 2^53 and stubbed registry failures. |
| [04 W01.1](04-notebook-templates.md) | `f1b124e3` | [Template cases](../../../forge/tests/integration/cli/test_template.py) cover scope, versions, typed parameters, inert imports, source preservation, output removal, stale preview and competing publication. Built-in was also checked in an offline wheel on the worker. |
| [05 T02](05-lab.md) | `ba297644`, `5bb3b15f` | [Lab screens](../../../forge/tests/unit/tui/test_lab.py) exercise creation at 80×24 and 140×40, duplicate identities, relocation, stale replies, local navigation, cancellation and terminal retry. Launch handoff was stubbed. |
| [06 H05.1](06-verification.md) | `61634bae` | [Verification tests](../../../workshop/builder/test_verification.py) count nine invocations per portable profile and zero additional calls on exact reuse. Checks cover proof, recipe, driver, control order, changed bytes, adverse observations, cancellation and drift. |

The linked assignments record design paths and section numbers. Used
`tasks` execute with architecture, execution and standard artifacts,
`testing` standard with design, Python, Rust, integration, lifecycle,
mathematical, conformance and differential methods, `documentation` with
authoring, Development, reference, research, workflow and Zensical guidance,
and `git` local with branching, commits and integration. No separate review.

## Combined acceptance

The [project workflow](../../../forge/tests/unit/tui/test_lab_integration.py)
created liquidity in Lab, imported the [trusted example](../../../docs/content/examples/notebooks/research_project.ipynb)
through the CLI, checked a write-free preview and confirmed its digest.
The Notebooks view rediscovered the output under the selected UUID.
Browsing left the workspace unchanged. The test matched the generated
cells to the maintained example before explicitly executing the trusted
cells from the notebook directory. One trade survived the filter.
No terminal, server or kernel was started.

A local Python harness ran the paired, shared budget, choice and verification
blocks from the Builder guide. At 1599 slots neither alternative fit.
At 1600 the two 400-level BTree books fit and the 401-point bitmap pair
needed 1604. At 1601 the same winner required a new assessment. At 1604
both fit and the explicit preference selected BTree. Changing the budget
missed prior gap evidence. Both portable profiles ran and then reused
ordinary-first, RPI-first, wrong acknowledgement, gap and checksum cases.
The session tests independently changed proof while retaining selection
identity and verified selective misses for changes to single controls.

On this 32-processor host, the native Bitget and paired OKX prefix
controls ran against generic and x86-64-v2 releases. Clean verbose
Cargo logs showed the CPU flag on all 61 trade and 66 depth target
invocations and on none of the 32 and 33 respective host invocations.
The generic and Thin LTO controls kept their existing settings.

A local Python harness recomputed executable hashes and copied only
assessments and manifests into an isolated display store. At 120×32 it
opened all nine records in Instances → Builds, checking each full
assessment, build, executable and profile in the detail view. Paths and
modification times were unchanged (exit 0). SHA-256 prefixes follow.
An omitted ceiling means no explicit slot limit.

| Kind | Profile | Slots | Assessment | Build | Executable |
|---|---|---:|---|---|---|
| depth | release | 1604 | 02014ce8cea9bc59 | 4a794dbd55b4e8ff | 7f8917cfee453031 |
| depth | release | 1601 | 302e0ecd56eb76f2 | 4a794dbd55b4e8ff | 7f8917cfee453031 |
| depth | thin-lto | 1600 | 4adffd8c08fb0b3f | 2f3531859def5b00 | 54d7a5dadedc74b0 |
| depth | x86-64-v2 | — | 53f352213178c2cb | 667b0a2ce18bbbe8 | 129dd9d47140e75f |
| depth | thin-lto | 1601 | ae1634cda88e6903 | 2f3531859def5b00 | 54d7a5dadedc74b0 |
| depth | release | 1600 | d1da4beddcf3b859 | 4a794dbd55b4e8ff | 7f8917cfee453031 |
| trades | release | — | 3059df172bd7fc37 | ba9d18bdd3bd0c47 | 7265e869592558cf |
| trades | thin-lto | — | 52437b8b7810c411 | 720be4a1d85b2b6c | 03a9919865608630 |
| trades | x86-64-v2 | — | b1c190df544e53b3 | fb10d13dec0d5fce | 531b603173abc5ec |

## Verification

Linux GNU x86-64, CPython 3.13.12, Rust 1.94.1 and uv 0.13.7.
Used `uv sync --offline --locked --project forge --group dev` with
a private `UV_PROJECT_ENVIRONMENT` and the same sync with `--group lab`
added for scientific reads, templates and the full TUI. Pytest commands
below use `python -m pytest -c forge/pyproject.toml -q`. Counts overlap.
The long Builder run started on the integrated code revision above.
The final targeted suite, static and documentation checks ran on the
implementation revision.

| Command or selection | Exit | Evidence |
|---|---:|---|
| `-s workshop/builder -m 'not database' --basetemp=<scratch>/fixtures` with offline Cargo | 0 | 218 passed in 566.84 s, 2 database cases deselected. |
| `workshop/conformance/test_evidence.py -m 'not database'` | 0 | 5 passed, 1 database case deselected. |
| `forge/tests/unit/tui -p no:cacheprovider --basetemp=<scratch>/full-tui` | 0 | 230 passed in 281.72 s. No skips. |
| `forge/tests/unit/lab forge/tests/integration/cli/test_{research,help,template}.py forge/tests/unit/tui/test_lab_integration.py -rs` | 0 | Dev only, 43 passed. 13 PyArrow and 4 nbformat cases skipped. |
| Same selection with `forge/tests/unit/datasets/test_{notebook,causal_merge,physical}.py` added | 0 | Dev plus Lab, 85 passed including all optional cases. |
| `cargo fmt --all -- --check` and `cargo check --frozen -p marketforge-live --no-default-features` | 0 | Formatting and disabled-feature isolation passed. No Live source or feature changes. |
| `cargo clippy --frozen --target-dir <scratch>/lint --bin generated-<kind> --no-deps -- -D warnings` | 0 | Copies of generated trade and depth sources for all three profiles passed. |
| `ruff check`, `ruff format --check` with `--config forge/pyproject.toml`, `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | All 28 changed Python files. No diagnostics. |
| `(cd docs && .venv/bin/zensical build --strict)` and `python3 docs/check_links.py` | 0 | No build issues. Links, fragments and assets across 159 HTML pages. |

An earlier parallel TUI run passed groups of 85, 35 and 65. In the
fourth group the Overview pipeline Errors button click returned false
(44 passed, 1 failed, exit 1). The route passed alone and the entire
group passed on repeat (45, exit 0). No assertion or timeout changed.
An initial namespace test changed the parent shared by a merge and
its normalized input (79 passed, 1 failed, exit 1). Using separate
fixture trees established independent namespaces, and all 80 passed.
The selection test also replaced an invalid mutated snapshot fixture
with a freshly resolved losing plan. Worker typing and import-order
diagnostics were corrected before the final checks.

## Limits and Git

All six scoped tasks integrated on local main. H02 covers explicit store
preference only. H05 reuse is process-local and limited to the supported
prefix fixture. The CPU profile needs live host evidence at use time.
No timing, tuning recommendation or production promotion follows.
W01 covers single notebooks. Tracking, Data handoff, template selection
inside Lab and remote execution remain separate work. Registry and
terminal boundaries were stubbed. No managed database, acquisition,
benchmarking, orchestration tooling, dependency changes, publication
or push. Unrelated local skill and agent configuration edits were preserved.

The local ignored `CHANGES.diff` covers the baseline through the
implementation revision above, excluding this report. 41 files,
192017 bytes. Reverse application check and Git whitespace checks passed.
SHA-256 `a3b5e42c9b6fb41032ec986d13e3a41c040375e4da89593a49e81196de48bc9d`.
