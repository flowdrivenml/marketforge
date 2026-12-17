# Batch 14 — Offline collector results

## E04.6 independent variable replay

**Verified offline on local main.** [Assignment](06-independent-replay.md) ·
[Independent review](REVIEW.md) · [Reader contract](../../../engine/src/collector/README.md#independent-variable-replay)

- Collector baseline `3d8a14adec00df0a6681b7f69a64ef0d3d08fe45`.
  Session baseline `96cce48be4add3671c4c6302d7ae8387936e6a81`.
  The separate [mf-dev recovery](../dev-orchestrator/RESULT.md) and its
  evidence left the collector unchanged through `135deb4a7689eae8320f00a916e0497fae3ece91`.
- Supplied E04.6 patch SHA-256 `bb3ba6f83a751a5bf1cf4071a55054c0f6d0c9f807e12670ca3e28f47c05c315`.
  Tested and integrated implementation `7f44fc76785d7f0534981ff901fb2ce36d3a977e`,
  reviewed tree `98f88d00b9708f76bb03208aa06d6458cc093ab3`.
  The full checks below supersede the supplied reduced harness.

### Replay and retention

A fresh reader process received only the spool path and resolved its own
catalogue and synthetic declaration. After the writer and peer exited,
Lab read IDs `905, 22, 44, 31, 9, 18446744073709551615, 19, 88, 112, 3`
in physical order across segments of 5, 3 and 2 rows. The first file
contained row groups of 2, 2 and 1. No receipt sidecar was present.
A separate retention test blocked all three candidates while pinned.
After release it removed segment 2 and read exactly seven rows at
positions 1–5 and 9–10. An interrupted writer admitted six and left
only the first five visible.

The reader checks the epoch, positions, snapshot identity, ordered file
membership, row-group counts, spot fields, exact decimals and ID endpoints.
An interior copy of ID 905 passed in isolation and failed across segments.
The E04.5 peer oracle still checks the exact rows and C04 receipts. Both
readers selected the same paths before Lab read through the independent
pins. Plausible substitutions can pass structural checks alone.

### Local archive and loopback observations

The original B04 index, matrix and selected `b04-19d8a39d/0005` matched
the [pinned evidence](../04-fixtures-registry-and-depth/RESULT.md#native-evidence).
The index, matrix, manifest, sidecar and 12 record files had the same
SHA-256 hashes before and after the runs. A separate local JSON and Decimal
check confirmed IDs 7028094634–7028094643, eight buys and two sells totaling
0.06538000 BTC. The archive used fresh loopback receipt timestamps.

All four examples stopped cooperatively. Peaks are charged events/bytes.
Lag is the observed maximum milliseconds from admission to publication,
rounded to three decimals. These single runs establish no performance target.

| Input | Early / suppressed | Accepted / committed / Lab | Debug peak | Release peak | Debug / release lag |
| --- | --- | --- | --- | --- | --- |
| B04 | 0 / 0 | 10 / 10 / 10 | 1/385 | 1/385 | 2.948 / 1.341 |
| Portable archive | 1 / 0 | 1 / 1 / 1 | 1/376 | 1/376 | 1.744 / 0.673 |
| Idle seal 5/3/2 | 1 / 1 | 10 / 10 / 10 | 5/1902 | 5/1902 | 3.243 / 1.108 |
| Uninterrupted 5/5 | 1 / 0 | 10 / 10 / 10 | 5/1902 | 6/2280 | 3.734 / 1.431 |

### Verification on the reviewed tree

Rust 1.94.1, Linux, cached dependencies and serialized Cargo commands.
The following checks exited 0. Counts are per profile, debug and
`--release`. Suites overlap. No failed tests in the final runs.

| Command or selection | Passed | Ignored |
| --- | ---: | ---: |
| `bash scripts/engine/testing/check_components.sh` before / after E04.6 | 162 / 170 | 1 each |
| `cargo test --frozen -p marketforge-collector` | 22 library + 6 integration | 0 |
| Same with `--features loopback` | 49 library + 6 integration | 1 B04 |
| [Explicit B04 commands](../../../engine/src/collector/README.md#archived-spot-replay) with existing files | 1 | 0 |
| `cargo test --frozen -p marketforge-engine --no-default-features --features parquet --no-fail-fast` | 278 including 42 in seven Parquet targets | 0 |
| Same with `--features historical` for Lab | 1,433 including 244 convert, 322 merge and 165 normalize | 10 |
| `cargo test --frozen -p marketforge-fixtures --lib` | 9 | 0 |
| `cargo test --frozen -p marketforge-live --no-default-features --features live-trades --test live_trades` | 22 | 1 |

The component script also passed 60 G08 Python controls per invocation.
B04 ran explicitly with 49 other library tests filtered. The three
non-B04 observations used `cargo test --frozen -p marketforge-collector --features loopback --lib -- portable_archive_round_trip tests::variable_prefix tests::ten_rows_without_idle_seal --nocapture --test-threads=1`.
The historical suite left eight opt-in publication checks, one cursor
benchmark and one dashboard export ignored. Live's generated C06
differential was ignored. The separate recorded historical features
were outside this offline assignment.

- `cargo fmt --all -- --check` and `git diff --cached --check` passed.
  `cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings`
  and `RUSTDOCFLAGS="-D warnings" cargo doc --frozen -p marketforge-collector --no-deps`
  passed with default features and with `--features loopback`. Scoped Clippy
  also passed for `-p marketforge-live --no-default-features --features collector-projection --test collector_projection`.
  Existing Engine warnings concern unused reference helpers and the unused
  `temp` binding in Lab's normalization tests.
- `cargo build --frozen -p marketforge-collector` passed with both feature
  configurations in both profiles. `cargo run --frozen -p marketforge-collector`
  drained five accepted and committed rows. `cargo run --frozen -p marketforge-live`
  confirmed offline startup in both profiles.
- `cargo metadata --frozen --no-deps --format-version 1` confirmed that
  the shared batch visitor now uses `arrow-array` directly. Direct
  `arrow-schema`, fixtures, SHA-256 and Engine historical remain test-only.
  `cargo tree --frozen -e normal,build,features` showed unchanged resolved
  package/version and feature sets in default and loopback collector builds.
  Only loopback includes WebSocket. Default Live, live-trades and live-depth
  exclude collector, Engine, Arrow and Parquet. The lockfile is unchanged.
- `(cd docs && .venv/bin/zensical build --strict)`, `python3 docs/check_links.py`
  (158 pages), and local Markdown links and fragments passed.
- `./mf-dev run --task E04.6 --dry-run --config .agents/orchestrator/example.toml`
  and `./mf-dev run --batch 14 --dry-run` resolved the assignment, all
  three design references and dependencies C04, C07 and E04.5. Batch 14
  included E04.1 through E04.6. Preview requires ownership, verification
  configuration and prerequisite attestations for dispatch. No providers ran.

### Scope and local attachments

The 32-row, single-epoch synthetic scope remains in force. Coverage remains
unknown and durability false. Variable restart, cross-connection continuity
and collector §5 step 3 remain open. No external acquisition, database,
deployment, remote push or documentation publication.

Generated with Git full-index diffs and five lines of context. Both passed
reverse checks against the index and working tree. Reports, unrelated
workflow changes, drafts, mf-dev and local archive files are excluded.

- `CHANGES.diff` covers the 47 Batch 14 implementation and assignment paths
  from `1576847a884539213edfa996834a8926abd1c0c3` through `7f44fc76`.
  SHA-256 `b8d99f1a0c38ae126714a9aeba7348722bcbc6c4940ee4dd2dfd362e8dbce6f4`.
- `REVISION.diff` covers E04.6 alone from `3d8a14ad`. It matches the scoped
  comparison from `96cce48b` and the staged diff reviewed before commit.
  SHA-256 `8880fe84d9f81063ac475c47fb178269d7764a4e7930fdecea591f949c53b233`.

## E04.5 archived spot replay

**Completed offline.** [Assignment](05-archive-replay.md) · [Independent review](REVIEW.md)
Baseline `b4701350f8084238891361b97235090cab00b503`.
Supplied patch SHA-256 `b2c803945ada9ee747eaf7b0bb2da553a3f0ffec499bda8269e26bf62adf0816`.
Tested implementation `1db3aaab0f690410a6edea0124c1b489d7aa9f5b`. Local CHANGES.diff covers the baseline
through that commit, excluding reports and fixtures. Reverse application
checked against the implementation index. Size 43,691 bytes, SHA-256
`7fc89c59a359e90ff2d1bf1e7617d26d15c428ceb5b7faf2856c094e410c3f15`.

### Archived and portable evidence

The [B04 index and matrix](../04-fixtures-registry-and-depth/RESULT.md#native-evidence)
matched their published hashes. Selected `b04-19d8a39d/0005`, manifest
SHA-256 `2ab25f0bf4c724d78fec7f9c7d53dc68631b132933fd895d4921a8dd74d5f3b8`.
The outbound subscription preceded one ACK and ten trades, IDs
7028094634–7028094643, eight buys and two sells totaling 0.06538000 BTC.
T and E coincided here. The portable case separates them and excludes
an early trade sharing the confirmed ID. Original ACK and trade strings
were replayed with fresh C04 receipts. No acquisition or archive writes.

All cases retired with `Stopped`. Peak columns show charged events/bytes.
Lag is the observed maximum monotonic time from acceptance to observed
publication in milliseconds. Archive pacing waits for writer progress.

| Input | Early / suppressed | Accepted / committed / Lab | Debug peak | Release peak | Debug / release lag |
| --- | --- | --- | --- | --- | --- |
| B04 | 0 / 0 | 10 / 10 / 10 | 1/385 | 1/385 | 3.012 / 1.082 |
| Portable archive | 1 / 0 | 1 / 1 / 1 | 1/376 | 1/376 | 1.473 / 0.352 |
| Synthetic idle seal 5/3/2 | 1 / 1 | 10 / 10 / 10 | 5/1902 | 6/2280 | 3.310 / 1.171 |
| Synthetic uninterrupted 5/5 | 1 / 0 | 10 / 10 / 10 | 5/1902 | 6/2280 | 3.392 / 1.459 |

Both synthetic schedules verified first-file groups 2/2/1. Single-run
measurements support no performance claim. Synthetic terms, unknown
coverage and false durability remain. Collector §5 step 3 stays pending.

### Reproduction and verification

Rust 1.94, frozen Cargo, offline, serialized. Debug and release counts
are per profile. All final checks exited 0.

- Before correction, startup tests and module declaration alone on
  baseline with `cargo test --frozen -p marketforge-collector --features loopback --lib variable::startup`
  and its release equivalent failed both tests, exit 101. Both now pass.
- `bash scripts/engine/testing/check_components.sh` passed 162 Rust tests
  (13 + 82 + 7 + 5 + 8 + 41 + 6) and 60 G08 Python controls. The one
  ignored archive test passed separately using the [explicit commands](../../../engine/src/collector/README.md#archived-spot-replay).
  Repeated variable tests with `--nocapture --test-threads=1` for measurements.
- `cargo test --frozen -p marketforge-collector` passed 22 library and
  six integration tests. Default CLI drained five rows.
  `cargo test --frozen -p marketforge-fixtures --lib` passed nine.
  Live with `--no-default-features --features live-trades --test live_trades`
  passed 22. Its separate generated differential remained ignored.
- Workspace rustfmt, scoped Clippy with warnings denied, collector Rustdoc
  in both configurations and default Live release startup passed. Existing
  Engine dead-code warning remains. Frozen metadata confirms both added
  edges are development-only. Collector default and loopback normal/build
  feature trees matched E04.4 byte for byte. Ordinary Live default,
  trades and depth graphs exclude collector, Engine and Parquet.
- Zensical and local site checks passed across 158 pages. Local Markdown
  references and scoped Git whitespace checked separately.

The partial checks below describe the supplied candidate before integration.

## E04.5 pre-integration checks

**Partial.** [Assignment](05-archive-replay.md) · [Review](REVIEW.md).
Upstream baseline `b4701350f8084238891361b97235090cab00b503`.
The full-index diff from this base for the 11 implementation and assignment
paths, excluding RESULT and REVIEW, has SHA-256
`8a73257e4142a82fe5cc7a3ed9bcfffe1ca4fd6d413d5d94c0854f206a8da5b0`.
Integration and full collector verification remain pending.

- On a source snapshot with an offline cache, 137 Cargo tests passed
  per profile (13 public-loopback, 82 + 7 Auth, 5 G08, 8 projection,
  22 Live trades). One Live test was ignored per profile. Seven
  standalone spool tests passed at each of opt-level 0 and 3. G08
  passed all 60 Python controls. Live started offline in release.
- An isolated harness compiled the new archive reader, startup tests,
  C04 acquisition, catalogue resolver, projection, C07 admission,
  handoff and spool with an in-memory sink and direct row checks.
  Four checks passed at each optimization level. The synthetic archive
  excluded one early trade and accepted one confirmed trade with the
  same ID. No Parquet or Lab counts can be inferred from this run.
- Formatting, scoped projection Clippy and Live normal/build graph
  isolation passed. Locked metadata identifies both new collector edges
  as development dependencies. The fixture library built offline.
- Both frozen collector profiles stopped at the missing cached
  `adler2 2.0.1` dependency. Full collector lint, Lab, rotation and
  corrupt-tail assertions need the complete cache. Original B04 files
  were unavailable. No native capture or external service was used.

## E04.4 variable loopback

**Completed offline.** [Assignment](04-variable-loopback.md) ·
[Review](REVIEW.md) · [Reader and stop contract](../../../engine/src/collector/README.md#variable-loopback-trades)

Collector baseline `c6308e68583c5ee3e13fc8b45d2c3556cdfacddb`.
Work began at `fdd83847da3223175e26aad8697e3545f779ea1b` to preserve the
intervening unrelated draft. Preflight patch SHA-256
`b41c90670cc729585f2ce8b23b2ae612be69a4bdbf2c37bf887e195dec62c9e7`.
Tested implementation `2bb217b0ea9d28d73ce3ca216565e3acebb255bc`.
Local CHANGES.diff from the actual start through this commit excludes
the draft and reporting commit. Reverse application checked against the implementation index.
64,187 bytes, SHA-256
`04d42f9032cce583cd90ced9092717563e1354114062159787d4503fbf01382f`.

### Observed prefixes

One early row in every case below. Only the ten-row run suppressed a
duplicate (one). Peak columns show charged events/bytes. Times are maximum
monotonic milliseconds from acceptance to observed publication for committed
rows only. Each profile ran the six variable tests serially with output
enabled. These are single synthetic observations, sensitive to scheduling
and deliberate writer stalls.

| Scenario | Retirement | Accepted / committed / Lab | Debug peak | Release peak | Debug / release ms |
| --- | --- | --- | --- | --- | --- |
| Variable | Stopped | 10 / 10 / 10 | 5/1902 | 6/2280 | 3.682 / 1.247 |
| Claimed and queued | Stopped | 2 / 2 / 2 | 2/755 | 2/755 | 2.066 / 0.830 |
| Idle peer | Stopped | 1 / 1 / 1 | 1/378 | 1/378 | 1.423 / 0.573 |
| Sender lost | StopSenderDropped | 1 / 1 / 1 | 1/378 | 1/378 | 1.314 / 0.635 |
| Final seal blocked | Sink, OS error 17 | 6 / 5 / 5 | 5/1902 | 6/2280 | 2.028 / 0.451 |
| Changed retained ID | Admission | 1 / 1 / 1 | 1/378 | 1/378 | 1.635 / 0.386 |
| Event limit | Capacity | 2 / 2 / 2 | 2/755 | 2/755 | 43.430 / 41.653 |
| Byte limit | Capacity | 2 / 2 / 2 | 2/755 | 2/755 | 41.945 / 42.369 |

Size, injected idle deadline and cooperative final seal yielded 5, 3 and
2 rows. First file row groups held 2, 2 and 1 rows. In a separate process
test the writer exited with code 86 after six admissions. A fresh reader
verified only five committed rows. No joined outcome exists for this exit.

### Verification

Linux x86_64, Rust 1.94, offline frozen Cargo, serialized builds.
The earlier partial review below is historical. The local cache supported
the complete collector here.

- [Component script](../../../scripts/engine/testing/check_components.sh)
  after preflight and after integration passed 151 then 157 Rust tests
  per profile. Final counts were 13 + 82 + 7 + 5 + 8 + 36 + 6, including
  loopback collector and Lab. G08 Python oracle passed.
- Default collector CLI and 22 library plus 6 integration tests passed per
  profile. Live trades passed 22 per profile with the generated differential
  ignored in ordinary runs. Separate C06 Builder trade and depth
  suites passed all 47 tests, including artifact comparisons.
- Workspace formatting, scoped Clippy with warnings denied, collector
  Rustdoc with and without loopback, default Live release startup and
  normal/build graph checks passed. Ordinary Live default, trades and
  depth exclude collector, Engine and Parquet. Collector excludes Engine
  historical, Auth, HTTP, Execution and SQLx at runtime. Default excludes
  WebSocket too. Existing Engine dead-code and pytest loop-scope warnings remain.
- Zensical and local site checks passed across 158 pages. Local Markdown
  references and scoped Git whitespace checked separately.

The CLI and both fixed fixtures retain their contracts. Variable capture
requires a fresh private epoch and bounded caller evidence. No variable
restart or retention claim. Coverage unknown, durability false. Native
capture, continuity, bootstrap, deployment and performance claims remain
outside this assignment.

## E04.4 input boundary and queued cancellation

**Partial.** [Assignment](04-variable-loopback.md) · [Review](REVIEW.md).
Collector base `c6308e68583c5ee3e13fc8b45d2c3556cdfacddb`. Tested
[projection suite](../../../engine/src/live/tests/collector_projection.rs)
blob `194491e94e07db32e8f3a9aac1788e1742b4604a` with
[resolver](../../../engine/src/live/collector/spot.rs)
blob `e66ea84a7e7ca16de8980e9b711fe9d72e573f91`.
The original projection and the separately declared spot binding both
passed C04 loopback delivery. The changed-value vector checked trade
ID 73, buy side, price 98765.43, base size 0.375 and three distinct clocks.
Catalogue metadata, terms revision, canonical identity and generation
were tested separately. The binding is synthetic.

Linux x86_64, Rust 1.100.1, frozen Cargo in the review workspace.
Debug and release test selections below exclude the blocked collector.

| Verification | Result |
| --- | --- |
| Frozen Live `collector_projection` test with `collector-projection` | 8 passed per profile |
| HTTP example, Auth and G08 component selections | 107 passed per profile |
| Standalone `rustc --test` on spool.rs | 7 passed at each of optimization levels 0 and 3 |
| G08 Python oracle | 60 controls passed |
| Cargo fmt for Live and collector, scoped Live projection Clippy, three disabled Live graphs | Passed |

A reduced Tokio test using the real spool reproduced a directory created
after pre-start cancellation. The guard prevented it at both optimization
levels. The full loopback collector test command exited 101 in both
profiles because the local cache lacks `adler2 2.0.1`. Run the integrated
regression with cached dependencies. Variable persistence, cooperative
stop and independent variable replay remain pending.

The following results refer to earlier implementations.

## E04.3 loopback handoff

**Completed offline on local main.** [Assignment](03-loopback-handoff.md) ·
[Independent review](REVIEW.md) · [Composition](../../../engine/src/collector/README.md#optional-loopback-handoff)

### Identity and scope

- Original baseline and previous implementation `851b769f193f4c78575c29b6f63a3ccde3704ff0`.
- Supplied patch SHA-256 `76be6375cdf552afafcb698efb9a69219eea19574c071d750e5572e9bf47b98f`.
- Separate workflow commit `00ee04c68f9ef1d8e51740c0d3a77f3ea4c6676d`.
- Tested and integrated implementation `2073f942f0c5e457807445b88f568587cba7395a`. Local CHANGES.diff
  covers the requested baseline through that commit, including the separate
  workflow changes. This execution has no subsequent revision attachment.
  Attachment size 93,791 bytes, SHA-256
  `f4966467904d2e793db1fadb8fea735fe14bc1d635a6561dbf76e4fe554748c9`.
  Reverse application checked against the implementation index.

The optional collector reuses C04 delivery, projection, C07 and the E04.2
writer on a blocking worker. The CLI remains the fixed offline fixture.
The input boundary rejects absent and non-loopback sockets before opening
the spool. A bounded handoff counts claimed and queued rows until append
returns. Expected loopback IDs and financial terms are fixed separately
from callback receipt evidence. The seven-row run sealed five rows by
size, one on an injected idle deadline and one on shutdown. The first
file held row groups 2, 2 and 1. Lab counted every file before selecting
pinned ranges. No historical schema changes.

### Observations

One isolated release run with a single test thread. Each peer sent one
early row, excluded from admission. Complete and failed-seal cases each
suppressed one duplicate. The failure injected an occupied manifest
path (OS error 17). No uncommitted row appeared in the readback.

| Retirement | Accepted | Committed | Lab | Peak rows | Peak bytes | Max lag ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Peer close | 7 | 7 | 7 | 6 | 2268 | 1.271601 |
| Admission conflict | 1 | 1 | 1 | 1 | 393 | 0.644906 |
| Idle seal failure | 6 | 5 | 5 | 6 | 2268 | 0.889045 |
| Event capacity | 2 | 2 | 2 | 2 | 768 | 42.705675 |
| Byte capacity | 2 | 2 | 2 | 2 | 768 | 41.350602 |

Lag is monotonic time from accepted admission immediately before enqueue
until the writer observes publication after append or seal. Peak bytes
cover owned slots and strings. Scheduling affects these observations.
Held-writer cases deliberately delay progress. No throughput or latency
target is inferred. Financial coverage remains unknown and durability false.

### Verification

Linux x86_64, Rust and Cargo 1.94.1, frozen Cargo and cached dependencies.
All final commands below exited 0. Both profiles include debug and release.

| Command or selection | Evidence |
| --- | --- |
| `bash scripts/engine/testing/check_components.sh` | 140 per profile on input, 147 per profile integrated, zero ignored. Python G08 oracle passed 60 controls |
| `cargo test --frozen -p marketforge-collector` | 22 unit/process and 6 Lab cases per profile without loopback |
| Same with `--features loopback` in runner | 29 unit/process and 6 Lab per profile, including forced SIGKILL and Lab offset regression |
| `cargo test --frozen -p marketforge-collector --release --features loopback --lib loopback::tests -- --nocapture --test-threads=1` | 7 passed. Also repeated in debug |
| `cargo test --frozen -p marketforge-live --no-default-features --features live-trades --test live_trades` | 22 per profile. Generated differential driver ignored here and exercised by Builder |
| `forge/.venv/bin/python -m pytest -q workshop/builder/test_artifact.py workshop/builder/test_depth.py` | 47 passed with offline Cargo |
| `cargo fmt --all -- --check`, scoped Clippy with `--no-deps -- -D warnings`, Rustdoc | Collector default and loopback, Clippy also on Live projection and HTTP example |
| `cargo tree --frozen -e normal,build,features` by package and selection, standalone release startup | Default Live, live-trades and live-depth excluded Engine, collector and Parquet. Both collector graphs excluded historical, Auth, execution and database dependencies. Only loopback enabled WebSocket. Both CLIs stayed offline |
| Zensical, `docs/check_links.py`, local reference and Git whitespace checks | 158 site pages and task-scoped changes passed |

Existing Engine dead-code and pytest-asyncio loop-scope warnings remain.
No native acquisition or credential, database, production or deployment
verification. The input review below is historical and its dependency
blocker did not recur here.

### Workflow and reference resolution

The repository policies for all five skills parsed with implicit invocation
enabled. Names, AGENTS selection entries, declared reference files and
implementer TOML were checked locally. Explicit selection and inferred
scope agreed for tasks execution, testing standard, Git local and
documentation Development. This verifies repository configuration and
manual resolution in this session. Automatic host invocation in a new
session was not independently exercised.

Tasks used architecture, execution, review and artifacts. Testing used
design, lifecycle, integration, replay, resource accounting, Rust and
Python. Git used branching, commits and integration. Documentation used
authoring, Development and Zensical. No optimization or publication
workflow was selected. No subsystem index was available under the relevant
Live directories. The linked sections in the [assignment](03-loopback-handoff.md#boundaries)
resolved under `.agents/design/live/` at the baseline.

- `infrastructure/collector-implementation.md` §§1–5 and
  `infrastructure/recording-bootstrap.md` §§2–4.
- `networking/subscription-protocol.md` §6 and
  `normalization/trade-normalization.md` §§3 and 6.
- `integrity/trade-liquidation-integrity.md` §§3, 4.4, 5 and 8 and
  `observability/instrumentation.md` §5.
- `infrastructure/bootstrap-lifecycle.md` §§1–2 remain outside scope.

## E04.3 input boundary and E04.2 follow-up

**Partial.** [Assignment](03-loopback-handoff.md) · [Review](REVIEW.md).
Base `851b769f193f4c78575c29b6f63a3ccde3704ff0`. Linux x86_64,
Rust 1.100.1, frozen Cargo in a review workspace. The tested
[projection suite](../../../engine/src/live/tests/collector_projection.rs)
has Git blob `030b793ae2fcf85d9c3ca657116d0df37eb7bd5b`.

The literal loopback peer sent one early frame and three confirmed frames.
The typed callback projected two owned trades and suppressed one duplicate.
The lower distinct ID survived. The test stops before a writer handoff.
No external service, financial coverage or durability claim.

- Frozen Live `collector_projection` test with `--no-default-features
  --features collector-projection` passed all five in debug and release.
  Scoped Clippy with warnings denied and both package format checks passed.
  Default Live, live-trades and live-depth normal and build graphs excluded
  Engine, collector and Parquet.
- The other portable component selections passed 107 cases per profile.
  Standalone `rustc --test` on the spool passed seven at optimization levels
  0 and 3. The G08 Python oracle passed 60 controls.
- Frozen collector tests exited 101 in both profiles. The first uncached
  dependency was `adler2 2.0.1`. The termination helper passed isolated
  kill and early-exit controls. Rerun the integrated interruption and Lab
  range checks with cached dependencies before accepting the changes.

The following results describe the earlier revisions.

## E04.2 spool lifecycle

[Assignment](02-spool-lifecycle.md) · [Review](REVIEW.md) · [Collector usage](../../../engine/src/collector/README.md)

Two complete epochs yielded ten exact Lab rows across six segments
and ten files. Each epoch had five accepted and five committed rows.
The independent oracle rejected an extra epoch in single-epoch mode.
After noncontiguous retention it verified the precise remaining paths
and positions. Removing all segments left both epoch reservations intact.
Restart published five rows in epoch 3. A separate interrupted-writer
scenario retained epoch 2, left epoch 3 empty and published in epoch 4.
Coverage remains unknown and durability false throughout.

### Reproduction and identities

Baseline `a1c52d8af3023a2390c71937f4d07fb021c6b44b`. Checked and applied
marketforge-e04-spool.patch, SHA-256
`de1f1ce4093a786c3ca806e945b73e47c53131e207062dde5ecb16ec8595967c`.
Tested implementation tree before reports
`553345f481a1d7f1a3e027e950929b0aa6246c7d`. Linux x86_64, Rust and
Cargo 1.94.1. Release SHA-256 for the collector
`c9476b55b433b23aa82ad6d442d9b892cf85fda8d6465f18232b36507223de14`
and default Live
`f161df1a42bd2a70a9e1511a1dae4e84f2bdfc2c9dbb1fac0e6311e55b35c9a7`.
The historical schema and lockfile are unchanged.

~~~sh
export RUSTUP_TOOLCHAIN=1.94 CARGO_NET_OFFLINE=true
bash scripts/engine/testing/check_components.sh
cargo test --frozen -p marketforge-collector --lib --release process_pins
cargo run --frozen --release -p marketforge-collector
cargo run --frozen --release -p marketforge-live
cargo tree --frozen -p marketforge-collector -e normal,build,features
cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings
cargo fmt --all -- --check
cargo doc --frozen -p marketforge-collector --no-deps
~~~

Both the applied candidate and the integrated code passed the component
runner. The candidate had 13 collector unit and 4 Lab cases. Final counts
below exclude empty targets and additional reruns. No selected tests
were ignored.

| Final component selection | Debug | Release |
| --- | ---: | ---: |
| Public HTTP loopback and Auth | 13 + 89 | 13 + 89 |
| G08 offline admission and Live projection | 5 + 4 | 5 + 4 |
| Collector unit and process tests | 22 | 22 |
| Independent Lab readback | 6 | 6 |
| Total | 139 | 139 |

Standalone collector tests and fixture startup passed in both profiles.
The synchronized process case passed ten additional runs per profile.
The Python G08 oracle passed all 60 controls. Normal/build graphs for
default Live, live-trades and live-depth excluded Engine, collector and
Parquet. Default Live started offline. The collector requests Parquet
for validation and excludes historical, SQLx, Auth, execution and network
transports in its normal/build graph. Only tests request the Lab reader.
Scoped Clippy passed for ordinary and all-target collector, HTTP example
and Live projection. Existing Engine dead-code warnings remain.
The C06 artifact and depth suites passed all 47 cases with offline Cargo.
The existing pytest-asyncio loop-scope warning remains. Rustdoc, Zensical,
158-page site validation, 48 local Markdown references and scoped Git
whitespace checks passed.

No venue, database, deployment, power-loss or native coverage evidence
was collected. The next design milestone requires separately authorized
public capture and comparison of accepted, committed and independently
decoded counts, queue high-water marks and commit lag, including generation
interruption. Bootstrap continuity remains a separate requirement.

## E04.1 offline result

The [independent collector](../../../engine/src/collector/README.md)
accepted 5, committed 5 and read back 5 individual BTCUSDT spot trades.
Three immutable segment directories covered inclusive positions 1–2,
3–4 and 5. Each of five physical files held one row. The first two
segments sealed on controlled idle ticks and shutdown sealed the tail.
Separate tests forced size rotation. Coverage remains unknown and
durability false. See [review](REVIEW.md) for negative controls.

## Identities

- Baseline `1576847a884539213edfa996834a8926abd1c0c3`.
- Supplied marketforge-offline-e04.patch SHA-256
  `1165ffe5dcd5a21a7de4f17714f79e6ba49af887210b33aaa15018795f4443d4`.
  Applied after check and committed as `d6caafcf0eac19d003c05e37dd8974e6faee38bc`.
- Collector implementation tree `80b1872ef993ed966ef054367599275a2d1d1f28`
  before task reports. Cargo.lock SHA-256
  `a5363b721eb4f29d7a8e6d4b48e76c1295a89ec00f09ea86488a417d5fb04f23`.
- Linux x86_64, Rust and Cargo 1.94.1. Release SHA-256 for collector
  `8a66ade5865494d2639da60f5ae20b897d1a246df926f97cbbf773f04f5aea15`
  and default Live
  `f161df1a42bd2a70a9e1511a1dae4e84f2bdfc2c9dbb1fac0e6311e55b35c9a7`.

## Verification

Frozen Cargo with cached dependencies. Counts per profile, zero ignored
in the listed Rust selections. The component suite ran before and after
adding the independent package.

| Target | Debug | Release |
| --- | ---: | ---: |
| Public HTTP example with synthetic loopback | 13 | 13 |
| All-feature Auth library and integration | 89 | 89 |
| G08 offline admission | 5 | 5 |
| Live opt-in projection | 4 | 4 |
| Collector admission and storage | 6 | 6 |
| Independent Lab readback | 3 | 3 |

The G08 Python oracle passed 10 prefixes, 14 grid, 4 minimum, 5 scope,
8 fill and 19 replay controls. C06 artifact and depth suites passed
47 cases before and after integration with the Forge environment.
Both standalone collector profiles drained exactly five rows. Default
Live printed offline startup complete. Normal and build dependency trees
for default Live, live-trades and live-depth excluded Engine, Parquet and
collector. Collector enabled Engine parquet without historical, SQLx,
HTTP, WebSocket, Auth or execution. Historical is a test dependency.
No canonical schema or historical code changed.

~~~sh
export RUSTUP_TOOLCHAIN=1.94 CARGO_NET_OFFLINE=true
bash scripts/engine/testing/check_components.sh
forge/.venv/bin/python -m pytest -q workshop/builder/test_artifact.py workshop/builder/test_depth.py
cargo run --frozen --release -p marketforge-live
cargo run --frozen --release -p marketforge-collector
cargo test --frozen -p marketforge-collector
cargo test --frozen --release -p marketforge-collector
cargo tree --frozen -p marketforge-collector -e normal,build,features
cargo fmt --all -- --check
cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings
cargo doc --frozen -p marketforge-collector --no-deps
~~~

Scoped Clippy also passed the ordinary collector, projection test and
HTTP example. Zensical and 158-page site validation passed. Existing
Engine dead-code and pytest-asyncio loop-scope warnings remain. Git
whitespace checks cover task paths only. The unrelated local draft is
excluded. No database or venue access, performance measurement, durable
recovery, live continuity or native acceptance.
