# Batch 25 — Builder selection, verification and notebook workflows

**Proposed against local main at `8411c7586710549e71754b1a5ff5d46199cd105d`.**
Execution requires separate authorization. Verification below is prospective.

## Objective

Resolve explicit alternatives for a reconstructed book, verify the chosen
paired composition and make CPU requirements explicit before local use.
Independently let researchers open exact inputs, reuse notebook templates
and manage local projects from Forge.

## Readiness

Use the [parallel execution model](../ROADMAP.md#3-execution-model) and
[development priorities](../../../ROADMAP.md#current-development-priorities).
[Batch 24](../24-builder-and-workspace/RESULT.md#delivery-and-limits)
established fixed-plan admission, two portable profiles, R01 and T01.

| [Roadmap](../ROADMAP.md#stage-h--advanced-builder-and-optimization) dependency | Current boundary and decision |
|---|---|
| H01 ← C05, D13. H02 ← H01, D11 | [Admission](../../../workshop/builder/compatibility.py) sees one concrete plan. [Depth](../../../workshop/builder/depth.py) already supports five reconstructed stores. Resolve a finite domain first, then select within it. [D11](../06-normalization-integrity-and-evaluation/RESULT.md#d11-local-measurement-evidence) supplies correctness context. Its earlier timings cannot rank these releases. |
| H06 ← C06, B10 | [Portable comparison](../../../workshop/builder/test_profiles.py) checks generic CPU flags. Add a separately gated local CPU choice without changing those defaults. |
| H05 ← H01, C06 | [Paired cases](../../../workshop/builder/test_depth_pair.py) have real controls. Existing success records alone cannot validate a current choice. Require the fresh selection from 01. |
| [R02 and W01](../ROADMAP.md#workspace-and-lab) ← R01 | [Project services](../../../forge/lab/projects/__init__.py) and [MarketData](../../../forge/datasets/catalog.py) exist. Project-aware notebook reads and reusable template selection are absent. Both can start independently. |
| [T02](../ROADMAP.md#interactive-forge-workspace) ← T01, R01 | The [navigation inventory](../../../forge/tui/navigation.py) ends at Instances. A local Lab can use the existing default notebook and explicit launch contract. |

## Execution graph

| Task | Owner | Start |
|---|---|---|
| [01 H01.2 and H02.1](01-book-choice.md) | Builder resolver | Ready. Admission precedes policy inside this task. |
| [02 H06.2](02-cpu.md) | Builder compiler | Ready |
| [03 R02](03-research.md) | Lab API | Ready |
| [04 W01.1](04-notebook-templates.md) | Template service and CLI | Ready |
| [05 T02](05-lab.md) | Forge shell and project launch | Ready |
| [06 H05.1](06-verification.md) | Builder and Conformance | 01 selected decision. Uses existing portable profiles. |

Recheck limits at execution. The repository allows six threads. This
session allows five including the coordinator. With four workers start
01, 02, 04 and 05 concurrently and let the coordinator own 03 or use
the first available slot. With five workers dispatch all ready tasks.
Start 06 as soon as 01 lands. Use isolated worktrees, locked environments
and private stores. Coordinate Cargo links and shared caches only where
necessary. Keep the portable controls usable throughout.

## Integration contracts

- 01 returns the concrete C05 plan and a separate decision that can be
  revalidated. 06 consumes this interface. 02 preserves default calls,
  the profile keyword and portable receipt formats. Neither selection
  nor case reuse depends on CPU specialization.
- 05 alone edits `forge/lab/projects/__init__.py` and preserves R01
  signatures and exclusive publication helpers. 04 adds a sibling
  notebook adapter using those existing helpers. 03 consumes public
  discovery and resolution. Only 04 edits CLI registration and help.
- Each owner supplies focused tests and assigned documentation. The
  integrator owns shared Builder guidance, design status, combined tests,
  public navigation if needed, integration evidence and cumulative diff.

## Verification and combined acceptance

- [ ] All task criteria pass on integrated main. Run the locked Forge dev
  environment with `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`,
  affected Conformance cases, full offline TUI and targeted research,
  template, CLI and dataset tests. Repeat optional notebook cases with
  the locked Lab group. Check Ruff format and lint, strict Pyright,
  affected Rust targets including feature isolation and generated code,
  strict Zensical build and local links. Record commands, revisions,
  counts, skipped cases and unavailable capabilities.
- [ ] Resolve the OKX prefix pair with two authorized stores, construct
  the winner and verify exact reuse under both portable profiles.
  Change admission and evidence independently. Inspect resulting
  assessments in Builds. On a proven compatible host, compare the CPU
  release with its generic control and demonstrate profile isolation.
- [ ] Create a project in Lab, preview and publish a trusted notebook
  through the CLI, rediscover it by UUID in the TUI and exercise its
  R02 example against local synthetic data. Confirm preview and browsing
  execute nothing. Preserve the default scaffold and prior CLI behavior.

## Skills and boundaries

Planning used `tasks` with planning and architecture, Development
`documentation` with authoring and local `git` with branching and commits.
Execution uses `tasks`, standard `testing` with the methods in each task,
`documentation` including Zensical for public changes and local `git`.
The task references identify applicable sections under `.agents/design/`.

Keep verification local with synthetic data, loopback peers and stubbed
external boundaries. No new dependencies, lock changes, external acquisition,
managed database, authentication, deployment, benchmark, optimizer trial,
publication or orchestration-tooling work. Preserve user projects, existing
receipts and ordinary Live behavior. No experimental result grants promotion.

## Deferred candidates

H03 already has hybrid trades and paired books. H04 needs a justified
topology decision beyond storage choice. H07 needs H06 and E08 with
representative training evidence. H08 and general verification remain
open. [E04](../20-collector-acquisition-limits/RESULT.md#local-delivery-and-limits)
still needs authorized capture, constraining E05 and F01. L01 needs a
separate remote boundary. O01 would introduce study storage and Optuna.
R03 requires R02. T03 needs the combined W01, R02 and T02 contracts
and separate member-selection work. T05 and broader T06 compete for the
same shell. Prioritize the newly unlocked Lab workflow.
