# Order Book Composition and Specialization

## 1. Selection Dimensions

Builder must jointly resolve compatible order book storage, representation, traversal, indexing and analytical implementations.

| Dimension | Candidate selection |
|---|---|
| Storage | BTree, dense array, sorted vector. |
| Price representation | Decimal, fixed-point, integer ticks. |
| Quantity representation | Numerical type, scale, quantum, denomination. |
| Level metadata | None, order count, additional required fields. |
| Input representation | Native, compact canonical, existing canonical. |
| Update semantics | Absolute, relative, snapshot replacement. |
| Traversal | Storage-native, linear, binary search, bitmap-assisted. |
| Best-price access | Derived or cached. |
| Auxiliary indexing | None, occupancy bitmap, Fenwick tree, segment tree. |
| Aggregation | Direct computation or incrementally maintained state. |
| Change emission | None, effective changes, snapshot differences. |
| Capacity | Fixed, bounded growth, dynamic. |
| Ownership | Thread-local, transferred or shared. |

Resolve these dimensions jointly rather than optimizing individual components independently.

## 2. Storage-Specific Parameters

| Implementation | Parameters |
|---|---|
| BTreeBook | Key representation, level representation, capacity policy, best-price caching. |
| DenseBook | Tick quantum, price interval, array capacity, occupancy representation, traversal policy, range policy. |
| SortedVecBook | Level representation, initial capacity, growth policy, lookup algorithm, physical ordering. |

Evaluate storage compatibility against numerical range, retained coverage, instrument metadata and resource constraints.

DenseBook capacity represents a price interval rather than occupied-level count.

## 3. Consumer-Driven Composition

Resolve required capabilities from all downstream consumers.

For example:

| Consumer requirement | Candidate composition |
|---|---|
| Best prices only | Book with direct or cached best-price access. |
| Frequent top-N queries | Efficient ordered traversal. |
| Frequent price-range aggregation | Direct traversal or auxiliary range index. |
| Fixed-range liquidity | Direct computation or incremental aggregates. |
| State reconstruction | Required mutation and synchronization capabilities. |
| Downstream change processing | Compatible effective-change emission. |

BBO-only state may replace full order book reconstruction only when the source and consumer contracts permit reduced coverage.

## 4. Static Specialization

Generate concrete compositions that:

- Consume compatible native or compact depth representations directly.
- Eliminate unnecessary quantity conversions and metadata.
- Exclude unused traversal, indexing and aggregation machinery.
- Exclude unnecessary snapshot differencing and change collection.
- Share traversal and intermediate computations across compatible consumers.
- Avoid redundant order book instances and auxiliary state.
- Maintain auxiliary indexes consistently with committed mutations.
- Preserve atomicity and required publication semantics.

Do not impose a universal order book representation, runtime dispatcher or mandatory intermediate collection.

## 5. Compatibility Constraints

Reject compositions violating:

- Required financial semantics and numerical precision.
- Price range and capacity requirements.
- Depth coverage and reconstruction semantics.
- Mandatory integrity and synchronization requirements.
- Consumer query capabilities.
- Ownership, lifetime and thread-safety constraints.
- Auxiliary state consistency.

Disabling optional integrity or analytical capabilities must not weaken mandatory reconstruction guarantees.

## 6. Performance Evaluation

Evaluate complete update-and-query workloads using Workshop conformance and benchmarking evidence.

Account for:

- Update frequency and batch sizes.
- Query frequency and requested depth.
- Price-level density and price span.
- Snapshot and recovery frequency.
- Numerical representation size.
- Auxiliary index maintenance costs.
- Memory consumption.
- End-to-end latency, tail latency and throughput.

Do not assume the fastest storage mutation produces the fastest complete pipeline.

Select compositions according to configured performance objectives and resource constraints.

## 7. Scope

This specification defines the order book composition and specialization space.

Optimization algorithms, search strategies and configuration interfaces remain deferred.
