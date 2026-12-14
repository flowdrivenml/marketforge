# A02 — Establish the minimal Workshop SDK

## Objective

Provide an independently buildable Rust SDK package for subsequent capability contracts.

## Context

Core, Development and Verification are logical layers. The first concrete transport contracts are B01 and B02. Their consumers will determine the API surface. Shared is a module of `marketforge-engine`, with no independently consumable Shared crate today.

## References

- [SDK design](../../design/workshop/sdk/DESIGN.md), §§1.1–1.6 and 12.1–12.6.
- [Repository architecture](../../design/platform/repository-structure.md), §§3–5.

## Skills

- `tasks` for planning. No additional specialized skills selected.

## Dependencies

- A01’s root Cargo workspace, historical and legacy compatibility, and authoritative shared definitions.

## Requirements

- Introduce one minimal package under `workshop/sdk/`, register it with the workspace, and record its package identity and build entry point for A03 and later consumers.
- Keep the base package independently buildable. Introduce dependencies or public interfaces only when a concrete Stage A consumer requires them. Leave Engine shared in place, avoid a dependency cycle and preserve a single source of financial definitions.
- Do not add a dependency on the whole Engine to anticipate Shared usage. If an actual contract would require a cycle, identify the specific type and report the ownership decision before extracting any crate.
- Keep runtime-facing code independent of Registry, Builder, conformance orchestration and benchmarking backends.

## Out of Scope

- Transport and financial contracts scheduled later, universal component traits, separate development or verification crates, and external SDK publishing.

## Verification

Build the SDK alone with locked resolution, then compile a temporary external Rust consumer importing it by path with defaults disabled. Inspect resolved normal dependencies and enabled features separately from test dependencies. Pass the exact package selector and verified invocation to A03.

## Acceptance Criteria

- [ ] A locked package-specific build with default features disabled succeeds. Cargo metadata and effective dependency resolution show the intended dependency direction and no mandatory higher-level tooling.
- [ ] An isolated Rust consumer can resolve the SDK. Verify any public behavior introduced with a focused test, and report a package build separately from behavioral verification.
- [ ] Rust formatting and applicable lint checks pass. The workspace still supports the existing Engine package and features.
