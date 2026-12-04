# Byte-Oriented Parsing & Minimal Data Conversions

## 1. Objective

Minimize allocations, copying, intermediate representations, and redundant
numerical conversions when transforming incoming market data into
validated computational events.

Preserve incoming representations until conversion is necessary.

Parse directly, borrow where practical, and perform semantic
normalization without unnecessary physical transformations.

## 2. Parsing Architecture

Avoid unnecessary conversion chains:

~~~text
WebSocket payload
    → Owned String
    → Generic JSON tree
    → Typed object
    → Intermediate event
    → Canonical event
~~~

Prefer:

~~~text
WebSocket payload
    → Borrowed bytes
    → Schema-aware decoder
    → Validated canonical event
~~~

These are candidate execution paths, not mandatory architectures.

An intermediate representation is justified when it provides meaningful
validation, ownership, compatibility, or maintainability benefits.

Do not remove necessary semantic transformations merely to reduce
the number of processing stages.

## 3. Transport & Message Boundaries

Preserve the distinction between transport and application protocols.

| Layer | Responsibility |
|---|---|
| TCP | Ordered byte stream |
| TLS | Secure transport and encrypted record processing |
| WebSocket | Framing, fragmentation, and application messages |
| Exchange protocol | Interpretation of application messages |
| Normalization | Establishing canonical market-data semantics |

TCP read boundaries do not establish complete WebSocket messages.

Prefer an initial parser interface consuming complete application
messages:

~~~rust
fn parse_message(
    payload: &[u8],
) -> Result<NativeMessage<'_>, ParseError> {
    // Decode the complete application message.
    todo!()
}
~~~

Handle fragmentation, compression where negotiated, message-size limits,
and transport-specific validation at the appropriate boundaries.

Do not duplicate framing logic inside exchange parsers unnecessarily.

## 4. Typed & Borrowed Deserialization

Prefer schema-aware deserialization over generic JSON trees when
message structures are known.

Avoid unnecessary intermediate parsing:

~~~rust
let value: serde_json::Value =
    serde_json::from_slice(payload)?;
~~~

Prefer direct typed decoding:

~~~rust
use serde::Deserialize;

#[derive(Deserialize)]
struct NativeTrade<'a> {
    symbol: &'a str,
    price: &'a str,
    quantity: &'a str,
    timestamp: u64,
}

let trade: NativeTrade<'_> =
    serde_json::from_slice(payload)?;
~~~

This is an illustrative schema, not an actual exchange message contract.

Borrowed string fields avoid owned string allocation when the encoded
value can be borrowed directly.

JSON strings requiring unescaping may need owned storage. Where the
protocol permits such values, consider `Cow<'a, str>` with appropriate
Serde borrowing annotations.

Important distinctions:

- Borrowed deserialization does not guarantee allocation-free parsing.
- Nested vectors and maps may allocate independently.
- Escaping and string transformations may require additional storage.
- Typed deserialization does not replace semantic validation.
- Generic JSON representations remain appropriate for genuinely dynamic
  or unknown schemas.

Preserve required fields, optional fields, nullability, message variants,
and protocol-specific handling of unknown or duplicate fields.

## 5. Parser Implementation Strategies

| Strategy | Mechanism | Appropriate When |
|---|---|---|
| Typed deserialization | Deserialize directly into known structures | General-purpose correctness-first implementation |
| Borrowed deserialization | Reference compatible input storage | Reducing temporary string allocation |
| Reusable decoding | Decode into reusable scratch storage | Repeated similarly structured messages |
| SIMD decoding | Accelerate supported parsing operations | Profiling identifies decoding as a bottleneck |
| Direct decoding | Parse directly into required numerical or event representations | Intermediate representation costs are significant |
| Streaming decoding | Incrementally consume partial input | Protocol and workload justify incremental parsing |
| Binary decoding | Interpret native binary messages | Exchange provides a supported binary protocol |

These strategies are not necessarily mutually exclusive.

Do not implement every strategy by default.

Select the simplest implementation satisfying the required semantics
and performance characteristics.

When evaluating SIMD parsers, account for:

- Mutable input requirements.
- Input copying and buffer preparation.
- Scratch memory requirements.
- CPU instruction-set compatibility.
- Small-message versus large-message performance.
- Malformed-input behavior.

SIMD acceleration does not independently establish faster end-to-end
processing.

## 6. Direct Numerical Conversion

Financial values frequently arrive as decimal strings or JSON numbers.

Convert directly into the numerical representation required by the
approved component contract.

Avoid unnecessary conversion chains:

~~~text
Decimal string → f64 → Decimal → Integer ticks
~~~

Prefer validated direct conversion:

~~~text
Decimal string → Exact decimal representation

Decimal string → Checked integer representation
~~~

The second path applies only when the selected numerical contract
supports integer or fixed-point representation.

Preserve applicable:

- Price tick sizes.
- Quantity increments and units.
- Decimal precision and scale.
- Signedness and valid numerical domains.
- Scientific notation where supported.
- Timestamp units and precision.
- Sequence and identifier representation.

Validate numerical syntax, range, overflow, and representability.

Do not silently truncate fractional values or round prices and
quantities to fit an optimized representation.

Avoid intermediate floating-point conversion when exact decimal
semantics are required.

For JSON numerical tokens requiring exact interpretation, preserve
their numerical precision during decoding rather than relying on an
already rounded floating-point representation.

Do not redesign canonical numerical types solely to simplify parsing.

## 7. Semantic Normalization

Distinguish semantic transformation from physical representation conversion.

| Transformation | Responsibility |
|---|---|
| Native symbol resolution | Establish instrument identity |
| Trade-side interpretation | Preserve source-defined participant semantics |
| Quantity conversion | Establish canonical financial units |
| Timestamp interpretation | Preserve source clock and precision |
| Depth operation interpretation | Distinguish snapshots, absolute and relative updates |
| Sequence interpretation | Preserve protocol-specific ordering relationships |
| Representation conversion | Change physical storage without changing meaning |

Semantic normalization remains necessary even when a parser decodes
directly into canonical representations.

Parser and normalizer implementations may be fused where existing
architecture permits it.

Fusion must preserve their logical contracts and independent
correctness requirements.

Do not repeatedly serialize and deserialize data between components
within the same process.

## 8. Borrowing & Buffer Ownership

Prefer temporary parsed views borrowing valid input storage.

~~~rust
fn process(
    &mut self,
    payload: &[u8],
) -> Result<(), PipelineError> {
    let event = self.parser.parse(payload)?;

    self.book.apply(&event)?;
    self.features.update(&event, &self.book)?;

    Ok(())
}
~~~

This illustrates compatible synchronous component interfaces.
Failure propagation must follow the actual pipeline contract.

Establish:

- Ownership of network receive buffers.
- Lifetime of parsed views.
- Ownership of reusable decoding storage.
- Lifetime of downstream event references.
- Explicit ownership of persistent computational state.
- Ownership transfer across asynchronous or cross-thread boundaries.

Borrowed data must not outlive its backing storage.

Do not retain references into recycled transport or scratch buffers.

If data must persist beyond the input lifetime, retain the necessary
owned representation.

Copying a small canonical value may be preferable to retaining a
large source buffer or introducing complex shared ownership.

## 9. Validation Before State Mutation

Direct decoding must preserve complete-message and state-validity
guarantees.

Avoid applying partially parsed updates when subsequent decoding or
validation failures could corrupt authoritative state.

~~~text
Decode complete message
          |
          v
Validate syntax and semantics
          |
          v
Validate applicable state requirements
          |
          v
Apply accepted update
~~~

Where necessary, use reusable staging buffers, transactional
application, or explicit invalidation and recovery.

Preserve the relevant message or batch acceptance boundary.

Do not silently accept the valid prefix of an invalid message unless
the protocol contract explicitly permits partial acceptance.

Account for failures occurring after successful decoding, including
capacity exhaustion and downstream processing failures.

## 10. Streaming & Binary Decoding

Streaming decoding is justified when incremental consumption produces
meaningful benefits and the protocol permits correct implementation.

Define:

- Partial-input handling.
- Parser state across chunks.
- Framing and message completion.
- Maximum message and buffer sizes.
- Truncated-input handling.
- Reset and recovery behavior.

Do not confuse incremental decoding of a message with independent
acceptance of incomplete observations.

For binary protocols:

- Validate message lengths and schema versions.
- Respect byte ordering and field representations.
- Preserve numerical semantics.
- Validate offsets and variable-length fields.
- Handle alignment correctly.
- Reject malformed or unsupported messages.

Prefer checked slicing and explicit byte decoding over unsafe
reinterpretation of incoming memory.

Unsafe decoding requires demonstrated necessity, documented
invariants, and focused verification.

## 11. Exchange-Specific Correctness

Exchange messages may include more than market observations:

- Subscription acknowledgments.
- Heartbeats and control messages.
- Error responses.
- Trade batches.
- Order-book snapshots.
- Incremental depth updates.

Distinguish these message categories according to the actual protocol.

Preserve:

- Native instrument identity.
- Market-specific field interpretation.
- Event and reception timestamp semantics.
- Sequence and reconstruction metadata.
- Snapshot and delta distinctions.
- Source ordering and batch boundaries.
- Required error and recovery behavior.

Do not assume that equivalent field names across exchanges establish
equivalent financial semantics.

## 12. Component Integration

Multiple parser implementations may satisfy the same approved contract.

~~~text
Parser contract
      |
      +-- Typed decoder
      +-- Borrowed decoder
      +-- Specialized decoder
      +-- SIMD decoder
      |
      v
Conformance verification
      |
      v
Performance comparison
~~~

Where supported by Workshop, compatible implementations may be
selected during static pipeline construction.

Preserve concrete component interfaces, efficient ownership transfer,
and independent downstream processing.

Do not introduce mandatory runtime dispatch, graph traversal,
serialization, or communication queues solely to integrate parsers.

Do not independently introduce new SDK contracts or Builder mechanisms.

## 13. Correctness Verification

Compare optimized parsers against independently validated reference
implementations and applicable exchange specifications.

Select relevant conformance checks:

| Category | Verification |
|---|---|
| Message structure | Valid, malformed, missing, optional, and unknown fields |
| Numerical values | Precision, overflow, invalid values, boundary conditions |
| Market semantics | Trade side, quantities, instruments, timestamps |
| Depth | Snapshot, absolute and relative updates, empty updates |
| Ordering | Sequence metadata, source order, batch boundaries |
| Transport | Fragmentation and truncated messages where applicable |
| Resources | Maximum accepted sizes, bursts, capacity exhaustion |
| Failure behavior | Rejection, state validity, reset, and recovery |

Use actual captured exchange fixtures where available.

Use synthetic and adversarial inputs to exercise numerical boundaries,
malformed messages, and failure paths.

Apply fuzz testing to specialized parsers where justified.

Use exact equality for exact financial and protocol values.
Numerical tolerances are appropriate only where explicitly permitted
by the computational contract.

A reference implementation is not automatically authoritative when
its behavior conflicts with the approved exchange semantics.

## 14. Performance Verification

Measure relevant costs:

| Metric | Purpose |
|---|---|
| Cycles per message | Computational cost |
| Instructions per message | Decoding and transformation work |
| Parsing latency | Decoder execution cost |
| Normalization latency | Semantic transformation cost |
| Ingress latency | Combined relevant processing cost |
| Throughput | Sustained processing capacity |
| Allocations per message | Heap allocation frequency |
| Allocated bytes | Allocation volume |
| Bytes copied | Representation movement |
| Peak memory | Resource consumption |

Benchmark both individual parser execution and representative
integrated processing where applicable.

Include:

- Realistic trade and depth messages.
- Small updates and large snapshots.
- Different supported numerical representations.
- Normal and burst traffic.
- Initialization and steady-state behavior.
- Required validation and normalization costs.

Use equivalent input populations and correctness guarantees.

Separate transport latency from local decoding measurements.

Do not omit validation, input preparation, or required representation
conversion from one implementation merely to improve its benchmark.

Report unsupported measurements and unavailable fixtures explicitly.

For autotuning, evaluate only contract-compatible implementations.
Performance optimization does not determine parser correctness.

Follow mandatory testing requirements.

## 15. References

- Serde borrowing: https://serde.rs/lifetimes.html
- Serde JSON: https://docs.rs/serde_json/
- SIMD JSON: https://docs.rs/simd-json/
- Rust ownership: https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html

## Core Principle

Transform incoming market data into validated computational events
using the minimum justified computation, allocation, copying,
and representation conversion.

Preserve exact financial meaning and protocol correctness throughout
the complete processing path.
