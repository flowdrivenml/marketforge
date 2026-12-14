# C05 — Initial Builder execution plans and compatibility

## Objective and dependencies

Derive an inspectable construction-time plan in `workshop/builder/` from the working [C04 composition](../../../engine/src/live/live_trades.rs). Use B07 [declarations](../../../workshop/components/declarations/README.md), B08 [Registry](../../../workshop/registry/README.md) and B09 [conformance](../../../workshop/conformance/README.md). No runtime Builder dependency.

## References

[Builder](../../design/workshop/builder/DESIGN.md) §§1–6, 11, [provider guarantees and consumer requirements](../../design/workshop/builder/COMPATIBILITY.md), [parsing composition](../../design/workshop/builder/parsing-composition.md) §§1, 3–4 and [Registry](../../design/workshop/registry/DESIGN.md) §§2–10, 12.

## Skills

`tasks` for planning only.

## Requirements

- Represent explicit selections, mandatory requirements, typed inputs and outputs, wiring, ownership, dispatch and effective parameters for the concrete socket-to-consumer path. Resolve feed/schema, controls, decoding, revision, price and quantity representation and units per subscription. Validate shared connection constraints across bindings.
- Inventory current exports. Extend typed development declarations only for missing C04 bindings needed by the plan. Preserve separate implementation, contract, immutable revision and configuration identities, including target, dependencies and features. Validate imported settings against fresh declarations.
- Resolve conditional guarantees per requirement using [Registry assessment](../../../workshop/registry/evidence.py) and independently specified current cases. Distinguish declared-only, verified, unresolved and incompatible outcomes. Explain missing or conflicting evidence and reject unsatisfied mandatory constraints. Never substitute benchmark results, catalog eligibility or explicit user selection for proof.

## Acceptance criteria

- [ ] Compare plans to actual dedicated and multiplexed C04 JSON and eligible SBE configurations, including distinct numeric settings. Reordered discovery yields identical plans and diagnostics. Changing a material setting or revision changes the affected identity.
- [ ] Exercise valid, incompatible, ambiguous, missing, partial, adverse and stale evidence using real declaration and Registry interfaces. Verify exact evidence references and failed requirement explanations. No inferred executable or native verification.
- [ ] Test construction without exchange I/O. Confirm Live can still run without Builder or Registry.

## Out of scope

Rust emission, builds, artifact management, automated topology search and D13/H-stage resolution. Apply [batch exclusions](README.md#out-of-scope).
