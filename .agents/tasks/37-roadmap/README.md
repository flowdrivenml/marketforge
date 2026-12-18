# MarketForge roadmap implementation

The baseline is `421504ae5826185c6efbe9c25a480985ec8763eb` on local main. Follow the [implementation dependencies](../ROADMAP.md), [public objectives](../../../ROADMAP.md) and [repository architecture](../../design/platform/repository-structure.md) §§3–8. The user authorized continuous local implementation and independent review. Previous task results are reproduction leads. The [Builder review](../36-builder-audit/REVIEW.md) identifies protected boundaries.

Current results are in [milestone acceptance](ACCEPTANCE.md),
[the integration journal](RESULT.md), [verification commands](VERIFICATION.md)
and [the independent review log](REVIEW.md). The following table records
the initial decomposition and prerequisites.

## Coverage and dependencies

Each row names its owner, prerequisite and observable acceptance. Initial state is established from the checked-out producers and consumers. Pending checks carry no new acceptance credit. Subsystem owners follow AGENTS, the coding, Git and testing standards, tasks execution and architecture references, standard testing, local Git and documentation. Use the Rust performance skill for compiler and static specialization checks. Follow repository testing constraints with one Cargo job, offline Cargo and a single generation, compilation and linking lane under `flock /tmp/mf37/cargo.lock`. Use isolated worker trees and rollback-only guarded database tests. The coordinator owns integration, acceptance and these records.

| Requirements | Initial evidence and dependencies | Ownership and acceptance |
|---|---|---|
| A01–04, B01–10, C01–04, C07–08 | SDK, transport, typed decoding, registry and recovery exist in Workshop and Live. See records 01–08, 15–16. | Live and integration. Verify admission, liveness, source integrity, cancellation and recovery offline. Keep M02 external connectivity deferred. |
| D01–12, E01–03, E06–08 | Three book stores, integrity and recovery, normalized observations, merge, conversion and observability exist. Records 04–11 include prior comparisons. | Integration. Exercise financial and lifecycle invariants and distinguish comparison infrastructure from new measurements. |
| E04–05, F01–07 | Independent collector, pins, restart and acquisition evidence in records 14–20. Trade handover needs C08, depth needs D09 and recorder. | Bootstrap worker in engine/src/collector and live. [Recording](../../design/live/infrastructure/recording-bootstrap.md) §§2–8 and [lifecycle](../../design/live/infrastructure/bootstrap-lifecycle.md) §§1–9. Verify both joins, initialization, drain, retirement, failed activation and equivalence to continuous operation. |
| G01–08, RB01–05 | Existing execution contracts and lifecycle in Workshop, records 09–13. Local decisions need typed observations, fills need liquidity and risk. | Robot worker in workshop/components/execution. [Execution](../../design/live/execution/testing-environments.md) and roadmap §4 RB. Compare event, intent, refusal, fill and account traces across replay and local paper. Leave real venue and unspecified production policies open. |
| C05–06, D13, H01–08 | Audited static constructors and controls in 21–36. Compiler work needs generated executables and applicable correctness controls. | PGO worker in workshop/builder. [Compiler](../../design/workshop/builder/compiler-tuning.md) §§1–5, [PGO](../../design/workshop/builder/profile-guided-optimization.md) §§1–10. Exercise synthetic instrument, merge, profile use, provenance rejection and behavioral validation. Preserve H01/H03/H05, P1/P2. H02/H04/H08 expansion awaits Spectra and personal review. |
| Historical and Spectra | Historical pipeline, canonical streams and MarketData exist. Financial components require precise trade and depth semantics. | Spectra worker in workshop/components/spectra and coordinator in Forge. [Lab](../../design/lab/README.md) §§1–3, [Python/Rust](../../design/integration/python-rust.md) §§2–9. Verify exact units, causal windows, discontinuities, stream scope and real executable reports. Draft feature ideas require reconciliation with accepted designs. |
| W01, R01–05, O01–02 | Projects, notebooks, snapshots and study definitions in 24–30. Persistence and comparison need stable identities. | Lab worker in forge/lab, optional dependency lock and research SQL. [Lab implementation](../../design/lab/IMPLEMENTATION.md) §§4–10. Test offline resume, incompatible definitions, publishing, explicit registration, comparisons and actual notebook access. |
| O03–09 | Static subjects need E08, O02 and compatible build evidence. Host trials require a controlled target. | Integration. [Optimization](../../design/optimization/README.md) §§3–8 and [evaluation](../../design/optimization/EVALUATION.md) §§2–10. Verify evidence admission, unsuccessful attempts, independent validation and explicit promotion gates without running a campaign. |
| L01–04 | Supplied host facts and pinned build adapters exist. Staging needs a compatible plan, activation needs immutable releases. | Deployment worker in forge/deployment and deploy command. [Deployment](../../design/deployment/remote-deployment-implementation.md) §§1–5. Verify read-only plans, incompatible targets, interruption, rollback and status locally. Keep VM and generated-service acceptance separate. |
| T01–07 and Runs | Established navigation, Data handoff, Lab and build history in 24–30. New views consume the owning services. | Coordinator in Forge CLI/TUI. [Workspace](../../design/workspace/TUI.md) §§1–18. Check local studies, result inspection, comparison, component evidence, build failures, release review and failed activation at compact and wide layouts. |

Six isolated branches start at the baseline under `roadmap37/{bootstrap,robot,pgo,spectra,lab,deploy}`. The coordinator owns shared manifests at integration, workspace command registration, public navigation and combined checks. Each worker tests its own changes before merge. Recheck affected behavior on main and assign independent reviewers before accepting any new scope. Preserve all unrelated changes. No push or publication.

## Integration gates

| Milestones | Required evidence | Gate at start |
|---|---|---|
| M01, M03–05 | Independent SDK, typed trade, generated release, synchronized recovery | Recheck affected consumers |
| M02, M09 | External connectivity and venue acceptance | Explicitly deferred |
| M06, M13 | Comparable measurements and independent selection validation | Review existing evidence only. New campaigns deferred |
| M07, M08 | Committed recording, analytics, observability and continuous-equivalent startup | E04–05 and F01–07 |
| M10 | Full evidence-backed Builder | H02, H04, H08 review, PGO training and performance authorization |
| M11, M12 | Exact notebook selection, study continuation and immutable registration | R01–05, W01, O01 and T02–04 |
| M14, M15 | VM rollback, service readiness and traced release | L01–04 and T07. Real VM and deployment deferred |
| Robot | Same decision logic, causal risk and execution traces | RB01–05. Local substitutes only |

## Continuation

Follow the [current continuation instructions](RESULT.md#resume). Inspect `git status --short --branch`, `git worktree list`, `git branch --list 'roadmap37/*' -vv` and `git log --oneline 421504ae..main`. Check the latest result and review entries against the current code. Resume the first unmet prerequisite in each independent row. Preserve worker commits and any work in progress. Recheck affected controls after integration. Do not equate synthetic profiling with representative training or fixture deployment with remote acceptance. No exchange operations, capture, credentials, provisioning, representative training, benchmark campaigns, or production changes.
