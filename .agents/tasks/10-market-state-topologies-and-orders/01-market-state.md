# D13 — Builder market-state composition and specialization

## Objective and dependencies

Extend [C05/C06](../../../workshop/builder/README.md) to generate concrete Rust depth executables from the [typed D10 path](../../../engine/src/live/live_depth.rs). The CLI exposes only fixed BTree. Use [D11 results](../06-normalization-integrity-and-evaluation/RESULT.md#d11-local-measurement-evidence) within measured domains. [E03](../../../workshop/components/book-analytics/README.md) is optional. Apply the [shared prerequisites](README.md#tasks-and-ownership). No dependency on E07 or G03.

## References

[Builder](../../design/workshop/builder/DESIGN.md) §§2–5, 8–11, [compatibility](../../design/workshop/builder/COMPATIBILITY.md), [book composition](../../design/workshop/builder/order-book-composition.md) §§1–7, [integrity](../../design/workshop/builder/depth-integrity-composition.md) §§1–5, [representations](../../design/workshop/builder/representation-specialization.md) §§1–4 and [book semantics](../../design/live/market-state/order-book.md) §§2–3, 5–12.

## Skills

`tasks` for planning and revision only.

## Requirements

- Own Builder resolution, generation and depth declaration adapters. Derive deterministic inspectable plans from actual declarations, configuration and independently required evidence cases. Preserve incompatibility reasons, unresolved requirements and experimental status. Catalog verification alone cannot verify a composition.
- Extract only the D10 configuration validation and specialization boundaries needed to share route semantics. The [Live manifest](../../../engine/src/live/Cargo.toml) currently couples `live-depth` to recovery and HTTP. Generate WS-only paths without either dependency. Observation-only routes retain native validation without reconstruction, book allocation or analytics.
- Jointly resolve [D10 routes](../../../engine/src/live/DEPTH.md), revision, native units, independent fixed or tick i64 fields, storage, traversal, change emission and consumer needs. Distinguish per-side capacity, dense grid span, occupancy and authoritative coverage. Preserve unknown liquidity outside coverage.
- Bind feed semantics, D08 sequence and checksum requirements, compatible D09 snapshot sources, budgets and generation ownership. Isolate ordinary and RPI streams. Specialize optional direct or prefix analytics to committed versions, exact denominations and query coverage. Bind prefix state to stream, generation and a local publication ordinal increasing across same-generation recovery and native sequence resets. Revoke indexes and cached answers synchronously on invalidation, unverified state, failed maintenance, replacement or retirement. Expose only successfully maintained authoritative versions.
- Emit concrete types, constants, features and dependencies without runtime discovery. Preserve immutable plan, source, build and executable identities, atomic commitment, failure isolation and independent evidence reassessment on cache hits.

## Out of scope

[Batch exclusions](README.md#out-of-scope), new storage algorithms, automatic performance ranking and topology selection.

## Acceptance criteria

- [ ] Compile and run generated loopback cases covering BTree, Dense linear and bitmap, SortedVec linear and binary, all D10 JSON families and eligible Bitget and Gate SBE with text controls. Exercise independent field settings, changes on/off and analytics absent/direct/prefix.
- [ ] Compare against handwritten [D10 tests](../../../engine/src/live/tests/live_depth.rs) and independent expected states. Check snapshots, bounded observations, deltas, gaps, resets, checksum failure, stalled acquisition with heartbeat progress, invalid tails, backpressure and recovery. Match authority, generations, coverage, queries and ordered changes. No tentative state or replay differences escape.
- [ ] Reject incompatible routes, grids, capacities, units, unresolved quantity denominations, observation-only analytics, integrity, recovery and consumer requirements before compilation. Test deterministic regeneration, changed inputs, stale evidence, concurrent builds and interrupted commitment. Recheck C06 trade generation.
- [ ] With database and catalog, retain evidence UUIDs and veto exact current failures before and after registration on fresh builds and cache reuse. Add a failure after successful compilation. Unlinked passes cannot verify a selection. Missing or stale evidence leaves requirements unresolved. Unrelated failures do not veto.
- [ ] Inspect generated normal/build graphs, optimized code and allocation traces for WS-only and observation-only selections and disabled change emission, analytics and synchronization. Show absent optional work and storage against enabled controls while retaining required protocol clocks, validation and fencing.
- [ ] Compare generated prefix answers with direct traversal through same-generation recovery and sequence resets. Assert rising local ordinals, synchronous revocation for each failure or retirement path and no stale or replay publication. Repeat Gate null-side, Bitget sequence and D09 cooperative drain regressions.
