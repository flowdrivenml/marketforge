# E03 — Book traversal, auxiliary indexing and analytics

## Objective and dependencies

Start from [D01 capabilities](../../../workshop/sdk/src/depth.rs) and [D03 BTreeBook](../../../workshop/components/books/README.md). Use existing dense and sorted-vector policies, [D10 publications](../../../engine/src/live/DEPTH.md) and [exact conversion](../../../workshop/components/conversion/README.md) where applicable.

## References

[Order books](../../design/live/market-state/order-book.md) §§2–3, 5–12, [index compatibility](../../design/workshop/builder/order-book-composition.md) §§2–6, [numerics](../../design/live/numerical/numerical-representation.md) §§1–3, 5–6 and [benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§3–10.

## Skills

`tasks` for planning only.

## Requirements

- Keep traversal storage-owned. Compose independently selected concrete iterators, ranges and top-N queries with cumulative quantity, notional and price-range analytics. Specify side order, bounds, occupied ranks, denomination and completeness. Preserve unknown liquidity outside coverage and reject incompatible contexts, overflow and inexact arithmetic.
- Provide direct traversal and a workload-justified indexed path. Evaluate prefix sums, Fenwick and segment trees against update frequency, coordinate stability, memory and query mix. Explain omissions. Avoid mandatory indexing, change emission, boxed traversal or a common copied book.
- Bind indexes to instrument revision, numerical context, stream, generation and committed version. Apply complete committed changes atomically. Rebuild on replacement or successful recovery. Revoke on invalidation, missed changes or lost authority. Failed maintenance must leave no stale result accessible. Support stores without change emission through compatible direct or rebuild paths.

## Out of scope

New book storage algorithms, exchange recovery policy changes, Builder specialization and [batch exclusions](README.md#out-of-scope).

## Acceptance criteria

- [ ] Compare direct and indexed answers against independently calculated exact states across compatible BTree, dense and vector policies. Cover empty and sparse sides, boundaries, deletions, simultaneous edits, scale and contract mismatches, overflow and partial coverage.
- [ ] Exercise D10 replacement, rejection, gap, unverified state, reconnect and recovery. No tentative replay, mixed versions or cross-stream results. Verify disabled indexes allocate and maintain no auxiliary state.
- [ ] Reuse [book workloads](../../../workshop/benchmarking/README.md#book-workloads) and B10. Vary depth, span, occupancy, query width and read/write mix. Compare equivalent guarantees including validated updates and maintenance. Separate build/rebuild, query and mixed costs. Report latency, throughput, memory, allocations, uncertainty and applicable domains.
