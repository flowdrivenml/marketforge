# Batch 32 — Builder constraints and lifecycle

**Status: verified on local main.** See the [execution result](RESULT.md).

**Proposed against local main `77f4a34214c463536eb7c35e3f9abdd6a98ba733`.**
The [Batch 31 result](../31-builder-selection-and-conformance/RESULT.md)
verified implementation `cccb5c88` with 426 distinct targeted tests,
17 overlapping optimized repeats and combined checks A–D on integrated
main. It established exact shared-trio observations and a guarded B09
round trip. Fresh sessions still missed all six cases. Its compiler
repeat optimized the oracle, and its Bybit reset fixture stopped at the
replacement publication. Those distinctions determine this batch.

## Objective and graph

Close specific gaps in the [Stage H capabilities](../ROADMAP.md#stage-h--advanced-builder-and-optimization)
that support the [Live reliability priority](../../../ROADMAP.md#current-development-priorities).
Use seven isolated assignments with **up to six active implementers**.
All prerequisites in the third column are already on main. No
implementation task needs another Batch 32 interface to start.

| Task | Deliverable and exclusive owner | Prerequisites on main | Consumers |
|---|---|---|---|
| [01 · H01](01-trade-bindings.md) | Trade discovery and derived compatibility in `plan.py`, mutation tests | C04, C05, H01 linked consumers and H03 partitions | A |
| [02 · H02](02-rate-agreement.md) | Explicit agreement at both E08 rates, Benchmarking contrast and Builder analytics decision | H01, D11, E08, Batch 31 single-rate audit | B |
| [03 · H03](03-request-bytes.md) | Caller ceiling on each native subscribe message, trade choice only | B04, C06, existing per-owner exports and OKX pair | A |
| [04 · H04](04-placement.md) | Staged placement admission and exact writer selection | H02 store decisions, E07, H04 recovery writer | B, C |
| [05 · H05](05-history-applicability.md) | Inspect checked receipts against today's six shared-trio obligations | H01, C06, H05 archive and shared-trio suite | D |
| [06 · H06/H07](06-compiler-controls.md) | Controlled two-profile artifact and behavioral comparison, PGO readiness assessment | B10, C06, H06 portable controls, H05 shared oracle; E08 evidence available for assessment | D |
| [07 · H08/H05](07-recovery-handoff.md) | Generated recovery-to-steady-state coverage, separate reconnect decision note | D09–D10, D13, H08.3 exact reset peers and H05 local completion | C |

Start 01, 02, 03, 05, 06 and 07. Start 04 as soon as the first worker
is free. This queue order gives the longest fixture work an early start.
The seventh task is waiting for capacity only. Launch each combined
check when its producers have integrated. No global barrier precedes A–D.

## Shared contracts

- The concrete plan, native declaration, C06 recipe and assessment
  retain their respective identities. Decision-only restrictions belong
  on the decision. Recheck all permitted alternatives, including losers,
  and preserve ordinary pinned construction. Omitted opt-ins must keep
  valid legacy snapshots on identical inputs.
- 01 owns trade bindings in the planner. 03 consumes existing native
  request strings and groups. Neither changes the Rust wire generator.
  02 owns E08 contrast interpretation. 04 owns staged output policy.
  Keep the book resolver, joint selector and runtime worker graph as
  controls unless an in-scope defect demonstrably requires coordination.
- 05 and 06 use the ordinary shared-trio adapter, its exact helper
  hashes and the same stable driver. 05 owns historical inspection.
  06 owns profile comparison. 07 may extend the recovery case family
  and must preserve old archived case shapes and fixture identities
  subject to normal harness invalidation. Do not copy oracle logic
  into the archive. Coordinate any common helper change first.
- Each task owns its focused tests and usage example or limitation.
  The coordinator owns shared guide sections, consolidated evidence,
  release scheduling and integration. Preserve optional evidence,
  mandatory proof, exact units, adverse outcomes, peer retirement and
  missing-only completion. Inspect fresh inputs after source changes.

## Integrated regression controls

- [x] **A · 01 + 03.** Resolve real OKX shared and dedicated options
  at the singleton and shared byte boundaries. Check group-local
  requests, acknowledgment/decoder bindings, socket count and one
  writer/four lines. Cross a decoder on a losing owner and refuse
  selection/import/warm build. Match a winner's ordinary receipt.
  Run the existing OKX differential and one indexed Bitget control
  with the same settled driver.
- [x] **B · 02 + 04.** Use synthetic generated-arm evidence that favors
  prefix at both rates. Compare selection, links, recipe and assessment
  with the pinned E08 plan. Change only the second rate to be inconclusive
  and verify baseline selection and stale import refusal. The measured
  level-50 plan cannot authorize Bybit full recovery writer placement.
  On the actual writer fixture match staged and joint selection to direct
  construction, including nonwaiting/over-budget refusals. Keep campaign
  workload, explicit runtime overrides and terminal errors distinct.
- [x] **C · 04 + 07.** Run the cap-two Bybit queued and inline reset
  controls and the cap-three inline handoff on fresh plans. Check cap
  and placement in assessments, same-generation version continuity,
  final revocation, strict exact-suite separation and no additional
  HTTP request after retirement. Check the original weight-two session's
  two-then-one-then-zero attempts, and that cancelled fills publish none.
- [x] **D · 05 + 06.** On the same shared SBE fixed plan, use a recording session per profile. Collect the
  six ordinary release attempts once, including `Exhausted`, then use
  the two Thin-LTO controls from 06. Archive each newly checked set through B09 and inspect the receipts against
  each current profile. Expect six release matches and two candidate
  matches only within their own scopes, four candidate obligations with
  no supplied match, and zero fresh-session hits. An altered receipt or
  profile fails its own boundary. Inspection starts no peers. Reuse
  previously checked artifacts/attempts only with fresh matching inputs.

## Execution contract

Planning used `tasks` (architecture and planning), `testing` for evidence
and regression design, `documentation` for the assignments and design
notes, and local `git`. Six architects inspected independent scopes
read-only. Each assignment names its design sections. Future execution
uses `tasks`, standard `testing`, `documentation` and local `git`,
with the compiler-specific skill under 06.

Follow the [Batch 31 verification setup](../31-builder-selection-and-conformance/RESULT.md#verification).
Use locked offline dependencies, explicit pytest paths/node IDs with
assertions enabled, `-m 'not database'` by default, private stores and
bounded loopback peers. Use synthetic findings and campaigns for
permutations. Use real generated binaries at the changed behavioral
boundaries. Isolate worktrees and Cargo targets, serialize heavy
construction/linking in a bounded lane, and limit ordinary Cargo jobs.
Use the same settled native driver and reuse compatible prepared releases
after fresh assessment. 06's two profiles are the whole comparison.
Guard any optional DB check with the existing pre-migrated testing
database and outer rollback; report availability separately.

Repeat affected selectors and A–D on integrated main. Count the
selected Rust ignored test and completion markers where applicable.
Check affected Python with Forge Ruff lint/format and strict Pyright,
Rustfmt/locked check/targeted Clippy for changed Rust or generated
targets, and maintained examples/links. Run strict Zensical and
`python3 docs/check_links.py` for public guide changes. Record revisions,
counts, exits, skips, reuse and limits. No independent review cycle.
Execution needs separate authorization. No external capture, live venue,
new dependencies, migration, production storage, full workspace/profile
matrix, benchmark, LLVM training, deployment, orchestration or push.

## Decisions reserved for the user

| Decision | Evidence needed and consequence | Work that can proceed now |
|---|---|---|
| May an archived pass suppress verification in a different session? | Specify trusted producers/store, how the complete applicable history is discovered (including omitted adverse results), failure/error precedence, supersession, expiry and environment drift. A set of supplied receipts cannot prove absence of failures. | 05 compares exact scopes and reports every supplied outcome. Fresh ledgers retain local authority. |
| Who owns reconnect for generated depth? | Choose supervisor-owned fresh runs or a separately versioned Builder/D13 retry contract for reconstructed depth. Resolve generation fencing, per-owner retry/budget/cap lifetime, invalidation/drain, receipt compatibility and new conformance obligations first. | 07 exercises the existing single generation and documents both alternatives. Native retry support alone does not revise the declaration. |
| Which workloads, hosts and acceptance thresholds justify timing, PGO or computational placement? | Authorize a representative objective, resource envelope and trial budget. PGO also requires provenance-disjoint training and held-out traces on the actual generated code, a compatible toolchain and a release comparator. E07 gives no measured case for more computational workers. | 02 uses existing audited data or synthetic policy controls; 04 fixes admission; 06 checks correctness and size and identifies missing prerequisites. |

## Builder estimate and remaining milestones

Use the [existing rubric](../31-builder-selection-and-conformance/README.md#builder-milestone-estimate).
Count each of C05, C06, D13 and H01–H08 once: 0 deferred, 0.25 initial
foothold, 0.5 bounded with major gaps, 0.75 several representative paths,
1 stated milestone met. The following is the verified baseline.

| Milestone | Credit | Remaining closure evidence |
|---|---:|---|
| C05, C06, D13 | 1 each | Typed resolution, static generation and market-state specialization delivered; M04 met. |
| H01 | 0.75 | More global constraints and consistent proof across component families. 01 addresses trade owners. |
| H02 | 0.75 | Wider applicable measured choices across parameters and workloads. Historical E08 signals were inconclusive. |
| H03 | 0.75 | More venue/product and native connection constraints. 03 adds a caller message ceiling on existing routes. |
| H04 | 0.75 | Consistent staged admission plus measured justification for broader computation/communication layouts. |
| H05 | 0.75 | Wider lifecycle coverage and an approved applicability policy for reuse outside one session. |
| H06 | 0.75 | Controlled compiler evidence on representative workloads. Correctness and file size cannot rank speed. |
| H07 | 0 | No demonstrated representative training, compatible profiling pipeline or independent holdout validation. |
| H08 | 0.5 | Generated lifecycle beyond one generation, including an agreed reconnect contract. |

**Builder 8/11 ≈ 73%. Stage H 5/8 = 62.5%. M10 remains open.**
The seven assignments have no unresolved decision on their critical
paths. They close specific constraints and produce decision evidence.
Planning earns no credit. Even a passing bounded comparison or handoff
alone does not close an entire Stage H milestone. Rescore against the
same rubric after integrated evidence.
