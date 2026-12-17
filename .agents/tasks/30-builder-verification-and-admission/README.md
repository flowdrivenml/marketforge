# Batch 30 — Builder verification and admission

**Verified on local main.** See the [execution result](RESULT.md) for updated estimates and verification.

Planned against local main `49a81c17608b3863fd598e566b79e0d488aca41a`.
The original plan and pre-execution estimates follow.

## Objective

Reject contradictory decisions and over-budget executable layouts before
construction. Let callers finish the exact diagnostic coverage required
by a supported plan without repeating successful work or leaving active
peers behind. Connect existing build evidence to offline target checks.

## Implementation baseline

Apply the [execution model](../ROADMAP.md#3-execution-model) and
[Live reliability priorities](../../../ROADMAP.md#current-development-priorities).
The [Batch 29 result](../29-builder-and-offline-workflows/RESULT.md)
records 341 selected offline Builder passes and 44 optimized repeats.
It closes ordered store permissions, shared three-symbol dispatch,
Bybit reset validation, historical build comparison, selected notebook
helper tracking and supplied-facts target comparison. Keep these as
controls. No new venue, partition, inventory browser or snapshot format
is needed here.

### Builder milestone estimate

Count each of C05, C06, D13 and the eight [Stage H capabilities](../ROADMAP.md#stage-h--advanced-builder-and-optimization)
once. Score 0 for deferred, 0.25 for an initial foothold, 0.5 for a
bounded implementation with major gaps, 0.75 for several representative
paths with broader coverage open and 1 for the stated milestone met.
The estimates are **7.25/11 ≈ 66% overall** and **4.25/8 ≈ 53% for
Stage H**. Equal weighting includes H07 even though ordinary construction
does not require PGO. These are judgment calls about capability coverage,
independent of effort, production readiness or proposed work.

| Milestone | Credit | Evidence on main and remaining scope |
|---|---:|---|
| C05 | 1 | [08](../08-builder-market-state-and-observability/RESULT.md) delivered initial typed resolution and compatibility. |
| C06 | 1 | [09](../09-generation-analytics-and-execution/RESULT.md) produced static Rust, compiled artifacts and reuse. M04 met. |
| D13 | 1 | [10](../10-market-state-topologies-and-orders/RESULT.md) and [11](../11-order-lifecycle-and-composition-benchmarks/RESULT.md) exercised generated market state and specialized representations. |
| H01 | 0.75 | [24](../24-builder-and-workspace/RESULT.md) graph and [29](../29-builder-and-offline-workflows/RESULT.md) owner budgets. Repeated evidence, output and wider linked-consumer constraints remain. |
| H02 | 0.5 | [25](../25-builder-and-research/RESULT.md) and [27](../27-builder-and-offline-inspection/RESULT.md) explicit alternatives and joint choice. Comparable measured selection across parameters remains open. |
| H03 | 0.75 | [27](../27-builder-and-offline-inspection/RESULT.md) and [29](../29-builder-and-offline-workflows/RESULT.md) cover all three-symbol Bitget partitions. Broader venue and connection constraints remain. |
| H04 | 0.5 | [26](../26-builder-and-research/RESULT.md) and [28](../28-builder-and-offline-research/RESULT.md) inline and writer placement. Global budgets and broader worker topology selection remain. |
| H05 | 0.5 | [Paired](../../../workshop/builder/test_verification.py), [hybrid](../../../workshop/builder/test_hybrid_verification.py) and [trio](../../../workshop/builder/test_trio_verification.py) exact session evidence. Suite completion and durable Conformance linkage remain. |
| H06 | 0.75 | [24](../24-builder-and-workspace/RESULT.md) portable and Thin LTO plus [25](../25-builder-and-research/RESULT.md) local CPU checks. Broader comparative evaluation remains. |
| H07 | 0 | [Compiler design](../../design/workshop/builder/compiler-tuning.md) has no implemented training and independent holdout workflow. |
| H08 | 0.5 | [27](../27-builder-and-offline-inspection/RESULT.md) post-gap, [28](../28-builder-and-offline-research/RESULT.md) initial Binance and [29](../29-builder-and-offline-workflows/RESULT.md) Bybit reset cover bounded lifecycles. Complete generated instance validation including reconnect remains. |

M10 stays open. A passing fixture establishes only its declared scope.

## Execution graph

| Assignment and modification owner | Existing prerequisites | Batch dependency |
|---|---|---|
| [01 Book evidence](01-book-evidence.md) owns choice and book decision tests | C05, D13 → H01.4 and D11 → H02.4 | Ready |
| [02 Writer budgets](02-writer-budgets.md) owns graph, planner, placement, joint and Forge inventory | H02, E07 → H04.2 plus H03.6 and T06.3 | Ready |
| [03 Peer retirement](03-peer-retirement.md) owns Ledger, peer runners and cancellation tests | H01, C06 → H05.1–3 plus H08.1–3 | Ready |
| [04 Suite completion](04-suite-completion.md) owns verification adapters and takes over Ledger and cases | Same subjects and selectors as 03 | 03 verified, then start immediately |
| [05 Pinned requirements](05-pinned-requirements.md) owns Forge deployment service, units and example | Forge baseline → L01.1, C06 and H06.1–2 | Ready |

Use up to four independent implementers in isolated worktrees as capacity
allows. Prefer continuity from 03 to 04. No other assignment gates 04.
The coordinator owns shared Builder guidance, integration and evidence.
01 preserves the decision surface consumed by 02 and 04. Keep aggregate
limits on the pair, never on a member. In staged placement apply both
budgets before ranking so predictable refusal cannot appear as evidence
drift. 03 and 04 must invalidate changed harness scopes. 05 starts with
synthetic manifests and shares only receipt data with 02 at integration.

## Combined acceptance

- [x] Resolve an ordered mixed pair at one writer and four lines. Verify
  rejection at three lines, refusal of contradictory losing evidence
  even with a warm store and unchanged native recipe under a loose limit.
  Check the real bounded assessment and a legacy control in headless Forge.
- [x] For Bybit weight two observe `reset` and `stale_reset` successfully.
  Completing the suite runs only `mismatched_delta` on direct and prefix
  releases. Require three passes and two reused results. Repeat warm
  with no peers. In a separate session cancel during the fill, verify
  peer retirement and confirm only the original two passes remain.
- [x] Use the queued release manifest from 02 and separately retained
  pins with explicit fixture ABI and disk floors in 05. Compare complete
  and insufficient supplied facts. Reject a changed recipe. Exercise the
  specialized path separately with synthetic metadata and one missing flag.

## Verification strategy

Follow the [existing environment](../29-builder-and-offline-workflows/RESULT.md#verification).
Owners run named focused modules or node IDs with
`python -m pytest -c forge/pyproject.toml -q -m 'not database'` and
explicit paths. Prefer deterministic local fixtures and stub registry
boundaries. Use locked offline dependencies, bounded Cargo jobs, private
temporary stores and loopback for generated controls. Reuse prepared
releases within a stable input set. Avoid a full workspace matrix.

On integrated main repeat affected interface checks, the combined cases
and relevant optimized-driver guards. Run Ruff lint and format checks
and strict Pyright on changed Python using Forge configuration. Check
examples and links, including strict Zensical and `docs/check_links.py`
when public docs change. Record commands, revisions, selected counts,
skips, corrections and remaining limitations in standard execution
artifacts. No execution evidence is claimed by this plan.

## Skills

Planning used `tasks` with planning and architecture, `documentation`
with authoring and Development, and local `git` with branching and
commits. Three read-only architect investigations covered milestones,
verification and downstream candidates. Each assignment identifies
design sections. Execution uses `tasks`, standard `testing`,
`documentation` with applicable public profiles and local `git`.

## Boundaries and deferred work

No orchestration tooling, external acquisition, managed services,
deployment, publication, dependencies, trials or benchmarks. H07 needs
representative training and holdout inputs beyond H06 and E08. Reconnect
needs a decision on the D10 [single-generation contract](../../../workshop/components/declarations/examples/registry/depth.rs).
No such decision blocks these assignments.

T05 lacks trusted passive inventory. Registered comparisons and R05
need transactional R03. Persistent optimization lacks a locked optional
backend. E05 and F01 still need authorized E04 capture. L01 still needs
its SSH probe and plan command before dependent remote workflows.
Prioritize the verified receipt handoff over a new independent study
interface.
