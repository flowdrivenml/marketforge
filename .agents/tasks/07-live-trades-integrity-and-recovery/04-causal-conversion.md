# E02 — Financial conversion and causal reference selection

## Objective and dependencies

Extend [exact Workshop primitives](../../../workshop/components/conversion/README.md) with independently selectable reference policies. Use C03 trades and [D12 price observations](../../../workshop/components/parsing/observations/src/normalize.rs) directly. No C04 runtime or E01 merge prerequisite.

## References

[Merge and convert](../../design/live/analytics/merge-convert.md) §§1, 3–6, [quantity and conversion](../../design/live/normalization/trade-normalization.md) §§3–5, [reference prices](../../design/live/normalization/additional-financial-observations.md) §6 and [numerics](../../design/live/numerical/numerical-representation.md) §§1–6.

## Skills

`tasks` for planning only.

## Requirements

- Inspect [Shared conversion](../../../engine/src/shared/conversion/) graph, path, reference and exact evaluation logic. Reuse compatible algorithms and cases without importing Engine into production Live or changing historical behavior. Keep selection separate from arithmetic and family-specific price semantics.
- Support direct execution-price use and explicit causal reference selection, including mark and index sources. Bind instrument and revision, currency pair, direction, denomination, contract terms, source identity, timestamp basis and precision. Preserve provenance for every selected path leg. Keep native passthrough independent.
- Define deterministic as-of selection with event time and information available at the decision boundary. Specify equal-time ordering, freshness, bounded retention, late arrivals and out-of-order queries. No future or subsequently learned price may affect an earlier decision. Validate each leg and invalidate incompatible cached ratios. Fail explicitly on unavailable references, invalid terms, overflow or inexact output.

## Acceptance criteria

- [ ] Verify independent exact expectations for spot, linear and inverse quantities, direct and inverted rates and a composed currency path. Test different target representations, incompatible instruments, stale revisions, zero prices, missing multipliers and nonterminating ratios.
- [ ] Show that appending future data or late-arriving earlier timestamps cannot change an earlier decision. Cover ties, age boundaries, missing or evicted predecessors, source changes and mixed-validity paths. Verify selected identities, timestamps and failure reasons.
- [ ] Exercise narrow typed consumers with and without reference state. Recheck C03, D02 and D12 conversion behavior. Measure selection, arithmetic and composed consumption separately.

## Out of scope

Global ordering, analytics pipelines and implicit fallback to a different price source. Apply [batch exclusions](README.md#out-of-scope).
