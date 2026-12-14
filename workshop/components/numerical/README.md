# Exact numerical fields

Bind a decoder once per field and use `marketforge_sdk::numerical::DecodeNumber`
to decode a complete token. Each decoder is immutable. A failure returns a
typed error and leaves subsequent inputs independent.

| Decoder | Output | Domain |
|---|---|---|
| `DecimalDecoder` | `rust_decimal::Decimal` as used by Shared | 96-bit magnitude and scale 0–28 |
| `FixedPointDecoder` | `FixedPoint` with `units()` | Signed 64-bit multiples of 10 raised to the negative configured scale (0–28) |
| `IntegerTickDecoder` | `TickIndex` with `ticks()` | Signed 64-bit multiples of a positive instrument tick size |

All three support `Domain::Signed` and `Domain::NonNegative`. Use
`domain()` to validate a binding before decoding. Integer outputs provide
`checked_abs()` to reject a magnitude exceeding the signed range. Nonnegative
fields retain the i64 upper bound for integer representations. Zero is the
origin. Take the price quantum from instrument metadata. Missing and
nonpositive tick sizes fail initialization.

Keep each integer result paired with the original field configuration.
The number alone carries neither scale nor unit. Use that decoder's
`to_decimal` for explicit conversion. A tick value can exceed Decimal's
range, so this conversion is fallible. Financial normalization, conversion
between base, quote and contract quantities, and timestamp unit changes
remain outside these decoders.

## Input and verification

| Contract requirement | Behavior | Verification in `tests/conformance.rs` |
|---|---|---|
| C01.1 Exact value | ASCII `[+-]?[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?`, exponent magnitude ≤ 2,147,483,647. Numerical equality ignores insignificant zeros. | `common_exact_contract`, `decimal_exactness_and_boundaries` |
| C01.2 Binary | `decode_scaled` takes an i64 mantissa and unsigned decimal scale 0–28. `decode_i64_le` accepts exactly eight little-endian two's-complement bytes plus that external scale. Resolve protocol-specific sentinel values before decoding. | `common_exact_contract`, `signed_bounds_and_next_values` |
| C01.3 Range | Reject overflow of the significant magnitude or aligned coefficient in checked i128 arithmetic, including before tick division. Reject any inexact rescaling or division. | `signed_bounds_and_next_values`, `intermediate_alignment_and_decimal_conversion_cannot_wrap`, `divisibility_matches_integer_lattice_in_both_directions` |
| C01.4 Field settings | Reject invalid scales, unavailable tick metadata and forbidden negative values. | `reject_invalid_metadata_and_negative_fields` and the Live integration case |
| C02 signed binary fields | `DecodeExponent::decode_exponent` accepts an i64 mantissa and i8 exponent, with value mantissa × 10^exponent. Validate wire nulls before this call. | `signed_binary_exponents` |

The integer paths operate directly on bytes or scaled integers. Decimal is
used for tick metadata at initialization and optional output conversion.
Shared and Lab retain their existing canonical representations and parsers.

Run from the repository root with the locked dependencies available.

```bash
cargo test --locked -p marketforge-numerical
cargo test --locked -p marketforge-live --features numerical --test numerical
cargo bench --locked -p marketforge-numerical --bench decode
```

The benchmark first checks expected cents from the synthetic fixture.
Each decoder cycles through the same inputs synchronously. Initialization,
valid text, scaled mantissas, malformed tokens and overflow are measured
separately. Each case warms up for 1,000 operations and reports three
100,000-operation samples with elapsed nanoseconds and operations per
second. The samples include loop and fixture selection costs. They do
not establish a performance advantage.
