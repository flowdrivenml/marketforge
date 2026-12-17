# Batch 24 — Advanced Builder and independent Forge workflows

**Proposed against local `main` at `4f9f39ca2198bf566262be83467715675342f637`.**
Execution requires separate authorization. All verification below is future work.

## Objective

Let a caller reject a locally valid composition that exceeds a shared
resource budget, compare two explicit release builds for correctness,
and inspect recorded builds offline. Independently enable local research
projects and extract the navigation needed to expose new Forge views.

## Readiness and selection

The [execution model](../ROADMAP.md#3-execution-model) permits concurrent
tracks. Prioritize [Advanced Builder](../ROADMAP.md#stage-h--advanced-builder-and-optimization)
for [Live reliability](../../../ROADMAP.md#current-development-priorities)
and ship downstream work where existing contracts suffice.

| Candidate and prerequisites | Current evidence and decision |
|---|---|
| H01 ← C05, D13 | [Batch 23](../23-builder-paired-depth/RESULT.md#acceptance) now runs two books at once. Each fits an 800-slot ceiling in isolation. Together they need 1600. [Current checks](../../../workshop/builder/depth.py) enforce local bounds. Select fixed-plan compatibility and aggregate admission. |
| H06 ← C06, B10 | [Batch 03](../03-protocols-and-verification/RESULT.md) established B10. [Generated releases](../23-builder-paired-depth/RESULT.md#release-evidence) have actual peer controls, but the [compiler](../../../workshop/builder/compile.py) fixes the release profile. Select portable profile comparison. |
| [R01](../ROADMAP.md#workspace-and-lab) ← Forge paths and CLI | [Paths](../../../forge/shared/paths.py), [command dispatch](../../../forge/cli/main.py) and the [Lab group](../../../forge/pyproject.toml) exist. Project management is absent. This opens R02 and the notebook side of W01. |
| [T01](../ROADMAP.md#interactive-forge-workspace) ← existing TUI | The [shell](../../../forge/tui/app.py) still owns area tables and switch logic. Isolating these unblocks T02 and T05–T07. |
| T06 ← T01, C05, C06 | The [publisher](../../../workshop/builder/artifact.py) already stores assessments and manifests. Prepare the historical reader independently. Register its view only after T01. No pre-build refusal receipt exists. |

### Deferred candidates

- H03 now has [hybrid trades](../22-builder-hybrid-trades/RESULT.md#process-observations)
  and paired depth. Another arrangement has less leverage. H02 and H05
  need H01. Fixed-plan admission alone cannot settle global alternative
  selection or composition proof reuse. H04 needs H02 and E07. H07
  needs H06 and E08. CPU deployment, performance ranking and H08 remain open.
- [Batch 20](../20-collector-acquisition-limits/RESULT.md#local-delivery-and-limits)
  still needs public capture authorization for E04. E05 and F01 depend
  on it. Authenticated acceptance and deployment require separate access.
- O01 has no roadmap predecessor but Optuna is absent from Forge's lock.
  Defer new dependency and storage work. T02 becomes eligible with R01
  and T01 but competes for the same shell as T06. Prioritize inspection
  of Builder outputs. No subsequent capability is implied.

## Tasks and execution graph

| Task | Owner and deliverable | Start condition |
|---|---|---|
| [01 H01.1](01-compatibility.md) | Planner owner, graph and limits | Ready |
| [02 H06.1](02-profiles.md) | Construction owner, portable profile and provenance | Ready |
| [03 R01](03-projects.md) | Lab owner, local services and research CLI | Ready |
| [04 T01](04-navigation.md) | Shell owner, navigation and view registration | Ready |
| [05 T06.1 reader](05-assessments.md) | Inspection owner, read-only Forge projection | Ready for service work against existing C05/C06 records |
| [06 T06.1 view](06-builds.md) | Shell owner, Instances → Builds | 04 and 05. No dependency on 01–03 |

Recheck main and active limits before starting. The repository setting
is six threads. This planning session allowed five including the
coordinator. With four worker slots dispatch 01–04 and let the coordinator
own 05, or give it the first available slot if coordination is busy.
With five worker slots dispatch 01–05. Use isolated worktrees for
concurrent edits. Start 06 immediately when its two inputs land.
Keep one shell writer through 04 and 06. Only serialize expensive Cargo
links or shared environment changes where resources conflict. Keep
Forge environments separate when selecting Lab versus dev dependencies.

## Shared contracts and verification

- 01 owns selection and plan semantics. 02 owns construction. Preserve
  `resolve(spec, imported=...)`, default `build(plan)`, baseline recipe
  and assessment envelopes. 05 consumes historical metadata only. Agree
  on the navigation and reader interfaces before work starts.
- Each owner supplies focused cases and applicable documentation. The
  integrator owns shared Builder guide edits, design status, public
  navigation if needed, combined checks and standard task evidence.
  Record exact revisions, commands, counts, skips and limitations.
- On integrated main use the locked Forge dev environment for
  `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`,
  the full offline TUI suite and the targeted CLI, Lab and reader cases.
  Use the locked Lab group for notebook compatibility. Run affected
  Ruff format/lint, strict Pyright, generated Rust checks and public
  documentation validation. Inspect actual case identities and counts.
- Exercise 01 + 02 together on the Batch 23 pair. A fitting selection
  builds under both profiles. A tighter rejection cannot reuse either.
  A second fitting limit can reuse bytes with a new assessment. Inspect
  those receipts through 05 + 06, alongside historical format fixtures.
  Use isolated local stores and verify no writes while browsing.

## References and skills

Each specification lists its design sections. Planning used `tasks`
with architecture and planning, Development `documentation` with authoring,
`testing` for prior evidence and acceptance design only and local `git`
with branching and commits. Execution uses `tasks`, standard `testing`
with the indicated methods, `documentation` for affected internal and
public material and local `git`. Follow the [roadmap](../ROADMAP.md#8-task-management).

## Shared exclusions

Local synthetic inputs and loopback only. No external acquisition,
credentials, live venue, managed database, optimizer trials, benchmarking,
deployment, publication or orchestration-tooling changes. Preserve ordinary
Live, disabled-feature isolation, dependencies, lockfiles, existing user
projects and verification history.

## Combined acceptance criteria

- [ ] Each task meets its individual criteria and its independent controls.
- [ ] Combined admission, profile and historical inspection checks pass.
  Existing single and multi-connection diagnostics remain experimental.
- [ ] Research management works offline, all seven existing areas retain
  their interactions and browsing opens no workloads.
- [ ] Documentation, local integration and execution evidence identify
  outstanding roadmap scope without claiming deployment or performance.
