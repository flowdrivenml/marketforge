# Batch 24 — Advanced Builder and Forge workflows

**Verified locally.**

## Identity and scope

[Assignment](README.md) on local `main` from `66708e672677b1d7a0b28b5d83f13600979bc746`.
Implementation and tested tree at `8fb1c3041a4376d76b0a9f38b6982817b536cb7c`.
Four concurrent implementers used isolated branches while the coordinator
implemented 05. The shell owner began 06 when 04 and 05 were available.
Independent commits were merged locally. Cargo briefly serialized access to
its package cache. Combined verification used the integrated files on main.

| Task | Local commit | Acceptance evidence |
|---|---|---|
| [01 H01.1](01-compatibility.md) | `a8d1651abafa52636e27f24a151e356cde3ebd03` | PASS. [Real adapter cases](../../../workshop/builder/test_compatibility.py) cover all requested shapes, typed owner and callback edges, crossed streams, scoped proof, strict ceilings, stable imports and unchanged source. |
| [02 H06.1](02-profiles.md) | `f44b678a429f2efe958a9ec16921a0af5a7278de` | PASS. [Fresh Cargo comparisons](../../../workshop/builder/test_profiles.py) check final compiler flags, exact release controls, cache corruption, equal executable hashes, failure isolation and E08 construction. |
| [03 R01](03-projects.md) | `ec99159a89f2ad4562679586974fab666f472052` | PASS. [Projects](../../../forge/tests/unit/lab/test_projects.py) and [CLI](../../../forge/tests/integration/cli/test_research.py) cover identity, relocation, collisions, symlinks, interruption, optional Lab support and structured output. |
| [04 T01](04-navigation.md) | `8e64fb728976bd08e042a01263e85ce41bcf0e72` | PASS. [Workspace tests](../../../forge/tests/unit/tui/test_workspace.py) exercise ordered registration, keyboard, mouse, palette, draft handling, state restoration and obsolete responses. All seven original areas retained. |
| [05 T06.1 reader](05-assessments.md) | `f72d10c8d4babe286541a637c989b9e3a4f0b146`, `429a2281` | PASS. [Reader cases](../../../forge/tests/unit/tui/test_build_inventory.py) cover paging, sharing, incomplete stores, changes during browsing, unsafe entries and malformed envelopes with valid hashes. |
| [06 T06.1 view](06-builds.md) | `e4cb8f0357da9627dc0c3007eca417b6e7d7018f` | PASS. [Headless screens](../../../forge/tests/unit/tui/test_build_views.py) cover both sizes, partial scans, selection, stale list and detail replies, removal, literal content and offline operation. |

The linked assignments identify the applicable design paths and sections.
Used `tasks` execute with architecture, execution and standard artifacts,
`testing` standard with design, Python, Rust, integration, lifecycle and
differential methods, `documentation` with authoring, Development, workflow,
research and Zensical guidance, and `git` local with branching, commits and
integration. No separate review cycle was requested.

## Integrated observations

A pair of 400-level books uses two sockets and 1600 configured level
slots. Both profiles admitted 1600. A ceiling of 1599 refused both warm
caches. At 1601 both reused their respective bytes with fresh assessments.
The Bitget fixed JSON driver checked acceptance, refusal and malformed input.
Paired OKX prefix runs compared both retirement orders and the wrong-ack,
gap and checksum failures. Neither profile acquired a performance ranking.

The headless 120×32 Builds view opened all six assessments using Enter
and Escape in both isolated stores. A Python check compared each detail
with its full identifiers, limits and compiler profile, and compared paths
and modification times before and after inspection. It exited 0.
A separate local check recomputed receipt, recipe, executable and case
hashes and matched all four case associations. SHA-256 prefixes follow.
Reuse rows record a new selection without claiming a new peer run.

| Store | Profile | Slots | Assessment | Build | Executable | Case |
|---|---|---:|---|---|---|---|
| trades | release | — | 3059df172bd7fc37 | ba9d18bdd3bd0c47 | 7265e869592558cf | 8032e2b143e2f916 |
| trades | thin-lto | — | 52437b8b7810c411 | 720be4a1d85b2b6c | 03a9919865608630 | 86a8a70beeeb674c |
| depth | release | 1601 | 302e0ecd56eb76f2 | 4a794dbd55b4e8ff | 7f8917cfee453031 | reuse |
| depth | thin-lto | 1600 | 4adffd8c08fb0b3f | 2f3531859def5b00 | 54d7a5dadedc74b0 | 49fc38608a7b7def |
| depth | thin-lto | 1601 | ae1634cda88e6903 | 2f3531859def5b00 | 54d7a5dadedc74b0 | reuse |
| depth | release | 1600 | d1da4beddcf3b859 | 4a794dbd55b4e8ff | 7f8917cfee453031 | 3da757bc319cb5f4 |

The [Builder guide](../../../workshop/builder/README.md#check-a-shared-budget)
shows explicit limits and compiler selection. The
[research workflow](../../../docs/content/research/getting-started.md#start-a-local-research-project)
uses the selected checkout independently of storage overrides. The
[Builds workflow](../../../docs/content/workflows/forge-tui.md#inspect-recorded-builds)
documents the scan bounds and verification boundary.

## Verification

Linux GNU, Rust 1.94.1, CPython 3.13.12, uv 0.13.7.
Used `uv sync --offline --locked --project forge --group dev` and
added `--group lab` for notebook checks. Pytest entries use
`python -m pytest -c forge/pyproject.toml -q`. Counts overlap across runs.

| Command or selection | Exit | Evidence |
|---|---:|---|
| `workshop/builder/test_{plan,allocation,depth_resolution,compatibility}.py -m 'not database'` | 0 | 107 passed, 2 deselected on planner branch |
| `-s workshop/builder/test_profiles.py workshop/builder/test_artifact.py -k 'profiles or staging or linker or corrupt or interrupt'` | 0 | 15 passed, 19 deselected on compiler branch |
| `-s workshop/builder -m 'not database'` with offline Cargo and an isolated pytest base | 0 | 195 passed in 426.94 s. Two database cases deselected. |
| `forge/tests/unit/tui` in four disjoint file groups with separate `--basetemp` and `-p no:cacheprovider` | 0 | 85 + 35 + 45 + 58 = 223 passed. Matched full collection, no skips. |
| `forge/tests/unit/lab forge/tests/integration/cli/test_{research,help}.py` | 0 | 37 passed with dev and 37 with dev plus Lab. Repeated 37 on combined dev tree. |
| `nbformat.validate` on a newly generated project notebook | 0 | Version 5.11.1 validated both cells. Launcher stubbed, no real server or kernel. |
| `python -IS` with only Forge added to the standard library path | 0 | Workshop unavailable. All 345 pre-existing trade and depth receipts read without metadata errors. |
| `forge/tests/unit/tui/test_build*.py forge/tests/unit/lab forge/tests/integration/cli/test_{research,help}.py` | 0 | 58 passed on the final implementation revision. |
| `cargo clippy --frozen --target-dir <scratch> --bin generated-<kind> --no-deps -- -D warnings` | 0 | Copies of both profile workspaces for trades and depth passed. |
| `cargo check --frozen -p marketforge-live --no-default-features` and `cargo fmt --all -- --check` | 0 | Disabled feature build and formatting passed. No Live source or feature changes. |
| `ruff format --check`, `ruff check` with Forge config and `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | 21 changed Python files. No diagnostics. |
| `(cd docs && .venv/bin/zensical build --strict)`, `python3 docs/check_links.py` | 0 | 159 HTML pages. Builder guide resolution printed two owners and 1600 slots. |

The Builder suite started at `7c72cfee` with the final profile
integration tests in the working tree. Its selected files and reader
were unchanged through `8fb1c304`. TUI checks ran after the final shell
merge at `22c141a0` with the additional reader tests committed in
`429a2281`. The four TUI groups covered configuration, data, editor,
emergency and execution tests together, workflow and workspace tests,
Overview with recipe, run and visual tests, then build, interaction,
interval and market tests. All selected files match the final revision.

The initial isolated shell run had 186 passes, four failures and 11 skips.
Overview used a synthetic registry for listing but attempted real detail
lookup. The fixture now checks the requested reference and supplies the
matching empty result. All eight Overview tests passed on rerun. Main
provided the 11 managed Engine fixtures missing from the worker checkout.
Strict Pyright caught obsolete context-manager return annotations and
test typing errors during development. These were fixed before acceptance.

## Delivery and limits

R01 and T01 meet their assigned scope. H01 covers fixed selections only.
H06 covers portable correctness comparisons. T06 shows historical metadata
without establishing binary integrity or current eligibility. Pre-build
refusals have no published receipt. Diagnostics remain experimental.
No external acquisition, managed database, benchmark, deployment, push
or publication. Pre-existing skill and agent configuration edits remain
outside the implementation. The cumulative [CHANGES.diff](CHANGES.diff)
is a local Git-generated attachment excluded from version control.
The attachment covers 31 files. Git reverse application check and
`git diff --check` passed. SHA-256
`7f5e66c572520abfeaa565073882700326b40577bbd2fbcd2ec86fa45313e689`.
All four temporary branches and worktrees were removed after confirming
clean state and commit reachability. The Lab environment was restored.
