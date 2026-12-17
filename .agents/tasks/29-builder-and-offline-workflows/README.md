# Batch 29 — Advanced Builder and offline workflows

**Verified on local main.** See the [execution result](RESULT.md).

Planned against local main at `d456b84e0687599fde59c96717578b8fc1948161`.
The original plan and verification strategy follow.

## Objective

Let callers constrain book storage by owner and share a single trade
socket across three symbols. Check whether a generated book can recover
after a venue reset. Give Forge users a way to compare builds, researchers
a way to detect helper drift and deployment developers a way to check
target requirements offline.

## Candidate graph and readiness

Apply the [ROADMAP execution model](../ROADMAP.md#3-execution-model),
[Live priorities](../../../ROADMAP.md#current-development-priorities)
and [Batch 28 results](../28-builder-and-offline-research/RESULT.md#combined-acceptance).
Batch 28 verified dense single output, isolated trios, Binance initial
authority and portable local snapshots. The following extensions use
those controls without relying on any other proposed task.

| Candidate | Existing prerequisites | Gap on main |
|---|---|---|
| H01.4 and H02.4 | C05, D13 → H01 and D11 → H02.3 | A uniform pair cannot express a domain guarantee covering ordinary liquidity alone. |
| H03.6 | C06, B04 → H03.5 | Three symbols require at least two sockets even when sharing is acceptable. |
| H08.3 | D09, D10, D13, C06 and H08.1–2 | Native Bybit reset handling lacks the generated full-book comparison. |
| T06.3 | T01, C05, C06 → T06.2 | Build details expose one historical assessment at a time. |
| R03.4 | R02 → R03.1–3 | Notebook fingerprints leave selected project helpers untracked. |
| L01.1 | Forge CLI and configuration paths | Local CPU checks exist. Forge lacks a way to evaluate a declared target against supplied facts. |

## Execution graph

Only the six linked assignments belong to this proposal. Each can
start immediately. No implementation task waits on another.

| Task | Modification owner | Integration inputs |
|---|---|---|
| [01 Paired stores](01-paired-stores.md) | Depth model, choice, paired planner and generator, verifier guard, tests | Real paired assessments for 04 |
| [02 Shared trio](02-shared-trio.md) | Trade registry, planner, choice, launcher, generation and controls | Real trio assessments for 04 |
| [03 Bybit reset](03-bybit-reset.md) | New peer scripts, verification adapter and controls | Generated releases on settled inputs |
| [04 Build comparison](04-build-comparison.md) | Forge TUI, inventory, tests and workflow guide | Fixtures first, then 01 and 02 for combined checks |
| [05 Source evidence](05-source-evidence.md) | Tracking, snapshot and CLI tests, Python guide | Existing O01.2 baseline and T04.1 reader |
| [06 Target requirements](06-target-requirements.md) | New Forge service, unit cases and example | Existing H06 CPU declaration |

Recheck capacity at execution. The repository allows six threads and
this session five including the coordinator. With four workers start
01–04 in isolated worktrees while the coordinator handles 05. Give 06
to the first available owner or a fifth worker when available. Run
Python checks alongside Rust work. Use private stores, temporary roots
and bounded Cargo jobs. Schedule links around available memory and
shared cache locks.

## Shared contracts and integration

- 01 owns depth and 02 owns trade branches of [plan.py](../../../workshop/builder/plan.py).
  The coordinator owns any common helper change, integration of adjacent
  hunks, shared Builder documentation, design status and combined evidence.
  Keep tests separate. Preserve unchanged requests on equivalent inputs.
- 04 implements the proposed `rpi_store` and `shared_trio` contracts
  against fixtures without importing Builder. Each producer remains
  independently testable. Check actual receipt compatibility at integration.
- The [input digest](../../../workshop/builder/inputs.py) covers registry
  Rust sources and Live tests. Integrate the 02 Rust checkpoint early.
  Resolve fresh plans and repeat affected generated checks on stable
  combined inputs. Keep each verification session local to its inputs.
- 05 keeps v1 readers intact. 06 uses supplied records only. Pass real
  CPU requirements through the combined fixture outside production Forge.

## Combined acceptance

- [x] Open a mixed pair and a uniform control in Forge with only manifests
  and assessments present. Compare role domains, slots and findings
  against the plans. Repeat for the shared trio versus hybrid and
  dedicated controls. Check owner maps, frame allowances and identities.
- [x] Run the successful reset and stale replacement on both releases.
  Reuse one exact subset without peers. Confirm an unobserved mismatch
  misses. Repeat initial and post-gap Binance controls and existing
  exact paired and trade coverage. Mixed pairs cannot reuse uniform proof.
- [x] In a disposable project publish a local snapshot with a selected
  helper, a synthetic selection and a pinned study digest. Relocate,
  edit the helper and compare inspection through Python, CLI and headless
  Forge. Preserve run bytes and reopen the same study baseline.
- [x] Pass [H06 Linux flags](../../../workshop/builder/cpu.py) and target
  with explicit fixture ABI requirements to the offline evaluator.
  Compare complete synthetic facts with one processor missing a flag.
  Verify no probe, build or configuration mutation by the service.

## Verification strategy

Follow the [Batch 28 setup](../28-builder-and-offline-research/RESULT.md#verification).
Owners run focused checks in each assignment. On integrated main record
revisions, commands, exit codes, actual selections, skips and corrections.

- Run `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`
  with offline Cargo plus affected Conformance cases. Retain profiles,
  CPU eligibility and E08 construction coverage.
- Check disabled Live, trades, depth WebSocket and recovery feature
  boundaries. Run registry, recovery bridge, Live depth, trade and
  diagnostic controls in debug and release. Explicitly select applicable
  ignored generated drivers with matching binaries. Run Rustfmt and
  Clippy on changed targets and disposable generated copies.
- Use locked offline Forge dev and dev plus Lab environments for service,
  snapshot, CLI, help and optional import controls. Include notebook,
  dataset and handoff regressions with Lab. Prepare normalize, merge and
  convert offline for full headless TUI coverage.
- Check changed Python with Ruff lint, formatting and strict Pyright.
  Exercise maintained examples, build public docs with strict Zensical
  and run `python3 docs/check_links.py`. Keep implementation evidence local.

## Skills

Planning used `tasks` with architecture and planning, `documentation`
with authoring and Development, and local `git` with branching and
commits. Four read-only architect investigations covered paired choice,
trade dispatch, lifecycle and research. Each task records design sections.
Execution uses `tasks`, standard `testing` with indicated methods,
`documentation` with applicable public profiles and Zensical, and local `git`.

## Boundaries and deferred candidates

Use synthetic files, stubbed registry boundaries and loopback only.
Exclude orchestration tooling, dependency changes, managed databases,
external acquisition, credentials, benchmarks, trials, provisioning,
deployment and publication.

H07 needs representative training and independent evaluation. Broader
H08 reconnect work needs a decision on D10's one-generation declaration.
T05 needs trusted inventory beyond receipts. Registered T04 and R05
depend on transactional R03. Persistent O01 and R04 trials lack an
optional backend in the current lock. E05 and F01 await authorized E04
capture. L01.1 leaves the SSH probe, service mapping and real plan command
open. L02–L04 and T07 still require their deployment prerequisites and
a real VM milestone before generated deployment.
