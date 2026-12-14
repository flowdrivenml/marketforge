# A03 — Verify standalone Live execution

## Objective

Establish a minimal handwritten Live entry point under `engine/src/live/` and demonstrate executable independence for M01.

## Context

Live owns composition. Reusable capabilities belong in `workshop/components/`. No concrete component pipeline is required for M01.

## References

- [Platform](../../design/platform/repository-structure.md) §§1, 3–4 with the [batch amendments](README.md).
- [Component implementation](../../design/workshop/components/IMPLEMENTATION.md) §§1–5 and [Builder design](../../design/workshop/builder/DESIGN.md) §§1.5–1.7.

## Skills

`tasks` for planning only.

## Dependencies

A02’s verified SDK package and workspace handoff. No exchange research or connectivity required.

## Requirements

- Add a deterministic standalone executable with documented build and launch commands. Use static composition and existing Shared functionality where appropriate. Avoid artificial SDK calls and placeholder components.
- Inherit no prototype orchestration, runtime architecture, interfaces, dispatch, synchronization or communication mechanisms. Exclude prototype code and legacy-only dependencies from compilation. Use a separate Cargo package if needed to enforce isolation.
- Run without Forge, Workshop tooling, Workspace files, credentials, databases or exchange access.

## Out of Scope

Legacy coexistence checks, reusable capability implementation, generated wiring, networking and event processing.

## Verification

Build only the new target from a clean output directory with locked resolution. Inspect resolved packages, features, compiler inputs and module inclusion, including implicit Engine library builds. Copy the artifact alone to a temporary directory outside the repository. Run offline there with a clean environment, a timeout and child cleanup.

## Acceptance Criteria

- [ ] Build evidence excludes archived modules, prototype-only dependencies and mandatory Workshop tooling. Formatting and lint pass.
- [ ] The bounded process test checks documented behavior and successful exit without repository resources.
- [ ] Report executable independence separately from A02’s SDK consumption evidence. The smoke test establishes no end-to-end Workshop integration.
