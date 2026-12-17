# Batch 22 — H03.2 execution result

The [offline assignment](README.md) is complete on local `main`.
With ETHUSDT isolated, SOLUSDT delivered before BTCUSDT on their
shared connection. ETHUSDT delivered twice before BTCUSDT confirmed.
In a separate burst, BTCUSDT consumed the entire shared allowance
while ETHUSDT retained both of its frames.

## Revisions and scope

| Work | Local revision |
|---|---|
| Execution baseline including the plan | `1e2cb286221ef041ba22810100f78dc06be42696` |
| [01 Resolution and strict export](01-resolution.md) | `5879ff507769a825168fbfbfbe8d225f6cd36152` |
| [02 Generation and construction](02-generation.md) | `bc753917ca9ecace7e995b6b1c63ec2495bfb233` |
| [03 Handwritten sessions and peers](03-differential.md) | `7514601f6f57f3432bfe43380b7ef6971f616658` |
| Peer integration | `4299d0ab2578bfe6aa3c0f8b60d34655661c90ca` |
| 03 Release driver and full integrated checks | `c189177c34ea34011171b390ddf0cd51f9e00d99` |
| Final implementation with documentation and focused rerun | `b4b95c9368bf272051148a0f8ffbde273a906584` |

Only three Markdown files changed between the two tested revisions.
Used `tasks` execute with architecture, execution and standard artifacts,
standard `testing` with design, Python, Rust, integration, lifecycle and
differential guidance, Development `documentation` with authoring and
local `git` with branching, commits and integration. Applied the design
paths and sections in the [batch](README.md#references),
[01](01-resolution.md#references), [02](02-generation.md#references) and
[03](03-differential.md#references). Updated [Builder §§6.2.1–6.2.2](../../design/workshop/builder/DESIGN.md#621-resolving-a-fixed-subscription-set),
[dispatch §§1, 1.3–1.4](../../design/workshop/builder/dispatch-specialization.md#13-hybrid-trade-diagnostics)
and the [Builder guide](../../../workshop/builder/README.md#isolate-one-of-three-symbols).

## Acceptance

| Task | Result | Evidence |
|---|---|---|
| 01 | PASS | [Planner cases](../../../workshop/builder/test_allocation.py) covered all three isolated positions, exact grouped requests, clocks, endpoints, classifiers, settings and wiring. Reordering the inventory preserved the snapshot. Changed instruments, grouping or inputs invalidated imports. Ambiguity, conflicting capabilities, missing required proof and a current failure on either owner blocked eligibility. Optional gaps left the plan experimental. |
| 02 | PASS | [Construction cases](../../../workshop/builder/test_dedicated.py) covered both command boundaries, bad roles, cache integrity and reassessment. Moving the singleton changed selection, source, recipe, executable and assessment. Timeout and limit changes reused compatible bytes with a fresh assessment. [Release checks](../../../workshop/builder/test_artifact.py) covered concurrent builds, source, manifest, selected dependencies, symbols, interruption and cancellation. |
| 03 | PASS | The [hybrid peer](../../../engine/src/live/tests/combined/hybrid.rs) matched exact subscribe arguments on one listener. Five releases each passed eleven scenarios against handwritten C04 sessions. JSON Decimal additionally exercised closed and stalled output. |

### Selection and corrections

The [planner](../../../workshop/builder/plan.py) accepts `Hybrid(isolated=i)`
for exactly three distinct Bitget spot symbols with native base size,
a common encoding and matching decoder types. `Trades.groups` puts the
remaining pair in original order on owner 0 and the chosen symbol on
owner 1. With `i=1`, the shared projection consumes logical settings
0 and 2. A nested unchecked copy containing `False` could serialize as
position 0 during development. Resolution now revalidates the full
selection before serialization. Regression cases cover invalid copies.

The original [Registry fixture](../../../workshop/builder/test_plan.py)
reproduced the strict exporter's rejection of the unknown field `allocation`
offline with exit 1. Sending only accepted fields yielded 340 declarations.
Discovery and the fixture now share `Trades.export(owner)`. The offline
regression checks the actual exported request. The guarded database
transaction and proof assertions remain in place and were excluded here.

The [generator](../../../workshop/builder/generate.py) emits one two-binding
and one single-binding Bitget call on one current-thread runtime. Both use
one literal loopback listener with a nonzero port. They share the four-frame
writer queue and one-second drain bound. A session failure cancels unfinished
work and suppresses both summaries. The two existing string choices retain
their snapshot shapes. Resolve older plans again because participating
Live test sources changed.

## Process observations

- BTCUSDT, ETHUSDT and SOLUSDT occupied logical positions 0, 1 and 2.
  With 1 isolated, the shared request carried 0 then 2. Partial confirmation
  delivered logical indices `[2, 0]` and `[1, 1]` at generation zero.
  Each owner reported two frames and four rows. Early rows totaled four
  and two respectively. Each answered its own Ping. Isolating 0 instead
  yielded `[2, 1]` and `[0, 0]`. Summaries followed owner order.
- The comparisons preserved the complete sequence per socket. SOLUSDT
  kept SBE header index 1. The peer checked revision, domains, scales,
  prices 12.34 and 12.35, base sizes 0.123 and 0.124, sell then buy,
  IDs 1 and 2 and events at 14 and 15 ms. The two-frame bursts had send
  times 16 then 17 ms. Receipt and processing clocks were bounded separately.
- Confirmed Close succeeded with zero and one frames. A cap of one with
  SOLUSDT pending delivered the first complete frame before `Incomplete`.
  Pending Close produced the same error without a frame. A malformed
  second row left only the preceding complete frame.
- Shared `Rejected(1)` and `Expired(1)` identified logical 2. The latter
  used a 500 ms deadline. Singleton `Rejected(0)` identified its isolated
  position. A foreign reply caused shared `Correlation` and a foreign
  trade caused singleton `Decode`. Unindexed causes carried owner and
  membership. The idle sibling disconnected within the eight-second watchdog
  even with a ten-second pending acknowledgment timeout.
- Closed stdout interrupted idle sessions with `BrokenPipe`. Stalled
  stdout preserved `connection 0 subscriptions [0, 2]: Backpressure`.
  The [process helper](../../../engine/src/live/tests/combined/dedicated.rs)
  drained ordinary output and reaped child processes.

## Verification

Linux GNU, Rust and Cargo 1.94.1, CPython 3.13.12, uv 0.13.7,
`CARGO_NET_OFFLINE=true` and `UV_OFFLINE=1`. Python commands used
`uv run --project forge --locked --group dev`. Pytest selections below
use `python -m pytest -c forge/pyproject.toml -q`. Counts overlap.

| Selection or command | Exit | Result |
|---|---:|---|
| Baseline `workshop/builder/test_dedicated.py workshop/builder/test_allocation.py` | 0 | 21 passed |
| `workshop/builder/test_dedicated.py workshop/builder/test_plan.py workshop/builder/test_allocation.py -m 'not database'` | 0 | 75 passed, 2 deselected |
| `-s workshop/builder -m 'not database'` | 0 | 134 passed, 2 database cases deselected. Includes trade, timing, depth, cache, revocation and all 18 release selections. |
| `scripts/engine/testing/test_live_startup.py` | 0 | 1 passed |
| `cargo test --frozen -p marketforge-live --features live-trades --test live_trades` | 0 | 28 passed, 3 ignored. The release driver ran all three explicitly. |
| `cargo check --frozen -p marketforge-declarations --all-features --example registry` | 0 | Typed exporter |
| `cargo check --frozen -p marketforge-live --no-default-features` | 0 | Disabled features |
| `cargo tree --frozen -p marketforge-live --features <selection> -e normal,build,features` then `cmp` | 0 | Default, live-trades and live-depth each matched baseline stdout byte for byte. |
| `cargo fmt --all -- --check` and `cargo clippy --frozen -p marketforge-live --features live-trades --test live_trades --bin marketforge-live --no-deps -- -D warnings` | 0 | Both passed |
| `ruff format --check` and `ruff check` with `--config forge/pyproject.toml`, strict `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | Seven affected Python files. Zero errors, warnings or information diagnostics. |
| Final `-s workshop/builder/test_artifact.py::test_hybrid_release workshop/builder/test_dedicated.py` | 0 | 14 passed. All five hybrid records matched the full run. |

No selected test failed. The first graph comparison exited 1 because
combined output included a Cargo package-cache lock message. Repeated
all three with stderr separate. All four trade examples in the guide
ran locally. Generated Rust for the 13 prior selections matched the
baseline generator byte for byte. Local Markdown links and anchors and
`git diff --check` passed.

### Release evidence

The [driver](../../../workshop/builder/test_artifact.py) selected
`generated::differential` eight times, `generated::dedicated` five times
and `generated::hybrid` five times with `--exact --ignored`. Each
invocation returned 0 and reported one pass. Rechecked all 18 canonical
`target/workshop/trades/case-<digest>.json` records against the harness,
fixture, suite and driver hashes, plan identity, assessment, build recipe
and executable. Hybrid records also bind the structured allocation,
ordered groups and both peer sources. Driver SHA-256
`a6556884b81a6c16fca4887e3dae649e26b6dd091d8ecd3b1b4f8e5dfa508575`.
The table gives the first 16 hex digits of each local case digest.
SBE used schema 1 version 5.

| Encoding and fields | One symbol | Shared | Dedicated | Reversed dedicated | Hybrid isolate 1 | Hybrid isolate 0 |
|---|---|---|---|---|---|---|
| JSON Decimal | `03f7e3521fb7828e` | `76b3399fcee9fcb3` | `59047e900198ad3b` | — | `41679989d0d884cd` | — |
| JSON fixed | `8032e2b143e2f916` | `a378d137b04217be` | `9f5347e9c7e6cb02` | `48dc562bb2d29c25` | `89f0b8673e911351` | `534cf6cf7055b12a` |
| SBE Decimal | `5cb8b64a5bac01b4` | `9e2d266d57caba34` | `d4f85f4fa1274746` | — | `c8bbb0a1b1569ff3` | — |
| SBE fixed | `61b5d08b9da86886` | `ba4279b54ef965dd` | `5171311db1d742f4` | — | `737b246a588aef80` | — |

## Local delivery and limits

Two implementers worked in isolated worktrees on 01 and the Rust peer
for 03. Local `main` fast-forwarded to 01, added 02, merged the peer
and integrated the release driver. Both clean, merged worktrees and
branches were removed after verification. Unrelated local changes remain
untouched. No separate review, push or documentation publication occurred.

The ignored local `CHANGES.diff` covers the execution baseline through
`b4b95c93`, excluding this report. Applying and reversing it in a separate
index reproduced both Git trees. It spans 13 files and 83,174 bytes.
SHA-256 `22024b31f671b62ff89b47eb1a5d4043dba6a738c3aac3ed8161391821895c91`.

H03.2 is complete for this experimental diagnostic. General
[H03](../ROADMAP.md#stage-h--advanced-builder-and-optimization) remains
open. These runs establish no cross-socket financial order, wall-time
bound, persistent capture, venue acceptance or automatic allocation
policy. No exchange requests, credentials, database access, benchmarking,
orchestration changes or deployment were involved. C04, protocols,
Registry storage, dependencies and lockfiles are unchanged.
