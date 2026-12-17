# Batch 29 — Execution result

**VERIFIED** on local main. All six assignments and four combined
acceptance checks passed.

## Identity and task outcomes

Execution began at `a9c480919a01201067dd6531d1b1c2875327d887`.
The implementation through `1639b1263e47d29f63c8d126c554031085d92eee`
includes all six tasks. Shared guidance landed at `da52ccf7`.
The timing control correction completes the implementation at `dc1de9c00341c745fe1a8819d81bd136e9057f0e`.

| Task | Result | Commits and acceptance evidence |
|---|---|---|
| [01 H01.4 and H02.4](01-paired-stores.md) | PASS | `6c93ec1d`. [Ordered pairs](../../../workshop/builder/test_pair_choice.py) exercise the 1,602-slot boundary, socket refusals, tied and invalid permissions, stale losers, role and grid identity, both completion orders against singles, off-grid revocation and terminal failures. Uniform verification refuses mixed pairs. Six generated source comparisons preserved homogeneous output. |
| [02 H03.6](02-shared-trio.md) | PASS | `9a67ecec`, `c0cc9ec6`, `23eb3b21`. [Admission and generation](../../../workshop/builder/test_shared_trio.py) check one owner, isolation, cache freshness and both loopback guards. The [C04 comparison](../../../engine/src/live/tests/combined/generated.rs) covers early traffic, reverse replies, index two, cap, Close, incomplete confirmation, rejection and atomic failures across JSON and SBE with Decimal and fixed settings. |
| [03 H08.3](03-bybit-reset.md) | PASS | `66ee5b27`. [Reset checks](../../../workshop/builder/test_bybit_reset.py) cover replacement, stale sequence, mismatched delta and exhausted weight. Direct and prefix releases check fenced requests, exact quantities and totals, revocation and cleanup. The header exposes update ID. Acceptance at sequence 34 and rejection at 33 establish the sequence floor through behavior. |
| [04 T06.3](04-build-comparison.md) | PASS | `a37f70be`. [Inventory](../../../forge/tests/unit/tui/test_build_inventory.py) and [headless views](../../../forge/tests/unit/tui/test_build_views.py) cover full keys, missing and corrupt sides, ambiguous details, repeated identities, added and removed roles, root and selection changes, delayed replies, filtering, focus, keyboard and mouse at 80×24 and wide layout. |
| [05 R03.4](05-source-evidence.md) | PASS | `cf0635b0`. [Snapshot tests](../../../forge/tests/unit/lab/test_snapshots.py) cover explicit nested and empty helpers, stable ordering, skipped siblings, unsafe files and replacement, stale or duplicate projects, conflicting and identical retries, relocation and listing without source reads. A separate baseline comparison produced identical 524-byte v1 payloads for omitted and empty selection and reopened the old publisher's manifest. |
| [06 L01.1](06-target-requirements.md) | PASS | `1639b126`. [Service tests](../../../forge/tests/unit/test_deployment.py) execute the [example](../../../forge/deployment/README.md), reject unsafe profiles with redacted errors, compare numeric ABI and disk thresholds, require all CPUs and return stable missing and conflicting field identifiers. Forge includes the service in its Python package list. No new dependency or command. |

Four isolated implementers worked concurrently on 01–04. The coordinator
implemented 05 then 06 and integrated the Rust checkpoints first.
The trade and depth branches of the planner merged cleanly. The last Rust
input change was `c0cc9ec6`. Generated builds used four jobs each.
Cargo package locks and per-store construction locks serialized some work.

## Combined acceptance

A temporary harness ran the [Builder examples](../../../workshop/builder/README.md#choose-stores-by-owner)
at `1639b126`. It copied just assessments and manifests into an empty
workspace. For five real builds, identities, findings, mappings and
configured limits agreed with their plans. Headless Forge compared
a uniform tree pair against an ordinary bitmap with RPI tree, then one
shared socket against a hybrid and three dedicated sockets. All three
views preserved the metadata tree.

The [Bybit example](../../../workshop/builder/README.md#check-a-bybit-full-book-reset)
ran four peers for two cases on two releases. Lookup reused the successful
reset and left the unobserved delta mismatch unverified with no new peers.
The regression selections include initial and post-gap Binance controls
and exact paired, hybrid and dedicated evidence.

After project relocation, Python, a fresh research CLI process and
headless Forge agreed on the selected synthetic trades input, pinned
study digest and changed helper. The study reopened and snapshot bytes
and experiment modification times were unchanged. A separate comparison
used the H06 target and 16 Linux flags with explicit fixture ABI and disk
requirements. Removing one required flag from CPU 2 changed compatibility
to a specific mismatch without modifying configuration or probing a host.

## Verification

Linux x86-64, Python 3.13.12, Rust 1.94.1. Used `uv sync --offline --locked --project forge --group dev`
in a private environment and added `--group lab` in another. Prepared
normalize, merge and convert with `mf engine build <target> --offline --jobs 6`.
The following integrated selections use `python -m pytest -c forge/pyproject.toml -q`.
Counts overlap. Builder added `-s -m 'not database'` and private temporary
roots with offline Cargo. Revisions identify the inputs under test.

| Command or selection | Exit | Evidence |
|---|---:|---|
| `workshop/builder/test_{cpu,profiles}.py` | 0 | 12 passed including CPU, Thin LTO and E08. |
| `workshop/builder/test_depth*.py` | 0 | 70 passed. |
| `workshop/builder/test_{pair_choice,choice,joint,placement,revocation,session_timing,verification}.py` | 1 | 56 passed, one listener timeout. See correction below. |
| `workshop/builder/test_session_timing.py --showlocals -vv` | 0 after fix | One passed. Also repeated with `test_shared_trio.py -k 'test_probe_timeout or test_shared_loopback'` at `dc1de9c0` (exit 0, two passed). |
| `workshop/builder/test_{allocation,artifact,compatibility,dedicated,plan,trade_choice,shared_trio}.py` | 0 | 178 passed, two database cases deselected. |
| `workshop/builder/test_{hybrid,trio}_verification.py` | 0 | 10 passed. |
| `workshop/builder/test_{bybit_reset,recovery_verification}.py workshop/conformance/test_evidence.py` | 0 | 14 Builder and five Conformance passed. One database case deselected. |
| Optimized driver repeat below | 0 | 44 passed, 39 deselected. |
| `forge/tests/unit/tui -p no:cacheprovider` | 0 | 309 passed. |
| `forge/tests/unit/lab forge/tests/integration/cli/test_{template,research,help}.py forge/tests/unit/tui/test_lab_snapshots.py` | 0 | Dev only, 69 passed, 23 skipped for missing PyArrow or nbformat. |
| Same with Lab plus `forge/tests/unit/datasets/test_{notebook,causal_merge,physical}.py forge/tests/unit/tui/test_{lab_integration,research_workflow}.py` | 0 | 119 passed, none skipped. |
| `forge/tests/unit/test_deployment.py forge/tests/unit/shared/test_paths.py forge/tests/integration/cli/test_help.py` | 0 | 74 passed in each environment. |
| `cargo test --frozen -p marketforge-declarations --all-features` and `cargo build` with the same flags plus `--example registry` | 0 | Five tests passed and the adapter built. |
| `cargo test --frozen -p marketforge-recovery --test bridges` | 0 | 21 passed in each of debug and release. |
| `cargo check --frozen -p marketforge-live --no-default-features` | 0 | Disabled and separately adding `--features` for live-depth-ws, live-depth and live-trades. |
| `cargo test --frozen -p marketforge-live --features live-trades,live-depth --test live_trades --test live_depth --test trade_diagnostics` | 0 | Debug and release each passed 28 trades, 20 depth and one diagnostic. Six ignored drivers selected separately per profile. |
| `cargo fmt --all -- --check` and `cargo clippy --frozen ... --no-deps -- -D warnings` | 0 | Declarations registry example with all features, Live trades test with live-trades and seven disposable generated source copies with their matching `--bin`. |
| `ruff check`, `ruff format --check` with `--config forge/pyproject.toml`, `pyright -p forge/pyproject.toml --pythonpath <lab-python>` | 0 | All 26 changed Python files on final implementation. |
| `(cd docs && .venv/bin/zensical build --strict)` and `python3 docs/check_links.py` | 0 | Strict build and links across 159 pages. |

All 341 selected Builder tests passed across the disjoint selections
and corrected timing repeat. Two Builder database cases were excluded.
Registry and bridge checks started at `9a67ecec`, Live and profiles at
`7a58db03`, depth and paired checks at `f4011e24`, trade checks at
`7684a80e`, full TUI at `20332134` and recovery at `4c7ddf33`.
Lab checks ran on the changes committed in `cf0635b0` and service
checks on those committed in `1639b126`. Later changes preserved
these inputs except for the timing test itself.

For the optimized driver a temporary pytest plugin selected the exact
executable reported by `cargo test --frozen --release -p marketforge-live --features live-trades --test live_trades --no-run --message-format=json`.
Ran `test_{artifact,trade_choice,shared_trio,hybrid_verification,trio_verification}.py`
with `-k 'test_release or dedicated_release or hybrid_release or trio_release or test_shared_trio or test_exact_trio or test_exact_hybrid or test_integrity'`.
The shared trio differential ran six scenarios per encoding and decoder
combination, 24 per driver profile.

## Corrections and boundaries

Concurrent trade-only driver compilation replaced Cargo's unqualified
`target/debug/marketforge-live` after the dual-feature build. The timing
listener timed out twice (exit 1). The depth command on that binary
printed offline startup and exited. A dedicated Cargo target directory
now preserves the dual-feature executable. The same deadlines and
assertions passed alongside trade checks.

An initial source test changed only a TOML comment, which preserved
the parsed project configuration. Changing an actual metadata field
exercised stale project refusal. Strict typing caught an untyped
dictionary factory in the target service. Both were corrected. A
worker's initial Bybit oracle expected an unpublished header field.
A Binance warm-up rejected changing harness inputs. Stable generated
checks passed. A redundant worker regression run was stopped after 39
passes (exit 2) in favor of integrated coverage.

Used `tasks` execute with architecture, execution and standard artifacts,
standard `testing` with Python, Rust, numerical, lifecycle, replay,
differential, conformance and integration checks, `documentation` with
authoring, Development, Workflows, Reference and Zensical, and local
`git` with branching, commits and integration. Design paths and sections
are in the linked assignments. No separate review.

No open Batch 29 blocker. Receipts remain historical. Recovery checks
stay within one generation. Source fingerprints establish preparation
evidence only. Results remain unregistered. Offline target checks use
supplied facts only. External acquisition, remote probes, deployment,
benchmarking and publication were excluded.

## Git and attachments

All four worker branches and worktrees were removed after confirming clean state and reachability. All changes integrated on local `main`. No push or documentation
publication. The ignored local `CHANGES.diff` covers the implementation
from the execution baseline through `dc1de9c0` with full indices and
five lines of context. Reverse application checked cleanly. It excludes
this status update and all unrelated workspace changes.
