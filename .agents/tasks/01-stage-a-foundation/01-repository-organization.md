# A01 — Organize the workspace and archive prototype Live

## Objective

Establish the root Cargo workspace, preserve historical workflows and free the Live source location for A03.

## Context

Engine currently owns the manifest and lockfile. Its library exports Live protocols even without the server feature. Historical and management TUI code share module wiring.

## References

- [Platform](../../design/platform/repository-structure.md) §§2–10 with the [batch amendments](README.md).
- [Component implementation](../../design/workshop/components/IMPLEMENTATION.md) §§1–5.

## Skills

`tasks` for planning only.

## Dependencies

No Stage A predecessor. Use the existing locked Engine build, Forge workflows and deterministic fixtures as the baseline.

## Requirements

- Before removal, map consumers of Cargo targets, features and dependencies, library exports, bin and TUI wiring, clients, examples, tests, scripts, Forge and CI. Distinguish Lab and shared needs from prototype-only edges.
- Move `engine/src/historical/` to `engine/src/lab/` preserving historical interfaces, fixtures and workflows. Register Engine in the root workspace with one root lockfile. Preserve effective profiles, retained dependency resolution and Engine-manifest builds. Update artifact discovery and affected documentation.
- Relocate prototype source to `engine/src/live_legacy/` and retain relevant tests and fixtures as identifiable references outside active builds. Remove obsolete `marketforge-live` and `marketforge-live-tui` targets, entry points, application wiring and orphaned dependencies. Check automatic target discovery. Add no legacy aliases, exports or shims.
- Move only tracked `research/` content to `workspace/research/` in Git. Update references and ignore rules. Separately inventory ignored and untracked data in the original checkout, which isolated worktrees omit. Leave it intact and document a separate collision-safe migration with content verification. Never stage private data or overwrite destinations.
- Align roadmap §1 and platform §§2–4, 7 and 10 with the batch decisions. Correct the following files under `.agents/design/workshop/` by content, preserving originals through the moves.

| Current content | Destination or action |
|---|---|
| `conformance/IMPLEMENTATION.md` (SDK Implementation) | Move to `sdk/IMPLEMENTATION.md` |
| `conformance/README.md` (duplicate SDK navigation) | Confirm identical to `sdk/README.md` before replacing |
| `conformance/DESIGN.md` (Conformance navigation) | Move to `conformance/README.md` |
| `registry/README.md` (Conformance Design) | Move to `conformance/DESIGN.md` |
| `registry/DESIGN.md` (Registry Design) | Retain and provide accurate Registry README navigation |

Repair affected links and section references. Keep planned Conformance implementation guidance marked planned.

## Out of Scope

Legacy builds or compatibility testing, algorithm rewrites, local data relocation, policy edits, SDK and new Live implementation.

## Verification

Compare clean locked default and historical builds before and after. Exercise `historical_normalize`, `historical_merge`, `historical_convert`, affected Shared tests and Forge managed binary discovery with fresh artifacts. Inspect Cargo metadata, active module paths and retained feature graphs. Check research inventories, documentation links, formatting and lint.

## Acceptance Criteria

- [ ] Root and Engine manifests resolve the same workspace. Retained workflows and regressions pass.
- [ ] The dependency inventory accounts for removals. Archived code and tests remain accessible without active prototype targets or imports.
- [ ] Tracked research content resolves at its new location. Local data remains unchanged and unstaged.
- [ ] Design titles, destinations, links and placement rules agree. Hand off workspace paths and retained dependencies to A02.
