# D05 — SortedVecBook

## Objective and dependencies

Build a contiguous sorted L2 store from D01 alone. Own the SortedVecBook component and focused tests under `workshop/components/`.

## References

[Order book](../../design/live/market-state/order-book.md) §4.3 and [common book requirements](README.md#book-requirements).

## Skills

`tasks` for planning only.

## Requirements

Maintain separate sorted vectors with independently selectable linear or binary lookup. Preserve unique price keys during shifts. Expose direct best extremities and borrowed slices where compatible. Declare fixed or expandable capacity behavior and validate batch effects before publication. Keep logical side ordering independent of physical layout.

## Acceptance criteria

- [ ] Exercise head, middle and tail mutations, missing-key insertion points, best deletion, replacements, empty and full vectors, capacity transitions and rejected mixed batches. Verify sortedness and metadata alignment after shifts.
- [ ] Run identical traces against both search policies including shallow books and traversal-heavy cases. Verify slice lifetimes and equality of state, changes and reads. Run common checks without presuming a faster policy.
