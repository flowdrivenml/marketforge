# Builder subsystem audit and correction record

The [independent review](REVIEW.md) records the first audit, reproductions
and follow-up findings. The implementation and evidence belong to local
`main`. No remote publication was requested.

The original local revision is `7ab430c313d24237e3ac368b61b9dda01b7bf87a`. The user authorized independent audit, corrections, offline verification, integration and repeated final review. Follow the [roadmap](../ROADMAP.md), [Builder index](../../design/workshop/builder/README.md) and [P1/P2 decisions](../34-builder-milestone-closure/APPROVALS.md). Preserve prior snapshots and receipt interpretation. Real venues, performance trials, PGO, deployment and publication are deferred.

## Requirements and ownership

Start with the original [C05](../08-builder-market-state-and-observability/01-builder-plan.md), [C06](../09-generation-analytics-and-execution/01-static-generation.md) and [D13](../10-market-state-topologies-and-orders/01-market-state.md) contracts. Trace the concrete specializations and their tests through Batches 21–35. Historical results supply reproduction cases. Acceptance requires checking source and current observables.

| Lane | Design sections under `.agents/design/workshop/builder/` | Required observable |
|---|---|---|
| Admission | DESIGN §§1–4, COMPATIBILITY §§1–9 | Discovery reconciles provider, consumer, units, ownership, proof and global limits before cold resolution, import and reuse. |
| Selection | DESIGN §§5–6, execution-topology §§6–11 | Authorized choices preserve input identity, vetoes and provenance, including losing options. |
| Build | DESIGN §§8–10, compiler-tuning and profile-guided-optimization | Effective compiler, graph, inputs, artifacts, cache and cancellation agree through publication. |
| Conformance | DESIGN §11, Conformance DESIGN §11 | Only checked observations under matching effective inputs authorize session-local reuse. History remains readable. |
| Depth | DESIGN §§6–8, depth-integrity-composition §§1–11 | Generation, recovery, exact finance, terminal invalidation, backpressure and drain agree with Live. |
| Trades | DESIGN §§6–8, dispatch-specialization §§1–5 | Native ownership, classification, control order, deadlines and writer retirement agree with generated behavior. |
| Coordinator | DESIGN §§1–12, Workspace TUI §§16.2–16.5 | Integrate cross-boundary fixes, exercise actual artifacts and readers, preserve compatibility and document independent acceptance. |

Use the tasks audit workflow, testing, local Git, documentation and Rust performance review for static specialization. Isolate modifying workers. Serialize Cargo, generation, links and their tests with a shared lock and one Cargo job. Use bounded scripts on literal loopback, existing guarded test storage with rollback where applicable, and pinned local dependencies. Keep a distinct final review and verify corrections again on local main.

## Scope decisions during execution

The user approved an explicit OKX spot mixed-feed request with public grouped trades and business individual trades on separate native connections. Retain the requested feeds and logical indices, reject native sharing before preferences, distinguish owner-local refusals and preserve legacy inputs. Verify generated outputs against the actual Live contracts. For H08 the user selected verification of existing paths and kept wider lifecycle scope open. P2's retry scope remains the reconstructed WebSocket pair.
