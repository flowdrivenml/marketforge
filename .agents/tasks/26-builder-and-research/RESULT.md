# Batch 26 — Execution result

Local main started at `64e1e667c11a3887fe4e7dc39b5b2e99dde06732`.
Builder and Live were integrated at `e67bba730ddfdb8c8c0684dfa4c63ef2d8c0f22f`.
All six implementations were together at `6664e430e9c979112b902e8ed8b6a3b10aa6a1b6`.
The [combined workflow](../../../forge/tests/unit/tui/test_research_workflow.py)
brought the tested code to `8a30a46771506eea279602099ae73e628e7ac7ba`.
The runtime guide correction at `df16e4754bc580adff2e2a60f28d04888fa47433`
and [Builder examples](../../../workshop/builder/README.md#choosing-diagnostic-output)
and design status at `f2f1d78969d6f0e94b6840f26eb59a924ddc8fd7`
complete the implementation. Only documentation changed after the workflow test.

| Completed task | Commit | Acceptance evidence |
|---|---|---|
| [01 H04.1](01-output-placement.md) | `6a48eb4b` | [Placement](../../../workshop/builder/test_placement.py) and [terminal controls](../../../workshop/builder/test_depth_terminal.py) cover budgets, ties, stale selection, unsupported overrides, healthy equivalence, pending reads, held receivers, refused revocation, writer failure and bounded shutdown. |
| [02 H02.2 and H03.4](02-trade-choice.md) | `42e0d048` | [Trade decisions](../../../workshop/builder/test_trade_choice.py) check all singleton positions, authorized options, socket ceilings, preferences, isolated allowances, rejected alternatives, altered evidence and explicit plan equivalence. JSON and SBE burst comparisons exercise dedicated limits. |
| [03 H05.2](03-hybrid-verification.md) | `86369c6e` | [Hybrid verification](../../../workshop/builder/test_hybrid_verification.py) covers eleven protocol scenarios and both supported writer failures, all groupings, effective overrides, direct plans, exact lookup, adverse observations, cancellation and driver integrity. Empty or stale observations cannot grant coverage. |
| [04 R03.1](04-result-snapshots.md) | `51410661` | [Snapshot cases](../../../forge/tests/unit/lab/test_snapshots.py) cover exact scalars, independently hashed artifacts, provenance drift, UUID ambiguity, alias refusal, concurrent writers, interruptions, corruption and identical or conflicting retries. |
| [05 T03 service](05-research-inputs.md) | `9a409e17` | [Input cases](../../../forge/tests/unit/lab/test_handoff.py) exercise normalized file scope, merged streams, conversion outputs, membership changes, literal labels, empty intervals, clock selection, stale templates, kernel and parameter conflicts and explicit reopening. |
| [06 T03 interaction](06-use-in-research.md) | `daacbd67` | [Headless cases](../../../forge/tests/unit/tui/test_research.py) cover 80×24 and 145×39, F2 and mouse, marked pages, search, typed parameters, cancellation, stale replies, ownership, collisions, interrupted confirmation, rediscovery and separate stub launch. |

Four isolated implementers started 01, 02, 03 and 05. The coordinator
owned 04 and combined checks. The 02 owner continued with 06 against
the integrated 05 service. Used `tasks` execute with architecture,
execution and standard artifacts, `testing` standard with Python, Rust,
integration, mathematical, differential, lifecycle and conformance checks,
`documentation` for Development, workflows, research, reference and
Zensical, and `git` local. Each linked assignment lists design paths
and sections. No independent review cycle.

## Combined acceptance

A local harness executed both new Builder guide examples with debug and
release Rust controls. Inline and queued single-book traces agreed.
The nonwaiting request with zero writer threads still refused after
both builds were cached. The third Bitget SBE symbol was isolated.
Rejection and expiry targeted shared position 1, with a 500 ms expiry
override. Exactly two peer comparisons supplied both observations.
Exact lookup reused both. Switching isolation to position 0 rejected
the old decision and missed both observations. Changing only a proof
reason in a disposable assessment kept selection and executable fixed
and also missed both. Neither lookup ran another peer.

The paired guide selected the same concrete 1600-slot BTree plan as
direct resolution. All five cases ran and were reused under both portable
profiles. Release and Thin LTO build and executable hashes match
[Batch 25](../25-builder-and-research/RESULT.md#combined-acceptance).
Current assessment prefixes are `e52e5cb9ba789f25` and `ebd2a4e772c1f440`.
[Input discovery](../../../workshop/builder/inputs.py) includes Live Rust
tests. In memory, substituting only the two baseline Rust test file
digests reproduced the prior assessment prefixes `d1da4beddcf3b859` and
`4adffd8c08fb0b3f`. No historical assessment was used for current coverage.

The integrated pilot created a Lab project, marked a normalized row
with two registered file IDs, selected exploration, reviewed exact
nanosecond bounds and published once. It found the notebook by project
UUID and explicitly executed only the maintained setup cell. Both file
IDs used a local synthetic trades fixture through a stub registry.
Each selected the first row and excluded the row at the upper bound.
An additional pilot supplied all inventory columns and checked ordered
IDs 15 and 17 and testing scope after reopening. No experiment appeared
until publication. Inspection and identical retry after relocation agreed.

## Verification

Linux x86-64, Python 3.13.12, Rust 1.94.1 and uv 0.13.7.
Used `uv sync --offline --locked --project forge --group dev` with a
private environment and the same command with `--group lab` added for
optional cases and the full TUI. Prepared normalize, merge and convert
with `mf engine build <target> --offline --jobs 10` in the verification
checkout. Pytest rows use `python -m pytest -c forge/pyproject.toml -q`.
Counts overlap. Long runs started at the revisions indicated above.

| Command or selection | Exit | Evidence |
|---|---:|---|
| `-s workshop/builder -m 'not database' --basetemp=<scratch>/fixtures` with offline Cargo | 0 | 247 passed in 832.09 s, 2 database cases deselected. |
| `workshop/conformance/test_evidence.py -m 'not database'` | 0 | 5 passed, 1 database case deselected. |
| `forge/tests/unit/tui -p no:cacheprovider --basetemp=<scratch>/repeat-tui` | 0 | 252 passed in 328.25 s with Lab, no skips. |
| `forge/tests/unit/lab forge/tests/integration/cli/test_{template,research,help}.py -rs` | 0 | Dev only, 50 passed and 21 skipped for missing optional dependencies. |
| `forge/tests/unit/tui/test_{research,research_workflow,lab_integration}.py -rs` | 0 | Dev only, 1 passed and 22 skipped for missing PyArrow or nbformat. |
| Lab and CLI selection with `forge/tests/unit/datasets/test_{notebook,causal_merge,physical}.py forge/tests/unit/tui/test_{lab_integration,research_workflow}.py` | 0 | 98 passed with Lab. Full TUI covers the remaining optional cases. |
| `cargo fmt --all -- --check` and `cargo check --frozen -p marketforge-live --no-default-features` | 0 | Formatting, disabled features and a second check adding `--features live-depth-ws` passed. |
| `cargo test --frozen -p marketforge-live --features live-trades,live-depth --test live_trades --test live_depth --test trade_diagnostics` | 0 | Debug and `--release` each passed 28 trades, 20 depth and 1 diagnostics. Four generated drivers ignored in each ordinary run. |
| Generated controls, explicit driver runs | 0 | Builder selected ignored drivers using Cargo's test executable. A temporary pytest plugin selected the `--release` executable from Cargo JSON. Hybrid aggregate, exact and integrity passed 7 with 26 deselected. Single and dedicated controls passed 13 with 16 deselected. |
| `cargo clippy --frozen -p marketforge-live --features live-trades --test live_trades --no-deps -- -D warnings` | 0 | Also ran `cargo clippy --frozen --target-dir <scratch>/lint --bin generated-<kind> --no-deps -- -D warnings` on disposable inline, writer and hybrid source copies. |
| `ruff check`, `ruff format --check` with `--config forge/pyproject.toml`, `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | 28 changed Python files, no diagnostics. |
| `(cd docs && .venv/bin/zensical build --strict)` and `python3 docs/check_links.py` | 0 | No build issues. Local links, assets and fragments across 159 HTML pages. |

## Corrections and limits

A malformed snapshot originally leaked a KeyError. Strict manifest
validation now rejects it before field access. The workflow test first
expected a Decimal from the preview. It now checks exact text there
and a typed Decimal in Arrow batches. A worker warm-up correctly refused
a stale plan during edits. The first integrated TUI run passed 250 and failed 2 (exit 1).
The Merge toolbar timed out awaiting its form. All five toolbar variants
passed on focused repeat, then the entire suite passed unchanged apart
from the guide correction.
The merge runtime guide included an extra word in the memory setting
purpose. The isolated test reproduced the mismatch. Comparing all three
managed schemas found just that discrepancy. Corrected the guide and
repeated the anchor test and full suite. No assertions were disabled.

All six tasks advance M10–M12. Builder choices remain explicit synthetic
diagnostics and verification is process-local. Snapshot publication
uses Linux exclusive directory rename to preserve occupied destinations.
Local fingerprints describe preparation time. Registered inputs retain
observed evidence without implicit registry rechecks. Full R03 database
registration and comparison remain deferred. No managed database, external
acquisition, terminal or kernel launch, dependency change, benchmarking,
orchestration tooling, publication or push. Removed the four merged worker worktrees and local branches. Unrelated local edits were
preserved.

The local ignored `CHANGES.diff` covers the original baseline through
`f2f1d789`, excluding this report. 43 files, 188897 bytes. Git whitespace
and reverse application checks passed. SHA-256
`a1b22b5969f04c92f264e431c78aacd9ff472738419e68a0839e6cbee4af0c25`.
