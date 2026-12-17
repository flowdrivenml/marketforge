# Batch 26 — Builder decisions and reproducible research inputs

**Proposed against local main at `3457f8e8a3f006f5fd8d73db1bad963e40b801e8`.**
Execution requires separate authorization. Verification below is prospective.

## Objective

Let users constrain diagnostic output and trade connection ownership,
then check which hybrid scenarios have actually been verified. In Forge,
move a reviewed selection from Data to a notebook and explicitly preserve
a local result. Advance [M10–M12](../ROADMAP.md#6-integration-milestones)
within the offline boundary.

## Candidate dependencies and readiness

Use the [execution model](../ROADMAP.md#3-execution-model),
[development priorities](../../../ROADMAP.md#current-development-priorities)
and [Batch 25 evidence](../25-builder-and-research/RESULT.md#combined-acceptance).
The following edges describe prerequisites. Stage order adds no barriers.

| Candidate | Required capabilities | Current evidence and decision |
|---|---|---|
| H04.1 | H02, E07 | [Book decisions](../../../workshop/builder/choice.py) exist. The [single generator](../../../workshop/builder/generate_depth.py) can block on stdout. Reuse the paired writer for an explicit I/O requirement. [E07](../10-market-state-topologies-and-orders/E07.md) gives no basis for splitting computation. |
| H02.2, H03.4 | H01, D11 and C06, B04 | [Typed plans](../../../workshop/builder/plan.py) admit fixed shared, dedicated and hybrid layouts. Select among caller-authorized groupings using constraints. [D11](../06-normalization-integrity-and-evaluation/RESULT.md#d11-local-measurement-evidence) cannot rank sockets. |
| H05.2 | H01, C06 | The [hybrid control](../../../engine/src/live/tests/combined/hybrid.rs) covers only two isolation positions and the [driver](../../../workshop/builder/test_artifact.py) records aggregate success. Extend exact case reuse to this independent consumer. |
| R03.1 | R02 | [Research](../../../forge/lab/research.py) exposes rows and an experiments destination. Tracking has no publisher. Local artifact commitment is independently useful before registration. |
| T03 | T02, R02, W01 notebook scope | [Lab](../../../forge/tui/lab.py), [templates](../../../forge/lab/projects/templates.py) and exact reads are present. [Data actions](../../../forge/tui/data_actions.py) lack a reviewed transfer. Complete the missing M11 workflow. |

## Execution graph

| Task | Owner and modification boundary | Start |
|---|---|---|
| [01 H04.1](01-output-placement.md) | Builder depth planner, generator and compiler projection | Ready |
| [02 H02.2 and H03.4](02-trade-choice.md) | Builder trade choice adapter and tests | Ready |
| [03 H05.2](03-hybrid-verification.md) | Hybrid Rust test controls, Python verification and Conformance | Ready with explicit plans |
| [04 R03.1](04-result-snapshots.md) | Lab tracking package, snapshot tests and Python guide | Ready with existing R02 handles |
| [05 T03 service](05-research-inputs.md) | Lab input and rendering service, notebook guide | Ready |
| [06 T03 interaction](06-use-in-research.md) | Forge Data dialog, shell hooks and workflow guide | Start against agreed 05 types. Real integration requires 05. |

Recheck limits at execution. The repository permits six threads and
this session five including the coordinator. With four workers start
01, 02, 03 and 05 while the coordinator owns 04. Assign 06 to the
first free owner once the service contract is agreed. With a fifth
worker start 06 against that contract immediately. Keep worker edits
in isolated worktrees. Use private stores and temporary roots. Coordinate
cold Cargo links and cache contention without serializing unrelated work.

## Integration contracts

- 01 alone changes shared plan and compiler files. Preserve all trade
  entry points. 02 returns a separate decision and ordinary concrete
  plan. 03 consumes a freshly verified concrete plan. When starting from
  02 revalidate the complete choice before presenting the winner to 03.
  A direct plan remains a valid independent entry point.
- 05 owns a versioned ordered input description, eligible member lookup,
  preview with confirmation digest, exclusive publication and explicit
  notebook reopening. Pass typed values across the boundary, with
  [row semantics](../../design/lab/PROJECTS.md#10-reviewed-data-selections)
  and [review lifecycle](../../design/workspace/TUI.md#18-data-to-research).
  06 supplies immutable row values and registry context, collects user
  decisions and displays results. Keep widget types out of Lab.
- 04 accepts existing R02 project and row handles. No tracking dependency
  in generated notebooks. The coordinator owns shared Builder guidance,
  design status, combined tests, documentation navigation if needed,
  verification evidence and cumulative diff.

## Combined acceptance

- [ ] Select the ordinary synthetic prefix book, construct both admissible
  output placements and compare successful traces. Require isolated
  output under an insufficient budget and confirm refusal even with
  warm builds. Repeat paired verification without changing its identity.
- [ ] Isolate the third symbol through 02. Exercise rejection and expiry
  of shared logical position 1 through 03, then demonstrate exact reuse.
  Change grouping and proof independently. Reject stale decisions and
  show missing coverage without executing a peer on lookup.
- [ ] Create a project in Lab. Mark normalized inputs from a multi-member
  publication, choose a template and review exact bounds. Publish once,
  rediscover by UUID and explicitly run the trusted example against local
  synthetic files with a stub registry. Compare actual rows with an
  independent expected selection. Explicitly preserve an unregistered
  result, relocate the project and verify an identical retry. Preview,
  browsing and creation alone produce no experiment.
- [ ] Verify on integrated main as described below. Record commands,
  revisions, selected counts, skips and unavailable prerequisites.

## Verification strategy

Assume a cold checkout. Use locked offline Forge dev and dev plus Lab
environments. Check the [editor fixtures](../../../forge/tests/unit/tui/test_editor_sessions.py)
and [managed binaries](../../../docs/content/reference/cli/engine.md#mf-engine-build).
Prepare required normalize, merge and convert copies through
`mf engine build <target> --offline` in the verification checkout before
TUI coverage. Preserve user configuration and report unavailable fixtures.
A direct Cargo build does not populate `.bin/`.

Run `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`,
affected Conformance checks, full offline TUI and focused Lab, template,
CLI and physical dataset regressions. Repeat optional cases with Lab.
Run the affected Live feature combinations including disabled features,
Rust formatting, Clippy on changed targets and disposable copies of
generated sources, and the affected debug and release loopback controls.
Check actual individual case selection. Ordinary test runs omit ignored
Rust drivers. Check changed Python with Ruff formatting, lint and strict
Pyright. Build public docs with strict Zensical and check local links.

## Skills and boundaries

Planning used `tasks` with planning and architecture, Development
`documentation` with authoring and local `git` with branching and
commits. Execution uses `tasks`, standard `testing` with the methods in
each specification, `documentation` including Zensical and local `git`.
The specifications identify design sections under `.agents/design/`.

Keep checks local with synthetic inputs, loopback peers and stubbed
registry and terminal boundaries. Preserve existing receipts, datasets
and user projects. Exclude external acquisition, managed databases,
credentials, deployment, dependency changes, optimization trials,
benchmarking, orchestration tooling and publication. No eligibility
promotion or performance claim follows from diagnostic evidence.

## Deferred capabilities

H07 needs representative training and independent validation inputs beyond
the [E08 projections](../../../workshop/benchmarking/composition/build.py).
H08 requires broader lifecycle coverage. [E04](../20-collector-acquisition-limits/RESULT.md#local-delivery-and-limits)
still needs authorized capture, constraining E05 and F01. L01 introduces
a remote probe. O01 needs a study storage contract and Optuna dependency
work. T05 and broader T06 are independent candidates but compete for
shell ownership with the newly unblocked T03.

Full R03 requires transactional migrations and isolated database
integration. R05 and the registered-results part of T04 depend on that
service. R04 also needs O01. The current Lab `TRACKING.md` contains an
unrelated historical assignment. Use [the R03 contract](../../design/lab/IMPLEMENTATION.md#6-r03--explicit-result-registration)
and storage rules for 04. Leave that historical text untouched.
