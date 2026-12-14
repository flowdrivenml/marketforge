# D03 — Generic BTreeBook

## Objective and dependencies

Build the general sparse L2 store from D01 alone. Own the BTreeBook component and focused tests under `workshop/components/`.

## References

[Order book](../../design/live/market-state/order-book.md) §4.1 and [common book requirements](README.md#book-requirements).

## Skills

`tasks` for planning only.

## Requirements

Use separate standard `BTreeMap` instances per side with exactly ordered keys and selectable level values. Support sparse unbounded growth subject to resource limits or declared capacity. Use logarithmic tree operations, extremities and native ranges. Avoid full-tree cloning for ordinary updates and exposing containers through SDK contracts.

## Acceptance criteria

- [ ] Exercise sparse, widely separated keys and equal prices across sides. Verify insert, replace, best deletion, missing keys, reversed ranges and empty replacement with independent exact price and quantity choices.
- [ ] Prove late invalid updates leave both trees and optional output unchanged. Run common checks with a standalone static consumer, including Shared comparisons where valid. No custom tree or dependency on other stores.
