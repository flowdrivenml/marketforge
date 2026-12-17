# Batch 31 — Builder selection and Conformance

**Verified on local main.** See the [execution result](RESULT.md) for
validation, remaining milestones and revised estimates.

Planned against local main `1db3ed59f0cfb4afbdd288e060f1dbaf8eb57e2a`.
The original plan and pre-execution estimates follow.

## Objective

Check the requirements of consumers sharing a book and use applicable
measurements to choose an analytics parameter. Extend connection choice
to OKX and writer placement to Bybit recovery. Verify individual shared
trade scenarios and preserve checked attempts in Conformance without
changing the authority of local results.

## Baseline and readiness

Apply the [execution model](../ROADMAP.md#3-execution-model),
[Stage H dependencies](../ROADMAP.md#stage-h--advanced-builder-and-optimization)
and [Live priorities](../../../ROADMAP.md#current-development-priorities).
[Batch 30](../30-builder-verification-and-admission/RESULT.md) verified
implementation `da27948f` with 483 distinct selected cases across Builder,
Conformance and Forge. The 44 optimized repeats overlap. Its evidence
commit is the planning baseline. Retain the mixed-store refusal on
conflicting evidence, executable-wide writer limits, peer retirement,
missing-only completion and independent receipt pins.

### Builder milestone estimate

Use the [Batch 30 rubric](../30-builder-verification-and-admission/README.md#builder-milestone-estimate)
and [post-execution adjustment](../30-builder-verification-and-admission/RESULT.md#progress-and-boundaries).
Count C05, C06, D13 and H01–H08 once each. Credit 0 for deferred, 0.25
for an initial foothold, 0.5 for bounded work with major gaps, 0.75 for
several representative paths with broader scope open and 1 for the stated
milestone met. Only H05 moved in Batch 30, from 0.5 to 0.75.

| Milestone | Credit | Evidence on main and remaining work |
|---|---:|---|
| C05 | 1 | [Typed resolution](../08-builder-market-state-and-observability/RESULT.md) and initial compatibility delivered. |
| C06 | 1 | [Static generation](../09-generation-analytics-and-execution/RESULT.md), compilation and artifact reuse delivered. M04 met. |
| D13 | 1 | [Market state](../10-market-state-topologies-and-orders/RESULT.md) and [specialization](../11-order-lifecycle-and-composition-benchmarks/RESULT.md) delivered. |
| H01 | 0.75 | [Occurrence graph](../../../workshop/builder/compatibility.py), aggregate limits and consistent repeated bindings. Linked consumer requirements and wider global constraints remain. |
| H02 | 0.5 | [Explicit store](../../../workshop/builder/choice.py) and [joint](../../../workshop/builder/joint.py) choices. Comparable measured choices across parameters and workloads remain. |
| H03 | 0.75 | [Bitget partitions](../../../workshop/builder/trade_choice.py) through three symbols. Broader venues and connection constraints remain. |
| H04 | 0.5 | [Placement](../../../workshop/builder/placement.py) and shared writer admission. Recovery placement and justified computational layouts remain. |
| H05 | 0.75 | [Session completion](../../../workshop/builder/test_completion.py) and [retirement](../../../workshop/conformance/test_retirement.py). Durable composition history, wider coverage and cross-session applicability remain. |
| H06 | 0.75 | [Portable profiles and explicit CPU checks](../../design/workshop/builder/compiler-tuning.md#1-portable-candidate-evaluation). Comparative evaluation remains limited. |
| H07 | 0 | [PGO](../../design/workshop/builder/profile-guided-optimization.md) lacks representative training and independent holdout validation. |
| H08 | 0.5 | [Initial, gap and reset cases](../../design/workshop/builder/depth-integrity-composition.md#8-generated-same-socket-recovery-validation) within one generation. Full generated lifecycle validation remains. |

**Builder 7.5/11 ≈ 68%. Stage H 4.5/8 ≈ 56%.** M10 remains open.
H07 counts even though ordinary construction is independent of it.
These estimates measure capability coverage. They give no delivery
date or production readiness guarantee. Reassess after integrated
evidence. The proposals earn no credit.

## Execution graph

Only the six assignments below belong to this proposal. Each row has
its prerequisites on main. The final column lists the consumers of
its outputs during combined verification.

| Task and ROADMAP capability | Existing prerequisites | Exclusive implementation owner | Combined checks |
|---|---|---|---|
| [01 Linked consumers](01-linked-consumers.md) · H01.6 | C05, D13, E03, H01.5 | Compatibility report and depth branch of the planner | A, B |
| [02 Measured choice](02-measured-choice.md) · H02.6 | H01, D11, E08, H02.5 | Benchmarking comparison and new Builder analytics decision | A |
| [03 OKX connections](03-okx-connections.md) · H03.7 | B04, C04, C06, H03.4, T06.3 | Trade allocation, OKX peer and Forge trade inventory | C |
| [04 Recovery writer](04-recovery-writer.md) · H04.4 | E07, H02.3, D09–10, H04.3, H08.3 | Single-depth writer eligibility, generation, placement and joint selection | B |
| [05 Composition history](05-composition-history.md) · H05.6 and B09 | B09, C06, H01, H05.4–5 | Conformance Ledger, persistence adapter and history tests | B, D |
| [06 Shared trio cases](06-shared-trio-cases.md) · H05.7 | C06, H01, H03.6, H05.2–5 | Shared Bitget oracle, exact trade suite and adapter | C, D |

**01–06 can all start immediately.** No task waits for another task.
Start combined checks as soon as their listed producers are integrated.
Use up to six isolated implementers as capacity permits. Prioritize the
Rust test changes in 03 and 06 while model, evidence and fixture work
proceeds. Bound concurrent links and Cargo jobs across worktrees.

## Shared contracts and ownership

- 01 changes the depth portion of [plan.py](../../../workshop/builder/plan.py)
  and its derived report. 03 owns only trade allocation there. 02 and
  04 consume the current resolver and concrete plan shape. Keep typed
  requests, canonical exports and C06 receipts compatible. The coordinator
  owns common hunks, shared Builder guidance, design status, integration
  and standard execution artifacts. Each owner supplies a usage example
  or updated limitation and verifies the affected documentation.
- 03 owns the OKX test inclusion in `live_trades.rs` and a separate peer.
  06 owns `combined/generated.rs`. Both reuse the same driver target.
  [Input discovery](../../../workshop/builder/inputs.py) hashes Live test
  sources even for depth. After either change resolve fresh inputs.
  Compare legacy shapes on identical inputs. Reuse prepared artifacts
  only under fresh assessments on a stable tree.
- 05 consumes the existing typed cases and owns publication of checked
  observations. 06 keeps the existing trade case shape and Ledger
  contract. Exercise storage with current cases before adding the new
  suite to the combined check. 04 uses the existing recovery oracle
  separately from the inline-only exact suite.
- Keep Registry findings, Benchmarking contrasts, session verdicts and
  archived attempts separate. No decision or historical record upgrades
  a plan's experimental status or changes the meaning of a build receipt.

## Combined acceptance

- [x] **A · 01 + 02.** Use a synthetic E08 contrast favoring prefix and
  resolve the chosen Bybit level-50 plan directly. Match consumer links,
  plan, recipe and assessment. Run the [restart control](../../../workshop/builder/test_revocation.py)
  on that release. Record its 3,000 ms and two-publication overrides
  separately from the plan defaults and the measured workload.
  Refuse a changed losing binding or altered campaign on warm construction.
- [x] **B · 01 + 04 + 05.** On Bybit full recovery compare the queued
  prefix trace to inline. Repeat Batch 30's weight-two inline partial
  fill with recording enabled. Expect two new observations, then one,
  then none. A cancelled fill adds none. Reject writer substitution
  in that exact suite. Recheck the mixed OKX pair at 1,602 slots,
  one writer and four lines, including a three-line refusal.
- [x] **C · 03 + 06.** Compare real shared and dedicated OKX receipts
  in headless Forge and check the existing Bitget shared trio alongside
  them. Match logical indices, owner counts, allowances and limits with
  the plans. Exercise both trade oracles on the settled driver. Reject
  exchange or layout substitution for exact coverage.
- [x] **D · 05 + 06.** Observe `Exhausted`, complete the shared trio,
  then repeat warm. The expected refusal passes only its own case.
  Read back the six distinct attempts through the archive adapter.
  A fresh session still misses. Report the storage boundary actually
  exercised under [05](05-composition-history.md).

## Verification strategy

Follow the [Batch 30 setup](../30-builder-verification-and-admission/RESULT.md#verification).
Use locked offline dependencies, bounded synthetic inputs, private
stores, temporary roots, guarded local peers and controlled database
doubles by default. Run `python -m pytest -c forge/pyproject.toml -q -m 'not database'`
with explicit files or node IDs from each assignment. Keep assertions
enabled. Reuse existing releases and drivers across compatible checks.
Prefer resolver fixtures for permutations and real processes at changed
boundaries. Avoid a full workspace or profile matrix.

On integrated main repeat affected controls and A–D on settled inputs.
Check selected tests actually ran, including ignored Rust driver cases.
Repeat the affected trade cases with the [optimized driver](../30-builder-verification-and-admission/RESULT.md#verification).
Check touched Python with Forge Ruff lint, format and strict Pyright.
Run targeted Rustfmt, Clippy and locked feature checks for affected Rust
targets and disposable generated projects. Verify maintained examples
and links, with strict Zensical and `python3 docs/check_links.py` for
public changes. Record revisions, commands, exits, counts, skips and
limitations. Keep the optional guarded database check distinct.

## Skills

Planning used `tasks` with architecture and planning, `testing` for
evidence and regression design, `documentation` with authoring and
Development, and local `git` with branching and commits. Three read-only
architect investigations covered measured choice, layouts and persistence.
Each assignment supplies its own design sections. Execution uses `tasks`,
standard `testing` with the indicated methods, `documentation` for
affected guides and local `git`. No separate review is requested.

## Blockers and boundaries

- [E08's generated comparisons](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#e08-paired-results)
  were inconclusive at both Bybit rates. No current winner is established.
  Test the selection policy with fixtures. Actual ranking needs applicable
  measurements. [E07](../10-market-state-topologies-and-orders/RESULT.md#e07-operating-decision)
  gives no measured reason to add computational workers.
- H05 storage uses the existing schema. A real PostgreSQL round trip
  requires an authorized, pre-migrated testing database. Keep that
  verification open if unavailable. No provisioning, migrations,
  durable pass reuse or Registry promotion.
- Broader H06 needs controlled comparative workloads. H07 depends on
  H06 and E08 and needs separate PGO training and evaluation. H08
  reconnect requires resolving the
  [one-generation declaration](../../../workshop/components/declarations/examples/registry/depth.rs).
  E05 and F01 still need authorized E04 capture. None gates this work.
- Exclude external acquisition, managed services, new dependencies,
  benchmarks, optimizer trials, deployment, orchestration changes and
  remote publication. Leave unrelated roadmap work for separate approval.
