---
name: marketforge-cache-aware-structures
description: Optimize Rust data structures for CPU cache locality, efficient memory access, and reduced cache misses. Use only when explicitly requested to investigate or optimize cache performance in MarketForge components.
---

# MarketForge — Cache-Aware Data Structures

## Objective

Improve execution performance by organizing data to minimize cache misses, unnecessary memory accesses, pointer chasing, and cache-coherence overhead.

Prioritize CPU cache locality while preserving correctness, maintainability, and established component contracts.

**Principle:** Optimize how data is stored and accessed, not merely how memory is allocated.

## 1. Scope

This skill covers:

- Cache-aware data structures.
- Memory layout optimization.
- Contiguous storage.
- Array of Structures (AoS) vs Structure of Arrays (SoA).
- Dense and sparse indexing.
- Hot/cold data separation.
- Cache-line alignment.
- False-sharing prevention.
- Pointer-indirection reduction.
- Cache-aware traversal.
- Data-oriented design.
- Cache profiling and benchmarking.

### Related Skills

- **Preallocation:** Allocation timing, buffer reuse, borrowing, capacity management.
- **Incremental Algorithms:** Avoiding redundant computation and full-state recalculation.
- **Static Pipelines:** Component wiring, dispatch, and thread topology.

Do not duplicate their responsibilities.

## 2. Activation Policy

Apply this skill only when:

1. Cache optimization is explicitly requested.
2. Profiling identifies memory access as a meaningful bottleneck.
3. Alternative data layouts are being evaluated.
4. A latency-sensitive component requires cache-aware design.

Do not automatically redesign working structures.

Do not introduce complexity solely because an alternative appears theoretically faster.

## 3. Core Rules

1. Prefer memory layouts matching actual access patterns.
2. Minimize unnecessary pointer indirection.
3. Favor contiguous storage where beneficial.
4. Avoid traversing unrelated data.
5. Separate frequently accessed fields from rarely accessed metadata when justified.
6. Minimize cache-line contention between threads.
7. Consider dense indexing only when the key space permits it.
8. Preserve component interfaces and computational semantics.
9. Prefer safe Rust and standard collections.
10. Avoid custom memory layouts without benchmark evidence.
11. Measure cache behavior before and after changes.
12. Reject optimizations that degrade correctness or meaningful performance metrics.

## 4. Cache-Aware Storage

### Contiguous Storage

Prefer contiguous collections when algorithms frequently access neighboring elements.

```rust
struct OrderBook {
    levels: Vec<PriceLevel>,
}
```

A `Vec<T>` stores its elements contiguously.

This can improve spatial locality when processing neighboring price levels.

However, contiguous storage alone does not guarantee efficient access.

A linear search over thousands of elements may remain expensive.

### Pointer-Based Storage

Structures involving multiple allocations or pointer dereferences may increase cache misses.

Examples include:

- Linked lists.
- Pointer-heavy trees.
- Nested heap allocations.
- Large collections of boxed objects.

Do not automatically replace these structures.

Their performance depends on access patterns, dataset size, and algorithmic complexity.

## 5. Array of Structures vs Structure of Arrays

### Array of Structures (AoS)

```rust
struct Level {
    price: i64,
    quantity: i64,
    timestamp: u64,
    flags: u32,
}

struct Book {
    levels: Vec<Level>,
}
```

Useful when operations frequently access most fields of individual levels.

### Structure of Arrays (SoA)

```rust
struct Book {
    prices: Vec<i64>,
    quantities: Vec<i64>,
    timestamps: Vec<u64>,
    flags: Vec<u32>,
}
```

Useful when operations primarily scan one or two fields across many levels.

### Selection Rules

- Prefer AoS when processing complete records.
- Consider SoA when processing individual fields in bulk.
- Consider SoA for SIMD-friendly operations.
- Account for additional indexing and synchronization complexity.
- Preserve relationships between corresponding fields.
- Benchmark realistic access patterns.

Never assume SoA is universally faster.

## 6. Hot/Cold Data Separation

Separate frequently accessed computational state from rarely accessed metadata when profiling justifies it.

### Example

```rust
struct HotLevel {
    price: i64,
    quantity: i64,
}

struct ColdLevelMetadata {
    last_updated: u64,
    source_id: u32,
    flags: u32,
}
```

Potential benefits:

- Smaller hot working sets.
- Reduced cache pollution.
- More useful data per cache line.
- Better access locality.

### Requirements

- Preserve correct relationships between hot and cold records.
- Avoid introducing expensive cross-structure lookups.
- Do not split structures when most operations require all fields.
- Evaluate memory overhead and complexity.

## 7. Dense vs Sparse Indexing

Order-book reconstruction is a primary candidate.

### Dense Tick-Indexed Storage

```rust
struct DenseBook {
    base_tick: i64,
    quantities: Vec<i64>,
}
```

Price lookup:

```rust
let offset = price_tick
    .checked_sub(book.base_tick)
    .ok_or(BookError::PriceOutOfRange)?;

let index = usize::try_from(offset)
    .map_err(|_| BookError::PriceOutOfRange)?;

let quantity = book.quantities
    .get_mut(index)
    .ok_or(BookError::PriceOutOfRange)?;

*quantity = new_quantity;
```

Advantages:

- Constant-time indexed access.
- Contiguous storage.
- Potentially excellent locality.
- Minimal pointer indirection.

Limitations:

- Large sparse ranges waste memory.
- Price movement may exceed allocated ranges.
- Best bid/ask lookup requires additional logic.
- Instrument tick sizes affect storage requirements.

### Sparse Storage

Examples:

- `BTreeMap`
- `HashMap`
- Sorted vectors.
- Hybrid indexing structures.

These may be preferable when populated levels occupy a sparse or unpredictable price range.

### Selection Criteria

- Instrument tick size.
- Expected price range.
- Number of populated levels.
- Update frequency.
- Lookup frequency.
- Insert/delete frequency.
- Best bid/ask access requirements.
- Memory footprint.
- Cache-miss measurements.

Do not select dense storage solely because its lookup complexity is O(1).

## 8. Cache-Line Alignment

Cache lines are the units through which processors commonly transfer data between cache levels.

Typical x86-64 systems use 64-byte cache lines, but hardware characteristics must be verified.

### Consider Alignment When

- Data is accessed frequently.
- Multiple threads access neighboring fields.
- SIMD operations benefit from specific alignment.
- Profiling reveals cache-line contention.

Rust supports explicit alignment:

```rust
#[repr(align(64))]
struct AlignedCounter {
    value: std::sync::atomic::AtomicU64,
}
```

### Requirements

- Verify relevant hardware cache-line properties.
- Understand padding and increased memory consumption.
- Prefer natural alignment unless measurements justify otherwise.
- Avoid unnecessary use of `#[repr(packed)]`.
- Do not introduce unsafe unaligned references.
- Use alignment only when it addresses a demonstrated access pattern.

Explicit alignment does not guarantee better performance.

## 9. False Sharing

False sharing occurs when independent threads modify different variables occupying the same cache line.

The cache-coherence protocol may repeatedly transfer ownership of that line between CPU cores.

### Example

```rust
struct Counters {
    received: AtomicU64,
    processed: AtomicU64,
}
```

If different threads frequently modify these counters, contention may occur even though the variables are logically independent.

Possible solutions:

- Separate frequently modified counters.
- Use cache-line padding where justified.
- Prefer thread-local counters.
- Aggregate statistics outside critical loops.
- Reduce shared writes.

### Requirements

- Confirm actual cross-thread contention.
- Do not add padding indiscriminately.
- Measure cache-coherence effects where hardware tooling permits.
- Account for increased memory footprint.

False sharing is primarily relevant to multithreaded execution.

## 10. Cache-Aware Traversal

When processing arrays:

- Prefer predictable access patterns.
- Avoid unnecessary random memory accesses.
- Minimize repeated traversal of large structures.
- Consider processing data in contiguous blocks.
- Avoid unnecessary intermediate pointer-based structures.

### Data-Oriented Design

Organize data according to how algorithms access it.

For example, a feature reading quantities across many price levels may benefit from contiguous quantity storage.

A feature accessing individual complete levels may benefit from AoS.

Choose based on measured behavior.

## 11. Order-Book Component Optimization

Candidate optimizations:

- Compact price-level representations.
- Dense tick-indexed storage.
- Sparse ordered storage.
- Hybrid dense/sparse structures.
- Efficient best bid/ask access.
- Reduced pointer chasing.
- Hot/cold metadata separation.
- Cache-friendly level iteration.

### Correctness Requirements

Preserve:

- Exact price-level semantics.
- Snapshot initialization.
- Incremental update behavior.
- Level insertion and deletion.
- Bid/ask ordering.
- Sequence validation.
- Recovery behavior.
- Numeric precision.
- Component contracts.

Optimized structures must pass the same conformance suite as their reference implementations.

## 12. Feature Component Optimization

Candidate improvements:

- Compact feature-state representations.
- Contiguous numerical arrays.
- AoS/SoA selection.
- Separation of hot values and cold metadata.
- Cache-friendly rolling storage.
- Reduced pointer indirection.
- Improved locality between frequently interacting fields.

This skill focuses on storage and access patterns.

Algorithmic changes that eliminate recalculation belong to the incremental-algorithms skill.

## 13. Benchmarking

Compare optimized implementations against existing baselines.

### Metrics

- CPU cycles per event.
- Instructions per event.
- Cache references.
- Cache misses.
- Cache-miss rate.
- Throughput.
- p50/p99/p99.9 latency.
- Memory footprint.
- Cache-coherence contention where measurable.

### Linux Profiling

Example:

```bash
perf stat \
    -e cycles,instructions,cache-references,cache-misses \
    -- ./target/release/marketforge-benchmark 2>&1 | cpout
```

The executable name is illustrative.

Hardware-counter availability depends on CPU, kernel permissions, and the profiling environment.

### Benchmark Requirements

1. Use identical input workloads.
2. Compare release-optimized builds.
3. Preserve algorithmic equivalence.
4. Test realistic dataset sizes.
5. Include hot-cache and large-working-set scenarios.
6. Include realistic market-data bursts.
7. Repeat measurements.
8. Evaluate cache behavior alongside end-to-end latency.
9. Record hardware and compiler configuration.
10. Reject improvements that do not survive independent validation.

A lower cache-miss count does not automatically imply a faster implementation.

## 14. Component Architecture Integration

MarketForge may provide multiple implementations behind a stable component contract.

Example:

    OrderBook Contract
           |
           +── BTreeBook
           +── DenseBook
           +── SparseBook
           +── HybridBook
           |
           v
    Conformance Testing
           |
           v
    Performance Benchmarking
           |
           v
    Static Pipeline Builder

The Builder selects an eligible implementation before compilation.

No runtime implementation selection is required in the critical processing path.

### Optuna Integration

When multiple valid implementations exist, Optuna may benchmark alternatives.

Candidate parameters:

- Data structure implementation.
- AoS vs SoA layout.
- Dense indexing range.
- Hybrid storage thresholds.
- Cache-line padding policies.

Only compare configurations preserving the intended computational semantics.

## 15. Implementation Workflow

When activated:

1. Inspect the existing component.
2. Identify dominant memory access patterns.
3. Establish correctness and performance baselines.
4. Determine whether cache behavior is a bottleneck.
5. Evaluate alternative layouts.
6. Select the least complex promising implementation.
7. Preserve existing interfaces and semantics.
8. Implement using safe Rust where possible.
9. Run conformance and recovery tests.
10. Benchmark cache behavior and end-to-end latency.
11. Compare against the original implementation.
12. Retain the change only when justified.

Do not introduce broad architectural refactoring without explicit authorization.

## 16. Prohibited Patterns

Avoid:

- Blindly replacing maps with arrays.
- Assuming contiguous storage is always faster.
- Assuming O(1) lookup guarantees low latency.
- Unnecessary cache-line padding.
- Excessive structure splitting.
- Large dense allocations for sparse key spaces.
- Introducing unsafe pointer manipulation without necessity.
- Sacrificing numerical correctness for locality.
- Changing component semantics during layout optimization.
- Introducing architecture-specific assumptions without validation.
- Optimizing synthetic benchmarks while degrading actual workloads.
- Duplicating preallocation or incremental-algorithm responsibilities.
- Rewriting working components without demonstrated need.

## 17. Completion Criteria

A cache optimization is complete when:

- The original component contract remains satisfied.
- Correctness and recovery tests pass.
- Memory access patterns are documented.
- Cache performance has been measured.
- End-to-end performance has been compared.
- Memory overhead is acceptable.
- No unnecessary complexity has been introduced.
- Results are reproducible.
- Existing project conventions are preserved.

## Architectural Decision

Cache-aware optimization is an **optional, demand-driven development capability**.

It should not be automatically applied to every MarketForge component.

Use it when performance profiling, latency requirements, or explicit implementation goals justify specialized memory layouts.

Maintain multiple validated implementations when their performance characteristics differ meaningfully.

**Goal:** Improve CPU cache locality and memory access efficiency without sacrificing correctness, component extensibility, or maintainability.

## References

- Rust Vec:
  https://doc.rust-lang.org/std/vec/struct.Vec.html

- Rust BTreeMap:
  https://doc.rust-lang.org/std/collections/struct.BTreeMap.html

- Rust Memory Layout:
  https://doc.rust-lang.org/reference/type-layout.html

- Rust Representation Attributes:
  https://doc.rust-lang.org/reference/type-layout.html#representations

- Linux perf:
  https://perf.wiki.kernel.org/
