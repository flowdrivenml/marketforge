# Batch 28 — Execution result

**VERIFIED** — All six tasks and three combined workflows passed on local main.

Local main began at `f44f9f6908167f0fba823fbf7c3a6d0bf241ba32`.
All six implementations were integrated at `0f2d1fe3e3d482ca35214ddda2d1b7bc61d71438`.
The Forge error-display correction at `9c3c604733a94f5fc135c12abc619ee59b47ef2a`
and shared guidance at `117fb03bc42529825d812b46bd4eb42abb7b9a15`
complete the implementation.

| Task | Commit | Acceptance evidence |
|---|---|---|
| [01 H04.2](01-dense-output.md) | `69d57365` | [Joint](../../../workshop/builder/test_joint.py) and [placement](../../../workshop/builder/test_placement.py) tests cover both dense variants, 799–802 slot boundaries, explicit preference, warm refusals, stale decisions, native exports and direct equivalence. A 10.01 bid off the step-two grid revoked the view with InvalidPrice on inline and queued paths. Broken and stalled pipes and held-receiver refusal retained terminal semantics. |
| [02 H05.3](02-trio-evidence.md) | `ce5e8fa9`, `9a8f6c49` | [Exact cases](../../../workshop/builder/test_trio_verification.py) share the [C04 comparator](../../../engine/src/live/tests/combined/trio.rs) with aggregate tests. Both layouts use [trade evidence](../../../workshop/conformance/trade_cases.py). Integrity cases cover wrong markers, zero tests, missing summaries, drift, timeout, interruption, contradictions and stale inputs. |
| [03 H08.2](03-first-publication.md) | `2234361e` | [Recovery controls](../../../workshop/builder/test_recovery_verification.py) verify one early bridge, duplicate early data, wrong and expired confirmation, a complete 128-frame replay through version 138, overflow at 129 and Close. Direct and prefix observations check HTTP admission, exact analytics, cancellation, terminal revocation, cleanup and evidence scope. |
| [04 R03.3](04-snapshot-validation.md) | `3a5a6b03` | [Snapshot](../../../forge/tests/unit/lab/test_snapshots.py) and [CLI](../../../forge/tests/integration/cli/test_research.py) cases reject rehashed invalid tags, metrics, membership, source and interval declarations. Tests preserve typed values, signed zeros, unknown counts, artifact checks, drift reporting, retry and unregistered status. |
| [05 T04.1](05-lab-snapshots.md) | `93b2402f`, `9c3c6047` | [Headless cases](../../../forge/tests/unit/tui/test_lab_snapshots.py) exercise 80×24 and 140×40, mouse and keyboard, damaged pages, scan truncation, changed selections, digest replacement, relocation, duplicate UUIDs, stale replies and absence of launch, database and write effects. |
| [06 O01.2](06-study-baselines.md) | `3db2b11c` | [Study cases](../../../forge/tests/unit/lab/test_studies.py) execute the guide across restart and relocation. Checks include simultaneous creators, interruption, occupied destinations, changed budgets and revisions, links, oversized or noncanonical content and substitution under the same IDs. The independently retained digest pins the declaration. |

Peak concurrency was four isolated implementers on 01–03 and 05 plus
the coordinator on 04 then 06. The coordinator integrated the Rust
checkpoint before resolving fresh plans, scheduled disjoint suites
around shared Cargo locks and owned combined checks and guidance.
Used `tasks` execute with architecture, execution and standard artifacts,
`testing` standard with Python, Rust, numerical, integration, lifecycle,
conformance, differential and replay methods, `documentation` with
authoring, Development, Workflows, Reference, Research tutorials and
Zensical, and local `git` with branching, commits and integration.
Each linked task records design paths and sections. No separate review.

## Combined acceptance

A temporary harness executed the [Builder examples](../../../workshop/builder/README.md#choosing-the-book-and-output-together)
on integrated inputs. The 802-slot decision chose the explicit bitmap
writer. Headless Forge opened that build, the three singleton owners,
a hybrid isolating position 1 and both Binance builds in a new inventory
containing only manifests and assessments. The harness compared storage,
groups, output, limits, identities, findings and wiring with the plans.
All five views identified historical metadata and preserved the files.

The exact SBE fixed-scale driver ran twice, for expiry of owner 1
at 500 ms and rejection of owner 2 at 10000 ms. Lookup reused the
rejection and missed expiry of owner 2. Ten depth peer invocations
covered two releases for the first early bridge and four post-gap cases.
The fresh and behind-gap subset and the initial bridge were reusable.
Unobserved overflow remained uncovered. No lookup started another peer.

A disposable project stored a baseline and an unregistered result with
its digest and the same synthetic trades selection. After relocation,
Python, fresh CLI processes and headless Forge agreed on the valid run
and isolated a rehashed metric missing its unit. A fresh process accepted
a ceiling increase from 20 to 30 and rejected a one-nanosecond input
shift with that increase. The experiment tree retained its bytes and
modification times. Separately, the baseline revision's v1 publisher
wrote a run with five local and stubbed registered trade and depth
inputs and an artifact. New preparation matched the original payload.
Inspection and retry after relocation preserved manifest bytes and mtime.

## Verification

Linux x86-64, Python 3.13.12, Rust 1.94.1 and uv 0.13.7.
Used `uv sync --offline --locked --project forge --group dev` in a
private environment and the same command with `--group lab` added for
optional tests and full TUI. Prepared normalize, merge and convert with
`mf engine build <target> --offline --jobs 8`. Pytest rows use
`python -m pytest -c forge/pyproject.toml -q`. Counts overlap.

Live and CPU/profile controls started at `5bab0648` with the final Rust
sources. Aggregate trade and full TUI started at `8c26c92e`, recovery
at `12e41674`, depth and paired at `76f9314f`, and exact trade and
combined Builder workflows at `0f2d1fe3`. Later changes left their
Builder inputs intact. After correcting the Forge error path, repeated
the affected TUI, Lab, CLI, documentation and combined Lab checks at
`9c3c6047`. Only internal guidance changed afterwards.

| Command or selection | Exit | Evidence |
|---|---:|---|
| `-s workshop/builder -m 'not database'` in six disjoint selections with offline Cargo and private `--basetemp` paths | 0 | All 316 selected cases passed. Two database cases deselected. See below. |
| `workshop/conformance/test_evidence.py -m 'not database'` | 0 | 5 passed, 1 database case deselected. |
| `forge/tests/unit/tui -p no:cacheprovider --basetemp=<scratch>/full-tui` | 0 | 286 passed in 373.32 s before the error-display correction. |
| `forge/tests/unit/lab forge/tests/integration/cli/test_{template,research,help}.py forge/tests/unit/tui/test_lab_snapshots.py` | 0 | Dev only, 66 passed, 23 skipped for missing PyArrow or nbformat. |
| Same selection with Lab plus `forge/tests/unit/datasets/test_{notebook,causal_merge,physical}.py forge/tests/unit/tui/test_{lab_integration,research_workflow}.py` | 0 | 116 passed, no skips. |
| `cargo fmt --all -- --check` and `cargo check --frozen -p marketforge-live --no-default-features` | 0 | Disabled and separate checks adding `--features live-depth-ws` and `--features live-depth`. |
| `cargo test --frozen -p marketforge-live --features live-trades,live-depth --test live_trades --test live_depth --test trade_diagnostics` | 0 | Debug and `--release` each passed 28 trades, 20 depth and 1 diagnostics. Each ordinary run ignored six generated drivers. |
| `cargo clippy --frozen -p marketforge-live --features live-trades --test live_trades --no-deps -- -D warnings` | 0 | Also ran `cargo clippy --frozen --target-dir <scratch>/lint --bin generated-<kind> --no-deps -- -D warnings` on all five disposable sources from combined acceptance. |
| `ruff check`, `ruff format --check` with `--config forge/pyproject.toml`, `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | 24 changed Python files. Repeated on both corrected files. No diagnostics. |
| `(cd docs && .venv/bin/zensical build --strict)` and `python3 docs/check_links.py` | 0 | No build issues. Local links, assets and fragments across 159 HTML pages. |

| Builder selection under `workshop/builder/` | Passed | Seconds |
|---|---:|---:|
| `test_{cpu,profiles}.py` including x86-64-v2, portable release, Thin LTO and E08 construction | 12 | 282.55 |
| `test_{allocation,artifact,compatibility,dedicated,plan,trade_choice}.py` | 163 | 591.53 |
| `test_depth*.py` | 70 | 134.64 |
| `test_{choice,joint,placement,revocation,session_timing,verification}.py` | 51 | 367.24 |
| `test_recovery_verification.py` | 10 | 102.59 |
| `test_{hybrid,trio}_verification.py` | 10 | 353.75 |

Builder selected the ignored controls using the debug Rust test binary.
For the optimized repeat a temporary pytest plugin selected the executable
reported by `cargo test --frozen --release -p marketforge-live --features live-trades --test live_trades --no-run --message-format=json`.
The selection `test_{artifact,trade_choice}.py -k 'test_release or dedicated_release or hybrid_release or trio_release'`
passed 22 with 36 deselected (exit 0). The selection
`test_{hybrid,trio}_verification.py -k 'test_exact_trio or test_exact_hybrid or test_integrity'`
passed 7 with 3 deselected (exit 0). Trio coverage comprises nine cases per JSON/SBE and
Decimal/fixed combination plus two JSON Decimal writer failures,
38 scenarios in both aggregate and exact selections. The exact suite
also checks Short under Thin LTO.

## Corrections and limits

A malformed snapshot substituted after listing exposed a redacted
parameter in a validation error. The new `test_identity` assertion
reproduced the leak (exit 1). Forge now reports a generic invalid
manifest in this path. The isolated regression passed (exit 0), followed
by both affected suites and the combined workflow. A worker corrected
an asynchronous test context manager. A recovery warm-up rejected
mid-run harness edits. Stable inputs passed. A standalone Rust control
needed an absolute binary path because the child changes directories.
The unsupported Reject1 selector was refused as intended.

The six tasks advance M10 and offline prerequisites for M12.
Diagnostic coverage remains local to exact invocations. It confers no
deployment readiness or performance ranking. Checksums cannot establish
authorship. Snapshots remain unregistered and study definitions contain
no optimizer state or permission to resume trials. Publication uses
Linux exclusive directory rename. Full database registration, comparative
history, persistent optimization and broader Live lifecycle work remain
deferred.

No external acquisition, managed database, credentials, notebook or
terminal launch, optimizer trials, benchmarking, dependency changes,
orchestration changes, deployment, documentation publication or push.
Removed all four merged worker worktrees and local branches. Unrelated work was preserved.

The ignored local `CHANGES.diff` covers the baseline through `117fb03b`,
excluding this report. 37 files, 154625 bytes. Git whitespace and
reverse application checks passed. SHA-256
`41071219f6f3e2261bd1c86880cec04664e2142fbaa8c6894cdcc61999e94566`.
