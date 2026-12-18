# Independent Builder review

The audit baseline is `7ab430c313d24237e3ac368b61b9dda01b7bf87a`. Four read-only reviewers independently compared the supported constructors, implementation and tests with the original contracts. The first review covered the integrated lanes as they landed, through `6c4a56ce46a35d3900c1a62e4a883e2e5bd82d67`. Findings below refer to the uncorrected behavior. Changes after that checkpoint belong to the revision. No review produced performance evidence.

The reviewers applied the tasks review and architecture references, testing and documentation skills. Artifact and generated-code review also applied the Rust performance skill for static inspection. They used the [Builder index](../../design/workshop/builder/README.md), DESIGN §§1–12, COMPATIBILITY §§1–9, execution-topology §11, dispatch-specialization §§1–5, depth-integrity-composition §§6–11, compiler-tuning §§1–5 and the PGO design. Boundary checks used [Registry](../../design/workshop/registry/DESIGN.md) §§8–10, [Conformance](../../design/workshop/conformance/DESIGN.md) §§9–12, [Forge](../../design/workspace/TUI.md) §§16.2–16.5 and [P1/P2](../34-builder-milestone-closure/APPROVALS.md).

## Findings and corrections

| Reference | Observable failure | Correction and regression |
|---|---|---|
| G01 · medium | Canonically sorted plan keys reordered depth refusal reasons after reading a snapshot. | `4176a5a2` derives native provider and requirement order. Exercise rejected trade, single, paired and REST plans in `test_proof_refusal_roundtrip`. |
| EX01 · medium | A v2 receipt without the opt-in policy displayed a legacy allowance. Swapping the two OKX channels in a specification could contradict the recorded bindings. | `c8a719f2` checks the recorded session and feed metadata and rejects cross-family fields. Preserve older summaries with unavailable optional bindings. |
| EX02 and I01 · high | A timed-out driver could leave a child alive. Two reviewers independently reproduced the failure. | `3b661507`, `ade4bba4` and `6830b627` retire owned process groups. Unix socket EOF checks cover driver, compiler and discovery deadlines. `efe308cb` refuses nonregular digest inputs. |
| I02 · high | Both generated controls could swap the financial sides without the independent totals check noticing. Real paired traces accepted eight reversed comparisons. | `b24e23eb` checks the entire ordered publication. Four publications each face eight mutations. `6768ba27` also checks the exact v1 and v2 terminal diagnostics. |
| I03 · medium | An old loaded Python oracle and current source could receive the same evidence scope. | `99d7c308` pins loaded sources at import and rechecks them before observations and reuse. The regression changes a real module copy before its first call. |
| B01 · medium | Rewriting a hard-linked projection could modify the original source or lock. | `5e4db686` rejects shared projection inodes before any rewrite. Both negative controls preserve original bytes. |
| B02 · medium | Slow checks on the event loop could defer cancellation through publication and stall other sessions during campaign validation. | `37082ce1` drains final validation before synchronous publication. The E08 selector also needs an owned worker and a cancellation gate. |
| B03 · medium | A failed observation during the last awaited build could supersede a reported profile pass. | `ed3a0cef` checks both verdict sets together after the final suspension. Tests change either live ledger during that build. |

The initial admission run exposed a source change between staging and reassessment in `test_exact_singleton`. The integrated Rust test file is a tracked input. The system refused the stale plan. Acceptance requires a fresh run on stable Rust sources.
