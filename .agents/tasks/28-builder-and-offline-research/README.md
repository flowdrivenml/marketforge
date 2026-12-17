# Batch 28 — Advanced Builder and offline research

**Proposed against local main at `b48cc6f8b483c8be30edb2ab3e6b99ee4f0b2992`.**
Execution requires separate authorization. All checks below are prospective.

## Objective

Advance M10 with dense book output placement, independently verifiable
three-owner trade failures and initial book authority. Advance the offline
prerequisites of M12 by validating saved declarations, inspecting them
in Forge and reopening an immutable study definition after restart.

## Candidate graph and readiness

Apply the [ROADMAP execution model](../ROADMAP.md#3-execution-model),
[Live priorities](../../../ROADMAP.md#current-development-priorities)
and [Batch 27 results](../27-builder-and-offline-inspection/RESULT.md#combined-acceptance).
Each row starts from capabilities already on main. The numbered
assignments below are the complete proposed batch.

| Candidate | Existing prerequisites | Remaining user need |
|---|---|---|
| H04.2 | H01 → H02.3, E07 and H04.1 | [Writer admission](../../../workshop/builder/depth.py) excludes every dense choice even when the caller can guarantee the domain. |
| H05.3 | H01, C06, H03.5 and H05.2 | The [trio comparator](../../../engine/src/live/tests/combined/trio.rs) runs a matrix. Exact observations currently cover hybrids only among trade layouts. |
| H08.2 | D09 → D10 → D13, C06 and H08.1 | [Gap verification](../../../workshop/conformance/recovery_cases.py) assumes a successful first publication. Test confirmation and bounded replay before it. |
| R03.3 | R02 → R03.1 → R03.2 | [Snapshot validation](../../../forge/lab/tracking/__init__.py) checks a digest but leaves nested result fields partly unconstrained. |
| T04.1 | T01 → T02 and R03.2 | [Lab](../../../forge/tui/lab.py) exposes projects and notebooks. Local discovery and detail work without infrastructure. Reserve registered Results for full R03. |
| O01.2 | O01 has no ROADMAP predecessor. O01.1 and R01–R02 supply local inputs. | [Study comparison](../../../forge/lab/optimization/__init__.py) requires the caller to retain and locate a trusted baseline across processes. |

## Execution graph

| Task | Exclusive ownership | Ready |
|---|---|---|
| [01 Dense output](01-dense-output.md) | Depth admission, placement, joint and terminal tests | Immediately |
| [02 Trio evidence](02-trio-evidence.md) | Rust trade controls, trade driver, trio verification and tests | Immediately |
| [03 First publication](03-first-publication.md) | Recovery cases, peers, adapter and tests | Immediately |
| [04 Snapshot validation](04-snapshot-validation.md) | Tracking validation, Lab snapshot and CLI tests, Python API guide | Immediately |
| [05 Lab snapshots](05-lab-snapshots.md) | Forge TUI, navigation tests and workflow guide | Immediately |
| [06 Study baselines](06-study-baselines.md) | Optimization, study tests and notebook guide | Immediately |

No assignment unlocks another. Only the combined checks wait for the
corresponding producers. Recheck capacity at execution. The repository
allows six threads and this session five including the coordinator.
With four workers start 01–03 and 05 in isolated worktrees while the
coordinator handles 04. Start 06 with the first free owner or a fifth
worker when capacity permits. Use private stores and temporary roots,
bound Cargo jobs and concurrent links and overlap Python work with builds.

## Shared contracts and integration

- 01 uses the existing generator and writer. 02 and 03 consume
  [Ledger](../../../workshop/conformance/observations.py) without
  changing shared evidence semantics. Keep separate sessions and scope
  identities. Any required shared correction has one coordinator-assigned
  owner. Recheck affected consumers after integration.
- [Builder inputs](../../../workshop/builder/inputs.py) include Live test
  sources. After 02 lands, resolve fresh plans and assessments on stable
  integrated inputs for all three tracks. Worker evidence remains local
  to its original inputs. Do not edit inputs during long checks.
- 05 uses the existing discovery and detail contracts. Test it initially
  with real valid snapshots and existing corruption cases. Add 04's
  newly rejected manifests at integration. 06 stores declarations under
  studies, separate from runs. Neither reader depends on the other.
- The coordinator owns shared Builder guidance, design status, combined
  fixtures, final verification and evidence. Update the BTree-only guide
  and compatibility example when 01 lands. Preserve historical reports.

## Combined acceptance

- [ ] Select an explicit dense-bitmap writer with a declared grid, then
  verify the real assessment in Forge without the executable. Match
  storage, owner and output to the concrete plan. Repeat with an
  explicitly isolated trio and a hybrid control. Historical receipts
  cannot establish current verification.
- [ ] On final inputs run one owner-specific expiry and a different
  rejection, an initial early bridge and a post-gap refusal. Look up
  exact subsets without starting peers. A different owner, limit or
  fixture must miss or be rejected. Recheck both legacy aggregate
  controls and exact hybrid and paired coverage.
- [ ] In one disposable project store a study baseline and publish an
  unregistered run recording its digest and exact synthetic selection.
  Relocate the project. Compare Python, CLI and headless Forge detail
  alongside a rehashed invalid metric. Reopen the pinned baseline in
  another process. Accept a budget-only extension and refuse a changed
  input. Preserve experiment bytes and modification times throughout reads.

## Verification strategy

Follow the [Batch 27 verification setup](../27-builder-and-offline-inspection/RESULT.md#verification).
Each owner runs the focused controls in their assignment. On integrated
main record revisions, actual commands, exit codes, selected counts,
skips, corrections and outstanding prerequisites.

- Run `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`
  with offline Cargo and affected Conformance cases. Disjoint selections
  may run concurrently. Retain release, Thin LTO, CPU eligibility and
  E08 construction coverage.
- Check Live disabled, depth WebSocket only, recovery and trade feature
  boundaries. Run Rustfmt, Clippy on changed targets and disposable
  generated copies, and Live depth, trades and diagnostic controls in
  debug and release. Explicitly select all applicable ignored generated
  drivers including the new exact trio case with matched binaries in
  both profiles. Record actual selections and scenario counts.
- Use locked offline Forge dev and dev plus Lab environments. Repeat Lab,
  research CLI, template and help tests in both. Include notebook,
  dataset and handoff regressions with Lab. Before full headless TUI
  coverage prepare normalize, merge and convert in the verification
  checkout via `mf engine build <target> --offline`.
- Check changed Python with Ruff lint, formatting and strict Pyright.
  Build public docs with strict Zensical and run `python3 docs/check_links.py`.
  Exercise the maintained examples. Keep cumulative implementation
  evidence local.

## Skills

Planning used `tasks` with architecture and planning, `documentation`
with authoring and Development, and local `git` with branching and commits.
Four read-only architect investigations covered placement, lifecycle,
Lab and workspace. Each assignment identifies design sections. Execution
uses `tasks`, standard `testing` with the indicated methods, `documentation`
with relevant public profiles and Zensical, and local `git`.

## Boundaries and deferred candidates

Use synthetic files, stubbed registry boundaries and local loopback.
Exclude orchestration tooling, dependency changes, managed databases,
external acquisition, credentials, terminal or kernel launch, benchmarks,
optimization trials, deployment and publication.

H06 already checks local CPU eligibility. H07 needs representative
training and independent evaluation. H08 still needs broader lifecycle
coverage. T05 requires a trusted inventory and evidence source beyond
build receipts. Full R03, registered T04 and R05 need transactional
registration and isolated database checks. Use Lab IMPLEMENTATION §6
for tracking. Persistent trials under O01 and R04 require an optional
Optuna backend absent from the current lock and restart semantics.
E05 and F01 remain constrained by authorized E04 capture. L01 needs a
remote probe. None is a prerequisite for the six offline assignments.
