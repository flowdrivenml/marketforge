# D12 — Additional financial observations

## Objective and dependencies

Decode public liquidation, BBO, ticker, funding, open-interest, mark and index observations. Start with B06 and [C01](../../../workshop/components/numerical/README.md). Reuse [B04 classification](../../../workshop/components/connectivity/subscription/README.md#classification) and D02 field handling. Coordinate shared conversions with C03 per [batch plan](README.md#shared-constraints).

## References

[Additional observations](../../design/live/normalization/additional-financial-observations.md) §§1–10, [financial representations](../../design/live/normalization/canonical-representations.md) §§4–6, [native decoding](../../design/live/parsing/native-decoding.md) §§0–8 and [liquidation constraints](../../design/live/integrity/trade-liquidation-integrity.md) §§3, 5–6.

## Skills

`tasks` for planning only.

## Requirements

- Inventory applicable public WS and REST variants across Binance, Bitget, Bybit, Gate and OKX by market and family. Reuse captured JSON and eligible pinned SBE, including Gate USDT templates 1 and 9 and compatible Bitget depth-one observations. Preserve per-record exponents, symbols and ordering within multi-observation frames.
- Prioritize missing liquidation samples across all five venues, sparse statistics and uncovered REST responses. Use the [B06 runner](../../../workshop/fixtures/README.md) in fresh external directories. Add only necessary public routes or bounded sampling settings. Respect venue limits, shared budgets and access refusals. Retain original bytes and provenance independently of decoding.
- Provide compact family-specific representations, independent field selection and native, separated and fused paths. Share extraction for combined feeds. Preserve actual instrument scope, event and observation times, sampling, aggregation, reporting bounds and units.
- Distinguish liquidation order side from position direction and order, execution and bankruptcy prices. Preserve funding sign, rate units, classification, interval and settlement identity. Keep open interest distinct from volume. Validate units and reference inputs for conversions. Mark and index prices need their own precision rules.
- Keep BBO independent of L2. Handle missing sides, replacement and patches. Retain ticker windows and turnover units. Maintain only required state, distinguishing absent, unchanged, unavailable and zero. Apply applicable identity, ordering and freshness checks.

## Acceptance criteria

- [ ] Deliver a per-family coverage matrix with specification and schema pins, attempted routes, fixture references and gaps. Verify independent financial expectations for every observed shape. Keep silent, restricted and synthetic-only variants unverified.
- [ ] Test multi-symbol and nested messages, sampled liquidation scope, changing funding intervals, partial updates, missing baselines, precision and conversion failures, controls, malformed frames and late errors. Verify atomic publication and equivalent promised fields across compositions.
- [ ] Demonstrate independent offline Live consumers and preloaded workloads, including BBO without a book and ticker projections without unused families. Exclude options, private feeds, C07 integrity infrastructure and downstream analytics.
