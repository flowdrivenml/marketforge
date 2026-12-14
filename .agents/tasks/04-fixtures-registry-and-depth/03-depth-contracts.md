# D01 — Depth representations and order-book SDK contracts

## Objective and dependencies

Define L2 semantics, compact representations and independent SDK capabilities using [C01 exact fields](../../../workshop/components/numerical/README.md) and B03 feed semantics. Compare [Shared BookStore](../../../engine/src/shared/domain/book/), [relative updates](../../../engine/src/shared/formats/depth/relative.rs) and existing canonical types within their actual domains. Preserve historical behavior. No capture, Registry or database prerequisite.

## References

- [Order book](../../design/live/market-state/order-book.md) §§1–3, 5–6, 9–11, [canonical representations](../../design/live/normalization/canonical-representations.md) §§1, 3, 5–6 and [depth normalization](../../design/live/normalization/depth-normalization.md) §§2–6.
- [Numerical representation](../../design/live/numerical/numerical-representation.md) §§1–3, 5, [depth integrity](../../design/live/integrity/depth-integrity.md) §§2–5 for metadata needs only and [SDK](../../design/workshop/sdk/DESIGN.md) §§2–4, 7–9, 12.

## Skills

`tasks` for planning only.

## Requirements

- Keep interaction types and capability traits in SDK Core and concrete representations under `workshop/components/`. C01 integer outputs carry no scale or tick context and currently lack ordering traits. Demonstrate exact ordering within compatible field configurations without assuming raw units are comparable across them.
- Specify traceable semantics for snapshot replacement within declared coverage, bounded observations, absolute sets and signed relative deltas. Absolute zero deletes. Relative zero leaves state unchanged. Require checked arithmetic, nonnegative resting quantities and explicit initialization, missing-level, duplicate and ordering rules. Never infer full depth from top-N or treat BBO as a full book.
- Preserve atomic message boundaries and source order across sides. Support borrowed, owned and reusable buffers, split sides where valid and flat ordered batches otherwise. Carry common identity, operation, coverage, timestamps, sequence ranges/previous IDs and required checksum inputs once per batch. Distinguish absent metadata from zero and reconstruction requirements from optional checks.
- Select exact ordered price, resting quantity, signed delta, denomination and optional level metadata independently where compatible. Preserve scale, tick and instrument context. Avoid mandatory Decimal conversion, per-level duplication or a second canonical financial model.
- Separate initialization, clear/status, atomic mutation, exact and best lookup, ordered, top-N and range traversal and optional change emission. Define range boundaries, rejection and capacity semantics. Rejected batches leave state, metadata and visible changes untouched. Use static borrowed interfaces without exposing containers, forcing allocation, locking or blanket thread bounds.

## Acceptance criteria

- [ ] Use independent expected states and test-only adapters or probes. Check replacement, empty and bounded coverage, insert/delete, relative zero, underflow, overflow, duplicates and a late invalid entry with no partial effects. Compare supported absolute cases with Shared and document differences.
- [ ] Demonstrate best-to-worst bids descending and asks ascending, best deletion, empty results, range edges and top-N without changing retained coverage. Preserve sequence and cross-side order through borrowed and reused batches.
- [ ] Compile a static consumer with distinct C01 price/quantity combinations and optional counts. Show a narrow consumer requires only its capabilities and reject unsupported operations or invalid borrows in compile tests. Verify SDK isolation and affected Shared regressions.

## Out of scope

D02 onward, including native decoding, normalization pipelines, new book storage, full shared suites, benchmark workloads, synchronization, recovery and analytics.
