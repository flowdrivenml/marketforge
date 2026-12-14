# Stage A — Foundation

## Objective

Reach roadmap milestone M01 with a minimal Workshop SDK and an independently runnable new Live executable. Preserve historical processing and legacy Live. Produce exchange research for the downstream connectivity and execution tasks.

## Context

Planning baseline for source, roadmap and design references is `9db15b12ba9b6f0da641ff1b30502a517520cab7`. Engine currently owns the Cargo manifest and lockfile, historical code is under `engine/src/historical/`, legacy Live occupies `engine/src/live/`, and shared definitions are under `engine/src/shared/`. There is no root Cargo workspace or Workshop SDK package yet.

## References

- [Roadmap](../ROADMAP.md), §§3–4 (Stage A), §6 (M01), §8.
- [Repository architecture](../../design/platform/repository-structure.md), §§1–5, 8–10. The target layout is incremental.
- [SDK navigation](../../design/workshop/sdk/README.md). The implementation document listed there is absent. Use the linked SDK design sections in the assignments.

## Skills

- `tasks` for planning. No additional specialized skills selected.

## Tasks

| ID | Assignment | Depends on | Primary ownership |
|---|---|---|---|
| A01 | [Repository organization](01-repository-organization.md) | None | Workspace migration, existing Engine paths and compatibility consumers |
| A02 | [Minimal SDK](02-minimal-sdk.md) | A01 | SDK crate, workspace membership and lockfile update |
| A03 | [Independent Live executable](03-independent-live.md) | A02 | New Live target and its offline process test |
| A04 | [Exchange research](04-exchange-research.md) | None | Research handoff in this batch directory |

## Execution order and handoffs

- Start A01 and A04 concurrently on isolated branches in separate worktrees when execution is authorized. A04 reads the architecture and official exchange references and owns only its research deliverable. Public exchange research may be divided by exchange if useful, with one owner consolidating the evidence.
- A01 hands off the workspace and legacy compatibility baseline. A02 hands off the SDK package identity and minimal dependency graph. Each task takes ownership of shared Cargo files after its predecessor integrates.
- The M01 path is **A01 → A02 → A03**. A04 runs independently. Stage A completion needs both M01 and the research handoff.
- For scheduling only, A02 also unblocks B01, B02 and C01. A04 unblocks B03, supplies G01 alongside B01 and B02, and supplies G02 alongside A02. Those assignments require separate authorization.

## Shared Constraints

- Interpret the roadmap’s `engine/shared/` as the existing `engine/src/shared/` per repository architecture §4. Keep canonical financial definitions and foundational infrastructure there.
- The target feature names in §3 overlap existing Live semantics. Preserve the current `live` feature, Rust paths and binary throughout Stage A. A03 chooses a distinct target name. Final feature renaming and legacy retirement remain deferred.
- The checkout lacks the documentation standards named in `AGENTS.md`. Recheck before execution and resolve missing guidance before affected public documentation edits. Record documentation impact for each code or configuration change.
- Recheck referenced designs, current consumers and staged or unstaged work before execution. Preserve existing behavior and record any unresolved architecture conflicts.
- These assignments are proposed. Execution requires user authorization.

## Out of Scope

- Later roadmap implementation, including actual exchange integration in the new Live binary, protocol implementations, generalized runtime orchestration, Registry, Builder and authenticated trading.

## Combined Acceptance Criteria

- [ ] A01’s legacy and historical entry points pass focused regression checks on the integrated workspace.
- [ ] The standalone SDK build and runtime dependency inspection pass. The new Live executable passes its independent, offline smoke test.
- [ ] A04 supplies a traceable handoff covering public acquisition and documented Demo/Testnet execution details, with unknowns and availability evidence labeled.
- [ ] Repeat affected checks on the integrated revision and report commands, relevant test counts and prerequisites that prevented any checks.
