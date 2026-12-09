# MarketForge — Parser Component Variants & Byte-Oriented Processing

**Status:** Architectural decision — Planned
**Scope:** Component SDK, parser contracts, static Builder, Optuna.
**Objective:** Minimize unnecessary data conversions, allocations, and copying while supporting interchangeable parsing implementations, including direct-to-native-event and validated depth-limited variants.

## 1. Core Principles

- Preserve incoming data as bytes until conversion is necessary.
- Avoid unnecessary `Bytes → String → JSON Value → Event` transformations.
- Support multiple parser implementations behind compatible contracts.
- Preserve exchange-specific validation and normalization semantics.
- Prefer borrowed data and reusable buffers where practical.
- Support both immutable and mutable input buffers.
- Select implementations at build time for static live execution.
- Benchmark alternatives rather than assuming one parser is fastest.
- Allow different parser implementations for different message types.
- Support direct construction of canonical events without redundant exchange-specific intermediate objects.
- Permit bounded top-N depth consumers only when feed and reconstruction guarantees make them correct.
- Preserve correctness and equivalent canonical event semantics.

**Key distinction:** Logical component boundaries must not require additional memory allocations or representation conversions.

## 2. Parser Variants

| Implementation | Input | Mechanism | Difficulty |
|---|---|---|---|
| `SerdeParser` | JSON bytes | Typed deserialization | 2/10 |
| `BorrowedParser` | JSON bytes | Borrow fields from input | 3/10 |
| `SimdParser` | Mutable JSON bytes | SIMD-accelerated parsing | 5/10 |
| `DirectParser` | JSON bytes | Construct canonical events without intermediate exchange-event objects | 7/10 |
| `StreamingParser` | Byte chunks | Incremental decoding | 7/10 |
| `BinaryParser` | Binary messages | Decode exchange-specific binary formats | 3–8/10 |

Difficulty depends on protocol complexity and implementation requirements.

Not every variant applies to every exchange or message type.

Borrowing, SIMD acceleration, specialized numeric decoding, and direct canonical construction are not mutually exclusive. Individual implementations may combine these techniques.

A depth-limited direct parser is an optional specialization, not proof that the upstream feed contains at most N updates per message.

### Initial Implementation Priority

1. **Typed Serde:** Correctness reference and performance baseline.
2. **Borrowed Serde:** Evaluate reduced ownership and allocation costs.
3. **SIMD JSON:** Evaluate vectorized parsing with reusable mutable buffers.
4. **Direct Parser:** Evaluate Serde-based direct canonical construction before writing a custom tokenizer.
5. **Streaming/Binary:** Implement when supported protocols or benchmarks justify them.

Do not implement every variant prematurely.

## 3. Byte-Oriented Processing

### Avoid Unnecessary Conversions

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

### Preferred

    WebSocket Payload
          |
          v
    Borrowed Bytes (&[u8])
          |
          v
    Specialized Parser
          |
          v
    Canonical Market Event

### Native Binary Feeds

    Binary Protocol
          |
          v
    Binary Decoder
          |
          v
    Canonical Market Event

JSON messages already arrive as bytes. Converting them into owned strings is not inherently necessary.

For binary protocols, avoid introducing JSON representations.

## 4. Input Modes

Distinguish three input types.

| Input Mode | Description |
|---|---|
| TCP byte stream | Arbitrary chunks without application-message boundaries |
| Complete WebSocket message | Reassembled payload delivered by the protocol layer |
| Native binary message | Exchange-specific binary encoding with defined framing |

### Preferred Initial Design

Use complete WebSocket messages represented as borrowed byte slices.

### Optional Advanced Design

Support incremental streaming parsers when benchmarks justify the complexity.

Do not confuse TCP chunk boundaries with WebSocket message boundaries.

TLS and WebSocket framing remain responsibilities of the appropriate protocol layers.

## 5. Component Contracts

Parser implementations must declare:

| Contract | Purpose |
|---|---|
| `wire_format` | JSON, binary, Protobuf, SBE, etc. |
| `input_mode` | Complete message or incremental stream |
| `input_mutability` | Immutable or writable input requirements |
| `output_type` | Canonical market-event representation |
| `ownership` | Borrowed, owned, or reusable storage |
| `allocation_policy` | Memory allocation behavior |
| `framing` | Required message-boundary guarantees |
| `protocol_version` | Supported exchange schema/version |
| `validation` | Required field and semantic checks |
| `error_policy` | Malformed-message handling |
| `state` | Stateful or stateless decoding |
| `recovery` | Reset behavior after invalid input |
| `cpu_capabilities` | Required instruction sets or runtime detection |
| `scratch_requirements` | Temporary storage and buffer requirements |
| `output_completeness` | Complete canonical event or explicitly scoped projection |
| `depth_scope` | Full depth or bounded top-N per side, if applicable |
| `reconstruction_requirements` | Evidence required to maintain a correct limited-depth book |

The Pipeline Validator must reject incompatible transport/parser combinations.

### Mutability Contract

Some parsers accept immutable bytes:

```rust
fn parse(&mut self, input: &[u8]);
```

Others require writable bytes:

```rust
fn parse(&mut self, input: &mut [u8]);
```

These are illustrative interfaces.

The Builder must account for the difference.

If the upstream transport cannot provide mutable storage, the execution plan may require a reusable copy buffer.

Do not force every parser or transport to expose mutable buffers solely to support SIMD.

## 6. Ownership & Memory

Preferred practices:

- Borrow input buffers when possible.
- Avoid owned strings for temporary fields.
- Avoid unnecessary intermediate collections.
- Reuse parsing scratch memory.
- Minimize event cloning.
- Own persistent state explicitly.
- Never retain references into recycled buffers.
- Preserve valid lifetimes across component boundaries.
- Avoid copying complete payloads unless required.
- Measure allocations inside parser implementations.

**Rule:** Borrow temporary inputs; own persistent state.

Borrowing alone does not guarantee allocation-free parsing. Nested collections and escaped strings may still allocate.

### Mutable Input Lifetime

For parsers that modify input bytes:

1. Acquire exclusive access to the input buffer.
2. Execute parsing.
3. Consume or convert borrowed parser outputs.
4. Release all references into the buffer.
5. Reuse the buffer for subsequent messages.

The buffer must not be overwritten while downstream components retain references to its contents.

## 7. SIMD-Accelerated JSON Parsing

SIMD parsing uses CPU vector instructions to accelerate parts of JSON processing.

MarketForge should support `simd-json` as an alternative implementation of compatible JSON parser contracts.

### Basic Mechanism

    Mutable JSON Bytes
           |
           v
    SIMD Structural Scanning
           |
           v
    JSON Deserialization
           |
           v
    Canonical Market Event

Potential advantages:

- Faster JSON structural scanning.
- Improved parsing throughput for suitable payloads.
- Better utilization of CPU vector instructions.
- Potential benefits for large depth messages and snapshots.

Limitations:

- Requires writable input.
- May modify the original input bytes.
- Does not eliminate all allocations.
- Does not eliminate numeric conversion costs.
- May underperform efficient scalar parsers on small messages.
- Performance depends on CPU architecture and message structure.

### A. Standard Serde

```rust
let event: BybitDepth<'_> =
    serde_json::from_slice(payload)?;
```

Input:

```rust
&[u8]
```

No mutable input is required.

### B. SIMD JSON

```rust
let event: BybitDepth<'_> =
    simd_json::serde::from_slice(&mut payload)?;
```

Input:

```rust
&mut [u8]
```

The parser modifies its input buffer during processing.

### C. SIMD with Reusable Buffers

Prefer reusable scratch storage when mutable input cannot be obtained directly.

```rust
let mut scratch = Vec::with_capacity(65_536);
let mut buffers = simd_json::Buffers::new(65_536);

// For each message:
scratch.clear();
scratch.extend_from_slice(message);

let event: BybitDepth<'_> =
    simd_json::serde::from_slice_with_buffers(
        &mut scratch,
        &mut buffers,
    )?;

process_event(&event);
```

This example:

- Reuses the scratch allocation.
- Reuses internal SIMD parsing buffers.
- Avoids allocating a new input vector for every message when capacity suffices.
- Still copies the incoming payload into scratch.
- May reallocate if configured capacities are exceeded.

Borrowed outputs must be released before scratch storage is modified again.

### D. Direct Mutable Input

If the WebSocket implementation provides suitable exclusively owned writable storage:

    WebSocket Message Buffer
              |
              v
    Mutable Byte Slice
              |
              v
          SIMD Parser
              |
              v
       Canonical Event

This may avoid the additional full-message copy.

However:

- Transport ownership rules must permit mutation.
- Borrowed outputs must not outlive the buffer.
- Original message bytes may be modified.
- Raw payload retention requires separate handling.

Do not assume Tokio, Compio, or their WebSocket libraries always expose writable message storage.

### E. CPU Compatibility

SIMD acceleration depends on supported CPU instructions.

Relevant implementations may use:

- SSE4.2.
- AVX2.
- NEON on ARM64.
- Scalar fallback implementations.

`simd-json` supports runtime instruction-set detection on x86 by default.

The Builder may also produce CPU-specialized binaries.

Requirements:

- Validate target CPU capabilities.
- Record compiler target flags.
- Preserve portable builds when required.
- Verify the selected SIMD implementation.
- Benchmark on the actual deployment hardware.

Do not assume SIMD acceleration always improves performance.

## 8. Direct Parsing Into Native Events

Direct parsing changes **what the decoder constructs**, not necessarily which library parses JSON. It removes exchange-specific intermediate event objects when the parser can safely construct the required canonical representation directly.

### Baseline Versus Direct Construction

    Conventional:

    Exchange JSON Bytes
           |
           v
    Exchange-Specific Object
           |
           v
    Numeric Conversion / Normalization
           |
           v
    Canonical Event
           |
           v
    Consumer

    Direct:

    Exchange JSON Bytes
           |
           v
    Serde Visitor / Direct Decoder
           |
           +----> Shared Numeric & Semantic Rules
           |
           v
    Reusable Canonical Event Storage
           |
           v
    Full Message Validation
           |
           v
    Consumer

The direct variant can avoid redundant `String` objects, exchange-level vectors, and copies into a second event vector. It does **not** eliminate the responsibility to decode all required information or to preserve exchange-specific semantics.

### Implementation Variants

| Variant | Approach | Notes |
|---|---|---|
| `TypedSerdeNormalized` | Deserialize an exchange object, then normalize | Maintainable correctness baseline |
| `SerdeDirect` | Use Serde `Visitor` / `DeserializeSeed` to populate canonical staging storage | First direct-construction candidate |
| `SimdDirect` | Combine compatible SIMD JSON decoding with canonical construction | Requires mutable input or copying; validate available APIs |
| `CustomDirect` | Custom schema-aware decoder | Higher maintenance cost; benchmark before adopting |
| `TopNDirect` | Direct construction of an explicitly depth-limited projection | Only when feed/reconstruction guarantees permit it |

These are implementation combinations, not mandatory separate runtime nodes. A direct variant may reuse existing numeric-decoder and normalization functions, which Rust can often inline.

**Do not duplicate economic quantity normalization or exchange sequencing rules inside a fast parser.** Reuse the shared semantic contracts, even if the Builder generates a fused implementation.

### Validation and Atomicity

A direct parser must not partially modify persistent book state simply because it has decoded a subset of a message.

    Decode Into Reusable Staging Storage
                   |
                   v
    Validate Complete Message & Required Fields
                   |
             +-----+-----+
             |           |
           Valid       Invalid
             |           |
             v           v
    Commit / Apply    Reject / Recover

- Preserve snapshots, deltas, sequence IDs, timestamps, zero-quantity removal, reset, and recovery semantics.
- Reject malformed data without leaking partial updates into persistent state.
- Make staging-buffer capacity and overflow behavior explicit.
- Keep recovery and continuity checks at the appropriate stateful protocol/book boundary.
- Avoid retaining borrowed references after the underlying receive or scratch buffer is recycled.

### Example: A Strategy Only Needs the Top 10 Levels

A specialized live instance might require only the ten best bids and ten best asks. The Builder can specialize the downstream book:

```rust
// Illustrative layout, not a complete reconstruction implementation.
struct TopNBook<const N: usize> {
    bids: [Option<PriceLevel>; N],
    asks: [Option<PriceLevel>; N],
}

// Example selected build-time implementation:
type StrategyBook = TopNBook<10>;
```

    Exchange Depth Feed
            |
            v
    Validated Direct Decoder
            |
            v
    Top-N-Compatible Event / Staging Buffer
            |
            v
      TopNBook<10>
            |
            v
        Strategy

This can reduce **persistent book memory** and, where valid, event-construction work. However, the strategy requesting ten levels does **not** imply that incoming messages contain at most ten changed levels.

**Depth correctness constraints:**

1. `N = 10` means at most ten **retained price levels per side**, not ten updates per message.
2. A feed's advertised depth and its delta-message change count are different contracts. Do not infer update bounds from snapshot depth alone.
3. If a level leaves the top ten, the next-best level may come from deeper book state. Discarding all deeper levels can make the tenth level unknowable.
4. A top-N-only implementation is valid only when the exchange feed supplies sufficient information to reconstruct the top N correctly (for example, authoritative complete top-N snapshots or a verified delta/replenishment contract), or when a deeper reference book/recovery mechanism supplies missing levels.
5. If consuming a deeper feed (e.g. depth 50) and exposing only top 10, retaining a correct deeper internal book and projecting top 10 is the conservative baseline.
6. A fixed-size `TopNBook<10>` does **not** imply that the incoming delta staging buffer can have a capacity of ten. Derive event bounds from verified feed guarantees; otherwise allow bounded growth with explicit overflow/recovery handling.
7. Optional field-skipping must preserve required JSON validation, protocol metadata, ordering, and integrity guarantees. Never silently truncate malformed or oversized updates.
8. Selecting a lower-depth exchange subscription is a **feed selection decision**, not merely a faster parser. Compare parser implementations on identical input to isolate parsing improvements.

### Builder Compatibility and Output Scope

Direct parser implementations should declare:

| Contract | Meaning |
|---|---|
| `output_completeness` | Complete canonical event or scoped projection |
| `depth_scope` | Full depth or `top_n_per_side = N` |
| `source_depth_guarantee` | Verified feed depth and snapshot/delta semantics |
| `reconstruction_requirements` | State required to fill levels entering top N |
| `max_event_changes` | Verified upper bound, or explicit unbounded/size-limited handling |
| `staging_policy` | Reusable storage and atomic validation rules |
| `downstream_requirements` | Consumers requiring top N, full depth, raw payload, or replay data |

The Builder must reject a depth-limited output when a downstream consumer needs deeper levels or the feed cannot guarantee correct top-N reconstruction.

### Proving the Optimization

- Compare `TypedSerdeNormalized`, `SerdeDirect`, and any `TopNDirect` candidate using **the same recorded feed**, with equivalent canonical output scope.
- For a top-N consumer, maintain an independently validated full-depth reference book and compare the projected best N levels **after every update**.
- Exercise deletions, new levels entering top N, large deltas, snapshots, resets, sequence gaps, malformed messages, and bursts.
- Measure allocations, allocated bytes, copied bytes, cycles per message, end-to-end ingress-to-book latency, p99/p99.9, and persistent memory.
- Separate gains due to a shallower exchange feed from gains due to a different parsing implementation.

**Decision:** Support `DirectParser` as a first-class variant. Permit specialized top-N processing only as a **validated output/reconstruction contract**, not an assumption that input messages have N or fewer updates.

## 9. Normalization

Preserve semantic normalization across exchanges.

    Binance Parser ──┐
                     |
    Bybit Parser ────┤
                     |
    OKX Parser ──────┼──► Canonical Market Event
                     |
    Bitget Parser ───┤
                     |
    Gate.io Parser ──┘

Distinguish:

- **Semantic conversion:** Required to establish canonical event meaning.
- **Physical conversion:** Allocation, cloning, or representation changes that may be avoidable.

The Builder may fuse compatible parsing and normalization operations without eliminating their semantic contracts.

Parser optimizations must not alter:

- Financial precision.
- Snapshot/delta interpretation.
- Exchange event ordering.
- Timestamp semantics.
- Sequence identifiers.
- Canonical event representation.

## 10. Correctness Requirements

All compatible parser variants must satisfy the same conformance requirements.

Validate:

- Required and optional fields.
- Missing or malformed values.
- Invalid UTF-8 and malformed JSON.
- Escaped strings and Unicode handling.
- Excessive nesting and message-size limits.
- Numeric precision and overflow.
- Snapshot/delta semantics.
- Direct-parser staging atomicity and rollback/rejection behavior.
- Correct top-N level replenishment after deletions, where applicable.
- Exchange timestamps.
- Sequence identifiers.
- Message ordering.
- Zero-quantity deletion semantics.
- Protocol-version differences.
- Recovery after malformed input.
- Input mutation and buffer lifetime requirements.

Do not partially mutate persistent order-book state before the relevant message has been validated unless rollback or invalidation semantics are explicitly defined.

Optimized parsers must produce equivalent canonical results for equivalent input messages.

### Differential Testing

For identical recorded messages:

    Original Message
           |
      +----+----+
      |         |
      v         v
    Serde      SIMD
      |         |
      v         v
    Canonical Canonical
      |         |
      +----+----+
           |
           v
    Compare Results

Maintain pristine source fixtures because some parser variants modify their input.

Use exact equality for canonical values where required.

Use explicit numerical tolerances only where the data contract permits them.

## 11. Static Pipeline Integration

    Component Registry
          |
          v
    Select Parser Variant
          |
          v
    Validate Input/Output Contracts
          |
          v
    Validate Buffer Mutability
          |
          v
    Select Required Scratch Storage
          |
          v
    Pipeline Builder
          |
          v
    Generate Concrete Rust Wiring
          |
          v
    Static Compilation
          |
          v
    Optimized Live Executable

Requirements:

- No mandatory runtime parser selection.
- No mandatory dynamic dispatch.
- No unnecessary intermediate serialization.
- No automatic thread boundary between parser and consumer.
- Preserve exchange-independent downstream components.
- Compile only selected implementations and necessary dependencies where feasible.
- Respect input mutability and borrowing contracts.
- Reuse scratch storage where possible.
- Avoid unnecessary buffer copying.

### Per-Message-Type Specialization

The Builder may select different parsers for different message types.

Example:

    Bybit Feed
        |
        v
    Static Message Dispatcher
        |
        +── Trades → SerdeParser
        |
        +── Depth Deltas → DirectParser
        |
        +── Depth Snapshots → SimdParser

The dispatcher performs necessary message-type routing without requiring dynamic component dispatch.

Introduce this only when benchmarks demonstrate benefits.

## 12. Optuna Integration

Treat parser implementation as a categorical build-time optimization parameter.

### Candidate Implementations

    serde_typed
    serde_borrowed
    simd_mutable
    simd_reusable_scratch
    direct_serde
    direct_simd
    top_n_direct_if_validated
    streaming

Only include implementations supporting the required protocol and semantics.

### Additional SIMD Parameters

| Parameter | Candidate Choices |
|---|---|
| Parser implementation | Serde / SIMD / Direct |
| Input ownership | Immutable / Mutable |
| SIMD input handling | Direct mutable / Reusable scratch |
| Scratch capacity | Protocol-valid candidate sizes |
| Internal SIMD buffers | Reusable / Standard API |
| CPU specialization | Portable / Target-specific |
| Message-type specialization | Shared parser / Specialized parsers |
| Direct event construction | Typed intermediate / Direct canonical |
| Consumer depth | Full book / Top N with validated reconstruction |

Not every configuration is compatible with every transport.

The Pipeline Validator must reject invalid combinations.

### Workflow

    Optuna
       |
       v
    Select Parser Implementation
       |
       v
    Select Compatible Buffer Strategy
       |
       v
    Validate Compatibility
       |
       v
    Generate / Reuse Binary
       |
       v
    Replay Identical Messages
       |
       v
    Verify Correctness
       |
       v
    Measure Performance
       |
       v
    Select Next Trial
       |
       v
    Publish Validated Implementation

### Benchmark Matrix

| Variant | Input Copy | Reusable Scratch | SIMD |
|---|---|---|---|
| Serde typed | No required copy | Optional | No |
| Serde borrowed | No required copy | Optional | No |
| SIMD mutable | No additional copy if writable input available | Optional | Yes |
| SIMD reusable scratch | Yes, into reusable storage | Yes | Yes |
| Direct specialized | Implementation-dependent | Optional | Optional |

### Required Measurements

- Parsing latency: p50/p99/p99.9.
- Complete ingress latency.
- Throughput.
- CPU cycles per message.
- Instructions per message.
- Allocations per message.
- Allocated bytes per message.
- Bytes copied per message.
- Peak memory usage.
- Buffer-capacity utilization.
- Numerical and semantic equivalence.

### Two Benchmark Levels

**Parser-only benchmark:**

Measure the parsing operation itself.

Useful for understanding algorithmic differences.

**End-to-end parser-boundary benchmark:**

Include:

- Required input copying.
- Scratch-buffer preparation.
- Parser execution.
- Canonical event creation.
- Required normalization.

This determines whether SIMD actually improves MarketForge's processing pipeline.

A SIMD implementation must not be declared faster based solely on a benchmark that excludes a copy required in production.

### Workload Categories

Compare implementations independently across:

1. Small trade messages.
2. Ordinary depth deltas.
3. Large depth deltas.
4. Full order-book snapshots.
5. High-frequency message bursts.
6. Mixed trade/depth workloads.
7. Top-N projection under level deletion and replenishment, where applicable.

Record latency distributions and correctness for each category.

The optimal parser may differ by exchange, instrument, message type, and CPU architecture.

### Experimental Requirements

- Use identical pristine input messages.
- Use optimized release builds.
- Include necessary buffer-copying costs.
- Warm up parsers and reusable buffers.
- Avoid allocations in benchmark setup contaminating measurements.
- Measure processing and memory behavior independently.
- Repeat experiments.
- Validate on held-out market-data traces.
- Preserve compiler and hardware provenance.
- Reject implementations that fail conformance tests.

## 13. Implementation Strategy

1. Define parser input/output and ownership contracts.
2. Implement typed Serde parsing as a reference.
3. Preserve existing exchange parsing fixtures.
4. Introduce borrowed-byte interfaces.
5. Establish correctness and performance baselines.
6. Implement `SimdParser` using existing `simd-json` APIs.
7. Support reusable mutable scratch storage.
8. Investigate direct mutable message buffers where supported.
9. Implement `SerdeDirect` as a separately validated canonical-construction variant.
10. Validate optional depth-limited direct variants against full-book projections and feed guarantees.
11. Add differential tests against Serde.
12. Benchmark parsing with and without required copying.
13. Evaluate performance by message category.
14. Implement additional parser variants on demand.
15. Integrate implementation selection into the static Builder.
16. Expose validated alternatives to Optuna.
17. Publish measured parser execution profiles.

Avoid implementing every parser variant prematurely.

## 14. Architectural Decisions

- Parsers are logical components with interchangeable implementations.
- Byte-oriented input is a first-class capability.
- Complete borrowed WebSocket payloads are the preferred initial interface.
- Parser contracts explicitly declare mutability requirements.
- SIMD parsing is a first-class optional implementation variant.
- `simd-json` may modify input buffers.
- Direct canonical construction is an optional parser variant using shared semantic logic.
- Depth-limited direct output is optional and requires complete, validated top-N reconstruction.
- Reusable scratch storage should be supported.
- Direct mutable-buffer parsing is optional.
- Streaming parsing is optional.
- Binary formats use native decoding.
- Semantic normalization remains mandatory where required.
- Parser implementation selection occurs before compilation.
- Performance optimization must preserve correctness.
- Alternative implementations require shared conformance tests.
- Optuna compares validated implementations and buffer strategies.
- Benchmarks must include all production-required copying.
- Per-message-type specialization is permitted when justified.
- Specialized depth-limited processing requires verified feed and reconstruction guarantees.
- Downstream components remain independent of parser implementation details.

**Goal:** Enable MarketForge to generate efficient, statically compiled ingestion pipelines using the fastest validated parser and buffer strategy for each exchange, protocol, message type, and target CPU.

## References

- [Serde JSON](https://docs.rs/serde_json/)
- [Serde Borrowing](https://serde.rs/lifetimes.html)
- [simd-json](https://docs.rs/simd-json/)
- [simd-json Serde API](https://docs.rs/simd-json/latest/simd_json/serde/)
- [simd-json Reusable Buffers](https://docs.rs/simd-json/latest/simd_json/serde/fn.from_slice_with_buffers.html)
- [simd-json Buffer Structure](https://docs.rs/simd-json/latest/simd_json/struct.Buffers.html)
- [Rust Ownership and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [Rust Conditional Compilation](https://doc.rust-lang.org/reference/conditional-compilation.html)
- [Serde DeserializeSeed](https://docs.rs/serde/latest/serde/de/trait.DeserializeSeed.html)
- [Serde Visitor](https://docs.rs/serde/latest/serde/de/trait.Visitor.html)
