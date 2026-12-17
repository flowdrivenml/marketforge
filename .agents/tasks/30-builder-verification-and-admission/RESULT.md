# Batch 30 — Execution result

**VERIFIED on local main.** All five assignments and three combined
checks passed. The baseline was `5b76e9e121ed75507e5c7b10913e423c4d40772c`.
The integrated Python revision is `dc18c9903a744169b522af9770ec0780ed6433ce`.
The final implementation including guidance is
`da27948f7c239d4c6b13730e18638a79b8ead10d`.

## Implementation and acceptance

| Assignment | Result and evidence |
|---|---|
| [01](01-book-evidence.md) | PASS · `e0771bf9`. [Choice](../../../workshop/builder/choice.py) checks concrete specifications and complete canonical reports before ranking. Three mismatched-specification controls reproduced the gap before the fix. Single, homogeneous and ordered snapshots and winners matched baseline. |
| [02](02-writer-budgets.md) | PASS · `7b331ca5`. [Admission](../../../workshop/builder/test_compatibility.py) counts one thread and four entries once per queued executable. Inline uses neither. [Placement](../../../workshop/builder/test_placement.py) honors both ceilings, nonwaiting and explicit choices. Nine old snapshots matched with omitted or partially specified limits. |
| [03](03-peer-retirement.md) | PASS · `23a5ab25`. [Barriers](../../../workshop/conformance/test_retirement.py) cover queued work, both trade families, pair controls, recovery prefix, independent sessions, interrupted recheck and runner shutdown. Cancellation drains the executor future before escaping. Real stalled recovery checks verify children and listeners. |
| [04](04-suite-completion.md) | PASS · `0f21c5b9`. [Completion](../../../workshop/builder/test_completion.py) derives exact suites, skips prior observations, retains failure vetoes and distinguishes retryable execution errors. Changed controls invalidate affected successes. Warm drift, unsupported inputs, invalid modes and interrupted publication are covered. |
| [05](05-pinned-requirements.md) | PASS · `9d3cb8c7`. [Forge](../../../forge/deployment/README.md) checks bounded canonical bytes, both independent pins and compiler contracts. ABI, space, instance and trusted specialization remain explicit. A missing import exposed by the standalone example was corrected. |

Four implementers worked concurrently in isolated worktrees. The 03
owner began 04 after verifying and committing 03. Cargo package cache
and construction locks serialized some work. The coordinator integrated
05 by fast-forward and merged the other task commits without conflicts.
No separate review cycle was requested.

## Combined acceptance

- At `89d46e4f` a temporary harness compared the real 1,602-slot mixed
  OKX decision and assessment byte for byte with the pre-change baseline.
  One writer and four lines fit. Three lines failed. An eight-line limit
  and the exact limit produced distinct assessments of the same cached
  build `5fdb0b3a`. Conflicting findings on the rejected pair stopped
  warm construction. With only two assessments and their manifest in
  a temporary workspace, headless Forge showed the changed selection
  and both new limits.
- On actual Bybit weight-two releases the two original observations
  were reused and only `mismatched_delta` ran on direct and prefix.
  The warm result reused all three without peers. A separately interrupted
  fill retired the direct peer, skipped prefix and preserved just the
  original two passes. Cancellation at final recheck discarded staged cases.
- The same OKX manifest and independently retained pins produced a
  compatible result at glibc 2.10 and 2,048 writable bytes. One byte
  less failed. A changed recipe failed against the original pins. A
  synthetic specialized record checked against the Builder CPU declaration
  rejected one missing flag as `processors.2.syscall`. No host probe ran.

## Verification

Used Python 3.13.12 with `uv sync --offline --locked --project forge --group dev --group lab`
in a temporary environment and Rust 1.94.1 with offline Cargo and six
jobs. Integrated pytest selections used `python -m pytest -c forge/pyproject.toml -q`
with explicit paths. Builder selections added `-s -m 'not database'`.
The first five selections passed 483 distinct cases. The optimized repeat overlaps those selections. Revisions identify the integrated
inputs. Later commits preserved the inputs of earlier selections.

| Selection | Exit | Result |
|---|---:|---|
| `9d3cb8c7` · `forge/tests/unit/test_deployment.py forge/tests/unit/shared/test_paths.py forge/tests/integration/cli/test_help.py` | 0 | 97 passed |
| `660442d4` · `forge/tests/unit/tui/test_build_{inventory,views}.py forge/tests/unit/lab/test_snapshots.py` | 0 | 88 passed |
| `660442d4` · `workshop/builder/test_{compatibility,plan,allocation,artifact,shared_trio,dedicated,session_timing,trade_choice}.py` | 0 | 187 passed, two database cases deselected |
| `89d46e4f` · `workshop/builder/test_{choice,pair_choice,placement,joint,revocation}.py` | 0 | 57 passed |
| `dc18c990` · `workshop/builder/test_{completion,bybit_reset,recovery_verification,verification,hybrid_verification,trio_verification}.py workshop/conformance/test_{retirement,evidence}.py` | 0 | 54 passed, one database case deselected |
| `dc18c990` · Optimized trade control below | 0 | 44 passed, 39 deselected |
| `ruff check` and `ruff format --check` with `--config forge/pyproject.toml`, `pyright -p forge/pyproject.toml --pythonpath <venv-python>` | 0 | 26 changed Python files clean |
| Builder README examples for paired depth, limits, ordered stores, Bybit and completion, plus combined harness | 0 | Verified against local artifacts |
| `(cd docs && .venv/bin/zensical build --strict)` and `python3 docs/check_links.py` | 0 | 159 pages |

The optimized repeat used the executable reported by
`cargo test --frozen --release -p marketforge-live --features live-trades --test live_trades --no-run --message-format=json`.
A temporary pytest plugin supplied it to `trade_driver.driver_path`.
The captured driver digests differ (`e6bfd59b` standard, `3339a8ad` optimized).
Ran `workshop/builder/test_{artifact,trade_choice,shared_trio,hybrid_verification,trio_verification}.py`
with `-k 'test_release or dedicated_release or hybrid_release or trio_release or test_shared_trio or test_exact_trio or test_exact_hybrid or test_integrity'`.

The isolated stalled recovery regression initially intercepted lazy
processor discovery as if it were the child under test. Priming the
platform field before intercepting process creation restored the
intended assertion on the real peer. No production timeout changed.

## Progress and boundaries

Using the [baseline rubric](README.md#builder-milestone-estimate), H05
moves from 0.5 to 0.75 for plan-derived completion and safe reuse across
several fixture families. The other milestones stay in their prior bands.
H01 and H02 gained consistency checks, H04 gained global output admission
and H08 gained coverage reporting within existing lifecycle scenarios.
L01 is downstream and excluded from this score. Builder now totals
**7.5/11 ≈ 68%** and Stage H **4.5/8 ≈ 56%**. M04 remains met and M10 open.

No Batch 30 blockers. Linked consumers, measured parameter selection,
broader connection and worker layouts, durable Conformance records,
compiler evaluation, PGO and full instance validation remain open.
The one-generation contract still limits reconnect. The offline checks
give no remote readiness or deployment authority. Database and external
tests, provisioning, benchmarks and unrelated workspace suites were
outside the targeted checks.

## Git and attachments

`CHANGES.diff` is the local, untracked full-index Git diff from baseline
through `da27948f`, with five context lines and rename detection.
SHA-256 `7f7d3616c6f345cb6ad55c6a69e701cfbc677a147122cf8dbe6abcabf92151a4`.
It excludes this evidence commit and unrelated user work. No push or
documentation publication.
