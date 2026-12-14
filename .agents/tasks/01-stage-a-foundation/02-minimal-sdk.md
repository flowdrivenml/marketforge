# A02 — Establish the minimal Workshop SDK

## Objective

Provide an independently consumable Rust package under `workshop/sdk/`.

## Context

Shared currently belongs to Engine. SDK Core, Development and Verification are logical boundaries. Later consumers will establish concrete contracts.

## References

- [SDK design](../../design/workshop/sdk/DESIGN.md) §§1 and 12.1–12.6 and `.agents/design/workshop/sdk/IMPLEMENTATION.md` §§1–2 after A01.
- [Component implementation](../../design/workshop/components/IMPLEMENTATION.md) §§1–4 and [platform](../../design/platform/repository-structure.md) §§3–5 as amended in the [batch](README.md).

## Skills

`tasks` for planning only.

## Dependencies

A01’s locked workspace, corrected SDK references and retained dependency inventory.

## Requirements

- Register the minimal SDK library and document its package selector and build invocation. Add only interfaces required by concrete consumers.
- Exclude legacy code, concrete components and mandatory development, verification or build tooling. Avoid a whole-Engine dependency for hypothetical Shared use. Preserve Shared ownership and acyclic dependencies. Split packages only for demonstrated isolation needs.

## Out of Scope

Speculative traits, framework scaffolding, transports, financial contracts, Registry and publishing.

## Verification

Build the package alone with locked resolution and defaults disabled. Compile an external temporary consumer importing the SDK by path. Inspect resolved features and normal and build dependencies separately from test dependencies.

## Acceptance Criteria

- [ ] Both builds succeed independently of legacy Live and Workshop tooling. The resolved graph respects the stated boundaries.
- [ ] Focused tests cover any introduced behavior. Formatting, lint and affected Lab and Shared checks pass.
- [ ] A03 receives the verified package identity, invocation and dependency graph.
