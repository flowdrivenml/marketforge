# Stage A — Foundation

## Objective

Reach M01 with an independently consumable SDK and a standalone Live executable. Preserve Lab and Shared, archive the Live prototype and prepare independent exchange research. Execution requires separate authorization.

## Context and references

Baseline `423903ab`. Follow the [roadmap](../ROADMAP.md) §§3–4, 6 and 8 with these approved amendments to §1 and the [platform design](../../design/platform/repository-structure.md) §§2–4, 7 and 10.

- Preserve legacy Live as source and relevant tests for reference only. No legacy executable, API, feature or consumer compatibility obligation remains.
- Follow [Workshop component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5. New reusable implementations belong in `workshop/components/`. New Live consumes and composes them in `engine/src/live/`. Keep canonical definitions and foundational infrastructure in `engine/src/shared/` and reuse them where appropriate.
- Legacy algorithms and tests may inform work only where component specifications permit. A04 excludes all legacy material.

## Skills

`tasks` in plan mode only.

## Tasks

| ID | Assignment | Depends on | Ownership |
|---|---|---|---|
| A01 | [Repository organization](01-repository-organization.md) | None | Workspace, Lab, prototype archive, research paths and documentation corrections |
| A02 | [Minimal SDK](02-minimal-sdk.md) | A01 | SDK package and dependency boundaries |
| A03 | [Independent Live](03-independent-live.md) | A02 | New executable and isolation checks |
| A04 | [Exchange research](04-exchange-research.md) | None | Research handoff only |

Start A01 and A04 concurrently in isolated worktrees and branches. A04 can split by exchange with one editor consolidating evidence. Transfer shared Cargo files and lockfile ownership along A01 → A02 → A03. A04 does not gate M01.

## Repository instruction conflicts

- `AGENTS.md` §§3, 8 and 11 require automatic implementation publication. Git §§2, 6, coding §13 and `tasks` require explicit publication authorization. Keep planning local and resolve publication instructions before implementation integration.
- `AGENTS.md` requires documentation updates but its four documentation standards are missing. Coding §13 assumes an explicitly assigned documentation skill. No such skill was selected. Recheck and resolve guidance before affected documentation work.
- Coding §1 restricts architectural reading to assigned materials. This request explicitly selects automatic discovery through `tasks`. Do not change repository policy in this batch.

## Out of Scope

Later roadmap implementations, live exchange testing and full Workshop integration.

## Combined Acceptance Criteria

- [ ] Integrated locked builds and focused regressions preserve Lab, Shared and affected Forge workflows. A01 verifies the archive, research safeguards and corrected design navigation.
- [ ] M01 has separate evidence for SDK consumption, Live build isolation and offline execution. No component pipeline is claimed.
- [ ] A04 supplies traceable protocol findings and gaps. Report actual checks, relevant test counts and limitations for the integrated revision.
