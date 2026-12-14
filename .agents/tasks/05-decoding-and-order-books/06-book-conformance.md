# D06 — Shared order-book conformance

## Objective and dependencies

Extend [B09](../../../workshop/conformance/README.md) with reusable D01 capability suites under `workshop/conformance/`. Start from independent traces and the [Shared adapter](../../../workshop/components/depth/tests/shared.rs). Add D03–D05 bindings individually as available.

## References

[Conformance](../../design/workshop/conformance/DESIGN.md) §§3–10, 12–14, [order book](../../design/live/market-state/order-book.md) §11 and [common book requirements](README.md#book-requirements).

## Skills

`tasks` for planning only.

## Requirements

- Separate reusable cases by required capability. Supply independent exact before/after states, errors, reads and ordered changes per step. Share versioned deterministic traces with D07. Include authentic depth examples when validated and clearly identified synthetic boundaries.
- Compare with unchanged Shared BookStore only for matching snapshot and absolute semantics. The D01 adapter stages signed deltas. Use independent arithmetic expectations for relative cases. Keep adapters from repairing, sorting or masking incorrect store behavior.
- Record requirement, fixture, implementation, configuration and coverage identities. Treat unsupported capabilities and incomplete coverage explicitly. Never weaken a case to admit an implementation.

## Acceptance criteria

- [ ] Cover initialization, replacement, clear, empty and bounded coverage, unknown baselines, duplicates, zero and unchanged updates, numerical limits, incompatible contexts, capacity and late rejection. Compare state, metadata, optional emissions and all applicable reads before and after failure.
- [ ] Check both sides, best deletion, top zero and oversized N, range endpoints, gaps, completeness and optional counts. Exercise enabled and disabled change paths where supported. Include negative controls detecting a broken guarantee and applicable SDK compilation probes.
- [ ] Run separately on BTree, both dense traversal policies and both vector lookups. Report exact case coverage and shared differential results. Supply D07 scoped eligibility without requiring every optional capability.
