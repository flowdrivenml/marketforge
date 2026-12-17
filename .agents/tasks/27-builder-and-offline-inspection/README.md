# Batch 27 — Advanced Builder and offline inspection

**Proposed against local main at `44792193fb5b1c73b925236425d2136a8adc4e08`.**
Execution requires separate authorization. Verification below is prospective.

## Objective

Resolve coupled book and output requirements, give three subscriptions
independent allowances and establish when a generated book regains
authority after a gap. Let users inspect recorded build decisions, find
local results and check whether a proposed study extension preserves
the declared problem. Advance M10 and the offline prerequisites of M12.

## Candidate graph and readiness

Apply the [ROADMAP execution model](../ROADMAP.md#3-execution-model),
[Live reliability priorities](../../../ROADMAP.md#current-development-priorities)
and [Batch 26 evidence](../26-builder-and-research/RESULT.md#combined-acceptance).
The edges below describe prerequisites. Stage order adds no dependency.

| Candidate | Required capabilities | Evidence and selection |
|---|---|---|
| H01.3 and H02.3 | C05, D13 → H01. H01, D11 → H02. H04.1 supplies output constraints. | [Store choice](../../../workshop/builder/choice.py) precedes [placement](../../../workshop/builder/placement.py). A store preference can hide the only feasible writer. Compare authorized pairs jointly. |
| H03.5 | C06, B04 and existing H03.4 | [Three-symbol choices](../../../workshop/builder/trade_choice.py) currently isolate one position. Two required isolations need a third owner. Existing [C04](../../../engine/src/live/live_trades.rs) accepts singleton requests. |
| H08.1 | D09 → D10 → D13, C06 and H05.1–2 evidence handling | The [depth peer](../../../workshop/builder/depth_peers.py) exercises successful reacquisition. Extend generated coverage to the handwritten freshness and budget refusals. No dependence on trade dispatch. |
| T06.2 | T01, C05, C06 | [Batch 24](../24-builder-and-workspace/RESULT.md) established read-only Builds. [Inventory](../../../forge/tui/build_inventory.py) summarizes roles and gaps but omits ownership and detailed findings. |
| R03.2 | R02 and R03.1 | [Inspection](../../../forge/lab/tracking/__init__.py) requires a known UUID. Discovery makes verified local artifacts usable after restart without database infrastructure. |
| O01.1 | No ROADMAP predecessor | [Shared study definitions](../../design/optimization/STUDIES.md#9-offline-comparison-of-declared-definitions) can be checked before persistent storage. The [package](../../../forge/lab/optimization/__init__.py) is empty and Optuna is absent from the [lock](../../../forge/uv.lock). |

## Execution graph

| Task | Exclusive ownership | Start |
|---|---|---|
| [01 Joint depth](01-joint-depth.md) | Depth choices and placement policy | Ready |
| [02 Trade trio](02-trade-trio.md) | Shared plan, compatibility, trade choice, generator and Live test controls | Ready |
| [03 Recovery validation](03-recovery-validation.md) | New Builder and Conformance recovery modules | Ready |
| [04 Build details](04-build-details.md) | Forge build reader and detail presentation | Ready |
| [05 Local snapshots](05-local-snapshots.md) | Tracking reader and research CLI | Ready |
| [06 Study compatibility](06-study-compatibility.md) | Lab optimization definitions | Ready |

Each task owns its focused tests and assigned guidance. All six can be
integrated separately. No implementation waits for another. Recheck
resource limits at execution. The repository allows six threads and
this session five including the coordinator. With four workers start
01–04 while the coordinator owns 05. Give 06 to the first free owner
or a fifth worker when available. Start the longer generated builds
early. Isolate modifying workers, temporary stores and verification
roots. Bound concurrent Cargo jobs and links to available resources.

## Shared contracts and integration

- 01 uses the existing depth resolver. 03 consumes direct plans.
  Neither changes common plan types. Only 02 extends the serialized
  trade allocation with `dedicated_trio` under [dispatch §3](../../design/workshop/builder/dispatch-specialization.md#3-three-independent-trade-allowances).
  Preserve existing defaults, receipt interpretation and source for
  prior layouts.
- 04 can use fixture receipts for the new mapping. Only real trio
  inspection needs both 02 and 04. Read stored fields without importing
  Builder. Do not parse human-readable wire values as a protocol.
- 05 and 06 use existing project identities. A saved result is neither
  a study definition nor a trial history. No mutual import or new common
  schema is required.
- The coordinator owns the shared Builder guide, any documentation
  navigation, design status, combined fixtures, final checks and evidence.
  [Input discovery](../../../workshop/builder/inputs.py) includes Live Rust
  test sources. After 02 lands, resolve fresh plans on integrated main
  before comparing assessments. Never transfer worker evidence as a
  current pass or change source inputs mid-run.

## Combined acceptance

- [ ] Select the only admissible nonwaiting OKX book and the three-owner
  Bitget plan. Build both and a hybrid control. Inspect copies of real
  assessments and manifests in Forge with no binaries present. Match
  every owner, mapping, allowance, output policy and available finding
  to the corresponding concrete plan. Confirm the inspector makes no
  claim about rejected alternatives or current verification.
- [ ] Run the Binance direct and prefix comparison on final inputs.
  Show a successful replacement and a refusal despite forward progress
  past the old book. Reuse an exact subset with zero new peers. Retain
  prior paired and hybrid controls.
- [ ] Use a disposable project and synthetic research selection. Save an
  unregistered snapshot, relocate the project and find and verify it by
  UUID in another process. Compare declared studies for the same project
  and selection. Increasing only the budget is compatible. Shifting the
  evaluation interval invalidates the extension. Neither read changes
  the experiment tree or starts an optimizer.

## Verification strategy

Use the [previous verification setup](../26-builder-and-research/RESULT.md#verification)
with locked offline Forge dev and dev plus Lab environments. Prepare
managed normalize, merge and convert copies through `mf engine build <target> --offline`
in the verification checkout before TUI coverage. Keep the existing
schema anchors and editor fixtures. Run focused checks per assignment,
then on integrated main use the following coverage.

- Run `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`,
  affected Conformance cases and existing release, Thin LTO, CPU and E08
  construction controls. Check actual target eligibility and report skips.
- Check disabled Live features, depth WebSocket only, recovery and trade
  combinations. Run Rust formatting and Clippy on changed targets and
  disposable generated copies. Repeat affected Live tests in debug and
  release. Explicitly select ignored generated drivers with the intended
  binaries and verify actual case counts. Ordinary Cargo runs omit them.
- Run the full offline TUI, Lab, research CLI, help, template and notebook
  regressions. Repeat optional cases with Lab. Check changed Python with
  Ruff lint, formatting and strict Pyright. Build public docs with strict
  Zensical and run `python3 docs/check_links.py`.
- Record exact revisions, commands, outcomes, counts, omissions, unresolved
  prerequisites and corrections. Keep the implementation diff local.

## Skills and boundaries

Planning used `tasks` with planning and architecture, `documentation`
with authoring and Development, and local `git` with branching and commits.
Four read-only architect investigations covered choice, lifecycle, Forge
and Lab. Each specification identifies applicable design sections under
`.agents/design/`. Execution uses `tasks`, standard `testing` with the
listed methods, `documentation` including applicable public profiles
and Zensical, and local `git`.

Use synthetic files, stubbed registry boundaries and local loopback
only. Exclude orchestration tooling, dependency changes, managed databases,
external acquisition, credentials, real notebook launches, benchmarks,
optimization trials, deployment and publication. Preserve existing
datasets, user projects and historical receipts.

## Deferred capabilities

H07 still lacks representative training and independent validation inputs.
H06 already checks local CPU eligibility. The portable H05 oracles retain
their existing scope. Full H08 also needs broader lifecycle and readiness
coverage. No speed ranking or deployment decision follows here.

T05 needs trusted component and benchmark evidence beyond build receipts.
T04 registered results and R05 need transactional R03 registration and
isolated database verification. Use Lab IMPLEMENTATION §6 for tracking.
The historical assignment in TRACKING.md is unrelated. Persistent O01
and R04 need a backend, dependency policy and restart semantics. E05 and
F01 remain constrained by authorized E04 capture. L01 needs a remote
probe. None blocks these six assignments.
