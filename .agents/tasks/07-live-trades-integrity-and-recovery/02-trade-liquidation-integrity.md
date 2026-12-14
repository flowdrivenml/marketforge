# C07 — Trade and liquidation integrity policies

## Objective and dependencies

Implement independently selectable integrity checks for [C03 executions](../../../workshop/components/parsing/trades/src/normalize.rs) and [D12 liquidations](../../../workshop/components/parsing/observations/README.md). Begin with typed samples without C04.

## References

[Trade and liquidation integrity](../../design/live/integrity/trade-liquidation-integrity.md) §§1–11, [liquidations](../../design/live/normalization/additional-financial-observations.md) §§2–3 and [recovery authority](../../design/live/recovery/recovery.md) §6.

## Skills

`tasks` for planning only.

## Requirements

- Map identity scope, ordering and reporting guarantees to supported feeds. Key state by authoritative financial domain, including actual instrument on wildcard feeds. Keep individual executions, aggregates, sampled orders and unidentified observations distinct. Require evidence for each guarantee.
- Implement static disabled, high-water, bounded bitmap, hash and content-aware policies where applicable. Bound retention, identity sizes and batches. Distinguish proven duplicates, conflicts, regressions, suspected discontinuity, confirmed gaps and unknown or evicted history. Never infer completeness from numeric IDs or discard equal-looking anonymous events.
- Separate detection from response. Keep mandatory validation enabled. Fence generations, retain applicable identity history across reconnects and stage atomic admission before advancing accepted state. Expose recovery requests only where meaningful.

## Acceptance criteria

- [ ] Verify representative numeric, opaque, composite and absent identities, equal cross-sequences, out-of-order arrivals, boundary IDs, eviction, collisions, in-batch repeats and conflicting late rows. Rejected batches and stale generations leave prior state intact.
- [ ] Exercise C03 and D12 evidence, including sampled product-wide liquidations. Demonstrate that sampling and aggregation alone produce no gap claim. Verify incompatible bindings fail and disabled checks need no retained identity state.
- [ ] Exercise report, suppression, rejection, suspension and request outcomes with typed consumers. Measure lookup, insertion, eviction, memory and complete admission under equivalent guarantees.

## Out of scope

Recovery execution, historical reconciliation and delivery infrastructure. Apply [batch exclusions](README.md#out-of-scope).
