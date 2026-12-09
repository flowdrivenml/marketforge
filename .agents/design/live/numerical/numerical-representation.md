# Numerical Representations and Decoding

## 1. Compatibility

Preserve existing `rust_decimal` canonical types, interfaces and dependent components.

Introduce alternative numerical representations additively. Do not modify existing canonical structures or historical normalization behavior.

Separate numerical decoding, numerical representation and financial normalization.

## 2. Numerical Representations

| Representation | Purpose |
|---|---|
| `Decimal` | Existing reference and compatibility representation. |
| `i64` fixed-point | Primary exact performance-oriented representation. |
| `i32` / `u32` fixed-point | Compact representations for bounded numerical domains. |
| `i16` / `u16` fixed-point | Specialized compact representations where applicable. |
| `u64` fixed-point | Nonnegative numerical domains. |
| `i128` / `u128` | Extended ranges and intermediate arithmetic. |
| Integer ticks | Exact price-level indexing and comparisons. |
| `f64` | Explicitly approximate analytical computations. |
| `f32` | Reduced-precision analytical and ML workloads. |

Support custom numerical representations through SDK contracts.

## 3. Fixed-Point Parameterization

Represent values as `x = n × q`, where `n` is the stored integer and `q` is the exact numerical quantum.

Support independently configurable:

- Integer width.
- Signedness.
- Decimal scale.
- Numerical quantum.
- Intermediate arithmetic width.

Allow different parameters for individual financial fields.

Bind invariant parameters at compilation or initialization. Avoid storing scale information alongside every numerical value.

Use zero-origin representations initially. Origin-based representations remain deferred.

Validate representable range and precision. Never silently truncate, round, saturate or overflow.

## 4. Numeric Decoder Implementations

| Implementation | Purpose |
|---|---|
| `RustDecimalDecoder` | Reference implementation. |
| `SpecializedDecimalDecoder` | Optimized exact decimal parsing. |
| `FixedPointDecoder` | Direct decoding into scaled integers. |
| `IntegerTickDecoder` | Direct decoding into integer tick indices. |
| `IntegerDecoder` | Integer fields, timestamps and sequences. |
| `FloatingPointDecoder` | Explicitly approximate numerical decoding. |

Support applicable decimal text, integer text, scientific notation and binary numerical encodings.

Decode directly into the selected representation without mandatory intermediate `Decimal`, floating-point or string materialization.

Reuse equivalent implementations across WebSocket and REST decoders.

## 5. Financial Field Compatibility

Numerical implementations must accommodate additional financial data families beyond trades and depth.

These include:

- Open interest.
- Funding rates.
- Mark and index prices.
- Tickers.
- Liquidations.
- Options data.
- Execution, account and position data.

Introduce dedicated canonical domain modules when implementing these financial families.

Do not assume uniform scale, quantum, signedness or numerical range across financial fields.

Use authoritative field semantics and instrument metadata.

## 6. Implementation and Verification

Place alternative numerical implementations within Workshop and their reusable contracts within SDK.

Preserve exact financial information within declared numerical domains.

Use explicit precision policies for nonrepresentable derived values and approximate computations.

Establish reusable conformance suites covering precision, range, overflow, numerical equivalence, malformed input and metadata dependencies.

Benchmark alternative implementations against equivalent numerical contracts using representative fixtures.

Prioritize `Decimal` compatibility, direct `i64` fixed-point decoding and integer tick representations.
