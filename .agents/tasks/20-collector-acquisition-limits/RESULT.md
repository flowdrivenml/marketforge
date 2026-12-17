# Batch 20 — E04.10 execution result

**VERIFIED on local `main` for the [offline assignment](README.md).**
The collector can end an observed v2 acquisition on elapsed time, message
count or payload bytes and await the writer. Independent pinned Lab replay
matched every published row in the nine combined runs in both profiles.

## Revisions and scope

| Work | Local revision |
|---|---|
| Execution baseline including the plan | `d67f054280357151ced887f2fb96545dea7a470e` |
| [01 Typed loop](01-input.md) | `d06ea371321301abb234d1243322306e9ceca60a` |
| [02 Capture lifecycle](02-lifecycle.md) | `65f1c5eeea6a91d970858f81b3e2f033608a5b59` |
| [03 Replay scenarios](03-replay.md) | `b8cd1d513e1a9bb201f9900f4dd4efca82179f04` |
| Integrated code and tests, start of the full matrix | `a2cae08ea662fe9ed1c56ace665091a845a60425` |
| Final implementation with guides and designs | `c471a02f787f2eebc1f319560b045ed193d30ff3` |
| Final tree before this report | `84845c3991b04355fe06c85b5f93110337be805b` |

Only four Markdown files changed during the matrix. The Rust sources
and manifests were identical throughout. The final implementation also
passed the focused collector selection again in both profiles.

Used `tasks` execute with architecture, execution and standard artifacts,
standard `testing` with design, lifecycle, Rust, integration, replay,
differential and Python guidance, Development `documentation` with
authoring and local `git` with branching, commits and integration.
Applied the design paths and sections in the [batch](README.md#references)
and [01](01-input.md#references), [02](02-lifecycle.md#references) and
[03](03-replay.md#references). Updated [collector §§2.2–2.3](../../design/live/infrastructure/collector-implementation.md#22-limits-for-one-acquisition),
[transport §5.1](../../design/live/networking/websocket-transport.md#51-accounting-for-received-messages)
and the [collector](../../../engine/src/collector/README.md#limiting-one-v2-acquisition)
and [Live](../../../engine/src/live/README.md#limiting-inbound-work) guides.

## Acceptance

| Task | Result | Evidence |
|---|---|---|
| 01 | PASS | [C04](../../../engine/src/live/live_trades.rs) selects a caller-owned input policy. The [loop cases](../../../engine/src/live/tests/support/input.rs) counted a fragmented reply once, observed a repeated Ping notification across cancellation with one charge, preserved Close and rejected stale or expired delivery. A final fitting input could confirm, fail decoding, be rejected or encounter backpressure. Ordinary entry points use the unit policy. |
| 02 | PASS | [Startup](../../../engine/src/collector/src/loopback/variable/startup.rs) covered expiry before opening and after reservation but before readiness. [Lifecycle cases](../../../engine/src/collector/src/loopback/variable/deadline.rs) covered invalid limits and peers, interrupted upgrade, pending and quiet confirmed reads, repeated duplicates, fresh limits on restart and stop winning a tie. A held inventory lock blocked final publication after acquisition ended. Successful drain, injected sink failure, prior Close and prior admission refusal retained their distinct results. |
| 03 | PASS | [Combined cases](../../../engine/src/collector/src/loopback/variable/tests/limits.rs) checked the original messages and receipts against the exact epoch under pins. Peer expectations covered all publications even when the JSON copies ran out. A changed receipt failed comparison. Pins released after agreement and disagreement. The existing interruption, retention, capacity, binding and idle writer failure cases passed. |

The [budget](../../../engine/src/collector/src/loopback/limits.rs)
charges whole payloads before interpretation. One checked monotonic
deadline covers startup and pending I/O as well as work that stays
ready. The [observed entry points](../../../engine/src/collector/src/loopback/capture.rs)
report limits and usage separately from retained evidence. Tokio clock
control is a development feature. No normal dependency graph, spool
version, schema or admission limit changed.

### Combined runs

All runs used a ten-second allowance. The deadline case advanced the
test clock with a further trade buffered. Each of the first seven runs
confirmed, counted one early trade and suppressed one duplicate.
Deliveries equalled admissions plus that duplicate. The portable archive
had one early trade and no suppression. Caps and charges below are
messages / bytes. Copies are retained / budgeted bytes.

| Case and epoch | Caps | Charged | Copies | Admitted / published / peer Lab | Comparison with copies |
|---|---:|---:|---:|---:|---|
| Messages 1 | 8 / 4096 | 8 / 789 | 558 / 682 | 5 / 5 / 5 | 5 matched |
| Bytes 1 | 16 / 912 | 8 / 789 | 558 / 682 | 5 / 5 / 5 | 5 matched |
| Both 1 | 9 / 913 | 9 / 913 | 682 / 682 | 6 / 6 / 6 | 6 matched |
| Both 2 | 9 / 913 | 9 / 913 | 558 / 558 | 6 / 6 / 6 | Missing input 6 |
| Both, seal failure 1 | 9 / 913 | 9 / 913 | 682 / 682 | 6 / 5 / 5 | 5 matched |
| Both, seal failure 2 | 9 / 913 | 9 / 913 | 558 / 558 | 6 / 5 / 5 | 5 matched |
| Deadline 1 | 16 / 4096 | 9 / 913 | 682 / 682 | 6 / 6 / 6 | 6 matched |
| Portable messages 1 | 2 / 4096 | 2 / 95 | 0 / 1024 | 0 / 0 / 0 | Empty epoch verified |
| Portable messages 2 | 3 / 4096 | 3 / 184 | 89 / 1024 | 1 / 1 / 1 | 1 matched |

The 912-byte case refused the entire 124-byte ninth payload with 123
bytes left. Both failed seals reported `Sink` while preserving
`MessagesAndBytes` as the acquisition cause. In the second failed run,
only the unpublished input lacked a copy.

| Case and epoch | Debug peak events / bytes | Debug max lag ns | Release peak events / bytes | Release max lag ns |
|---|---:|---:|---:|---:|
| Messages 1 | 4 / 1509 | 2056721 | 5 / 1885 | 896195 |
| Bytes 1 | 5 / 1885 | 2354803 | 5 / 1885 | 608244 |
| Both 1 | 5 / 1902 | 2896364 | 6 / 2280 | 950847 |
| Both 2 | 5 / 1902 | 2535800 | 6 / 2280 | 690537 |
| Both, seal failure 1 | 5 / 1902 | 1999429 | 6 / 2280 | 690327 |
| Both, seal failure 2 | 5 / 1902 | 2287600 | 6 / 2280 | 415336 |
| Deadline 1 | 6 / 2280 | 4823520 | 5 / 1902 | 747530 |
| Portable messages 1 | 0 / 0 | — | 0 / 0 | — |
| Portable messages 2 | 1 / 376 | 1715117 | 1 / 376 | 800782 |

These are individual observations from the serial focused runs.
Lag measures admission through successful publication and varies with
scheduling. There was no lag sample for the empty epoch.

## Verification

Linux, Rust and Cargo 1.94.1, offline Cargo and uv, private temporary
spools and loopback peers. All 46 integrated verification steps exited
0. No selected test failed. Counts apply separately to debug and
`--release`. Selections overlap. Each row uses `cargo test --frozen`
with the profile flag when applicable, then `-p` and the arguments shown.

| Package and selection | Passed | Ignored |
|---|---:|---:|
| `marketforge-collector` | 23 library + 6 integration | 0 |
| `marketforge-collector --features loopback` | 92 library + 6 integration | 1 B04 |
| Same with `--lib -- loopback::limits:: variable::deadline:: variable::startup:: tests::limits:: --nocapture --test-threads=1` | 14 | 0 |
| Same with `--lib -- tests::observed:: variable::oracle::run_tests:: tests::sources:: tests::epochs:: interrupted_tail_is_invisible_to_a_fresh_reader portable_archive_round_trip --nocapture --test-threads=1` | 14 | 0 |
| Same with `--lib loopback::variable::tests::b04_spot_archive_round_trip -- --ignored --exact --nocapture` | 1 | 0 |
| `marketforge-live --features live-trades --test live_trades --test public_receipt --test trade_diagnostics --test trade_consumers` | 28 + 2 + 1 + 1 | 1 generated |
| `marketforge-live --features live-trades --test live_trades input::` | 4 | 0 |
| `marketforge-live --features live-trades,admission,causal --test trade_consumers` | 1 | 0 |
| `marketforge-live --no-default-features --features collector-projection --test collector_projection` | 8 | 0 |
| `marketforge-live --features trade-recovery --test trade_recovery` | 5 | 0 |
| `marketforge-websocket --lib` | 14 | 0 |
| `marketforge-engine --no-default-features --features parquet --no-fail-fast` | 278 | 0 |
| Same with `--features historical` | 1433 | 10 |

The two focused collector selections filtered 79 each, B04 filtered
92 and Live input filtered 25. The final rerun of the 14 limits cases
used normal parallel execution and capture. With
`MARKETFORGE_B04_FIXTURES=$HOME/.local/share/marketforge/fixtures`,
the existing B04 `b04-19d8a39d/0005` replay accepted, committed and
matched ten trades in each profile. SHA-256 checks confirmed all 16
local files unchanged. Lab skipped eight opt-in recorded publication
cases, a cursor benchmark and a dashboard export.

- Both profiles passed `cargo build --frozen -p marketforge-collector --features loopback`.
  `cargo run --frozen -p marketforge-collector` drained five of five.
  `cargo run --frozen -p marketforge-live` started offline.
- `cargo tree --frozen -p <package> -e normal,build,features` matched
  the baseline byte for byte for collector default and loopback and
  Live default, live-trades and live-depth. Historical Lab remains
  confined to collector verification targets.
- `cargo check --frozen -p marketforge-declarations --all-features --example registry`
  and `cargo check --frozen -p marketforge-live --no-default-features`
  passed. With `uv run --project forge --locked --group dev python -m pytest -c forge/pyproject.toml -q`,
  `scripts/engine/testing/test_live_startup.py` and
  `-s 'workshop/builder/test_artifact.py::test_release[False-1-json]'`
  passed one case each. The latter explicitly ran the ignored
  `generated::differential` with a Bitget spot JSON release executable
  and a single decimal binding. Executable SHA-256
  `cf1f08de2a50b2856b72a6adddb3fa14efb8dec94c23f9d322e142ce9ae353b0`.
- `cargo fmt --all -- --check` passed. `cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings`
  passed for default and loopback. Live passed the equivalent lint
  for the four live-trades targets above with `--bin marketforge-live`
  and separately for the collector-projection selection.
  `RUSTDOCFLAGS="-D warnings" cargo doc --frozen -p <package> --no-deps`
  passed for collector default and loopback and Live live-trades.
  Engine reported existing unused reference helpers and an unused
  test binding in `lab/normalize/family_tests.rs`.
- Local link checking found two obsolete references in the WebSocket
  note. Both now point to the relevant design sections. All 164 local
  links across the four guides and designs and four task specifications
  resolved. Git whitespace checks passed.

Before integration the baseline loopback selection passed 81 library
and six integration cases with B04 ignored. The Live branch passed
31 Live and 14 WebSocket cases. The replay branch passed four focused
cases against temporary dependency snapshots. With 01 integrated,
02 passed 88 library and six integration cases with B04 ignored.
The integrated matrix above supersedes the worker checks.

## Local delivery and limits

Two implementers worked on 01 and 03 in isolated worktrees. Local
`main` fast-forwarded to 01, added 02 and merged 03 without conflicts.
Both clean, merged task worktrees and branches were removed after
verification. Unrelated local changes were preserved. Independent
review was disabled by request. No push or documentation publication
occurred.

The local ignored `CHANGES.diff` covers the execution baseline through
`c471a02f`, excluding this report. Applying and reversing it in a separate
index reproduced both Git trees. It spans 16 files and 84,570 bytes.
SHA-256 `9a272767c7a80e5ab5fdb21c5d0ef8dbc57a764f392ff20bd175dab62b2fae33`.

The acquisition deadline is cooperative. Writer cleanup can outlast
it. Payload limits govern local processing and leave wire traffic,
venue quotas and disk use outside their scope. Coverage remains unknown
and durability false. E04 stays open pending [public capture prerequisites](../../design/live/infrastructure/collector-implementation.md#51-public-capture-prerequisites)
and separate authorization. Native recovery, depth recording and bootstrap
remain unchanged. No external acquisition, database access, deployment
or performance work took place.
