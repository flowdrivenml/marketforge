---
name: marketforge-byte-oriented-parsing
description: Optimize Rust parsing and normalization through byte-oriented processing, borrowed data, minimal intermediate representations, and efficient numerical conversion. Use when developing or optimizing MarketForge exchange parsers, protocol decoders, and data-conversion boundaries.
---

# MarketForge — Byte-Oriented Parsing & Minimal Data Conversions

## Objective

Minimize unnecessary data transformations, memory allocations, copying, and serialization in latency-sensitive Rust parsing pipelines.

Preserve incoming data in its original representation until semantic conversion is necessary.

**Principle:** Parse directly, borrow where practical, convert only when necessary.

## 1. Scope

This skill covers:

- Byte-oriented parsing.
- Borrowed deserialization.
- Typed JSON decoding.
- Binary protocol decoding.
- Minimal intermediate representations.
- Direct numerical conversion.
- Parser and normalizer integration.
- Reusable parsing scratch memory.
- Zero-copy opportunities.
- Parser implementation variants.
- Parsing correctness and performance validation.

### Related Skills

- **Preallocation:** Buffer allocation, reuse, ownership, capacity.
- **Cache-Aware Structures:** Memory layout and access locality.
- **Incremental Algorithms:** Avoiding redundant computation.
- **Static Pipelines:** Compile-time component composition.

Avoid duplicating their responsibilities.

## 2. Activation Policy

Apply when:

1. Developing or optimizing exchange parser components.
2. Investigating unnecessary data conversions.
3. Evaluating alternative parsing implementations.
4. Reducing allocations or copying at parser boundaries.
5. Designing byte-oriented component interfaces.
6. Profiling identifies parsing or normalization as a bottleneck.

Do not automatically replace existing working parsers.

Preserve project conventions and prioritize maintainability unless stricter performance requirements are specified.

## 3. Core Rules

1. Preserve input as bytes whenever practical.
2. Avoid unnecessary `Bytes → String` conversions.
3. Prefer typed deserialization over generic JSON trees for known schemas.
4. Borrow temporary data rather than allocating owned copies.
5. Avoid unnecessary cloning between parsing stages.
6. Preserve semantic normalization.
7. Minimize redundant numerical conversions.
8. Prefer direct parsing into suitable native representations.
9. Reuse parsing buffers where beneficial.
10. Preserve message and exchange-protocol semantics.
11. Avoid introducing allocations through component boundaries.
12. Validate complete messages before unsafe state transitions.
13. Prefer safe Rust.
14. Benchmark before introducing custom parsing machinery.
15. Do not claim zero-copy or allocation-free execution without verification.

## 4. Byte-Oriented Input

### Avoid

    WebSocket Bytes
          |
          v
        String
          |
          v
      JSON Value
          |
          v
     Typed Object
          |
          v
    Canonical Event

### Prefer

    WebSocket Payload
          |
          v
      Borrowed &[u8]
          |
          v
       Typed Parser
          |
          v
    Canonical Event

Example:

```rust
fn parse_message(
    bytes: &[u8],
) -> Result<BybitDepth<'_>, serde_json::Error> {
    serde_json::from_slice(bytes)
}
```

Do not construct owned strings merely to invoke JSON parsing.

### Important Distinctions

- TCP provides an unframed byte stream.
- TLS processes encrypted records.
- WebSocket provides framed application messages.
- Exchange parsers interpret message payloads.

Do not confuse TCP read boundaries with complete WebSocket messages.

The preferred initial parser interface consumes complete, validated WebSocket payload boundaries.

## 5. Typed Deserialization

Prefer schema-aware deserialization when exchange message structures are known.

### Avoid

```rust
let value: serde_json::Value =
    serde_json::from_slice(bytes)?;

let symbol = value["data"]["s"].as_str();
```

### Prefer

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct DepthData<'a> {
    s: &'a str,
    b: Vec<[&'a str; 2]>,
    a: Vec<[&'a str; 2]>,
    u: u64,
    seq: u64,
}
```

Typed parsing can eliminate unnecessary dynamic object representations.

### Requirements

- Preserve optional and required field semantics.
- Validate supported message types.
- Handle malformed inputs.
- Avoid unnecessary owned strings.
- Account for allocations in nested collections.
- Respect borrowed-data lifetimes.

Borrowed string fields do not guarantee completely allocation-free parsing.

## 6. Parser Variants

MarketForge may support multiple implementations behind compatible parser contracts.

| Variant | Mechanism |
|---|---|
| `SerdeParser` | Typed JSON deserialization |
| `BorrowedParser` | Borrowed fields and input storage |
| `SimdParser` | SIMD-accelerated JSON decoding |
| `DirectParser` | Direct decoding into canonical events |
| `StreamingParser` | Incremental byte-stream decoding |
| `BinaryParser` | Native binary protocol decoding |

### Rules

- Do not implement every variant by default.
- Select alternatives based on demonstrated requirements.
- Preserve equivalent canonical outputs.
- Reuse shared validation and normalization logic.
- Benchmark implementations using identical inputs.
- Keep variants independently testable.
- Prefer build-time selection for live pipelines.

A variant must not silently change the meaning of market data.

## 7. Numerical Conversion

Financial values frequently arrive as decimal strings.

Example:

    "97000.10"
         |
         v
    Integer Price Ticks

Prefer direct, validated conversion into the numerical representation required by downstream components.

### Requirements

- Respect instrument tick size.
- Respect quantity precision.
- Detect overflow.
- Handle negative values where permitted.
- Validate decimal formatting.
- Avoid unnecessary floating-point round trips.
- Preserve exact values when required.
- Reject invalid numerical representations.

### Avoid Unnecessary Conversion Chains

    Decimal String
          |
          v
         f64
          |
          v
       Decimal
          |
          v
     Integer Ticks

Prefer direct conversion when mathematically equivalent and supported by the component contract.

## 8. Normalization Boundaries

Preserve canonical market-data semantics.

    Exchange Payload
           |
           v
    Exchange Parser
           |
           v
    Semantic Normalization
           |
           v
    Canonical Event
           |
           v
    OrderBook / Features

Distinguish:

- **Semantic transformation:** Necessary to establish correct event meaning.
- **Physical representation conversion:** Potentially unnecessary copying or allocation.

Do not eliminate semantic validation merely to avoid constructing an intermediate object.

Where appropriate, parser and normalizer implementations may be fused while preserving logical component contracts.

## 9. Borrowing and Ownership

Prefer borrowed inputs for temporary processing.

```rust
fn process(
    &mut self,
    payload: &[u8],
) -> Result<(), PipelineError> {
    let event = self.parser.parse(payload)?;

    self.book.apply(&event)?;
    self.features.update(&event, &self.book)?;

    Ok(())
}
```

This example assumes compatible component interfaces.

### Ownership Rules

- Network buffers belong to the transport.
- Temporary parsed views may borrow input storage.
- Persistent state belongs to the corresponding component.
- Scratch memory should be reusable where practical.
- References must not outlive their backing storage.
- Data retained across events must have explicit ownership.

**Rule:** Borrow temporary inputs; own persistent state.

Avoid unnecessary cloning and serialization between components executing within the same process.

## 10. Direct Parsing

Direct parsing may eliminate intermediate event representations.

    WebSocket Payload
           |
           v
    Specialized Decoder
           |
           v
    Validated Native Values
           |
           v
    Computational Component

### Requirements

- Preserve complete-message validation.
- Preserve snapshot/delta semantics.
- Validate sequence identifiers.
- Avoid partial corruption of persistent state.
- Handle malformed messages safely.
- Maintain reference-equivalent outputs.

Do not apply unvalidated updates directly to persistent order-book state when later parsing failures could leave it inconsistent.

Use reusable temporary storage or transactional application where necessary.

## 11. Streaming Parsing

Streaming parsers operate on partial input chunks.

Use only when:

- The protocol supports meaningful incremental decoding.
- Message framing is correctly handled.
- Buffering overhead is measurable.
- Streaming provides demonstrated benefits.

### Requirements

- Support partial messages.
- Preserve parser state across chunks.
- Handle malformed or truncated input.
- Enforce size limits.
- Support reset and recovery.
- Avoid unbounded buffering.

Do not introduce streaming parsing solely to eliminate a complete-message interface.

## 12. Binary Protocols

When exchanges provide binary market-data formats:

- Decode the native binary representation.
- Avoid unnecessary JSON transformations.
- Respect byte ordering.
- Validate message lengths.
- Validate schema versions.
- Handle alignment correctly.
- Preserve numerical semantics.
- Reject malformed messages.

Avoid unsafe pointer casting unless necessary, justified, and independently tested.

## 13. Static Pipeline Integration

The Component SDK defines parser contracts.

The Builder selects compatible implementations before compilation.

    Component Registry
          |
          v
    Parser Variant Selection
          |
          v
    Contract Validation
          |
          v
    Static Code Generator
          |
          v
    Optimized Rust Executable

### Requirements

- Concrete component implementations.
- Static dispatch where practical.
- No mandatory runtime graph traversal.
- No unnecessary intermediate serialization.
- No mandatory parser-to-consumer channels.
- Compatible ownership and borrowing contracts.
- Independent downstream computational components.

## 14. Correctness Validation

All parser variants must pass shared conformance tests.

Test:

- Valid messages.
- Missing required fields.
- Unknown fields.
- Malformed JSON/binary data.
- Invalid numerical values.
- Numeric precision and overflow.
- Snapshot and delta handling.
- Sequence identifiers.
- Timestamps.
- Empty updates.
- Large messages.
- Partial/fragmented inputs where applicable.
- Protocol-version differences.
- Recovery after malformed input.

Compare canonical outputs against a correctness-first reference parser.

Use exact equality where appropriate and explicit tolerances where numerical differences are permitted.

## 15. Performance Validation

### Metrics

- CPU cycles per message.
- Instructions per message.
- p50/p99/p99.9 parsing latency.
- Complete ingress latency.
- Throughput.
- Allocations per message.
- Allocated bytes per message.
- Bytes copied per message.
- Peak memory usage.

### Benchmark Requirements

1. Establish baseline performance.
2. Use identical input messages.
3. Benchmark optimized release builds.
4. Include trades and depth updates.
5. Include large snapshots and bursts.
6. Separate parsing from normalization costs.
7. Verify correctness before comparing performance.
8. Repeat measurements.
9. Record hardware and compiler configuration.
10. Retain optimizations only when justified.

## 16. Optuna Integration

Treat parser variants as categorical implementation choices.

Possible candidates:

    serde
    borrowed
    simd
    direct
    streaming

Only evaluate variants compatible with the selected exchange protocol.

The Builder may compile separate executables for different implementations.

Optuna evaluates performance; it does not determine parser correctness.

## 17. Implementation Workflow

When activated:

1. Inspect the existing parser and dataflow.
2. Identify unnecessary representation conversions.
3. Establish correctness and performance baselines.
4. Preserve exchange-specific semantics.
5. Remove obvious redundant copies and allocations.
6. Prefer typed and borrowed decoding.
7. Evaluate reusable storage where appropriate.
8. Consider specialized decoding only when justified.
9. Preserve existing component interfaces where possible.
10. Add differential and malformed-input tests.
11. Benchmark against the reference.
12. Document remaining unavoidable conversions.
13. Retain improvements only when validated.

Avoid broad architectural rewrites unless explicitly requested.

## 18. Prohibited Patterns

Avoid:

- Converting byte slices into owned strings unnecessarily.
- Building generic JSON trees for fixed schemas without justification.
- Repeated serialization/deserialization between components.
- Cloning large events without an ownership requirement.
- Retaining references into recycled buffers.
- Unnecessary floating-point conversion chains.
- Removing required semantic normalization.
- Applying partially validated market updates.
- Assuming borrowed parsing eliminates all allocations.
- Assuming SIMD is always faster.
- Introducing unsafe parsing without justification.
- Implementing custom streaming parsers prematurely.
- Changing financial data semantics for performance.
- Optimizing only synthetic workloads.

## 19. Completion Criteria

A parsing optimization is complete when:

- Existing component contracts remain satisfied.
- Canonical event semantics are preserved.
- Correctness and recovery tests pass.
- Memory ownership is explicit.
- Redundant conversions are removed where justified.
- Allocation and copying behavior is measured.
- Performance is compared against a reference implementation.
- No unnecessary complexity is introduced.
- Results are reproducible.

## Architectural Decision

Byte-oriented parsing and minimal data conversion are optional, demand-driven optimization capabilities.

MarketForge should support independently validated parser variants selected during static compilation.

The Component SDK must preserve efficient borrowed-data interfaces without forcing all implementations into one representation.

**Goal:** Transform incoming exchange data into canonical market events using the minimum necessary computation, copying, and allocation while preserving protocol correctness.

## References

- Serde JSON: https://docs.rs/serde_json/
- Serde Lifetimes: https://serde.rs/lifetimes.html
- simd-json: https://docs.rs/simd-json/
- Rust Ownership: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html
- Rust Borrowing: https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
