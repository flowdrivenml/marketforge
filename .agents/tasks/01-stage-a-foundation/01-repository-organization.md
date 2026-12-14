# A01 — Organize the repository and preserve existing behavior

## Objective

Establish the repository-level Cargo workspace and separate existing historical and legacy Live source ownership so the SDK and new Live can be introduced independently.

## Context

`engine/Cargo.toml`, `engine/Cargo.lock`, and `engine/src/lib.rs` define the current package, targets and public module paths. The current `historical` and `live` features and `marketforge-live` executable already have consumers. The `management-api` feature enables `live`. The library also exposes management and streaming protocols without that feature. Check both client-only and server builds.

## References

- [Repository architecture](../../design/platform/repository-structure.md), §§2–4, 6 and 8–10.

## Skills

- `tasks` for planning. No additional specialized skills selected.

## Dependencies

- No Stage A predecessor.
- Existing locked Rust build and established Forge workflows. Use existing test fixtures and guarded test resources where a selected test requires them.

## Requirements

- Add the root Cargo workspace with Engine as a member and one authoritative root lockfile. Preserve effective profiles, dependency resolution and compatible Engine-manifest invocations. Check binary discovery and target paths used by Forge, install scripts, developer tooling and CI.
- Move historical implementation to `engine/src/lab/` and existing dynamic Live implementation to `engine/src/live_legacy/`. Preserve public Rust imports, package and executable names, existing CLI behavior and additive feature invocations through compatibility exports or equivalent wiring. Reserve the existing `live` feature and public path for compatibility during Stage A. Leave `engine/src/live/` available to A03. Hand off the mapping of previous paths, features and targets to the migrated layout.
- Carry existing tests and fixture references through the moves. Move maintained root `research/` content to `workspace/research/` and update affected references while preserving local research data, including ignored or untracked content. Inventory tracked files separately and leave private or generated files out of commits. Report local path collisions before any destructive move.
- Keep shared definitions authoritative in place. Update affected setup, testing and workflow documentation to reflect the workspace and artifact paths.

## Out of Scope

- SDK package creation, the new Live executable, historical algorithm changes, legacy retirement and speculative directories.

## Verification

- Compare locked builds and selected test results before and after the migration. Start with Engine targets `historical_normalize`, `historical_merge`, `historical_convert` under `historical` and `live_config` under `live`. Exercise public protocol imports with default features and client exports with `stream-client` and `management-client`. Check the `management-api` build.
- Check Forge’s managed artifact selection in `forge/historical/engine/managed.py` and its unit tests. Verify the fallback paths in `forge/tests/integration/cli/test_merge.py` and `test_normalization_runtime.py` against fresh artifacts. Stale binaries under `engine/target/` can mask broken discovery.
- Compare maintained research files before and after relocation and exercise affected path resolution without running user notebooks.

## Acceptance Criteria

- [ ] Root and Engine-manifest Cargo metadata identify the same workspace and Engine package. Locked builds resolve from the root lockfile.
- [ ] Baseline and migrated builds cover default/minimal, historical and legacy Live with the existing management/stream-client combinations used by affected consumers.
- [ ] Representative historical normalize/merge/convert and deterministic legacy configuration, application or client regressions exercise the migrated code. Existing binary and Forge discovery/CLI checks cover the changed integration paths.
- [ ] Existing public paths, fixture resolution and maintained research files remain available through their expected interfaces or updated repository paths. Affected formatting, lint and documentation checks pass.
