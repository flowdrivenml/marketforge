# Batch 18 — E04.8 execution result

**VERIFIED on local `main` for the [offline assignment](README.md).**
A v2 loopback recording binds one Binance BTCUSDT individual spot feed to
independent fixture evidence. A fresh reader replayed all 16 committed
trades across two writer epochs. Financial coverage remains unknown and
durability remains false.

## Revisions and scope

| Task | Local commit |
|---|---|
| Execution baseline including the plan | `687ce375d25a87bc507c611fb3761b16be26d389` |
| [01 Source binding](01-source-binding.md) | `6d040f0f36e6a2dcad275842a48556e3ad6a3c75` |
| [02 Acquisition](02-acquisition.md) | `154956bb9b0831943f32ee236b1c7e237bb4fc9f` |
| [03 Replay and retention](03-replay.md) | `ace1f5e036b6365654007f926f0540dbb62c711b` |
| Local merge of 02 and 03 | `6fb528bfa60284885d67653abcf3d8ef7935c60d` |
| [04 Process checks and guidance](04-integration.md) | `b89146c04fd39ba127e3e4c8c0a4b4a832dfaee4` |
| Review clarification and final tested implementation | `43025d5ce8e7a1f4d753cfdde6586e565371850a` |
| Tested tree | `995fff6906046389e2eff3958fbbf67b9fbe3091` |

Used `tasks` execute with architecture, execution, review and standard
artifacts, `testing` standard with design, Rust, integration, lifecycle
and replay, `documentation` authoring for Development and local `git`.
The [batch references](README.md#references) and numbered sections in
01–04 apply. Updated [collector §§1.1–1.2, 3.1–3.2 and 4.1](../../design/live/infrastructure/collector-implementation.md#12-instrument-and-specification-evidence),
[recording §4.2](../../design/live/infrastructure/recording-bootstrap.md#42-source-evidence-on-reuse)
and the [collector guide](../../../engine/src/collector/README.md#recording-with-explicit-source-evidence).

## Acceptance

| Task | Result | Evidence |
|---|---|---|
| 01 | PASS | [Resolution and writer tests](../../../engine/src/collector/src/evidence/tests.rs) compare independent fields at the root and in both rotated manifests. Unsupported definitions, invalid ranges, one-nanosecond gaps, incompatible restarts and malformed manifests failed. The v1 root bytes stayed unchanged. |
| 02 | PASS | [Acquisition tests](../../../engine/src/collector/src/loopback/variable/acquisition_tests.rs) exercised the inclusive start, a preceding execution, the excluded end, overflow, repeated IDs and stale generations. A refused trade consumed no receipt, position, queue capacity or admission history. Conflicting content retired with `Admission`. A failed final seal took precedence with `Sink`, six accepted and five committed. |
| 03 | PASS | [Replay tests](../../../engine/src/collector/src/loopback/variable/reader_tests/evidence.rs) rejected a replaced root or later manifest before returning pins or moving candidates. After rediscovery, an interior execution at the endpoint and a changed instrument ID each failed decoding checks and released all pins. Valid earlier trades remained readable after expiry and across a retention gap. |
| 04 | PASS | [Process tests](../../../engine/src/collector/src/loopback/variable/tests/sources.rs) and the [Lab oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs) verified the observations below. With ID 4, revision 23, generation 7 and stream identical, v1 and v2 each refused the other's restart, discovery, pinning and retirement. |

The [resolver](../../../engine/src/collector/src/evidence.rs) compares
typed definitions with the supplied reference and Shared catalogue.
The v2 root and manifests store the full binding, including normalized
decimal tick text. The format fixes individual JSON spot trades, BTC
base quantity and no contract sizing. Both formats keep the existing
canonical Parquet schema. The caller owns the provenance of the
reference. Comparing a candidate with a copy cannot establish trust.

Three controls kept ID 57, revision 31, generation 7 and stream fixed.
Each independently valid spool changed just the namespace, tick or
requested start time. Each incompatible restart returned `Sink` before
reservation or connection. The old lock identities, staging and
publications survived. Incompatible readers failed all three operations.

### Process observations

The requested interval was `[1700000000000, 1700000000005)` Unix ms,
converted exactly to ns. Executions at offsets 0–4 ms qualified even
though the transmit times fell outside. Epoch 1 drained six trades,
then `T` at the upper bound retired acquisition before C07. The final
seal published position 6. Epoch 2 stopped cooperatively.

| Epoch and reason | Early | Suppressed | Accepted / committed / Lab | Published positions by segment |
|---|---:|---:|---|---|
| 1 `Binding` | 1 | 0 | 6 / 6 / 6 | 1–5, 6 |
| 2 `Stopped` | 1 | 1 | 10 / 10 / 10 | 1–5, 6–8, 9–10 |

| Profile | Epoch | Peak events | Peak charged bytes | Maximum commit lag |
|---|---:|---:|---:|---:|
| Debug | 1 | 5 | 1,902 | 3.601531 ms |
| Debug | 2 | 5 | 1,902 | 4.180554 ms |
| Release | 1 | 5 | 1,902 | 1.262790 ms |
| Release | 2 | 6 | 2,280 | 1.403085 ms |

These are observations from the focused process runs. Queue peaks include
in-flight work. Timing varies with scheduling.

The reader child used the spool and its own source inputs. All five
segments resisted retirement under its pins and were removed after
release. Both copies of six recurring IDs survived. The parent compared
physical order, exact decimal coefficients, side, event and C04 receipt
times, identity and nulls by epoch and position. Wrong instrument and
receipt expectations failed at (1, 1) and (2, 10) respectively.

The [v1 interruption regression](../../../engine/src/collector/src/loopback/variable/tests/epochs.rs)
again exposed five of six accepted trades, followed by ten from epoch 2.
The sixth stayed unpublished. Removing positions 6–8 of the second run
left 12 rows, with the original positions intact.

## Independent review

**ACCEPTABLE.** A separate reviewer inspected the baseline through
`43025d5c` against all four assignments before final verification.
The review covered source authority, format compatibility, admission,
startup, pins, retention, test design and documentation. REV-01 identified
ambiguous guidance about the v1-only prefix helper. The reviewer confirmed
that `43025d5c` distinguishes the writer and reader interfaces and explains
independent v2 comparisons even for one epoch. No findings remain open.
The reviewer worked read-only. The coordinator ran the following checks.

## Verification

Linux, Rust 1.94.1, cached dependencies and serialized Cargo commands.
All final commands exited 0 with zero test failures. Test counts are per
profile, debug and `--release`. Suites overlap.

| Command | Passed | Ignored |
|---|---:|---:|
| `cargo test --frozen -p marketforge-collector` | 23 library + 6 integration | 0 |
| Same with `--features loopback` | 73 library + 6 integration | 1 B04 |
| `cargo test --frozen -p marketforge-collector --features loopback --lib -- tests::sources:: tests::epochs:: interrupted_tail_is_invisible_to_a_fresh_reader portable_archive_round_trip --nocapture --test-threads=1` | 6 | 0 |
| [Explicit B04 replay](../../../engine/src/collector/README.md#archived-spot-replay) with `--lib b04_spot_archive_round_trip -- --ignored --nocapture` | 1 | 0 |
| `cargo test --frozen -p marketforge-live --no-default-features --features collector-projection --test collector_projection` | 8 | 0 |
| `cargo test --frozen -p marketforge-engine --no-default-features --features parquet --no-fail-fast` | 278 | 0 |
| Same with `--features historical` for Lab | 1,433 | 10 |

The focused runs filtered 68 and 73 other library tests respectively.
Portable replay reproduced one confirmed trade after one early row.
The pinned B04 archive `b04-19d8a39d/0005` reproduced ten accepted,
committed and read-back rows using fresh C04 receipts. SHA-256 checks
matched all 16 input files before and after the runs. Lab skipped eight
opt-in recorded publication checks, one cursor benchmark and one dashboard
export. No required check was unavailable.

- Both profiles passed `cargo build --frozen -p marketforge-collector --features loopback`.
  `cargo run --frozen -p marketforge-collector` reported five accepted
  and committed. `cargo run --frozen -p marketforge-live` started offline.
- `cargo fmt --all -- --check` passed. Both default and `--features loopback`
  passed `cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings`
  and `RUSTDOCFLAGS="-D warnings" cargo doc --frozen -p marketforge-collector --no-deps`.
  Live passed `cargo clippy --frozen -p marketforge-live --no-default-features --features collector-projection --test collector_projection --no-deps -- -D warnings`.
  Other builds reported existing Engine warnings about unused reference
  helpers and an unused `temp` binding.
- `cargo tree --frozen -p <package> -e normal,build,features` matched the
  baseline byte for byte for collector default and loopback, and Live
  default, `live-trades` and `live-depth`. Only loopback adds WebSocket
  to the collector. Lab remains test-only there. Ordinary Live excludes
  collector, Engine, Arrow and Parquet.
- Local Markdown path and fragment checks passed across the designs,
  collector guide and report. Git whitespace checks passed.

Before integration the baseline loopback suite passed 60 library and
six integration tests with B04 ignored. With the same debug Cargo test
command and `--lib`, task 01 passed four `evidence::` tests. The 02 and
03 branches passed 33 and 32 `loopback::variable::` tests respectively
with B04 ignored. During development Clippy rejected a literal inverted
range and the reader test module initially preceded its inner doc comment
(E0753). Constructing the inverted case from bounds and placing the
module below the comment resolved both errors. The affected checks passed
again without disabling any cases.

## Local integration and limits

After 01, two implementers worked in isolated worktrees. Local `main`
fast-forwarded to 02 and merged 03 without conflicts. The clean worker
worktrees and branches were removed after combined verification. Unrelated
local edits were preserved. No push or documentation publication occurred.

This remains an offline fixture. The issuer, mapping to a native terms
revision and proof of applicability during real acquisition remain open.
Public capture needs that evidence and separate authorization. No external
acquisition, database access, in-place migration, bootstrap or performance
work was undertaken.

The local, ignored `CHANGES.diff` covers the execution baseline through
the tested implementation, excluding this report. Applying and reversing
the patch in a separate Git index reproduced both exact trees. The patch
contains 18 files and 81,493 bytes. Its SHA-256 is
`39a4fd867a956574d4323b4811e03f119372770c3463e66f8463995b7f4b72cc`.
