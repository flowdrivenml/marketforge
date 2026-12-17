# Batch 19 — E04.9 execution result

**Verified on local `main` for the [offline assignment](README.md).**
An awaited v2 capture records subscription acceptance, acquisition
termination and writer exit independently. Lab reproduced all six
committed trades after successful drain and all five published before
an injected final seal failure. Coverage remains unknown and durability
remains false.

## Identity and scope

| Work | Local revision |
|---|---|
| Execution baseline including the plan | `51668e7df2bc4568332da3e895887141a4ff1be9` |
| [01 Confirmation](01-confirmation.md) | `4c280b6eabe02e8e782b17f8ce14e800323545ca` |
| [03 Independent comparison](03-readback.md) | `84909772546defcd3e9063a5041f0ad33978ea81` |
| Integration of both branches | `47c58da89416ff22605b365e936898d75543e1ec` |
| [02 Capture and startup](02-capture.md) | `b3129bf199123cccb0b788705934d381fcf11f79` |
| [03 Combined runs](03-readback.md#combined-scenarios-and-acceptance-criteria) | `8191076cc64a87fb7e506ebfd5a01780ea2c0979` |
| Guides and designs, integrated and tested implementation | `246386a44136b75f39050d3e051bb5d5b31c6f89` |
| Tested tree | `8534a3e83a7968933ab2183eb25d49342c2d4a2b` |

Used `tasks` execute with architecture, execution and standard artifacts,
`testing` standard with design, Rust, lifecycle, replay, integration,
differential and Python guidance, `documentation` for Development and
local `git`. Design paths and sections follow the [batch](README.md#references)
and assignments [01](01-confirmation.md#references),
[02](02-capture.md#references) and [03](03-readback.md#references).
The [Live](../../../engine/src/live/README.md) and
[collector](../../../engine/src/collector/README.md#observing-one-v2-capture)
guides and subscription §6.1, collector §2.1 and recording §4.3 now
describe implemented behavior.

## Acceptance

| Task | Result | Evidence |
|---|---|---|
| 01 | PASS | [C04](../../../engine/src/live/live_trades.rs) reports each newly accepted binding once. A Pong after a reply proved processing before cancellation. Pending siblings, early or stale input, rejection and expiry supplied no false confirmation. A later error preserved acceptance. The transport tests exercised blocked flush and read-ahead. |
| 02 | PASS | [Capture](../../../engine/src/collector/src/loopback/capture.rs) separates skipped startup, empty reservation, confirmation, stop, Close, protocol failure and callback refusal. Incompatible reuse failed before reservation. Idle writer loss supplied no acquisition reason. Conflict and capacity refusals consumed no position. |
| 03 | PASS | The [test oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs) required the complete publication in the selected epoch, then compared pinned Lab rows with independent JSON interpretation and C04 receipts. Wrong epoch, source, missing segments, extra rows, changed receipt and changed price failed. Pins released on error. |

The opt-in callback copies a contiguous prefix of accepted JSON after
releasing the queue lock. The caller budgets the entire allocated byte
capacity. A fixed array holds 32 end offsets. Ordinary capture allocates
no message storage. A zero budget still permits accounting. The shared
handoff limits remain eight events and 8,192 bytes including in-flight
work, with 32 admissions per run. Raw message copies stay in memory.
No dependency, spool version or canonical schema changed.

### Observed runs

The [six paced runs](../../../engine/src/collector/src/loopback/variable/tests/observed.rs)
used the same BTCUSDT individual spot trace in one private v2 spool.
Each epoch started with fresh history under instrument 57, revision 31
and generation 7. Execution time `T` at the excluded endpoint of
`[1700000000000, 1700000000005)` Unix ms caused a `Binding` refusal.
Each run counted one early row, six admissions with six receipts and
one exact suppression. Every observed run confirmed and delivered seven.
The refused trade added no delivery or input. On failed seal the writer
reported `Sink` and left position six unpublished. The observed acquisition
reason stayed `Binding`.

| Epoch | Used / budget in bytes | First missing input | Final reason | Committed / peer Lab | Comparison using retained input |
|---|---:|---:|---|---:|---|
| 1 | 682 / 682 | None | Binding | 6 / 6 | 6 matched |
| 2 | 682 / 682 | None | Sink | 5 / 5 | 5 matched |
| 3 | Disabled | — | Binding | 6 / 6 | Ordinary capture |
| 4 | Disabled | — | Sink | 5 / 5 | Ordinary capture |
| 5 | 320 / 451 | 4 | Binding | 6 / 6 | Incomplete at 4 |
| 6 | 558 / 681 | 6 | Sink | 5 / 5 | 5 matched |

Epoch 5 fell one byte short of the fourth input. The smaller fifth
message could have fit and stayed excluded. Epoch 6 lacked only an
unpublished input. The independent peer comparison checked each run's
own receipts, physical order, event time, identity, side, exact decimal
coefficients and nulls. Swapping receipts between repeated IDs failed.

| Epoch | Debug peak events / bytes | Debug max lag in ns | Release peak events / bytes | Release max lag in ns |
|---|---:|---:|---:|---:|
| 1 | 6 / 2,280 | 3,746,135 | 6 / 2,280 | 2,159,254 |
| 2 | 6 / 2,280 | 2,694,364 | 6 / 2,280 | 1,090,392 |
| 3 | 5 / 1,902 | 3,404,382 | 6 / 2,280 | 1,226,088 |
| 4 | 5 / 1,902 | 2,895,202 | 6 / 2,280 | 557,452 |
| 5 | 5 / 1,902 | 3,744,135 | 6 / 2,280 | 975,857 |
| 6 | 5 / 1,902 | 2,116,682 | 6 / 2,280 | 989,649 |

These are single observations from the focused runs. Lag spans admission
through publication and depends on scheduling. Quiet confirmed and pending
stops both had zero payloads and no lag. Their confirmation flags differed.
A subsequent connection with the same generation started unconfirmed.

The [v2 process regression](../../../engine/src/collector/src/loopback/variable/tests/sources.rs)
again reproduced six then ten rows. All five segments resisted retirement
under pins and could be removed after release. The [v1 interruption](../../../engine/src/collector/src/loopback/variable/tests/epochs.rs)
exposed five of six admissions, then ten after restart. Retiring the
middle segment left 12 readable rows at their original coordinates.
Surviving files cannot reconstruct a lost capture report.

## Verification

Linux, Rust and Cargo 1.94.1, cached inputs, private temporary spools
and loopback peers. All 47 integrated commands and the separate isolated
startup check exited 0. No selected test failed. Counts below apply
individually to debug and `--release`. Selections overlap. Each row uses
`cargo test --frozen -p` followed by the package and arguments shown.

| Package and selection | Passed | Ignored |
|---|---:|---:|
| `marketforge-collector` | 23 library + 6 integration | 0 |
| `marketforge-collector --features loopback` | 81 library + 6 integration | 1 B04 |
| Same with `--lib -- tests::observed:: variable::startup:: variable::oracle::run_tests:: --nocapture --test-threads=1` | 11 | 0 |
| Same loopback feature with `--lib -- tests::sources:: tests::epochs:: interrupted_tail_is_invisible_to_a_fresh_reader portable_archive_round_trip --nocapture --test-threads=1` | 6 | 0 |
| Same loopback feature with `--lib b04_spot_archive_round_trip -- --ignored --nocapture` | 1 | 0 |
| `marketforge-live --features live-trades --test live_trades --test public_receipt --test trade_diagnostics --test trade_consumers` | 24 + 2 + 1 + 1 | 1 generated |
| `marketforge-live --features live-trades,admission,causal --test trade_consumers` | 1 | 0 |
| `marketforge-live --features trade-recovery --test trade_recovery` | 5 | 0 |
| `marketforge-live --no-default-features --features collector-projection --test collector_projection` | 8 | 0 |
| `marketforge-websocket --lib` | 14 | 0 |
| `marketforge-engine --no-default-features --features parquet --no-fail-fast` | 278 | 0 |
| Same with `--features historical` | 1,433 | 10 |

The three focused collector selections filtered 71, 76 and 81 other
library tests. Portable replay reproduced one trade after one early row.
With `MARKETFORGE_B04_FIXTURES` set to the local cache, the pinned
`b04-19d8a39d/0005` replay reproduced ten admissions and commits with
fresh C04 receipts. SHA-256 checks matched all 16 inputs before and
after verification. Lab skipped eight opt-in recorded publication cases,
one cursor benchmark and one dashboard export.

- `cargo check --frozen -p marketforge-declarations --all-features --example registry`
  passed. The [Builder test](../../../workshop/builder/test_artifact.py)
  ran a generated Bitget spot JSON release binary with one decimal
  binding against the independent driver. `generated::differential`
  passed its one selected case. Executable SHA-256
  `dbb9ea952045e9175b484ce416f70fd5c410957839a974c1f0f9a1670bac73be`.
- With Cargo and uv offline, `uv run --project forge --locked --group dev python -m pytest -c forge/pyproject.toml -q -s 'workshop/builder/test_artifact.py::test_release[False-1-json]'`
  passed one test. The same runner with `-q scripts/engine/testing/test_live_startup.py`
  passed one test in a fresh target and isolated runtime directory.
- Both profiles passed `cargo build --frozen -p marketforge-collector --features loopback`.
  Default `cargo run --frozen -p marketforge-collector` reported five
  accepted and committed. `cargo run --frozen -p marketforge-live`
  started offline.
- `cargo fmt --all -- --check` passed. Collector default and loopback
  passed `cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings`
  and `RUSTDOCFLAGS="-D warnings" cargo doc --frozen -p marketforge-collector --no-deps`.
  Live passed `cargo clippy --frozen -p marketforge-live` with
  `--no-deps -- -D warnings` for `--features live-trades --bin marketforge-live`
  and the four trade test targets above, then for
  `--no-default-features --features collector-projection --test collector_projection`.
  Dependencies and Engine tests reported existing warnings about unused reference
  helpers and an unused `temp` binding.
- `cargo tree --frozen -p <package> -e normal,build,features` matched
  the baseline byte for byte for collector default and loopback and
  Live default, `live-trades` and `live-depth`. Lab stays on collector
  verification targets. Local Markdown links and fragments and Git
  whitespace checks passed.

Before integration the baseline loopback selection passed 73 library
and six integration tests with B04 ignored. The confirmation branch
passed 27 focused Live tests with generated replay ignored and 14
WebSocket tests. The independent comparison branch passed four oracle
tests. The coordinator repeated the affected selections on local
`main` after integration.

## Local delivery and limits

Two implementers worked in isolated worktrees on 01 and independent
comparison. Local `main` fast-forwarded to 01 and merged comparison
without conflicts. The coordinator completed 02, integrated 03 and
updated the guides and designs. Both clean, merged worker worktrees
and branches were removed after verification. Independent review was
disabled as requested. Unrelated local changes were preserved.
No push or documentation publication occurred.

The local ignored `CHANGES.diff` covers the execution baseline through
the tested implementation, excluding this report. Applying and reversing
it in a separate index reproduced both exact Git trees. The patch spans
17 files and 76,283 bytes. SHA-256
`a4f1f10ca5ada2f86eb7eecad8ddfb2199bab199af6f0167d4803244c69e877d`.

This remains a finite loopback fixture. The native issuer, revision
mapping and applicability remain open. Public capture still requires
current route and limit evidence and separate authorization. No external
acquisition, database access, permanent raw archive, bootstrap, deployment
or performance work was undertaken.
