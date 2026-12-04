# Cache-Aware Data Structures

## 1. Objective

Improve execution performance by organizing data according to actual
memory-access patterns.

Minimize cache misses, unnecessary memory accesses, pointer chasing,
cache pollution, and coherence overhead while preserving component
contracts and computational semantics.

Optimize how data is stored and accessed, not merely how it is allocated.

## 2. Memory Access Analysis

Before changing a representation, establish:

- Frequently accessed fields and records.
- Sequential, random, and repeated access patterns.
- Read and write frequency.
- Working-set size.
- Pointer-indirection depth.
- Lookup, insertion, deletion, and traversal requirements.
- Cross-thread access and ownership.

A theoretically efficient data structure may perform poorly when its
memory-access pattern conflicts with the actual workload.

Distinguish computational complexity from memory-access cost.

## 3. Contiguous & Pointer-Based Storage

Prefer contiguous storage when algorithms frequently access neighboring
elements or traverse complete populations.

~~~rust
struct OrderBook {
    levels: Vec<PriceLevel>,
}
~~~

`Vec<T>` stores its elements contiguously, but heap-backed fields within
those elements may introduce additional allocations and indirection.

| Structure | Relevant Characteristics |
|---|---|
| `Vec<T>` | Contiguous storage, efficient traversal and indexed access |
| `VecDeque<T>` | Ring-buffer storage, potentially split into two contiguous regions |
| Sorted vector | Efficient ordered traversal and binary search; costly middle insertion |
| `BTreeMap<K, V>` | Ordered sparse storage with tree traversal |
| `HashMap<K, V>` | Expected efficient keyed lookup without inherent ordering |
| Linked structure | Flexible mutation but potentially expensive pointer chasing |

Choose according to actual access patterns rather than asymptotic
complexity alone.

Do not automatically replace existing maps or trees with arrays.

## 4. Array of Structures vs Structure of Arrays

### Array of Structures — AoS

~~~rust
struct Level {
    price: i64,
    quantity: i64,
    timestamp: u64,
    flags: u32,
}

struct Book {
    levels: Vec<Level>,
}
~~~

AoS is appropriate when operations frequently access most fields of
individual records.

### Structure of Arrays — SoA

~~~rust
struct Book {
    prices: Vec<i64>,
    quantities: Vec<i64>,
    timestamps: Vec<u64>,
    flags: Vec<u32>,
}
~~~

SoA can improve locality when operations scan selected fields across
many records. It may also simplify vectorized computation.

| Access Pattern | Candidate Layout |
|---|---|
| Complete record processing | AoS |
| Bulk processing of selected fields | SoA |
| Numerical vectorization | SoA |
| Frequent insertion of complete records | AoS or hybrid |
| Mixed access patterns | Hybrid or blocked layouts |

Preserve correspondence between fields during insertion, deletion,
reordering, and failed operations.

Account for additional indexing, ownership, and synchronization costs.

Never assume SoA is universally faster.

## 5. Hot/Cold Data Separation

Separate frequently accessed computational state from infrequently
accessed metadata when doing so reduces the active working set.

~~~rust
struct HotLevel {
    price: i64,
    quantity: i64,
}

struct ColdLevelMetadata {
    last_updated: u64,
    source_id: u32,
    flags: u32,
}
~~~

Potential benefits:

- More useful records per cache line.
- Smaller active working sets.
- Reduced cache pollution.
- More efficient numerical traversal.

Preserve stable relationships between hot and cold records.

Do not introduce expensive secondary lookups or duplicate authoritative
state merely to reduce structure size.

Fields are hot or cold relative to a workload, not intrinsically.

For example, timestamps may be cold for price-level lookup but hot for
liquidity-lifetime estimation.

## 6. Dense & Sparse Indexing

Dense indexing is appropriate when keys can be mapped to a bounded,
sufficiently populated integer range.

For order books, exact tick-indexed prices may provide such a mapping.

~~~rust
struct DenseBook {
    base_tick: i64,
    quantities: Vec<i64>,
}
~~~

Illustrative indexed update:

~~~rust
fn update(
    book: &mut DenseBook,
    price_tick: i64,
    new_quantity: i64,
) -> Result<(), BookError> {
    let offset = price_tick
        .checked_sub(book.base_tick)
        .ok_or(BookError::PriceOutOfRange)?;

    let index = usize::try_from(offset)
        .map_err(|_| BookError::PriceOutOfRange)?;

    let quantity = book.quantities
        .get_mut(index)
        .ok_or(BookError::PriceOutOfRange)?;

    *quantity = new_quantity;
    Ok(())
}
~~~

This illustrates checked indexing only. A complete order-book
implementation must additionally satisfy its quantity, side, ordering,
integrity, and reconstruction contracts.

### Selection Criteria

| Property | Dense Storage | Sparse Storage |
|---|---|---|
| Key population | Bounded and relatively dense | Sparse or unpredictable |
| Keyed lookup | Direct indexing | Tree or hash lookup |
| Memory consumption | Depends on represented range | Primarily depends on populated entries |
| Price movement | Requires explicit range handling | Naturally accommodates changing keys |
| Ordered traversal | Efficient within occupied ranges | Depends on selected structure |
| Best-price lookup | Requires supporting logic | Naturally supported by ordered structures |

For dense storage, define:

- Exact tick conversion and instrument constraints.
- Supported price range.
- Representation of empty and occupied levels.
- Out-of-range behavior.
- Range relocation or expansion policy, if supported.
- Best bid/ask maintenance.
- Capacity and recovery behavior.

Use checked arithmetic when deriving offsets and storage dimensions.

Do not introduce lossy price conversion to enable integer indexing.

Consider hybrid layouts when dense storage is efficient near the touch
but inappropriate for distant or sparsely populated prices.

## 7. Representation Size & Alignment

Inspect actual Rust type size and alignment rather than estimating
structure memory consumption from field sizes alone.

~~~rust
use std::mem::{align_of, size_of};

println!("Size: {}", size_of::<Level>());
println!("Alignment: {}", align_of::<Level>());
~~~

Consider:

- Field padding and alignment.
- Pointer and ownership overhead.
- Collection metadata.
- Optional-field representation.
- Nested heap-backed allocations.
- Cache-line and page boundaries.

Rust's default representation does not guarantee declaration-order
field layout.

Use explicit representation attributes only when required by an
established layout, interoperability, or measured performance need.

Avoid `#[repr(packed)]` as a general memory optimization.

Do not create invalid unaligned references or compromise numerical
precision to reduce representation size.

## 8. Cache-Line Alignment & False Sharing

False sharing occurs when independent threads repeatedly modify values
located within the same cache line, causing coherence traffic.

Potential mitigation includes:

- Thread-local state.
- Reduced shared writes.
- Deferred aggregation.
- Separation of frequently modified fields.
- Explicit cache-line alignment or padding.

Illustrative alignment:

~~~rust
#[repr(align(64))]
struct AlignedCounter {
    value: std::sync::atomic::AtomicU64,
}
~~~

Many x86-64 systems use 64-byte cache lines, but verify the target
hardware before relying on this assumption.

Alignment may increase object size, memory consumption, and working-set
pressure.

Do not add padding indiscriminately.

Prefer eliminating unnecessary shared mutation before optimizing its
memory layout.

Preserve required atomicity and synchronization semantics. Padding does
not independently establish thread safety.

## 9. Cache-Aware Traversal

Organize traversal according to how the algorithm consumes data.

- Prefer predictable, contiguous access where practical.
- Avoid repeatedly scanning unrelated records.
- Minimize unnecessary pointer dereferences.
- Consider blocked processing for large working sets.
- Keep frequently interacting values close together where beneficial.
- Avoid constructing temporary index collections unnecessarily.
- Distinguish sequential traversal from random lookup workloads.

Consider hardware prefetch behavior and vectorization opportunities,
but do not introduce manual prefetching or SIMD solely on theoretical
performance expectations.

Reducing the number of accessed records may provide greater benefits
than optimizing traversal of the entire population.

## 10. Order-Book Representations

Candidate implementations include:

- Ordered sparse books.
- Sorted contiguous books.
- Dense tick-indexed books.
- Hybrid dense/sparse books.
- Compact level representations.
- Hot/cold level metadata.
- Auxiliary best-price or occupancy indexes.

Evaluate representations against actual exchange depth, price ranges,
instrument tick sizes, insertion/deletion patterns, and update frequency.

Preserve:

- Exact price and quantity semantics.
- Snapshot initialization.
- Absolute and relative update behavior.
- Level insertion and removal.
- Bid/ask ordering.
- Sequence and reconstruction guarantees.
- State invalidation and recovery.

Auxiliary indexes must remain consistent with authoritative book state.

Do not assume that fast indexed lookup also establishes fast best-price
discovery or efficient ordered traversal.

## 11. Feature & Numerical State

For feature calculations, consider:

- Contiguous numerical state.
- Compact rolling-window representations.
- AoS or SoA based on the calculation's access pattern.
- Locality between frequently interacting values.
- Separation of computational state from diagnostic metadata.
- Reduced pointer indirection.

A feature scanning quantities across many levels may benefit from SoA,
while a feature processing complete level events may prefer AoS.

Storage optimization must preserve the mathematical definition,
observation population, temporal semantics, and numerical behavior.

Changes that eliminate redundant computation are separate algorithmic
optimizations.

## 12. Component Integration

Multiple validated implementations may satisfy the same component contract.

~~~text
Order-book contract
        |
        +-- Ordered sparse implementation
        +-- Dense implementation
        +-- Hybrid implementation
        |
        v
Conformance verification
        |
        v
Performance comparison
~~~

Where supported by existing Workshop architecture, implementation
selection may occur during static pipeline construction.

Do not introduce runtime dispatch, new component abstractions, or
representation-conversion layers solely to enable an optimization.

Evaluate representation costs across component boundaries, not only
inside an isolated component.

A locally faster representation may create additional conversion,
copying, or synchronization costs elsewhere in the pipeline.

## 13. Verification & Profiling

Establish behavioral equivalence before comparing performance.

| Category | Relevant Measurements |
|---|---|
| CPU | Cycles and instructions per event |
| Cache | References, misses, miss rate |
| Memory | Type size, working-set size, peak consumption |
| Coherence | Cross-thread cache-line contention |
| Latency | p50, p99, p99.9, maximum observed |
| Throughput | Events or operations per second |

Illustrative Linux profiling:

~~~bash
perf stat \
    -e cycles,instructions,cache-references,cache-misses \
    -- ./target/release/marketforge-benchmark
~~~

The executable name is illustrative.

Inspect hardware-counter availability with `perf list`. Counter support,
interpretation, and access permissions depend on the target environment.

Where supported, use more specific counters or `perf c2c` to investigate
cache-level behavior and coherence contention.

Benchmark:

- Identical input workloads and computational guarantees.
- Comparable release build configurations.
- Representative instruments and order-book populations.
- Small and large working sets.
- Sequential and random access patterns.
- Insertions, deletions, and price-range changes.
- Normal and burst traffic.
- Initialization, steady-state operation, and recovery where relevant.

Record hardware, compiler configuration, workload identity, and
measurement conditions.

Avoid concurrent workloads that materially distort measurements.

A lower cache-miss count does not independently establish a faster
implementation. Evaluate absolute misses, instructions, memory usage,
latency, and throughput together.

For autotuning, compare only implementations satisfying equivalent
semantic and correctness requirements. Do not introduce tuning
infrastructure unless explicitly authorized.

Follow mandatory testing requirements.

## 14. References

- Rust type layout: https://doc.rust-lang.org/reference/type-layout.html
- Rust `Vec`: https://doc.rust-lang.org/std/vec/struct.Vec.html
- Rust `VecDeque`: https://doc.rust-lang.org/std/collections/struct.VecDeque.html
- Rust `BTreeMap`: https://doc.rust-lang.org/std/collections/struct.BTreeMap.html
- Rust `HashMap`: https://doc.rust-lang.org/std/collections/struct.HashMap.html
- Linux performance tooling: https://perf.wiki.kernel.org/

## Core Principle

Choose representations according to actual access patterns, working-set
size, computational requirements, and measured behavior.

Minimize unnecessary memory traffic without compromising financial
semantics, state validity, or architectural consistency.
