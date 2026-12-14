# A03 — Build and verify an independent Live executable

## Objective

Demonstrate the smallest handwritten static Live entry point and establish a reproducible offline integration test for milestone M01.

## Context

The existing `marketforge-live` binary remains the legacy entry point. New Live is rooted under `engine/src/live/` and targets standalone execution. Engine already exports `marketforge_engine::live` for legacy consumers. Keep the new startup path separate from that module even in combined builds.

## References

- [Repository architecture](../../design/platform/repository-structure.md), §§1, 3 and 4 (Live).
- [Builder design](../../design/workshop/builder/DESIGN.md), §§1.5–1.7, for executable independence and static composition.

## Skills

- `tasks` for planning. No additional specialized skills selected.

## Dependencies

- A02’s independently buildable SDK and A01’s workspace, reserved legacy entry points and separate source locations.

## Requirements

- Add a distinct build and launch target with a small deterministic startup path. Use static wiring and consume SDK interfaces only where the startup path needs a real contract. If startup needs no SDK contract, repeat A02’s consumer check on the integrated revision and report it separately from runtime integration.
- Verify the executable by launching the built artifact directly from a temporary directory, using a bounded offline smoke test with observable startup or completion behavior and a checked exit status.
- Keep the build independent of legacy Live and its feature closure. Keep execution independent of repository paths, Forge, Workshop, Workspace, credentials, databases and exchange connectivity.
- Record the build and smoke-test commands and any required runtime inputs in the appropriate project documentation.

## Out of Scope

- Network connections, native message capture, event processing, generated wiring, deployment integration and general runtime infrastructure.

## Verification

Build the minimal target separately before testing coexistence with legacy features enabled. Inspect the resolved feature graph for each build. Copy the executable to the temporary directory and run it there with a clean environment. Fail the test on timeout, unexpected exit or missing expected behavior and clean up the child process.

## Acceptance Criteria

- [ ] A locked minimal build selects the new target without activating legacy Live's feature closure. Dependency inspection confirms no mandatory legacy orchestration or Workshop tooling.
- [ ] The built artifact passes the bounded process smoke test outside the repository. The test checks the documented behavior and exit status.
- [ ] Legacy and new Live targets coexist in the workspace with distinct entry points. Applicable formatting, lint and documentation checks pass.
