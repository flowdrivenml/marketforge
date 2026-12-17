# Batch 31 — Execution result

**VERIFIED on local main.** The execution baseline was
`63be5aac682671a03a3074ab62697d02f455044e`. All six assignments
started independently in separate worktrees. The coordinator merged their
commits locally, exercised A–D as their producers became available and
fast-forwarded local main. The tested implementation including guidance is
`cccb5c8815bd9c0b3979970f94299aacfa7a9cbf`. The final evidence commit follows that revision.

## Acceptance

| Task | Result | Implementation and controls |
|---|---|---|
| [01](01-linked-consumers.md) | PASS | `d0f7c67c`. Data and lifecycle edges identify borrowed observation, committed best, incremental changes and direct/prefix totals, plus their revocation. Resolution and derived report access check the native catalog, units, revision, reconstruction policy and conditional capabilities. Typed mismatches on fresh import and warm construction fail before compilation. |
| [02](02-measured-choice.md) | PASS | `7837c9a7`, combined assertion `0cf62d85`. Benchmarking audits both generated arms and their three paired runs at one rate, checks current projections and uses strict integer comparisons at ±10%. Builder checks every permitted concrete plan, both shared and losing evidence, and keeps the decision separate from its release. A changed campaign fails on warm input. |
| [03](03-okx-connections.md) | PASS | `6c8b2c01`. Two OKX native spot JSON subscriptions share one owner or use two dedicated owners. C04 and the generated releases agree for successful delivery, exhaustion, bad correlation, malformed input and cancellation. The OKX script is included through the existing dedicated peer to reuse its private socket helpers. Forge reads both historical layouts. |
| [04](04-recovery-writer.md) | PASS | `164b7310`, `4f9f69b6`. Direct, staged and joint choices agree on the Bybit full recovery prefix writer. The 20,000-slot, one-thread and four-line ceilings bind independently. Both weight budgets, reset/replacement, terminal refusal, broken output during HTTP and failure precedence have focused controls. |
| [05](05-composition-history.md) | PASS | `1f91fc96`. Opt-in sessions retain checked attempt sets before applying session verdicts. The archive appends one set per transaction and validates the ordered receipts by UUID and checksum. Rollback, cancellation, adverse history, explicit retry, recheck drift and warm reads are covered. The existing PostgreSQL schema was exercised under forced rollback. |
| [06](06-shared-trio-cases.md) | PASS | `d04b4e7d`, `ffbdc1d0`, `27995a8c`. Six exact shared Bitget scenarios use the same Rust oracle as the aggregate driver. JSON Decimal and SBE fixed releases complete only missing cases. The adapter binds actual invocation limits and requires one result marker. Unsupported layout, order and foreign suite controls precede construction. |

Tasks used the [skills and design sections](README.md#skills) in their
assignments. The coordinator used the Workflows and Zensical references
for the Forge guide. The two Rust owners began driver work first.
Cargo ran locked and offline. Worker-heavy operations shared a gate,
with one Cargo job per ordinary invocation. Generated C06 builds kept
their existing four-job limit. A second serialized lane handled the
coordinator's checks. Main used an isolated Cargo target for the driver.
No independent review was requested.

An independent baseline process loaded the pre-batch planner and
compatibility module on the same Live inputs as 01. The mixed OKX pair,
both single-book controls and the Bybit level-50 prefix release matched
in all 16 byte comparisons (plan, receipt, manifest and generated source
per fixture). Their private stores began without receipts. The mixed
assessment SHA-256 was
`a49c54b8c09e230e36e9e79c622d342b6c1411b71b7f575e6a21f4469709b178`.
04 also compared five existing source projections against baseline.

## Combined checks

- **A.** The synthetic 1,000 frames/s campaign selected prefix. Both the
  chosen and directly resolved plans had one provider with committed best
  and versioned prefix data plus revocation of both uses. Construction
  returned the same recipe, executable and assessment. The plan defaults
  were 10,000 ms and one publication. The restart control invoked the
  executable at 3,000 ms and two publications, checked quote totals
  2,000 and 5,400 across revocation and retired the final view. Changed
  losing evidence and changed campaign files stopped warm construction.
- **B.** The mixed 401/400 OKX pair kept two independent callback owners,
  consumed 1,602 slots, one writer and four queue lines, and failed at
  three lines. The weight-one and weight-two Bybit queued prefix matched
  the inline traces. Inline exact coverage refused writer substitution.
  The recording session published two attempts, discarded a cancelled
  fill after retirement, published the missing delta mismatch and
  produced no new attempts on warm completion.
- **C.** A temporary Forge workspace containing only real assessments
  and manifests displayed the two OKX layouts and Bitget shared trio.
  The OKX groups were `((0,1),)` and `((0,), (1,))`, each with a
  limit of two per owner. The Bitget group `((0,1,2),)` shared a
  limit of three. All showed the 10,000 ms deadline and the supplied
  socket and writer ceilings. Both Rust oracles ran. The exact Bitget
  suite refused each OKX plan.
- **D.** Observing `Exhausted` issued one attempt. Completion issued
  `Accepted`, `Rejected`, `Malformed`, `Short` and `CrossSymbol` in
  that order. Warm completion added no rows. The transaction double
  and guarded, pre-migrated `marketforge_test` both returned the six
  original observations through the archive adapter. The fresh session
  missed all six. Database checks used an outer forced rollback.
  There was no provisioning or DDL.

## Verification

Used Python 3.13.12 with `uv sync --offline --locked --project forge
--group dev --group lab`, and Rust 1.94.1. The pytest prefix was
`python -m pytest -c forge/pyproject.toml -q`. Builder runs added
`-s -m 'not database'`. Braces in the table abbreviate shell expansion.
The first six main selections cover 426 distinct tests. Optimized iterations,
combined controls and isolated worktree runs overlap.

| Main selection | Exit | Result |
|---|---:|---|
| `workshop/builder/test_{linked_consumers,compatibility,depth_resolution,pair_choice,choice,revocation,placement,joint,depth_terminal,bybit_reset,recovery_writer}.py` | 0 | 125 passed |
| `workshop/benchmarking/test_matched.py workshop/builder/test_{analytics_choice,profiles}.py -k 'not test_profiles or test_e08_construction'` | 0 | 41 passed, eight deselected |
| `workshop/builder/test_{okx_pair,allocation,trade_choice,shared_trio,shared_trio_verification,hybrid_verification,trio_verification,dedicated}.py` | 0 | 140 passed |
| `workshop/builder/test_completion.py workshop/conformance/test_{retirement,evidence,history}.py workshop/builder/test_recovery_verification.py::test_interrupt_stalled_recovery` | 0 | 32 passed, two deselected |
| `workshop/builder/test_artifact.py -k 'test_dedicated_release or test_hybrid_release'` | 0 | 10 passed, 19 deselected |
| `forge/tests/unit/tui/test_build_{inventory,views}.py` | 0 | 78 passed |
| Optimized trade drivers, below | 0 | 17 passed, 19 deselected |
| Strict Ruff lint and format with `--config forge/pyproject.toml`, Pyright with `-p forge/pyproject.toml --pythonpath <venv-python>` | 0 | 30 changed Python files clean |
| `rustfmt --edition 2024 --check` on the three touched Rust files, frozen Live checks and Clippy | 0 | Passed with default features disabled, and for `--features live-trades --test live_trades`. Driver Clippy used `--no-deps -- -D warnings`. |
| Four disposable generated projects, `cargo check --frozen --bin <binary>` and `cargo clippy --frozen --bin <binary> --no-deps -- -D warnings` | 0 | OKX shared and dedicated, Bitget shared SBE, Bybit recovery prefix writer |
| Builder guide examples and local links, `(cd docs && .venv/bin/zensical build --clean --strict)` and `python3 docs/check_links.py` | 0 | Measured baseline and shared case completion examples passed. Site checked across 159 pages. |

The combined suite passed both while assembling the batch and on
`cccb5c8815bd9c0b3979970f94299aacfa7a9cbf`. Initial A ran at `0cf62d85` (one case),
B scheduled at `39ac69c3` and run with the recovery-helper follow-up
`43a80fd1` (four), C at `f7c9809a`
(four), and D after `47711053` (one with the double and two marked
database controls). On main the same counts passed, with no skips.
The database prefix added `-m database`, the guarded project root,
the trio readback and `test_history.py::test_guarded_archive_rollback`.
Other database tests were filtered. Combined and regular totals count
different selections.

A is `test_analytics_choice.py::test_combined_measured_prefix`.
B used `test_recovery_writer.py::test_recovery_writer`,
`test_history.py::test_bybit_fill` and the mixed-owner limit check.
C used `test_okx_pair.py::test_releases`,
`test_shared_trio_verification.py::test_exact_shared` and the three-receipt
Forge workspace. D used a recording shared-trio session with the double
and with the guarded database. The temporary combined harnesses and
individual command outputs are available locally under `/tmp/mf31-coord`.

For the optimized repeat, the executable from
`cargo test --frozen --release -p marketforge-live --features live-trades
--test live_trades --no-run --message-format=json` supplied the driver
before pytest collection. Selected the OKX differential, both exact
shared cases, all four shared aggregates and the dedicated/hybrid release
controls. Driver SHA-256 prefixes were `d57c8ebe4fd7` (standard) and
`cb9ceb62d998` (optimized). The OKX entry selected exactly one ignored Rust
test for seven scripts. Shared runs selected one ignored test per scenario
and checked its completion marker. Verification used no live venue.

## Progress and boundaries

Apply the [Batch 30 scoring rubric](README.md#builder-milestone-estimate).
C05, C06 and D13 retain one point each. M04 remains met and M10 open.

| Stage H milestone | Credit | Evidence and remaining work |
|---|---:|---|
| H01 · Compatibility | 0.75 | Linked requirements now follow the checked owner through publication and revocation. Global constraints across more component families remain. |
| H02 · Selection | 0.75 (+0.25) | An applicable matched parameter decision joins the earlier explicit store and joint choices. Evidence spans one measured parameter and fixture. Both historical E08 rates were inconclusive. Further measured ranking needs applicable campaigns. |
| H03 · Connections | 0.75 | OKX spot pairs join the Bitget partitions. More venues, products and connection constraints remain. |
| H04 · Execution | 0.75 (+0.25) | The same bounded writer now handles ordinary, paired and REST recovery output with verified placement and failure behavior. Broader computational placement needs measurement. E07 supplies no justification for adding workers. |
| H05 · Conformance | 0.75 | Exact shared-trio cases and durable checked attempts extend suite breadth. General composition coverage and an applicability policy for cross-session reuse remain open. |
| H06 · Compiler | 0.75 | Portable profiles and local CPU preflight exist. Wider controlled comparative evaluation remains. |
| H07 · PGO | 0 | Separate representative training and independent holdout validation remain prerequisites. |
| H08 · Instance | 0.5 | Existing book initial, gap and reset cases cover one generation. Reconnect needs a resolved generation contract and broader lifecycle validation. |

**Builder 8/11 ≈ 73%** (previously 7.5/11 ≈ 68%).
**Stage H 5/8 = 62.5%** (previously 4.5/8 ≈ 56%).
These are capability estimates. No new performance winner or delivery
date was established. No batch blocker remains. External acquisition,
managed services, new dependencies, benchmarks, optimizer trials,
deployment and orchestration stayed outside this batch.

## Git and attachments

The local `CHANGES.diff` is the full-index, rename-aware implementation
diff with five context lines from the execution baseline through
`cccb5c8815bd9c0b3979970f94299aacfa7a9cbf`. SHA-256 `15267e6f5cc968f1e30564755c712755850d04514cd5049496c8165963d01dea`. It excludes the evidence commit
and unrelated working-tree changes. No push or documentation publication.
