# Batch 33 — Builder admission and evidence delivery

**Verified on local main.** See the [execution result](RESULT.md).

**Proposed against local main `d6c46fc679c7739d500ee5b1a90e9fa46db21f55`.** Batch 32 verified 287 targeted tests and repeated A–D. This batch addresses decisions that affect every candidate or attempt in existing families. It uses existing native routes and releases throughout. [Batch 32 result](../32-builder-constraints-and-lifecycle/RESULT.md) · [Stage H roadmap](../ROADMAP.md#stage-h--advanced-builder-and-optimization)

## Execution graph

| Assignment | Prerequisites already on main | Exclusive responsibility | Integration control |
|---|---|---|---|
| [01 · Provider proof](01-provider-proof.md) | C05, D13, H01 discovery and H08 single-generation contract | Common compatibility/proof admission and focused tests | A, B |
| [02 · Connection partitions](02-connection-partitions.md) | C06, existing H03 partition exports and trade decision | Trade selection relations and focused tests | A |
| [03 · Joint resource choice](03-joint-resource-choice.md) | H02/H04 joint selector, H01 configured counts, E07 | Joint store/output selection and focused tests | B |
| [04 · Archive delivery](04-archive-delivery.md) | H05 checked sets, B09 readback and transaction boundary | Same-session archive write and retry, focused tests | C |

On execution authorization start all four independently in isolated worktrees. Six is the worker ceiling. No worker needs a new interface from another. Coordinator owns shared guides, combined checks and execution evidence. Each owner supplies relevant usage/limitation text. Preserve canonical snapshots when optional fields are omitted, typed evidence on losing alternatives, local verdict authority and separate decision, concrete plan, recipe and assessment identities. The [three decision briefs](DECISIONS.md) gate only the extensions they describe.

## Integrated regression controls

- [x] **A · 01 + 02.** Resolve permitted OKX shared/dedicated and Bitget shared/hybrid/dedicated layouts. Enforce group relations and 77/118-byte boundaries. Drop one required finding on an otherwise losing owner with a valid sibling. Fresh selection, import and warm construction must refuse malformed evidence before building. Valid winners match direct receipts. Repeat the OKX differential and one indexed fixed SBE control.
- [x] **B · 01 + 03.** On the existing OKX prefix pair of resource alternatives enforce proof and lifetime constraints before ranking. Compare chosen dense-inline and BTree-writer to direct resolution and the staged placement controls. On Bybit reject altered D13 lifecycle declarations and retain the exact cap-two writer/cap-three inline boundary. Run the existing recovery handoff and two-rate E08 winner/second-cell drift controls.
- [x] **C · 04.** Deliver an actual recording session's Exhausted attempt through uncertain commit and retry in the transaction double, then complete the other five. Read back the six observations once in order, inspect from a fresh session with six misses and zero inspection peers. Repeat cancellation/retirement and a real guarded archive rollback if available. Reuse the settled C04 driver from A when inputs match. C can run before A.
- [x] Run controls when producers integrate, then repeat affected regressions and A–C on integrated main. Record selected counts, Rust ignored-case marker, exact revisions, tested stores and any unavailable DB check. Do not equate aggregate success with exact case coverage.

## Verification and scope

Planning used tasks (architecture/planning), testing (design), documentation (authoring/development) and local Git. Each assignment identifies its design sections. For authorized execution use tasks, testing, local Git and documentation for changed contracts. Follow the [Batch 32 verification setup](../32-builder-constraints-and-lifecycle/RESULT.md#verification): locked offline tooling, explicit pytest paths with assertions enabled, non-database selection by default, isolated private stores and bounded local peers. Serialize heavy compilation/linking, limit ordinary Cargo jobs to one, and reuse compatible generated artifacts after fresh assessment. Use synthetic findings and transaction faults for permutations, real release controls at integration boundaries. Use Ruff lint/format and strict Pyright on changed Python. Check maintained examples/links and validate public docs if changed.

Exclude new venues, generation-two runtime, database provisioning/migration, remote services, live capture, campaigns, compiler matrices, PGO, computational workers, deployment and publication. No independent review requested.

## Milestone estimate and blockers

Use the [existing quarter-point rubric](../32-builder-constraints-and-lifecycle/README.md#builder-estimate-and-remaining-milestones). C05, C06 and D13 remain at 1 each. Scores below reflect verified implementation only.

| Milestone | Credit | Ready work and remaining closure condition |
|---|---:|---|
| H01 | 0.75 | 01 closes a cross-family hole in global proof admission. Reassess coverage of all supported families and remaining global constraints before awarding 1. |
| H02 | 0.75 | 03 ranks admitted implementations by exact configured costs. Broader empirical parameter choice needs applicable measurements. |
| H03 | 0.75 | 02 resolves caller grouping constraints across existing dispatch partitions. Broader native venue/product constraints remain. |
| H04 | 0.75 | 03 makes an explicit resource objective actionable across store and placement. Additional computation layouts need bottleneck evidence and an approved trial. |
| H05 | 0.75 | 04 closes ambiguous archive delivery within a live session. Wider composition coverage and authority across sessions remain open. |
| H06 | 0.75 | Existing profile and CPU controls remain regression baselines. Representative comparative evaluation needs the approved workload, metric and budget. |
| H07 | 0 | No training task is ready. Provenance-disjoint training and holdout, compatible tooling, and resource approval are missing. |
| H08 | 0.5 | 01 checks the declared one-generation guarantee and B exercises handoff and retirement. Complete validation across generations needs a reconnect owner and policy. |

**Builder 8/11 (72.7%). Stage H 5/8 (62.5%). M04 met, M10 open.** No approval blocks the four proposed scopes once execution itself is authorized. Even if all pass, the remaining closure conditions support the same conservative estimate. Rescore against integrated evidence before changing any band.
