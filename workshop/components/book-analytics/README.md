# Exact book liquidity

Choose direct traversal for short, infrequent queries. Choose `Prefix` for
repeated rank and range queries on the same authoritative publication.
Both consume the i64 price and quantity specialization of the
[book stores](../books/README.md) with unit metadata and either change
setting. They leave storage, mutation and synchronization unchanged.

## Queries and units

Bind the entire D01 context, stream ID and desired quote scale with
`Binding::new`. Implement `Instrument` for the revisioned identity. Use
`u8` decimal places or a positive Decimal tick for each field. The
`decoding` feature also accepts D02 instruments, fixed fields and ticks.
The resolved storage denomination is required. Unresolved native quantities
cannot establish a quote value.

- `all` consumes one side in descending bid or ascending ask order.
- `top` counts occupied levels from the best. A request for zero is complete.
- `range` takes inclusive integer price keys. Reversed bounds are empty.
- Inspect `complete` before using a subtotal. With bounded coverage,
  a range beyond its authoritative edge can return zero and remain
  incomplete. An absent edge establishes no absence. Full coverage
  establishes absence even outside the physical dense grid.

The result includes the publication version, occupied count, quantity in
original book units and quote currency in units of 10 raised to the negative
quote scale. Keep the corresponding context with the result.

| Stored quantity | Contribution to quote value in financial units |
|---|---|
| Base | Quantity times level price |
| Quote | Quantity |
| Linear contracts | Contracts times base per contract times level price |
| Inverse contracts | Contracts times quote per contract |

Use positive [contract terms](../conversion/README.md) matching the
product. Binding precomputes factors from exact decimal coefficients.
Queries use checked i128 arithmetic and require an exact total at the
requested scale, even when individual rows are smaller than one unit.
Scales run from 0 through 28. A factor, weighted sum or intermediate
product can overflow before a representable final answer. A prefix build
requires both full side sums to fit. Direct traversal requires only the
queried subset.

## Publication ownership

Use one binding per authoritative stream. The publisher supplies its stream
ID, connection generation and a local increasing commit ordinal. Keep that
ordinal increasing on same-generation recovery, including after a native
sequence reset. D08 and D10 remain responsible for admission. Supplying
an initialized book alone cannot prove continuity.

1. For a committed publication, pass the version and borrowed book to
   `Binding::direct` or `Prefix::publish`. Use the returned handle inline.
2. On any invalidation, missed callback, unverified state or retirement,
   call `invalidate` and revoke downstream cached answers. Retain the
   generation fence. A replacement requires a fresh authoritative publication.
3. Rebuild from both complete retained sides on every publication. A missed
   change cannot be accidentally applied as a partial update. The index
   stores price keys and cumulative totals only. Failure revokes access
   before either side becomes queryable. The prior version cannot be reused.
   `last_publication` describes the last successful callback since invalidation.

The query handle borrows the originating book. Rust rejects using a previous
handle across a mutation or a new publication. Direct consumers allocate
no index, require no emitted changes and pay only for visited levels and
storage lookup. See the [five-store cases](tests/liquidity.rs) and
[Live peers](../../../engine/src/live/tests/combined/analytics.rs).

## Index selection

| Strategy | Update and query trade-off |
|---|---|
| Occupied prefix | Linear rebuild and storage in occupied depth. Constant-time top-N and logarithmic inclusive bounds. Stable under insertions and sparse price spans because each publication establishes new ranks. |
| Fenwick tree | Logarithmic point edits and range sums on a stable grid. Price addressing costs space proportional to span. Compressed ranks shift on insertion and deletion. Most attractive with frequent edits on a bounded grid and reliable change delivery. |
| Segment tree | Logarithmic edits and interval aggregation with extra internal nodes. Useful for richer nonadditive summaries. The selected quantity and weighted sums need only subtraction. |

This workload includes sparse, changing coordinates and stores with
emission disabled. Only occupied prefixes and direct traversal are
implemented. Compare complete [maintenance and query cycles](../../benchmarking/README.md#book-analytics)
for the intended read frequency.

```sh
cargo test --locked -p marketforge-book-analytics --all-features
cargo test --locked -p marketforge-live --features live-depth --test live_depth analytics::
```
