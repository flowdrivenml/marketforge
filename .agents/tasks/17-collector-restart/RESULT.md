# Batch 17 — E04.7 execution result

**VERIFIED on local `main` for the [offline assignment](README.md).**
The variable collector can restart and a fresh reader can replay pinned
segments across independent runs. Financial coverage remains unknown
and durability remains false.

## Revisions and scope

| Item | Revision |
|---|---|
| Execution baseline including the plan | `90d1aba8935f5e108ada04e4fa83d1b243794a52` |
| [01 Writer restart](01-writer-restart.md) | `3b2edb0be6ff6e0dbe45b1e564b39f54350cad1d` |
| [02 Reader and retention](02-epoch-replay.md) | `2e4306088dd9b0b3c78e69ae1a11d2ddadadb39c` |
| Combined writer and reader | `1e1fb3ea7bfee24ce47bdbdc5788ec3de7bfd16b` |
| [03 Process integration](03-process-verification.md), documentation and final tested implementation | `bac96ed5c2a1945a00f348e2413a0c626a4483a2` |
| Tested Git tree | `db3bf97f8a88ff37cee6045fb28fc4df422ac753` |

Two implementers worked in isolated worktrees. The reader fast-forwarded
onto `main`, then the writer merged without conflicts. Both commits are
reachable from `main`. The clean task worktrees and branches were removed
after combined verification. Unrelated local edits were left alone.
No separate review or audit was performed.

Used `tasks` execute with architecture, execution and standard artifacts,
`testing` standard with design, Rust, lifecycle, replay and integration,
`documentation` authoring with the Development profile and local `git`.
The [batch references](README.md#references) and the numbered design
sections in each task apply. Updated [collector §§3.1 and 4.1](../../design/live/infrastructure/collector-implementation.md#31-restart-of-a-variable-fixture),
[recording §4.1](../../design/live/infrastructure/recording-bootstrap.md#41-reading-across-writer-epochs)
and the [collector guide](../../../engine/src/collector/README.md#restart-an-independent-run).

## Acceptance

| Task | Result | Evidence |
|---|---|---|
| 01 | PASS | [Writer cases](../../../engine/src/collector/src/loopback/variable/restart_tests.rs) cover refusal before connection, preserved files and lock identities, empty reservations, duplicate suppression, conflict refusal and two runs of 32 accepted rows each. [Startup checks](../../../engine/src/collector/src/loopback/variable/startup.rs) cover stop and sender loss before submission, while queued and after reservation. |
| 02 | PASS | [Reader cases](../../../engine/src/collector/src/loopback/variable/reader_tests.rs) selected 36 rows across epochs 1, 2 and 10, including equal timestamps and recurring IDs. A duplicate inside one epoch across a gap failed. Tests rejected impossible positions, stale snapshots and corrupt payloads, released partial pins and verified retirement preflight. |
| 03 | PASS | [Process tests](../../../engine/src/collector/src/loopback/variable/tests/epochs.rs) and the [Lab oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs) reproduced the surviving trace below. Changed receipt and side evidence failed at epoch 2 positions 6 and 4 respectively. |

`variable::run` still requires a fresh root. `variable::restart` requires
a matching initialized spool. The writer sets `Outcome.epoch` at reservation
so failed staging setup cannot hide a consumed number. The v1 binding,
generation 7 and Parquet schema are unchanged. `Reader::new` and
`pin_prefix` still reject an extra empty epoch. `Reader::multi_epoch`
resets ID history at epoch boundaries and preserves both observations
when IDs recur. `Selection::file_rows()` associates pinned files with
their segment and local positions.

### Process observations

| Writer epoch | Accepted | Committed | Lab rows after publication | Segment rows |
|---|---:|---:|---:|---|
| 1, interrupted | 6 | 5 | 5 | 5 |
| 2, cooperative stop | 10 | 10 | 10 | 5, 3, 2 |
| 3, restart after removing all epoch 2 segments | 10 | 10 | 10 | 5, 3, 2 |

The original pin survived restart. Epoch 1's unpublished sixth row
stayed outside inventory. A fresh reader received only the spool as its
data source and read 15 rows, including both copies of the first five IDs.
All four pins blocked retirement. After reader death, retiring epoch 2
segment 2 invalidated the old selection. Lab verified 12 rows at epoch 1
positions 1–5 and epoch 2 positions 1–5 and 9–10. After the next restart
Lab verified 15 rows across epochs 1 and 3. Epoch 2 stayed empty.

In a separate failure scenario the restarted writer accepted six and
committed five on final seal failure. Both event and byte saturation
retired subsequent runs at two accepted and two committed rows each.

## Verification

Linux, Rust 1.94.1, frozen Cargo resolution and serialized builds.
All commands below exited 0. Counts are per profile, debug and
`--release`, with zero failures. Suites overlap.

| Command | Passed | Ignored |
|---|---:|---:|
| `cargo test --frozen -p marketforge-collector` | 23 library + 6 integration | 0 |
| Same with `--features loopback` | 60 library + 6 integration | 1 B04 |
| [Explicit B04 replay](../../../engine/src/collector/README.md#archived-spot-replay) | 1 | 0 |
| `cargo test --frozen -p marketforge-live --no-default-features --features collector-projection --test collector_projection` | 8 | 0 |
| `cargo test --frozen -p marketforge-engine --no-default-features --features parquet --no-fail-fast` | 278 | 0 |
| Same with `--features historical` for Lab | 1,433 | 10 |

The explicit archive test filtered 60 other library cases. It verified
the [B04 pin](../04-fixtures-registry-and-depth/RESULT.md#native-evidence)
and replayed `b04-19d8a39d/0005` with ten accepted, committed and read
back using fresh C04 receipts. SHA-256 checks matched all 16 input files
before and after replay. Lab left eight recorded publication checks, one
cursor benchmark and one dashboard export ignored.

- In debug, `cargo test --frozen -p marketforge-collector --features loopback --lib loopback::variable::`
  passed 19 with one ignored at baseline. The same target with
  `-- tests::epochs:: interrupted_tail_is_invisible_to_a_fresh_reader --nocapture`
  passed all three focused integration cases during development.
- Both profiles passed `cargo build --frozen -p marketforge-collector --features loopback`.
  `cargo run --frozen -p marketforge-collector` drained five accepted and
  committed rows. `cargo run --frozen -p marketforge-live` started offline.
- `cargo fmt --all -- --check`, `cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings`
  and `RUSTDOCFLAGS="-D warnings" cargo doc --frozen -p marketforge-collector --no-deps`
  passed. Clippy and Rustdoc ran with and without `--features loopback`.
  Scoped Clippy also passed for the Live projection target above with
  `--no-deps -- -D warnings`. Engine emitted existing warnings for unused
  reference helpers and an unused `temp` binding in normalization tests.
- `cargo tree --frozen -p <package> -e normal,build,features` matched the
  baseline byte for byte for default and loopback collector and default,
  `live-trades` and `live-depth` Live. In the collector only `loopback` enables
  WebSocket. Engine historical remains test-only there. Ordinary Live
  graphs exclude collector, Engine, Arrow and Parquet. Manifests and
  lockfile are unchanged. Local Markdown links and fragments and Git
  whitespace checks passed.

## Limits and attachment

No blocker remains for E04.7. Structural validation alone cannot prove
source equality or financial continuity. Public capture under collector
§5 step 3 still needs applicable native identity and specification evidence
and separate authorization. E04 and native C08 remain open. No external
acquisition, database, deployment, push or documentation publication.

The local ignored `CHANGES.diff` covers the 18 implementation and guidance
files from the execution baseline through the tested implementation.
Git generated the full-index diff with five context lines, excluding this
report. Forward and reverse application in a temporary index reproduced
both Git trees. Reverse checks passed against the index and working tree.
SHA-256 `bb2f05dac0fd1a2c24038579e524103467df4802761f660523d6af77559c2126`.
