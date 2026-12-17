# Batch 27 — Execution result

**VERIFIED** — All six tasks and three combined workflows passed on local main.

Local main began at `a5e2da4c0be182f070c9fc4ec84e2085168372b0`.
All six implementations were integrated at `864797b97eb172bea3aec2bcb6739f4934d1b37c`.
Additional Lab regressions at `7cabce15` and Builder guidance and design
status at `af318ffbfb62d66ff76bfa1671884a84a33b2060` complete the changes.

| Task | Commit | Acceptance evidence |
|---|---|---|
| [01 H01.3 and H02.3](01-joint-depth.md) | `9d53ae1b` | [Joint decisions](../../../workshop/builder/test_joint.py) cover 799, 800 and 802 slots, explicit pair restrictions, ambiguity, preference, invalid grids, unsupported writers, warm refusals, evidence changes and equivalence to explicit builds. The sequential APIs remain available. |
| [02 H03.5](02-trade-trio.md) | `2de52ef8` | [Trade choices](../../../workshop/builder/test_trade_choice.py) and [C04 comparisons](../../../engine/src/live/tests/combined/trio.rs) cover socket limits, three mapped owners, distinct hybrid receipts, local allowances, early traffic, rejection, expiry, foreign input, malformed tails, cancellation and closed or stalled output. Workers compared emitted source for 24 previous variants byte for byte. |
| [03 H08.1](03-recovery-validation.md) | `8240f423` | [Recovery tests](../../../workshop/builder/test_recovery_verification.py) exercise one socket, HTTP charges, ordered book and analytics observations, interruption, stale evidence, negative outcomes and exact reuse. Weight 4 refuses before acquisition, 5 denies replacement and 10 permits both requests. |
| [04 T06.2](04-build-details.md) | `03f9e43f` | [Inventory](../../../forge/tests/unit/tui/test_build_inventory.py) and [headless views](../../../forge/tests/unit/tui/test_build_views.py) cover historical and incomplete metadata, all layouts, repeated roles, malformed neighbors, literal text, scrolling, selection and stale replies. The worker also inspected 82 existing assessments. |
| [05 R03.2](05-local-snapshots.md) | `d3e2ead5` | [Discovery](../../../forge/tests/unit/lab/test_snapshots.py) and [CLI](../../../forge/tests/integration/cli/test_research.py) cover stable pages, scan truncation, staging, missing and disappearing runs, links, oversized or inconsistent manifests, exact numbers, ambiguous projects and detail failures. Listing reads manifests without hashing saved artifacts or datasets. |
| [06 O01.1](06-study-compatibility.md) | `ecd7d12c` | [Definition checks](../../../forge/tests/unit/lab/test_studies.py) execute the guide, round-trip in another process, exercise precise bounds, priority, each policy and simultaneous changes, reject duplicate keys and invalid types and distinguish foreign identity, revision, equality, extension and incompatibility. |

Four isolated implementers owned 01–04. The coordinator handled 05,
then 06, integration and shared documentation. Used `tasks` execute with
architecture and standard artifacts, `testing` standard with Python,
Rust, exact numerical, differential, lifecycle, integration and conformance
checks, `documentation` for Development, workflows, research, reference
and Zensical, and local `git`. Design paths and sections are recorded
in each linked specification. No separate review cycle.

## Combined acceptance

A disposable harness executed the three [Builder examples](../../../workshop/builder/README.md#choosing-the-book-and-output-together).
The OKX nonwaiting request selected BTree with one writer despite
the dense inline preference. Two required Bitget isolations selected
three singleton owners. A hybrid control grouped positions 0 and 2.
Only assessments and manifests for these builds and the two Binance
builds went into a new inventory. All five opened in headless Forge at
138×40. The harness compared groups, output, frame and acknowledgment
limits, role identities, wiring and requirement statuses and reasons
with each plan. Each view identified historical metadata. The inventory
remained unchanged and contained no executable.

Direct and prefix releases used eight peer runs for fresh, stale,
behind-gap and malformed cases. After publication at 11 and gap 15,
advancing to 13 still failed. Only fresh recovery published again at 17.
An exact fresh and behind-gap subset reused both results with zero
additional peers.

A synthetic study export became an artifact of an unregistered run.
After project relocation, two fresh CLI processes found and verified it
by UUID. The reloaded declaration allowed a ceiling increase from 20
to 30. Moving the holdout start by one nanosecond with the same increase
reported both differences and refused extension. Experiment contents
and modification times stayed unchanged. No optimizer was loaded.

## Verification

Linux x86-64, Python 3.13.12, Rust 1.94.1 and uv 0.13.7.
Used `uv sync --offline --locked --project forge --group dev` with a
private environment and the same command with `--group lab` added for
optional tests and full TUI. Built normalize, merge and convert with
`mf engine build <target> --offline --jobs 8`. Pytest rows use
`python -m pytest -c forge/pyproject.toml -q`. Counts overlap.

Live, optimized controls and CPU/profile work started at
`48aeea1e05e62e0e0d787b2e9ca14f7bea19e196`. Depth and full TUI started
at `08ed2dec4ffc7720a870ec1dec1d9ffe601171a3`. Their inputs remained
unchanged. Remaining Builder and combined checks used `864797b9`.
Repeated Python checks and Lab selections with the added tests in
`7cabce15`. Only internal documentation changed afterwards.

| Command or selection | Exit | Evidence |
|---|---:|---|
| `-s workshop/builder -m 'not database'` with offline Cargo and separate `--basetemp` paths | 0 | Three disjoint selections. CPU and profiles passed 12 including local x86-64-v2, portable release, Thin LTO and E08. Depth files passed 68. The remaining files passed 217 in 596.04 s with 2 database cases deselected. Total 297 passed. |
| `workshop/conformance/test_evidence.py -m 'not database'` | 0 | 5 passed, 1 database case deselected. |
| `forge/tests/unit/tui -p no:cacheprovider --basetemp=<scratch>/full-tui` | 0 | 280 passed with Lab in 336.52 s. |
| `forge/tests/unit/lab forge/tests/integration/cli/test_{template,research,help}.py` | 0 | Dev only, 57 passed, 21 skipped for missing PyArrow or nbformat. |
| Same selection with Lab plus `forge/tests/unit/datasets/test_{notebook,causal_merge,physical}.py forge/tests/unit/tui/test_{lab_integration,research_workflow}.py` | 0 | 105 passed without skips. |
| `cargo fmt --all -- --check` and `cargo check --frozen -p marketforge-live --no-default-features` | 0 | Disabled, then separately adding `--features live-depth-ws` and `--features live-depth`. |
| `cargo test --frozen -p marketforge-live --features live-trades,live-depth --test live_trades --test live_depth --test trade_diagnostics` | 0 | Debug and `--release` each passed 28 trades, 20 depth and 1 diagnostics. Five generated drivers ignored in each ordinary run. |
| `workshop/builder/test_{artifact,hybrid_verification,trade_choice}.py -k 'test_release or dedicated_release or hybrid_release or trio_release or test_exact_hybrid or test_integrity'` | 0 | 24 passed, 38 deselected with a temporary pytest plugin selecting the release driver. Full Builder uses the debug driver. |
| `cargo clippy --frozen -p marketforge-live --features live-trades --test live_trades --no-deps -- -D warnings` | 0 | Also ran `cargo clippy --frozen --target-dir <scratch>/lint --bin generated-<kind> --no-deps -- -D warnings` on all five disposable generated copies. |
| `ruff check`, `ruff format --check` with `--config forge/pyproject.toml`, `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | 26 changed Python files, no diagnostics. |
| `(cd docs && .venv/bin/zensical build --strict)` and `python3 docs/check_links.py` | 0 | No build issues. Local links, assets and fragments across 159 HTML pages. |

The release plugin used the executable reported by
`cargo test --frozen --release -p marketforge-live --features live-trades --test live_trades --no-run --message-format=json`.
The explicit selection covered differential (8), dedicated (5), hybrid
(5), exact hybrid and integrity (2) and dedicated trio (4). The trio
driver checks nine cases for each JSON/SBE and Decimal/fixed combination
and two writer failures, 38 scenarios per full trio selection.

## Corrections and limits

A rehashed unknown evidence root could escape inspection as a lookup
error. Manifest validation now rejects the location directly. The first
CLI restart case invoked a missing package entry point. It passes with
`python -m forge.cli.main`. Recursive JSON typing resolved strict Pyright
diagnostics. A recovery warm-up detected source edits during formatting.
Fresh integrated resolutions supplied the combined evidence.

These tasks advance M10 and offline prerequisites for M12. Choices
require explicit authorization. Recovery evidence remains process-local
and specific to the invocation. Historical receipts cannot certify a
current build. Local snapshots remain unregistered. Definition comparison
cannot establish trial history or authorize continuation. Broader H08,
database tracking and persistent optimization remain deferred.

Only synthetic fixtures, local files and loopback peers were used.
No managed database, external acquisition, credentials, optimizer trials,
benchmark, notebook launch, dependency change, orchestration changes,
deployment, publication or push. Removed all four merged worker worktrees and branches. Unrelated local edits were preserved.

The ignored local `CHANGES.diff` covers the baseline through `af318ffb`
excluding this report. 40 files, 169091 bytes. Git whitespace and reverse
application checks passed. SHA-256
`38360a32a2a945efefe8a00b032f71022deabd56cc059b40229e69c3691a7865`.
