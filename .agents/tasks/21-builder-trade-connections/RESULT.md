# Batch 21 — H03.1 execution result

**Verified on local `main` for the [offline assignment](README.md).**
One generated Bitget spot diagnostic sustained two independent loopback
sessions. With two frames allowed per connection, the pair delivered
four frames even when BTCUSDT finished before ETHUSDT sent its first
trade. The default shared connection stopped after the two BTCUSDT frames
at the same limit.

## Revisions and scope

| Work | Local revision |
|---|---|
| Execution baseline including the plan | `6bc32d66dea9d26420c627f396a2a4e3cfedb54b` |
| [01 Allocation](01-allocation.md) | `72d2c585077720d01f566862b7dc4b21166c1e39` |
| [02 Generation](02-generation.md) | `d23a4eb7efac54af9a66eb8bccc4a4f4a84ce7a0` |
| [03 Loopback peers](03-differential.md) | `56d5a3315d899e428ad8352c2f22ac9bdf4f69a9` |
| Peer integration | `45398fcbdaa56cdac958e3277583c4b04ebe254e` |
| 03 Release driver and integrated verification | `8ba902a6f8a0aa2ab8b926ecfa0dce6058e19580` |
| Final implementation with guides and designs, focused rerun | `317ec180093049983be3c40a6707d8305ed504a9` |

Only three Markdown files changed after the full verification run.
Used `tasks` execute with architecture, execution and standard artifacts,
standard `testing` with design, Python, Rust, integration, lifecycle and
differential guidance, Development `documentation` with authoring and
local `git` with branching, commits and integration. Applied the design
paths and sections in the [batch](README.md#references),
[01](01-allocation.md#references), [02](02-generation.md#references) and
[03](03-differential.md#references). Updated [Builder §6.2.1](../../design/workshop/builder/DESIGN.md#621-resolving-a-fixed-subscription-set),
[dispatch §§1–1.2](../../design/workshop/builder/dispatch-specialization.md#1-trade-diagnostics)
and the [Builder guide](../../../workshop/builder/README.md#choose-the-trade-connections).

## Acceptance

| Task | Result | Evidence |
|---|---|---|
| 01 | PASS | [Planner cases](../../../workshop/builder/test_allocation.py) checked the native requests, endpoints, owner roles, wiring, SBE classifier, clocks, revisions, scales, field domains and order. The planner rejected conflicting or duplicate selections, ambiguous exports, inconsistent inputs, stale imports, missing required proof and adverse evidence on either owner. Optional gaps retained experimental status. |
| 02 | PASS | [Construction cases](../../../workshop/builder/test_dedicated.py) and [release checks](../../../workshop/builder/test_artifact.py) verified static calls, both command boundaries, competing builds, assessed reuse, edited plans, corrupt cache entries, manifest and executable hashes, normal dependencies and symbols. Runtime limit changes produced a fresh assessment with the same executable. |
| 03 | PASS | The [paired peer](../../../engine/src/live/tests/combined/dedicated.rs) identified each subscription from its one-symbol request before replying. Each of five selections passed nine scenarios against two handwritten C04 sessions. Four also ran the shared comparison at two caps. JSON Decimal exercised both output failures. |

The [planner](../../../workshop/builder/plan.py) uses `Trades.groups` for
discovery, wiring and generation. `one_connection` preserves the old role
names. Opting into `dedicated` selects two distinct Bitget spot base
subscriptions with common decoder types and JSON or SBE schema 1 version
5. Each connection receives its own typed export. The whole selection
shares one assessment. **Resolve older trade specifications again.**
Canonical trade snapshots now include the allocation, including the default.

The [generator](../../../workshop/builder/generate.py) emits two direct
single-binding calls on one current-thread runtime. Both use a single
literal loopback address and nonzero port. Each has its own confirmation,
heartbeat and frame allowance. The first session error cancels outstanding
work. The writer watches one four-frame queue and emits summaries in
logical order only on joint success. The existing one-second drain bound
applies. Accepted output can be lost on writer failure.

## Process observations

- Both connections sent their requests before either received a reply.
  Each discarded two early rows and answered its own Ping. Logical 1
  confirmed and finished before 0 confirmed. Both reported one delivered
  frame, two rows and two early rows at generation zero. Reversing the
  JSON fixed-point symbols preserved logical attribution.
- The two-frame burst delivered four rows per dedicated connection in
  send-time order, 16 then 17 ms. A shared cap of four matched both
  traces. The peer checked prices 12.34 and 12.35, base sizes 0.123 and
  0.124, sell then buy, IDs 1 and 2, events at 14 and 15 ms, instrument
  terms and receipt bounds for each run. It checked ordering per socket.
- Confirmed early Close succeeded with zero and one frames respectively.
  Pending Close produced `Incomplete`. A foreign reply produced
  `Correlation` and a foreign trade produced `Decode`. Rejection identified
  logical 0. Logical 1 expired at its own 500 ms setting despite activity
  on 0. A malformed second row left only the preceding complete frame.
  Failure released the idle sibling within the eight-second watchdog
  even with a ten-second pending acknowledgment timeout.
- Closed stdout interrupted idle reads with `BrokenPipe`. Stalled stdout
  preserved `subscription 1: Backpressure` through shutdown. The driver
  drained ordinary output and reaped child processes on exit.
- Initial comparisons exposed two expectation errors. The peer now
  checks Rust's escaped error string and the native SBE binding index.
  ETHUSDT uses local index 0 on its own socket and 1 on the shared socket.
  The logical diagnostic index remains 1 in the configured BTC-first order.

## Verification

Linux GNU, Rust and Cargo 1.94.1, CPython 3.13.12, uv 0.13.7,
`CARGO_NET_OFFLINE=true` and `UV_OFFLINE=1`. All 16 integrated steps and
the focused rerun exited 0. No selected test failed. Counts overlap.
Python tools ran under `uv run --project forge --locked --group dev`.
The pytest prefix was `python -m pytest -c forge/pyproject.toml -q`.

| Selection or command | Exit | Result |
|---|---:|---|
| Baseline `workshop/builder/test_plan.py -m 'not database'` | 0 | 14 passed, 2 deselected |
| `-s workshop/builder -m 'not database'` | 0 | 89 passed, 2 database cases deselected. Includes trade, depth, timing, cache and all 13 release cases. |
| `scripts/engine/testing/test_live_startup.py` | 0 | 1 passed |
| `cargo test --frozen -p marketforge-live --features live-trades --test live_trades` | 0 | 28 passed, 2 ignored. Pytest selected each ignored test explicitly with its executable. |
| `cargo check --frozen -p marketforge-declarations --all-features --example registry` | 0 | Typed exporter |
| `cargo check --frozen -p marketforge-live --no-default-features` | 0 | Disabled features |
| `cargo tree --frozen -p marketforge-live --features <selection> -e normal,build,features` then `cmp` | 0 | Default, live-trades and live-depth each matched the baseline byte for byte |
| `cargo fmt --all -- --check` and `cargo clippy --frozen -p marketforge-live --features live-trades --test live_trades --bin marketforge-live --no-deps -- -D warnings` | 0 | Both passed |
| `ruff format --check` and `ruff check` with `--config forge/pyproject.toml`, strict `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | Six changed Python files. Zero errors, warnings or information diagnostics. |
| Final `-s workshop/builder/test_artifact.py::test_dedicated_release workshop/builder/test_dedicated.py` | 0 | 8 passed. All five paired records identical to the full run. |

The worker planner selection passed 46 cases with two database cases
deselected. The integrated run supersedes focused checks. All three
trade examples in the guide ran locally. Generated source for all eight
default selections matched the baseline generator byte for byte. Local
link and anchor checks passed after correcting three case-sensitive
paths in the Builder design. `git diff --check` passed.

### Release evidence

The [driver](../../../workshop/builder/test_artifact.py) selected
`generated::differential` eight times and `generated::dedicated` five times
with `--exact --ignored`. Each invocation reported one pass. Rechecked
the 13 canonical `target/workshop/trades/case-<digest>.json` records
against fixture, suite, harness and driver contents, plan identity,
assessment, build recipe and executable. Each ordinary pair also binds
its matching shared artifact. The reversed case uses handwritten controls.
Driver SHA-256 `e680a7e413c35ea9a2d5d9f742183da65bb7aa38de22771ab08bb8d13ef9175a`.
The table gives the first 16 hex digits of each local case digest.

| Encoding and fields | One symbol | Shared | Dedicated | Reversed dedicated |
|---|---|---|---|---|
| JSON Decimal | `8ba15c8e8e5fd5c6` | `ef8cb3bca2e0a86c` | `7b0d121920b6353d` | — |
| JSON fixed | `46077f57f34548d6` | `92495b59a4ebefb4` | `89f6bc27671825f4` | `0e37e669b7599429` |
| SBE Decimal | `b0a17d84535d526b` | `56a69a1a3d9f1744` | `6d7c950f92c8d8e3` | — |
| SBE fixed | `98dc25d3ee64b2b8` | `0b7b6c707a659ca2` | `0efcd8118c60b52c` | — |

## Local delivery and limits

Two implementers worked in isolated worktrees on 01 and the Rust peer
for 03. Local `main` fast-forwarded to 01, added 02, merged the peer
and integrated the release driver. Both clean, merged worktrees and
branches were removed after verification. Unrelated local changes remain
untouched. No separate review, push or documentation publication occurred.

The ignored local `CHANGES.diff` covers the execution baseline through
`317ec180`, excluding this report. Applying and reversing it in a separate
index reproduced both Git trees. It spans 11 files and 81,583 bytes.
SHA-256 `2c10f20f74f8de1c7488bab4b9a0ac9dcb96da7ad083970462ddf0780ab8cd09`.

H03.1 is complete for this experimental diagnostic. Full H03 remains
open. No cross-socket financial order, elapsed-time bound, persistence
or venue support follows from these runs. No external acquisition,
database access, benchmarking or deployment took place. C04, protocols,
Registry storage, dependencies and lockfiles are unchanged. E04 still
requires [public capture prerequisites](../../design/live/infrastructure/collector-implementation.md#51-public-capture-prerequisites)
and separate authorization.
