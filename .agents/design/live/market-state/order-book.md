# L2 Order Book

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Market state |
| Family | L2 order book |
| Responsibility | Maintain price-aggregated resting liquidity. |
| State ownership | One independent order book instance. |
| Implementations | BTree, dense array, sorted vector. |

Preserve existing `BookStore` and dependent components under `engine/src/shared/domain/book/`.

Use existing `BookStore` as a correctness reference within its supported semantics.

Develop new implementations within `workshop/components`. Define reusable capability-specific contracts within `workshop/sdk`.

Do not migrate or modify existing historical consumers.

BBO state is a separate, reduced-information component family, not an interchangeable full-depth order book implementation.

## 2. Common Capabilities

Define independently consumable SDK contracts for:

- Snapshot initialization and replacement.
- Absolute level updates.
- Relative level updates where supported.
- Atomic batch application.
- Exact-price lookup.
- Best bid/ask lookup.
- Ordered level traversal.
- Top-N traversal.
- Price-range traversal.
- Optional change emission.
- State clearing and initialization status.

Do not require every implementation to support every capability.

Do not expose concrete storage containers through common SDK contracts.

Use associated types and generic interfaces to preserve implementation-specific numerical representations, ownership and traversal mechanisms.

## 3. Representation Parameters

| Parameter | Alternatives |
|---|---|
| Price | Decimal, fixed-point, integer ticks. |
| Quantity | Compatible exact numerical representations. |
| Denomination | Native, base, quote, contracts. |
| Level metadata | None, order count, additional required fields. |
| Input representation | Native, compact canonical, existing canonical. |
| Operation | Absolute or relative. |
| Change emission | Disabled, effective changes, snapshot differences. |
| Capacity policy | Fixed, bounded growth, dynamic. |

Select parameters independently wherever compatibility permits.

Store only required quantity denominations and metadata.

Use zero-sized types for statically excluded metadata and policies.

Do not mandate conversion into `Decimal` or existing canonical structures.

## 4. Storage Implementations

### 4.1 BTreeBook

Use separate bid and ask `BTreeMap<P, L>` instances as the initial general-purpose sparse implementation.

| Parameter | Alternatives |
|---|---|
| Price key | Compatible exactly ordered numerical representation. |
| Level value | Selected quantity and metadata representation. |
| Best-price access | Tree extremity or maintained cache. |
| Capacity | Dynamic or explicitly bounded. |
| Change emission | Independently selectable. |

Support logarithmic price lookup, insertion and removal.

Traverse bids in descending price order and asks in ascending price order.

Use tree-native range traversal.

Avoid redundant lookups and cloning during mutation where possible.

Use standard library BTreeMap initially. Custom tree implementations remain optional.

### 4.2 DenseBook

Use separate tick-indexed contiguous arrays for bids and asks.

Represent price implicitly:

    index = price_ticks - minimum_price_ticks

    price_ticks = minimum_price_ticks + index

Array capacity describes the covered price interval, not the number of occupied levels.

For example:

    Price:     100.00  100.01  100.02  100.03
    Quantity:       3       8       0       5

An absolute update at 100.02 directly addresses index 2.

| Parameter | Alternatives |
|---|---|
| Quantity storage | Compatible exact numerical representation. |
| Minimum price tick | Initialization-time or compile-time parameter. |
| Maximum price tick | Initialization-time or compile-time parameter. |
| Occupancy representation | Zero quantity or explicit occupancy index. |
| Traversal | Linear scanning or bitmap-assisted traversal. |
| Best-price access | Search or maintained cache. |
| Range policy | Fixed initially; expansion or repositioning as alternatives. |

Requirements:

- Provide constant-time level lookup and mutation within the allocated range.
- Preallocate storage and avoid allocation during ordinary in-range mutation.
- Validate tick alignment, index arithmetic and capacity.
- Handle out-of-range updates explicitly.
- Never silently discard occupied levels during expansion or repositioning.
- Preserve exact price reconstruction.
- Permit direct access to contiguous quantities without materializing price-level records.

Implement linear traversal as the baseline and bitmap-assisted traversal as an independently selectable alternative.

DenseBook memory consumption depends on the covered price span and tick size.

### 4.3 SortedVecBook

Use separate contiguous sorted vectors of price-level records.

| Parameter | Alternatives |
|---|---|
| Price | Compatible exactly ordered representation. |
| Quantity | Selected numerical representation. |
| Level metadata | Statically selectable. |
| Lookup | Linear or binary search. |
| Capacity | Preallocated fixed or expandable capacity. |
| Ordering | Implementation-specific physical ordering. |

Preserve logical best-to-worst traversal regardless of physical ordering.

Use contiguous slices for compatible consumers.

Support direct extremity access for best prices.

Insertion and deletion may require shifting elements.

Evaluate particularly for shallow books, small batches and traversal-intensive workloads.

Do not assume binary search is faster than linear search for small books.

## 5. Update Semantics

| Operation | Required behavior |
|---|---|
| Snapshot | Replace authoritative state within declared coverage. |
| Absolute update | Set the resulting quantity at a price level. |
| Relative update | Apply a quantity change to existing state. |
| Bounded observation | Maintain only the coverage established by the source protocol. |

Absolute zero quantity deletes a level.

Relative zero quantity represents no change.

Relative updates require checked arithmetic and must not produce negative resting quantities. Signed update representations may differ from stored quantity representations.

Implement relative updates where required by selected feed contracts.

Preserve initialization requirements, source ordering and duplicate-level semantics.

Atomic batch implementations must leave authoritative state unchanged when a batch is rejected.

Do not require snapshot differencing or change collection when consumers only require resulting state.

Do not truncate arbitrary incremental feeds to top-N levels unless the resulting coverage is contractually valid.

## 6. Traversal

Traversal is primarily a storage-owned SDK capability, not a mandatory standalone component.

| Capability | BTreeBook | DenseBook | SortedVecBook |
|---|---|---|---|
| Best-to-worst | Ordered iterator | Index traversal | Contiguous traversal |
| Top-N | First N occupied entries | Occupied-index search | First N entries |
| Price range | Tree range | Index interval | Search and slice |
| Exact lookup | Tree search | Direct indexing | Linear or binary search |

Allow independently selectable traversal policies where meaningful.

Use concrete iterators, borrowed slices or specialized visitors.

Do not impose boxed iterators, dynamic dispatch or intermediate collections.

Allow consumers to exploit storage-specific properties directly where compatible with their contracts.

## 7. Auxiliary Indexes

Auxiliary indexing is independently selectable.

| Capability | Purpose |
|---|---|
| Occupancy bitmap | Skip unoccupied price intervals. |
| Best-price cache | Avoid repeated best-level discovery. |
| Prefix sums | Accelerate cumulative quantity queries. |
| Fenwick tree | Incremental range aggregation. |
| Segment tree | Incremental hierarchical aggregation. |
| Fixed-range aggregates | Maintain selected liquidity aggregates incrementally. |

Occupancy and best-price policies may be internal storage specializations.

Independent auxiliary indexes must consume committed state changes and remain consistent with snapshot replacement, deletion, invalidation and reconstruction.

Do not impose index maintenance overhead when no consumer requires it.

Implement additional aggregation indexes when required by concrete analytical workloads.

## 8. Analytics Compatibility

Keep analytical algorithms independently selectable from storage implementations.

Support direct traversal and incrementally maintained analytical state.

Applicable computations include:

- Cumulative depth.
- Order book imbalance.
- Liquidity within price ranges.
- Executable quantity.
- Estimated execution price.
- Notional depth.
- Depth distributions.

Do not require conversion into a universal order book representation before computation.

Do not embed financial analytics into mandatory storage operations.

## 9. Integrity and Lifecycle

Separate book storage from:

- Exchange-specific sequence continuity.
- Checksum verification.
- Snapshot synchronization.
- Connection and reconstruction generations.
- Recovery coordination.
- Publication and downstream delivery.

Preserve mandatory storage invariants independently of optional integrity verification.

Expose sufficient capabilities for integrity and recovery components to maintain authoritative state.

Do not impose exchange-specific protocol dependencies on generic storage implementations.

## 10. Execution and Ownership

Do not impose unconditional `Send`, `Sync` or `'static` bounds.

Support thread-local mutation without mandatory synchronization.

Allow compatible ownership transfer and shared access according to selected execution topology.

Do not introduce mandatory locks, atomic reference counting, queues or background tasks.

## 11. Verification

Establish shared contract-specific conformance suites across compatible implementations.

Verify:

- Snapshot initialization and replacement.
- Absolute insertion, replacement and deletion.
- Relative arithmetic where supported.
- Atomic rejection of invalid batches.
- Duplicate and unchanged update handling.
- Best-price changes following deletion.
- Ordered, top-N and range traversal.
- Empty books and initialization transitions.
- Numerical boundaries and overflow.
- Capacity and out-of-range behavior.
- Auxiliary index consistency where implemented.
- Equivalent resulting state across compatible implementations.

Use existing BookStore and independently established expected states as correctness references.

Reuse authentic exchange fixtures and synthetic boundary cases.

## 12. Benchmarking

Benchmark equivalent financial contracts and retained coverage.

Evaluate:

- Single-level mutation.
- Batched mutation.
- Snapshot replacement.
- Snapshot differencing.
- Best-price queries.
- Top-N and price-range traversal.
- Mixed update-and-query workloads.
- Sparse and dense price distributions.
- Different numerical widths and book sizes.
- Allocation frequency and retained memory.
- Latency, tail latency and throughput.

Measure optional indexing and caching costs during both mutation and querying.

Do not assume constant-time mutation establishes superior end-to-end performance.

## 13. Implementation Priorities

1. Generic BTreeBook.
2. DenseBook with preallocated arrays and linear traversal.
3. DenseBook with occupancy bitmap and optional best-price caching.
4. SortedVecBook with linear and binary lookup alternatives.
5. Shared conformance and comparative benchmarks.
6. Additional storage and auxiliary indexing implementations where justified.

Establish concrete SDK contracts through representative implementations.

Avoid premature universal abstractions and independently maintained structures for every parameter combination.
