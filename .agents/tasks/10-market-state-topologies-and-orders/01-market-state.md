# D13 — Builder market-state composition and specialization

## Objective and dependencies

Extend [C05/C06](../../../workshop/builder/README.md) to generate concrete Rust depth executables from the [typed D10 path](../../../engine/src/live/live_depth.rs). The CLI exposes only fixed BTree. Use [D11 results](../06-normalization-integrity-and-evaluation/RESULT.md#d11-local-measurement-evidence) within measured domains. [E03](../../../workshop/components/book-analytics/README.md) is optional. No Batch 10 prerequisite.

## References

[Builder](../../design/workshop/builder/DESIGN.md) §§2–5, 8–11, [compatibility](../../design/workshop/builder/COMPATIBILITY.md), [book composition](../../design/workshop/builder/order-book-composition.md) §§1–7, [integrity](../../design/workshop/builder/depth-integrity-composition.md) §§1–5, [representations](../../design/workshop/builder/representation-specialization.md) §§1–4 and [book semantics](../../design/live/market-state/order-book.md) §§2–3, 5–12.

## Skills

`tasks` for planning only.

## Requirements

- Own Builder resolution, generation and depth declaration adapters. Derive deterministic inspectable plans from actual declarations, configuration and independently required evidence cases. Preserve incompatibility reasons, unresolved requirements and experimental status. Catalog verification alone cannot verify a composition.
- Jointly resolve [D10 routes](../../../engine/src/live/DEPTH.md), revision, native units, independent fixed or tick i64 fields, storage, traversal, change emission and consumer needs. Distinguish per-side capacity, dense grid span, occupancy and authoritative coverage. Preserve unknown liquidity outside coverage.
- Bind feed semantics, D08 sequence and checksum requirements, compatible D09 snapshot sources, budgets and generation ownership. Isolate ordinary and RPI streams. Specialize optional direct or prefix analytics to committed versions, exact denominations and query coverage. Revoke stale indexes on invalidation or replacement.
- Emit concrete types, constants, features and dependencies without runtime discovery. Preserve immutable plan, source, build and executable identities, atomic commitment, failure isolation and independent evidence reassessment on cache hits.

## Out of scope

[Batch exclusions](README.md#out-of-scope), new storage algorithms, automatic performance ranking and topology selection.

## Acceptance criteria

- [ ] Compile and run generated loopback cases covering BTree, Dense linear and bitmap, SortedVec linear and binary, all D10 JSON families and eligible Bitget and Gate SBE with text controls. Exercise independent field settings, changes on/off and analytics absent/direct/prefix.
- [ ] Compare against handwritten [D10 tests](../../../engine/src/live/tests/live_depth.rs) and independent expected states. Check snapshots, bounded observations, deltas, gaps, resets, checksum failure, stalled acquisition with heartbeat progress, invalid tails, backpressure and recovery. Match authority, generations, coverage, queries and ordered changes. No tentative state or replay differences escape.
- [ ] Reject incompatible routes, grids, capacities, units, integrity, recovery and consumer requirements before compilation. Test deterministic regeneration, changed inputs, stale evidence, concurrent builds and interrupted commitment. Recheck C06 trade generation.
