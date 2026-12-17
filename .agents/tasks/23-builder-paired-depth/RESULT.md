# Batch 23 — H03.3 execution result

**Verified on local `main` for the [offline assignment](README.md).**
One release maintained OKX ordinary and RPI depth for the same synthetic
instrument. Either book could retire first. A failed session revoked
both views through cancellation. A separate forced refusal showed that
an undeliverable terminal diagnostic failed the invocation even after
the initiating session reached its publication limit.

## Revisions and scope

| Work | Local revision |
|---|---|
| Execution baseline including the plan | `2b6f2cf5e1930738ccc4030fa3f0437279246307` |
| [01 Resolution](01-resolution.md) | `81830a9f01d56f00cfe6ab4fbdffdbd72d859ad9` |
| [02 Generation and construction](02-generation.md) | `2490f2285d56668e63d53b6e3ae8090fc0e2515e` |
| [03 Process comparisons](03-lifecycle.md) | `4aeba3e6d82250d5fd7166ea399560cf7da5dee3` |
| Peer integration | `6609043727eb391cd54bd685c57bfd938f7afd34` |
| Terminal refusal fixture and full Builder run | `ec152b1fbb9c229a73df97521c4ab6192df008e0` |
| Command revalidation and regression | `ffb9588df6dde94c1db4deb9e9f51bcf2b646318` |
| Final implementation with documentation and paired rerun | `fb3a263c79d00561b797b99a632a80b5a97e5cf1` |

Used `tasks` execute with architecture, execution and standard artifacts,
standard `testing` with design, Python, Rust, integration, lifecycle and
differential guidance, Development `documentation` with authoring and
local `git` with branching, commits and integration. Applied the design
paths and sections in the [batch](README.md#references),
[01](01-resolution.md#references), [02](02-generation.md#references)
and [03](03-lifecycle.md#references). Updated [depth composition §6](../../design/workshop/builder/depth-integrity-composition.md#6-paired-ordinary-and-rpi-authority)
and the [Builder guide](../../../workshop/builder/README.md#paired-okx-depth).

## Acceptance

| Task | Result | Evidence |
|---|---|---|
| 01 | PASS | [Resolution cases](../../../workshop/builder/test_depth_resolution.py) checked both real typed exports, ordered requests, ownership, wiring, units, clocks, stable inputs and imports. Invalid nested copies, missing or conflicting declarations, mandatory proof gaps and a current failure on either stream prevented eligibility. |
| 02 | PASS | [Construction cases](../../../workshop/builder/test_depth_construction.py) covered both command boundaries, rejected roles, escaping, concurrent construction, cache damage, stale plans, selected dependencies, source, recipe and executable integrity. Operational limits allowed reuse with a fresh assessment. Changing analytics changed the executable. |
| 03 | PASS | [Scripted peers](../../../workshop/builder/test_depth_pair.py) identified both native requests before replying. Plain, direct and prefix pairs matched six single releases in both retirement orders. Explicit expected values checked each trace independently. Eight session failures and two output failures exercised bounded cleanup. |

The [planner](../../../workshop/builder/depth.py) accepts
`DepthPair(ordinary=spec)` for OKX spot JSON `books`, 400 levels at
100 ms with native base size, a bounded store and no REST. The second
member changes only the channel to `books-rpi`. The [generator](../../../workshop/builder/generate_depth.py)
constructs both bindings before dialing one literal loopback listener.
Two direct D10 calls share one current-thread runtime and the four-line
diagnostic writer. Each keeps separate authority, limits and analytics.

## Process observations

- X at revision 7 used fixed scales 2, BTree capacity 400, generation 1
  and two publications per stream. At sequence 10 the ordinary bid at
  10 had stored size 200. RPI total 500 included organic 200. Bid quote
  totals were 2000 and 5000. Ask sizes at 12 were 400 and 700. Coverage
  stayed bounded. Direct and prefix answers agreed.
- RPI finished before ordinary confirmation in one run. In the other,
  ordinary retired while RPI remained active. An empty linked keepalive
  consumed no allowance. Ordinary linked from 10 to 3 while RPI advanced
  to 11. Both analytics ordinals advanced from 1 to 2. Images carried
  no changes. Each update changed one bid. Each stream retired once.
- A foreign reply caused correlation failure. Foreign data, excess
  organic size and a nonzero ordinary reserved field failed decoding.
  A broken predecessor caused a gap. A nonzero checksum failed after
  sibling retirement. Premature Close and acknowledgment expiry failed
  the correct stream. Healthy output showed revocations without another
  publication or duplicate terminal event.
- Closed stdout caused `BrokenPipe`. Stalled output preserved stream 0
  backpressure through the one-second drain. The [instrumented fixture](../../../workshop/builder/test_depth_terminal.py)
  held one publication in a single-slot queue. It checked the actual
  prefix before and after invalidation, cancellation of the unconfirmed
  peer and exit 1 with the terminal refusal despite a secondary drain
  error. This private build produced no C06 assessment.

## Verification

Linux GNU, Rust and Cargo 1.94.1, CPython 3.13.12 and uv 0.13.7.
Set `CARGO_NET_OFFLINE=true` and `UV_OFFLINE=1`. Python checks used
`uv run --project forge --locked --group dev`. Pytest selections below
use `python -m pytest -c forge/pyproject.toml -q`. Counts overlap.

| Selection or command | Exit | Result |
|---|---:|---|
| Focused resolution, depth and plan cases in 01 | 0 | 52 passed, 2 database cases deselected |
| Focused `workshop/builder/test_depth_pair.py` in 03 | 0 | 11 passed |
| `workshop/builder/test_depth_construction.py workshop/builder/test_depth_terminal.py` after correction | 0 | 4 passed |
| `-s workshop/builder -m 'not database'` | 0 | 173 passed in 293.04 s, 2 database cases deselected. Includes trade, timing, recovery, cache, revocation and depth coverage. |
| Final `-s workshop/builder/test_depth_{resolution,construction,pair,terminal}.py` | 0 | 39 passed in 52.59 s. All 13 paired records reproduced. |
| `scripts/engine/testing/test_live_startup.py` | 0 | 1 passed |
| `cargo test --frozen -p marketforge-live --features live-depth --test live_depth` | 0 | 20 reported passed, zero ignored. The optional B06 archive case returned early with `MARKETFORGE_B04_DEPTH_RUN` unset. No native replay claimed. |
| `cargo check --frozen -p marketforge-declarations --all-features --example registry` | 0 | Typed exporter |
| `cargo check --frozen -p marketforge-live --no-default-features` alone and with `--features live-depth-ws` | 0 | Both passed |
| `cargo tree --frozen -p marketforge-live --features <selection> -e normal,build,features` then `cmp` | 0 | Default, live-trades, live-depth-ws and live-depth each matched baseline stdout byte for byte |
| `cargo fmt --all -- --check` and `cargo clippy --frozen -p marketforge-live --features live-depth --test live_depth --bin marketforge-live --no-deps -- -D warnings` | 0 | Both passed. Also ran frozen Clippy with `--bin generated-depth --no-deps -- -D warnings` on copies of all three paired source workspaces. |
| `ruff format --check` and `ruff check` with `--config forge/pyproject.toml`, strict `pyright -p forge/pyproject.toml --pythonpath "$PWD/forge/.venv/bin/python"` | 0 | All ten affected Python files. Zero errors, warnings or information diagnostics. |

The initial comparison expected top-level decode errors for the foreign
channel and reserved field. The [integrity stream](../../../workshop/components/integrity/src/lib.rs)
returns `Integrity(Decode)` in both cases. Corrected the expected categories
and retained exact stream attribution. An unchecked copied timeout also
reproduced a missing validation error in `Artifact.command`. The helper
now revalidates the pair before returning arguments. Verified zero and
overflow cases. Corrected a test double's parameter typing and Ruff
formatting, then repeated static checks.

The full run started at `ec152b1f`. The helper correction, extra assertions
and a formatting edit landed during that run. Repeated all four affected
test files on `fb3a263c`. The guide example ran locally. The nine existing
D13 selections plus the two standalone example channels generated identical
Rust source with the baseline and final generators. Local links and anchors
and `git diff --check` passed.

### Release evidence

Checked each canonical `target/workshop/depth/case-<digest>.json` against
the driver and framing sources, ordered settings, plan, assessment,
recipe and executable, including both controls for each healthy case.
The table gives the first 16 SHA-256 digits. Both retirement orders
share a record per configuration. Failure cases use prefix analytics.

| Case | Digest prefix |
|---|---|
| none rpi-first ordinary-first | `a1ba5ffc8c7d2f69` |
| direct rpi-first ordinary-first | `c8b2a659555c9d89` |
| prefix rpi-first ordinary-first | `ced2bd497ceac9e6` |
| prefix wrong-ack | `9dc547f131341b68` |
| prefix foreign | `a61908d3bc333529` |
| prefix organic | `2d2ef0bc22469481` |
| prefix reserved | `512e3f051b5cf639` |
| prefix gap | `01edac16851461be` |
| prefix checksum | `6aefdd78d715403a` |
| prefix close | `aa8998beaefac6f1` |
| prefix timeout | `c774a77d4ea615e8` |
| prefix closed | `280043d13951ab4f` |
| prefix stalled | `2705cba9151c4250` |

Rechecked the eight single, five dedicated and five hybrid trade records
against their artifacts and [Batch 22 evidence](../22-builder-hybrid-trades/RESULT.md#release-evidence).
All 18 matched.

## Local delivery and limits

Two implementers worked concurrently in isolated worktrees on resolution
and scripted peers while the coordinator implemented generation. Peer
verification used temporary copies of the shared implementation. Local
`main` fast-forwarded to 01, added generation, merged 03 and integrated
the terminal fixture and correction. Removed both clean, merged worktrees
and branches after verification. Preserved unrelated edits. No separate
review, remote push or documentation publication occurred.

The ignored local `CHANGES.diff` covers the baseline through `fb3a263c`,
excluding this report. Applying and reversing it in a separate index
reproduced both Git trees. It spans 12 files and 68,120 bytes.
SHA-256 `23eeba1d5ba13a45f84e6ef11fe1349cde391e046b354d7c27b4b92590d64f26`.

H03.3 is complete within the experimental offline scope. General
[H03](../ROADMAP.md#stage-h--advanced-builder-and-optimization) remains
open. These runs establish no cross-stream order, combined liquidity,
native acceptance or capacity. No external acquisition, credentials,
database access, benchmarking, orchestration changes or deployment.
Live, protocols, dependencies and lockfiles remain unchanged.
