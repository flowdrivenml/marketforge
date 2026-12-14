# D04 — DenseBook

## Objective and dependencies

Build a fixed-range tick-indexed L2 store from D01 alone. Own the DenseBook component and focused tests under `workshop/components/`.

## References

[Order book](../../design/live/market-state/order-book.md) §4.2 and [common book requirements](README.md#book-requirements).

## Skills

`tasks` for planning only.

## Requirements

Preallocate separate contiguous side arrays and required scratch/index space. Check inclusive tick span, size and offsets before allocation or access. Reconstruct prices exactly. Provide constant-time in-range slot access and ordinary mutation, contiguous quantity access and independently selectable linear and occupancy-bitmap traversal. Keep physical span separate from authoritative coverage. Reject out-of-range mutations explicitly. No resizing or recentering.

## Acceptance criteria

- [ ] Test invalid bounds, arithmetic overflow, off-grid prices, edge ticks, single-slot spans, sparse gaps, word boundaries and unused bitmap tail bits. Reject a late out-of-range row without any state change.
- [ ] Show both policies return identical results through insertion, last-bit deletion, snapshot replacement and clear. Verify bitmap consistency and measure zero allocations for ordinary preallocated in-range updates after initialization. Run common checks for both policies.
