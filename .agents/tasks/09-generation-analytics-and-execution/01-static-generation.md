# C06 — Static Rust generation, compilation and artifact management

## Objective and dependencies

Build the first standalone trade executable in [Workshop Builder](../../../workshop/builder/README.md) from an accepted C05 selection. Use the actual [C04 preflight and diagnostic entry point](../../../engine/src/live/live_trades.rs), [declarations](../../../workshop/components/declarations/README.md) and [peer cases](../../../engine/src/live/tests/live_trades.rs).

## References

[Builder](../../design/workshop/builder/DESIGN.md) §§8.1–8.8, 8.10–8.12, 9–11 and [compatibility](../../design/workshop/builder/COMPATIBILITY.md).

## Skills

`tasks` for planning only.

## Requirements

- Re-resolve the [plan](../../../workshop/builder/plan.py) against fresh declarations, [inputs](../../../workshop/builder/inputs.py) and required evidence. Reject edited, stale, incompatible or unsupported selections and unmet mandatory requirements. Allow structurally valid experimental plans with explicit unresolved guarantees.
- Emit deterministic, inspectable Rust and a minimal Cargo manifest. Bind actual implementations, generics, per-subscription settings, ownership, dispatch, consumer, diagnostics and failure behavior. Use trusted typed construction and safe literal emission. Reuse component and session logic. No runtime discovery, plan interpreter or delegation to the handwritten CLI.
- Build an isolated locked release target with Cargo. Record immutable plan snapshot and selection identities, generated and implementation source digests, effective dependencies and unified features, toolchain, target, profile, relevant build inputs and executable digest. Separate operational settings and evidence from compilation inputs. Trace diagnostics to bindings.
- Stage privately in workspace-managed local storage. Validate manifest, executable and compatibility before atomic commitment or reuse. Protect concurrent writers, prior artifacts and failure diagnostics. Bind verification to exact artifacts and cases. Track compilation, experimental status and verification independently.

## Out of scope

D13, generalized topology or optimization, PGO, Runner and [batch exclusions](README.md#out-of-scope).

## Acceptance criteria

- [ ] Compile and run dedicated and multiplexed JSON and eligible SBE plans with Decimal and distinct fixed scales. Compare complete typed rows, ordering, metadata, acknowledgment gating, limits, rejection and shutdown against equivalent C04 loopback runs and independent expectations. Control variable clocks or compare their semantics.
- [ ] Inspect generated sources, optimized calls and dependency graphs. Confirm static paths and isolated startup outside the build tree. No Builder, Registry, test tooling or unselected execution dependencies at runtime.
- [ ] Demonstrate repeatable generation, valid cache hits, material input misses and detection of corrupt or mismatched artifacts. Race identical builds and interrupt compilation and commitment. No partial discovery, overwrite or false promotion. Preserve historical evidence when current verification lapses.
