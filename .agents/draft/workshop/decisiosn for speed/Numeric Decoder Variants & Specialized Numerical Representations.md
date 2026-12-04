# MarketForge — Numeric Decoder Variants & Specialized Numerical Representations

**Status:** Architectural decision — Planned  
**Scope:** Component SDK, numeric decoding, canonical data contracts, instrument metadata, static Builder, Optuna.  
**Objective:** Support interchangeable numerical decoding implementations, preserve exact financial semantics, and enable optimized numeric representations for different exchanges, market types, instruments, and computational workloads.

## 1. Core Principles

- Preserve numerical correctness before optimizing performance.
- Keep `rust_decimal` as the initial canonical reference implementation.
- Support alternative numerical decoding algorithms through component variants.
- Allow users to implement and register custom numeric decoders.
- Separate numeric decoding from numerical representation and market normalization.
- Prefer generic implementations unless specialization provides measurable benefits.
- Allow exchange-, market-, instrument-, and field-specific implementations.
- Use instrument metadata rather than hardcoded assumptions.
- Select compatible implementations during static pipeline compilation.
- Benchmark implementations using identical inputs and equivalent output semantics.
- Never silently introduce rounding, precision loss, or overflow.

**Key principle:** The numeric decoder determines the value, the numerical representation determines how that value is stored, and the market normalizer determines what that value means economically.

These responsibilities are logically separate but may be fused by the static Builder when correctness and compatibility are preserved.

---

## 2. Existing MarketForge Implementation

MarketForge currently uses `rust_decimal::Decimal` extensively.

Relevant implementations include:

| File | Responsibility |
|---|---|
| `engine/src/shared/domain/canonical/numeric.rs` | Canonical price and quantity types |
| `engine/src/shared/normalization/decimal.rs` | Exact decimal parsing |
| `engine/src/shared/domain/instrument/spec.rs` | Instrument metadata and tick sizes |
| `engine/src/live/infrastructure/normalization/quantity.rs` | Quantity normalization and precision policies |
| `engine/src/live/streaming/protocol/market.rs` | Exact decimal serialization using coefficient and scale |

### Current Canonical Types

```rust
pub type Price = rust_decimal::Decimal;
pub type Quantity = rust_decimal::Decimal;
pub type TimestampNs = i64;
```

The existing decimal parser already supports:

- Byte-slice input.
- UTF-8 validation.
- Exact decimal parsing.
- Scientific notation.
- Rejection of unsupported precision.
- Explicit error handling.

The quantity normalizer also supports:

- Base-asset quantities.
- Quote-asset quantities.
- Contract quantities.
- Linear and inverse contract denomination semantics.
- Checked arithmetic.
- Explicit rounding policies.

**Decision:** Preserve this implementation as the initial correctness reference.

Alternative implementations must demonstrate equivalent behavior under their declared contracts.

Do not rewrite historical normalization merely to introduce live numeric decoder variants.

---

## 3. Three Distinct Component Capabilities

Numeric processing consists of three logically independent capabilities.

### A. Numeric Decoder

Converts an encoded numerical field into a native value.

Example:

    Input: "97000.125"
             |
             v
       Numeric Decoder
             |
             v
       Decimal(97000.125)

Responsibilities:

- Parse numerical syntax.
- Validate supported formats.
- Detect overflow.
- Preserve exactness.
- Apply field-specific numerical constraints.
- Produce the declared output representation.

A generic decimal decoder does not need to understand whether the input originated from spot, linear, inverse, or options markets.

### B. Numeric Representation

Determines how numerical values are stored and manipulated.

Possible representations:

- `rust_decimal::Decimal`.
- Integer price ticks.
- Fixed-point quantities.
- `i64` / `i128`.
- `f32` / `f64` for explicitly approximate computations.
- Specialized user-defined numeric types.

Example:

    Decimal Price
          |
          v
    Representation Adapter
          |
          v
    Integer Price Ticks

Representation choices affect:

- Memory consumption.
- Arithmetic performance.
- Precision.
- Comparison behavior.
- Component compatibility.
- Instrument metadata requirements.

### C. Market Normalizer

Interprets decoded values according to market semantics.

Example:

    Price:    97000.10
    Quantity: 100
          |
          v
    Market Normalizer
          |
          v
    100 Contracts
          |
          v
    Economic Quantity Conversion

Responsibilities:

- Interpret native quantity units.
- Apply contract multipliers.
- Handle base/quote/contract denomination.
- Respect instrument metadata.
- Preserve source values.
- Apply explicit precision policies.
- Produce canonical economic quantities.

**A numerical decoder must not infer economic meaning merely from a field's numerical value.**

---

## 4. Numeric Decoder Variants

MarketForge should support interchangeable numeric decoder implementations.

| Implementation | Output | Primary Purpose |
|---|---|---|
| `RustDecimalDecoder` | `Decimal` | Existing correctness reference |
| `SpecializedDecimalDecoder` | `Decimal` | Optimized exact decimal parsing |
| `LexicalDecoder` | Integer/float | Evaluate optimized byte-oriented parsing |
| `FixedPointDecoder` | Integer units/ticks | Instrument-aware decoding |
| `CustomNumericDecoder` | Declared type | User-provided implementation |

These names describe implementation families, not a finalized registry schema.

### Initial Priorities

1. `RustDecimalDecoder` — reference implementation.
2. `SpecializedDecimalDecoder` — optimized byte-to-Decimal conversion.
3. `CustomNumericDecoder` — third-party extension capability.
4. `FixedPointDecoder` — specialized numeric representation.
5. Additional implementations when benchmarks justify them.

`CustomNumericDecoder` is an extension point, not a single algorithm.

Different developers may contribute multiple independently registered implementations.

### Important Distinction

`lexical-core` and fast floating-point parsers do not automatically provide exact decimal semantics equivalent to `rust_decimal`.

Implementations returning approximate floating-point values must not be substituted into exact-decimal contracts without an explicit, validated conversion policy.

---

## 5. Specialized Decimal Parsing

The initial optimization target should be faster parsing without changing canonical numerical types.

### Reference Implementation

    Exchange Decimal String
               |
               v
      RustDecimalDecoder
               |
               v
      rust_decimal::Decimal

### Specialized Implementation

    Exchange Decimal Bytes
               |
               v
      Specialized ASCII Parser
               |
               v
       Integer Coefficient
           + Scale
               |
               v
      rust_decimal::Decimal

For example:

    Input:       "97000.10"
    Coefficient: 9700010
    Scale:       2

The specialized parser may construct a `Decimal` directly using checked coefficient-and-scale construction.

Potential advantages:

- Reduced parsing overhead.
- No intermediate floating-point representation.
- No unnecessary owned strings.
- Fewer representation conversions.
- Potentially lower CPU cycles per numerical field.

### Required Validation

- Decimal syntax.
- Signed values.
- Leading and trailing zeros.
- Decimal points.
- Scientific notation where supported.
- Coefficient overflow.
- Maximum supported scale.
- Invalid characters.
- Exact representability.
- Rejection of silent rounding.

**Performance improvements must preserve the declared numerical contract.**

---

## 6. Market and Instrument Specialization

Numeric decoder implementations may have different compatibility scopes.

### Level 1 — Generic Decoder

Independent of exchange and market type.

Example:

    "97000.125"
          |
          v
    Generic Decimal Decoder
          |
          v
    Decimal(97000.125)

Applicable wherever the numeric field format and output semantics are supported.

### Level 2 — Field-Specific Decoder

Optimized for particular numerical fields.

Examples:

- Price strings.
- Quantity strings.
- Integer timestamps.
- Sequence identifiers.
- Trade IDs containing numeric text.
- Scientific-notation values.

A specialized integer timestamp parser does not need to support decimal fractions if the relevant protocol field is always an integer.

Field-specific specialization can reduce unnecessary generality.

### Level 3 — Instrument-Aware Decoder

Uses instrument metadata.

Example:

| Instrument | Tick Size | Input Price | Result |
|---|---:|---:|---|
| A | 0.01 | 97000.10 | 9,700,010 ticks |
| B | 0.25 | 97000.10 | Invalid increment |
| C | 0.001 | 97000.10 | 97,000,100 ticks |

The same input may produce different results depending on instrument specifications.

Relevant metadata may include:

- Price tick size.
- Quantity precision and applicable increments.
- Contract size.
- Instrument type.
- Supported numeric ranges.
- Exchange-specific field conventions.

Do not assume order-book quantities must always be multiples of the exchange's order-placement quantity step. Validate the applicable market-data contract independently.

### Level 4 — Market-Specific Decoder

May target:

- Spot.
- Linear perpetuals.
- Inverse perpetuals.
- Futures.
- Options.

Specialization can be appropriate when market types differ in:

- Native quantity encoding.
- Numeric field conventions.
- Message schemas.
- Instrument precision.
- Supported numeric ranges.
- Contract-specific representations.

However, market type alone does not determine numerical encoding.

**Market type should be an optional compatibility restriction, not a mandatory implementation boundary.**

### Level 5 — Exchange-Specific Decoder

May target:

- Binance.
- Bybit.
- OKX.
- Bitget.
- Gate.io.
- Individual exchange channels or schema versions.

Use exchange-specific implementations when protocol behavior or numerical encoding justifies them.

Avoid duplicating generic parsing logic merely because two exchanges use different names.

---

## 7. Component Compatibility Contracts

Numeric decoder implementations should declare their capabilities.

| Contract | Purpose |
|---|---|
| `input_format` | Decimal string, integer text, scientific notation, binary number |
| `output_type` | Decimal, integer, fixed-point, floating-point |
| `precision_policy` | Exact or explicitly approximate |
| `scale_policy` | Preserve scale, normalize scale, or instrument-defined |
| `overflow_policy` | Rejection and supported numerical ranges |
| `sign_policy` | Supported negative and positive values |
| `field_types` | Prices, quantities, timestamps, sequence numbers |
| `exchanges` | Supported exchanges |
| `market_types` | Supported market categories |
| `instrument_requirements` | Required instrument metadata |
| `protocol_versions` | Compatible exchange schemas |
| `cpu_capabilities` | Optional architecture-specific requirements |
| `state` | Stateless, instrument-configured, or stateful |
| `metadata_updates` | Behavior when instrument specifications change |
| `error_contract` | Required rejection and error semantics |
| `conformance_suite` | Required correctness tests |

### Example: Generic Decoder

```toml
# Illustrative registry declaration; not a finalized schema.

[component]
kind = "numeric_decoder"
name = "specialized_decimal"
version = "1.0.0"

[compatibility]
exchanges = ["*"]
market_types = ["*"]
input_formats = ["decimal_string"]
output_type = "rust_decimal"
precision_policy = "exact"
```

### Example: Specialized Decoder

```toml
# Illustrative registry declaration; not a finalized schema.

[component]
kind = "numeric_decoder"
name = "custom_bybit_inverse"
version = "1.0.0"

[compatibility]
exchanges = ["bybit"]
market_types = ["inverse"]
input_formats = ["decimal_string"]
output_type = "rust_decimal"
precision_policy = "exact"
```

### Example: Instrument-Aware Fixed-Point Decoder

```toml
# Illustrative registry declaration; not a finalized schema.

[component]
kind = "numeric_decoder"
name = "integer_tick_decoder"
version = "1.0.0"

[compatibility]
exchanges = ["*"]
market_types = ["*"]
input_formats = ["decimal_string"]
output_type = "integer_ticks"
precision_policy = "exact"

[requirements]
instrument_metadata = ["tick_size"]
```

The Builder must validate these declarations against the actual implementation contracts.

Compatibility declarations alone do not prove correctness.

---

## 8. Custom Developer Implementations

Developers should be able to contribute their own numeric decoder variants.

Possible examples:

- Highly optimized ASCII decimal parsers.
- Exchange-specific decoders.
- Instrument-specific fixed-point parsers.
- CPU-specialized implementations.
- Custom integer parsing algorithms.
- Experimental numerical representations.

### Conceptual Rust Contract

```rust
trait NumericDecoder {
    type Output;
    type Error;

    fn decode(
        &self,
        input: &[u8],
    ) -> Result<Self::Output, Self::Error>;
}
```

The final SDK may use more specialized interfaces for different numerical categories and contextual requirements.

### Requirements

Custom implementations must:

1. Declare input and output contracts.
2. Declare numerical precision guarantees.
3. Define supported formats and ranges.
4. Define instrument metadata requirements.
5. Implement explicit overflow behavior.
6. Implement explicit invalid-input behavior.
7. Pass shared correctness tests.
8. Pass any required protocol-specific tests.
9. Support reproducible benchmarking.
10. Integrate with static compilation.

The SDK should provide:

- Reference implementations.
- Conformance fixtures.
- Differential testing utilities.
- Benchmark harnesses.
- Numeric metadata definitions.
- Example decoder implementations.

**Goal:** Developers can experiment with numerical algorithms without modifying MarketForge's core engine.

---

## 9. Numeric Representation Variants

Numeric decoding and numeric storage must remain independent architectural decisions.

### Decimal-Based Representation

```rust
struct DecimalPriceLevel {
    price: rust_decimal::Decimal,
    quantity: rust_decimal::Decimal,
}
```

Advantages:

- Exact supported decimal values.
- Flexible decimal scales.
- Existing MarketForge compatibility.
- Suitable for generic market-data processing.

Disadvantages:

- Larger representation than some integer alternatives.
- Potentially more expensive arithmetic.
- May be unnecessary for fixed-increment price-level operations.

### Integer Tick Representation

```rust
struct IntegerPriceLevel {
    price_ticks: i64,
    quantity_units: i64,
}
```

Advantages:

- Compact storage.
- Exact integer comparisons.
- Efficient price-level indexing.
- Potentially faster arithmetic.
- Suitable for specialized order-book implementations.

Limitations:

- Requires instrument-aware scaling.
- Requires checked conversion.
- May not represent all derived quantities.
- Requires defined handling of metadata changes.
- May introduce representation adapters at component boundaries.

### Important Constraint

Do not replace all canonical `Decimal` values with integer ticks automatically.

Some financial transformations produce values that cannot be represented exactly using a particular fixed scale.

For example:

- Inverse-contract base quantities.
- Quote-to-base conversions.
- Currency conversion rates.
- Derived valuations.
- Fractional quantities from division.

**Decision:** Keep the existing canonical decimal model initially. Allow specialized numerical representations inside compatible computational components.

Representation variants must declare their numerical domain, precision, and adapter requirements.

---

## 10. Market Normalization

Market normalization remains logically separate from numeric decoding.

    Exchange Payload
           |
           v
       JSON Parser
           |
           v
      Numeric Decoder
           |
           v
     Native Numeric Value
           |
           v
      Market Normalizer
           |
           v
      Canonical Event

The normalizer interprets:

- Native quantity denomination.
- Base/quote asset relationships.
- Contract multipliers.
- Linear/inverse instrument conventions.
- Exact and rounded conversion policies.

MarketForge's existing quantity normalization rules remain the reference.

### Static Fusion

The Builder may combine compatible operations:

    JSON Parsing
         +
    Numeric Decoding
         +
    Market Normalization
         |
         v
    Specialized Static Pipeline

This must not eliminate required validation or change canonical semantics.

Logical component separation does not imply runtime allocation, dynamic dispatch, or additional thread transitions.

---

## 11. Instrument Metadata Changes

Some numerical implementations depend on instrument metadata.

Examples:

- Tick size.
- Quantity precision.
- Contract value.
- Contract denomination.

Metadata can change during an instrument's lifetime.

### Required Policies

Each instrument-aware implementation must declare whether it:

- Supports runtime metadata updates.
- Requires component reinitialization.
- Requires recompilation.
- Requires dependent state reconstruction.
- Rejects unsupported metadata changes.

### Example

    Initial Tick Size: 0.01
             |
             v
    Integer Tick Representation
             |
             v
    Tick Size Changes: 0.001
             |
             v
       Metadata Transition
             |
             v
    Reconfigure / Reinitialize

Do not silently reinterpret existing integer values under a new tick size.

Stateful components such as order books and feature engines may require coordinated reinitialization.

The Builder must account for metadata lifecycle requirements when composing implementations.

---

## 12. Static Builder Integration

    Component Registry
           |
           v
    Select JSON Parser
           |
           v
    Select Numeric Decoder
           |
           v
    Select Numeric Representation
           |
           v
    Select Market Normalizer
           |
           v
    Validate Contracts
           |
           v
    Generate Concrete Rust Wiring
           |
           v
    Static Compilation
           |
           v
    Optimized Live Instance

### Requirements

- Concrete component implementations.
- Static dispatch where practical.
- No mandatory per-field dynamic dispatch.
- No mandatory intermediate serialization.
- No unnecessary cloning.
- Compatible numerical representations.
- Explicit instrument metadata dependencies.
- Validated precision and error policies.
- Support for custom implementations.
- Reproducible build configurations.

### Generic Static Composition

```rust
struct ExchangeParser<N> {
    numeric: N,
}
```

Possible specializations:

```rust
type ReferenceParser =
    ExchangeParser<RustDecimalDecoder>;

type OptimizedParser =
    ExchangeParser<SpecializedDecimalDecoder>;
```

These are illustrative types.

The Builder generates the concrete implementation selected for the deployment.

---

## 13. Optuna Integration

Numeric decoder implementation should be an independent optimization parameter.

### Candidate Implementations

    rust_decimal
    specialized_decimal
    lexical
    fixed_point
    custom

Only compatible implementations should enter an optimization trial.

### Combined Parser Optimization

Possible combinations:

| JSON Parser | Numeric Decoder | Output |
|---|---|---|
| Serde | RustDecimal | Decimal |
| Serde | SpecializedDecimal | Decimal |
| SIMD JSON | RustDecimal | Decimal |
| SIMD JSON | SpecializedDecimal | Decimal |
| Direct Parser | SpecializedDecimal | Decimal |
| Specialized Parser | FixedPoint | Integer ticks |
| Custom Parser | Custom Decoder | Declared representation |

Not all combinations are necessarily supported.

The Builder determines compatibility before compilation.

### Benchmark Workflow

    Optuna
       |
       v
    Select Candidate Implementations
       |
       v
    Validate Numerical Contracts
       |
       v
    Generate / Reuse Binary
       |
       v
    Replay Identical Market Data
       |
       v
    Differential Correctness Tests
       |
       v
    Performance Benchmark
       |
       v
    Record Results
       |
       v
    Select Next Trial
       |
       v
    Publish Validated Configuration

### Performance Metrics

- CPU cycles per numerical field.
- Instructions per numerical field.
- Allocations per numerical field.
- Numerical decoding throughput.
- Full-message parsing latency.
- End-to-end event-processing latency.
- p50/p99/p99.9 latency.
- Memory usage.
- Numerical equivalence.
- Correctness under malformed input.

### Workload Categories

Benchmark separately:

1. Small trade messages.
2. Depth deltas.
3. Large order-book snapshots.
4. Spot markets.
5. Linear perpetuals.
6. Inverse perpetuals.
7. Options where supported.
8. High-frequency mixed workloads.
9. Different decimal precisions.
10. Different numerical input formats.

Performance may depend on the exchange, instrument, field distribution, and target CPU.

### Benchmark Levels

**Microbenchmark:**

Measure the numeric conversion algorithm in isolation.

**Parser benchmark:**

Measure JSON parsing and numerical decoding together.

**Pipeline benchmark:**

Measure decoding, normalization, and downstream processing.

Only the complete execution path establishes the deployment-level performance improvement.

---

## 14. Correctness & Conformance

All interchangeable implementations must satisfy their declared numerical contracts.

### Required Test Categories

- Exact decimal values.
- Maximum supported precision.
- Maximum and minimum representable values.
- Positive and negative numbers.
- Zero and negative zero where applicable.
- Leading and trailing zeros.
- Scientific notation.
- Invalid characters.
- Missing decimal digits.
- Numeric overflow.
- Invalid tick increments.
- Quantity precision.
- Contract multipliers.
- Timestamp scaling.
- Sequence-number boundaries.
- Instrument metadata changes.
- Exchange-specific formats.
- Malformed and adversarial inputs.

### Numerical Equivalence

Different numerical contracts require different equivalence rules.

**Exact Decimal Contract**

Require exact numerical equality.

When coefficient and scale are externally observable or contractually significant, also require their preservation.

**Integer Tick Contract**

Require exact conversion into valid tick indices.

Reject nonrepresentable prices unless an explicit rounding policy exists.

**Approximate Floating-Point Contract**

Require explicit error tolerances and well-defined rounding behavior.

Approximate implementations must not silently satisfy exact-decimal interfaces.

### Differential Testing

    Original Input
          |
     +----+----+
     |         |
     v         v
   Reference  Candidate
     |         |
     v         v
   Decimal    Decimal
     |         |
     +----+----+
          |
          v
   Compare Semantics
          |
          v
      Pass / Fail

A candidate that violates required numerical semantics must be rejected regardless of performance.

---

## 15. Implementation Strategy

### Phase 1 — Reference

1. Preserve the existing `rust_decimal` implementation.
2. Document numerical contracts.
3. Identify existing parsing entry points.
4. Preserve historical normalization behavior.
5. Establish correctness fixtures.
6. Record performance baselines.

### Phase 2 — Decoder Variants

1. Define the Numeric Decoder SDK contract.
2. Implement `RustDecimalDecoder` as the reference adapter.
3. Implement `SpecializedDecimalDecoder`.
4. Support custom implementations.
5. Add shared differential tests.
6. Benchmark numerical parsing independently.

### Phase 3 — Static Integration

1. Connect numeric decoder variants to exchange parsers.
2. Validate input and output compatibility.
3. Generate statically specialized implementations.
4. Avoid mandatory allocation or dynamic dispatch.
5. Benchmark complete parsing pipelines.

### Phase 4 — Representation Variants

1. Introduce instrument-aware fixed-point representations where justified.
2. Evaluate specialized order-book implementations.
3. Validate metadata lifecycle behavior.
4. Introduce explicit representation adapters when required.
5. Benchmark memory usage and end-to-end processing.

### Phase 5 — Automated Optimization

1. Expose compatible implementations to Optuna.
2. Benchmark combinations on representative workloads.
3. Record correctness and performance results.
4. Select validated configurations.
5. Preserve reproducible build metadata.

Do not prematurely implement every alternative.

---

## 16. Architectural Decisions

- `rust_decimal` remains the initial canonical numerical reference.
- Numeric decoding is a replaceable component capability.
- Numeric representation is a separate architectural choice.
- Market normalization remains logically independent.
- Generic numeric decoders should be preferred by default.
- Implementations may specialize by field, exchange, market type, instrument, or protocol version.
- Market type is an optional compatibility restriction.
- Instrument metadata must be explicit and validated.
- Developers may register custom decoder implementations.
- Custom implementations must pass shared conformance tests.
- The Builder selects compatible implementations before compilation.
- Static dispatch and inlining should be supported.
- Optuna compares validated implementations using representative workloads.
- Exact numerical contracts must not be weakened for performance.
- Specialized fixed-point representations are optional.
- Metadata changes require explicit handling.
- Existing historical correctness and normalization contracts must be preserved.

## 17. Related Optimization Skills

| Skill | Responsibility |
|---|---|
| `marketforge-byte-oriented-parsing` | Eliminate unnecessary representation conversions |
| `marketforge-numeric-parsing` | Optimize and validate numerical conversion algorithms |
| `marketforge-preallocation` | Reuse temporary memory |
| `marketforge-cache-aware-structures` | Optimize numerical storage and memory locality |
| `marketforge-incremental-algorithms` | Avoid unnecessary repeated computations |

The numeric parsing skill should focus on:

- Exact decimal conversion.
- Specialized byte-to-number algorithms.
- Instrument-aware fixed-point parsing.
- Numeric conformance tests.
- Overflow and precision validation.
- Performance measurement.
- Custom decoder implementations.

---

## Final Objective

MarketForge should allow developers to implement and compare alternative numerical decoding algorithms without modifying the core engine or sacrificing numerical correctness.

The architecture must support:

1. Generic decoders reusable across markets.
2. Specialized decoders targeting particular numerical formats.
3. Instrument-aware fixed-point implementations.
4. Exchange- and market-specific custom variants.
5. Alternative numerical representations for compatible computational components.
6. Automated correctness and performance comparison through Optuna.

**Fundamental rule:** Choose numerical representations according to their semantics and computational requirements, then optimize the algorithms that produce them.

The fastest implementation is only valid if it satisfies the required numerical contract.

## References

- [rust_decimal](https://docs.rs/rust_decimal/)
- [lexical-core](https://docs.rs/lexical-core/)
- [fast-float2](https://docs.rs/fast-float2/)
- [Serde](https://serde.rs/)
- [Rust Generic Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Optuna](https://optuna.readthedocs.io/)
