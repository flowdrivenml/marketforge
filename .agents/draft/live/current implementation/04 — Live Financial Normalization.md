# 04 — Live Financial Normalization

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
e9821a46a1373bde2c499d0bcd5c71ed02f06764
```

This document describes the existing Live financial normalization
infrastructure.

It examines:

- Native message extraction.
- Financial format compilation.
- Instrument identity.
- Numeric representation.
- Timestamp normalization.
- Trade normalization.
- Depth normalization.
- REST normalization.
- Contract quantity interpretation.
- Historical and Live financial compatibility.
- Existing verification.
- Current implementation limitations.

The findings are based on source inspection.

No fresh compilation, test execution or exchange acquisition
was performed.

---

## 2. Purpose

The normalization subsystem converts exchange-native financial
observations into MarketForge's canonical financial representation.

For example:

```text
Binance native trade
Bybit native trade
OKX native trade
Bitget native trade
Gate.io native trade
          │
          ▼
Canonical MarketForge Trade
```

The same principle applies to native order-book observations.

Normalization establishes the financial meaning and representation
of an observation.

It does not independently establish:

- Complete financial history.
- Trade sequence continuity.
- Duplicate-free publication.
- Authoritative order-book synchronization.
- Successful financial recovery.
- Durable financial recording.

Those responsibilities belong to the corresponding downstream
subsystems.

---

## 3. Source Organization

The Live normalization implementation resides within:

```text
engine/src/live/infrastructure/normalization/
├── context.rs
├── envelope.rs
├── extraction.rs
├── facade.rs
├── message.rs
├── numeric.rs
├── quantity.rs
├── side.rs
├── symbol_type.rs
├── mod.rs
│
├── trades/
│   ├── decoder.rs
│   ├── fields.rs
│   ├── plan.rs
│   ├── mod.rs
│   │
│   ├── websocket/
│   │   ├── compiler.rs
│   │   ├── decoder.rs
│   │   └── mod.rs
│   │
│   └── rest/
│       ├── compiler.rs
│       ├── decoder.rs
│       ├── ingestion.rs
│       └── mod.rs
│
└── depth/
    ├── compiler.rs
    ├── plan.rs
    ├── mod.rs
    │
    ├── websocket/
    │   ├── decoder.rs
    │   ├── fields.rs
    │   └── mod.rs
    │
    └── rest/
        ├── compiler.rs
        ├── decoder.rs
        ├── fields.rs
        ├── plan.rs
        └── mod.rs
```

Shared canonical financial models reside within:

```text
engine/src/shared/domain/canonical/
```

Shared normalization utilities also exist within:

```text
engine/src/shared/normalization/
```

However, Live currently contains its own implementations of
several financial normalization primitives.

This distinction is important when examining Historical and
Live financial equivalence.

---

## 4. Architectural Overview

The principal normalization flow is:

```text
Native exchange message
           │
           ▼
Native message envelope validation
           │
           ▼
Record extraction
           │
           ▼
Instrument identity validation
           │
           ▼
Native field interpretation
           │
           ├── Timestamp normalization
           ├── Price normalization
           ├── Quantity normalization
           ├── Trade-side interpretation
           └── Native sequence extraction
           │
           ▼
Canonical financial observations
           │
           ▼
NormalizedMessage
           │
           ▼
Source financial integrity
```

The implementation separates native message interpretation
from financial continuity management.

A successfully normalized event may still be rejected by
the downstream integrity layer.

---

## 5. NormalizerFactory

The central construction authority is:

```rust
NormalizerFactory
```

Relevant implementation:

```text
normalization/facade.rs
```

The factory receives:

- Shared exchange configuration store.
- Shared financial format configuration store.
- Normalizer resource limits.
- Quantity precision policy.

It constructs a Normalizer for a specific financial Source.

Conceptually:

```text
Persistent Source definition
          +
Exchange configuration
          +
Financial format
          +
Instrument specifications
          +
Normalization limits
          =
Source-specific Normalizer
```

The normalizer does not independently query the instrument
catalogue for every incoming financial observation.

The applicable financial context is resolved before
normalizer construction.

---

## 6. NormalizationContext

The existing immutable financial context is:

```rust
NormalizationContext
```

Relevant implementation:

```text
normalization/context.rs
```

The context retains applicable:

| Field | Purpose |
|---|---|
| stream_id | Authoritative logical Source identity |
| instrument_id | MarketForge instrument identity |
| exchange | Native exchange identity |
| symbol | Native instrument symbol |
| market_category | Spot, linear or inverse category |
| instrument_type | Instrument classification |
| base_asset | Base economic asset |
| quote_asset | Quote economic asset |
| settlement_asset | Settlement asset |
| quantity_type | Native quantity denomination |
| contract_value | Economic value of one contract |
| contract_value_asset | Contract-value denomination |
| channel | Trades or depth |

The context is constructed from an existing validated
Source creation request.

Contract values are parsed directly into decimal
representations.

The implementation does not require a floating-point
intermediate value.

### Architectural significance

Financial normalization must be instrument-aware.

For example, two instruments may report:

```text
Native quantity: 100
```

while those quantities mean:

```text
100 BTC

100 USDT

100 contracts
```

The same native numerical value can represent completely
different financial exposure.

The normalization context establishes the information
necessary to interpret that value.

---

## 7. Normalizer Interface

The principal runtime representation is:

```rust
Normalizer
```

Its applicable interfaces include:

```rust
normalize_ws(...)

normalize_rest_trades(...)

normalize_rest_depth(...)

supports_rest()

context()

stream_id()
```

Internally, the normalizer retains a compiled decoder
appropriate to the Source channel.

Conceptually:

```text
Normalizer
├── NormalizationContext
├── WebSocket decoder
└── Optional REST decoder
```

A trade normalizer does not automatically become a depth
normalizer.

A REST endpoint capability also does not independently
establish that a compatible normalization decoder exists.

---

## 8. Format Compilation

The normalization implementation compiles applicable
configuration into executable decoding plans.

```text
Native format TOML
        ↓
Configuration validation
        ↓
Normalization compiler
        ↓
Compiled extraction and financial plans
        ↓
Runtime decoder
```

The trade normalization compiler constructs applicable:

- Record extraction plan.
- Native field mapping.
- Native side interpretation.
- Timestamp representation.
- Quantity denomination declaration.
- Instrument identity validation.
- Message-envelope validation.
- Precision policy.
- Native sequence handling.

Depth normalization similarly compiles applicable:

- Bid and ask extraction.
- Native level layout.
- Native value types.
- Timestamp metadata.
- Sequence metadata.
- Supported message classification.

This avoids repeatedly interpreting the complete TOML
configuration for every incoming observation.

Some depth behavior retains and uses the validated
configuration directly.

Do not assume that every declared format option has been
compiled into a fully supported runtime operation.

---

## 9. Canonical Financial Representation

Live uses existing shared MarketForge canonical financial
models.

Relevant source:

```text
engine/src/shared/domain/canonical/
```

Important representations include:

```text
Trade

L2LevelUpdate

EventEnvelope

SequenceMetadata
```

The canonical numeric aliases include:

```rust
pub type Price = Decimal;
pub type Quantity = Decimal;
pub type ImpliedVolatility = Decimal;
pub type TimestampNs = i64;
```

The financial price and quantity representations use
`rust_decimal::Decimal`.

Canonical timestamps use signed 64-bit nanoseconds.

These are in-memory financial representations.

Do not confuse them with the wider decimal storage
representation used by some Historical Parquet
publications.

The effective financial arithmetic range remains constrained
by the actual in-memory numeric implementation.

---

## 10. Canonical Event Envelope

The canonical envelope identifies the originating
financial observation.

Its applicable fields include:

```text
event_timestamp_ns
system_timestamp_ns
exchange
instrument_id
symbol
stream_id
```

The envelope preserves the financial Source identity.

For example:

```text
Exchange:
    Binance

Instrument:
    MarketForge instrument ID

Symbol:
    BTCUSDT

Stream:
    Logical Binance BTCUSDT trade Source
```

Normalization must not substitute the identity of an
unrelated instrument merely because its symbol appears
similar.

The authoritative identity originates from the Source
definition and normalization context.

Native message identity is validated against that context.

---

## 11. Native Message Extraction

Relevant implementation:

```text
normalization/extraction.rs
normalization/envelope.rs
```

The generic extraction infrastructure interprets native
JSON structures.

The applicable configuration can describe:

- Native message root.
- Nested fields.
- Native record containers.
- Message types.
- Native channel identifiers.
- Native instrument identifiers.
- Topic identifiers.
- Required and optional fields.

For example:

```json
{
  "topic": "publicTrade.BTCUSDT",
  "data": [
    {
      "price": "65000.1",
      "quantity": "0.25"
    }
  ]
}
```

The field names above are illustrative.

The normalizer uses the configured native mapping.

It does not assume that every exchange places financial
data at the same JSON location.

### Optional versus missing fields

A field not represented by the applicable format may be
optional.

A field explicitly required by the compiled format must
not silently disappear from an observation.

This distinction is important for native trade identity,
financial quantities and sequence evidence.

---

## 12. Numeric Conversion

The existing Live numeric conversion implementation is:

```rust
NumericConverter
```

Relevant implementation:

```text
normalization/numeric.rs
```

Its responsibilities include:

- Exact decimal parsing.
- Signed integer parsing.
- Unsigned integer parsing.
- Price validation.
- Quantity validation.
- Timestamp conversion.
- Numeric overflow detection.

### Exact decimal strings

The implementation accepts ordinary decimal strings.

For example:

```text
"65000.12345678"
"0.00000001"
"125"
```

The strings are converted directly into `Decimal`.

The converter rejects unsupported scientific notation.

Values exceeding the supported decimal representation
must not silently become floating-point approximations.

---

## 13. Native JSON Numeric Representations

The implementation distinguishes two numeric conversion
paths.

### Ordinary decimal conversion

```rust
NumericConverter::decimal(...)
```

This supports:

- Decimal strings.
- Signed integer JSON numbers.
- Unsigned integer JSON numbers.

Fractional JSON number representations are rejected
through this ordinary conversion path.

### Lossless JSON conversion

```rust
NumericConverter::decimal_lossless_json(...)
```

This supports native decimal JSON numbers when their
original decimal representation has been preserved.

The Engine enables:

```text
serde_json/arbitrary_precision
```

This provides a mechanism for preserving native JSON
decimal representations without first converting them
into binary floating-point values.

### Important restriction

A JSON Value constructed from an already rounded `f64`
does not independently establish lossless native numeric
provenance.

The lossless conversion path is intended for ingress
that preserves the actual native decimal representation.

### Current implementation difference

Not every decoder uses the lossless JSON numeric path.

The ordinary trade field reader uses the stricter
decimal conversion functions for price and quantity.

The REST depth decoder explicitly supports a lossless
JSON path for original-byte decoding.

This is a deliberate distinction in the current code.

Whether all actual native exchange numeric representations
are accepted through the production paths requires
profile-specific verification.

---

## 14. Timestamp Normalization

The canonical timestamp representation is:

```text
Signed 64-bit Unix nanoseconds
```

The supported native timestamp units include:

| Unit | Meaning |
|---|---|
| Seconds | Integer Unix seconds |
| Milliseconds | Integer Unix milliseconds |
| Microseconds | Integer Unix microseconds |
| Nanoseconds | Integer Unix nanoseconds |
| DecimalMilliseconds | Decimal millisecond representation |
| DecimalSeconds | Decimal second representation |

Timestamp conversion uses the applicable configured unit.

For example:

```text
Native milliseconds:
    1790000000123

Canonical nanoseconds:
    1790000000123000000
```

The conversion uses checked arithmetic.

Unsupported overflow or sub-nanosecond precision must
not silently become a different timestamp.

The current trade decoder uses a nonnegative timestamp
validation path.

### Timestamp precision

A nanosecond canonical representation does not mean that
the exchange supplied nanosecond precision.

Converting a millisecond timestamp into nanoseconds
preserves its original time value.

It does not create additional native information.

---

## 15. Event Time Versus Receive Time

The canonical envelope distinguishes:

```text
event_timestamp_ns

system_timestamp_ns
```

### Event timestamp

Represents the applicable financial observation time.

Normally, this originates from the configured
exchange-native timestamp.

### System timestamp

Represents an applicable local observation or ingestion
time when captured and preserved.

These timestamps have different purposes.

```text
Exchange event occurs
          ↓
Exchange transmits message
          ↓
MarketForge receives message
          ↓
Normalization
          ↓
Financial publication
```

The timestamps associated with these stages may differ.

### Current decoder behavior

The inspected WebSocket trade and depth decoders
construct canonical envelopes with:

```rust
system_timestamp_ns: None
```

The decoder explicitly leaves receive-time ownership
to the transport ingestion boundary.

This is architecturally reasonable.

However, the complete production path must establish
whether a trusted receive timestamp is actually attached
and retained after decoding.

The decoder itself does not provide that guarantee.

---

## 16. Depth Timestamp Provenance

Depth normalization contains an additional timestamp
provenance representation.

```rust
pub enum DepthTimestampProvenance {
    Exchange,
    ReceiveTimeFallback,
}
```

This distinction is particularly important for REST
snapshots that do not provide an exchange timestamp.

### Native exchange timestamp

When an applicable native timestamp exists, the decoder
uses its normalized value.

The result explicitly identifies exchange timestamp
provenance.

### Receive-time fallback

When no mapped native snapshot timestamp exists, the
decoder can use a supplied trusted local timestamp.

The result distinguishes that fallback from actual
exchange event time.

Conceptually:

```text
REST snapshot without exchange timestamp
                  ↓
Use supplied local observation timestamp
                  ↓
Mark ReceiveTimeFallback
```

The message-level exchange timestamp remains unavailable.

The implementation does not claim that the fallback
originated from the exchange.

---

## 17. Confirmed REST Snapshot Timestamp Limitation

The actual Source recovery integration is implemented
within:

```text
engine/src/live/stream/source/depth_recovery.rs
```

The inspected implementation captures a local timestamp
when the completed recovery response is handled.

The source explicitly acknowledges that this is not the
original HTTP receive timestamp.

Conceptually:

```text
HTTP response arrives
         ↓
Recovery operation completes
         ↓
Completion reaches Source actor
         ↓
Local timestamp captured
         ↓
REST snapshot normalization
```

These stages may be separated by processing or scheduling
delay.

Consequently, the supplied fallback timestamp represents
completion handling rather than the actual original
transport reception boundary.

### Financial significance

This matters when using recorded financial data for:

- Latency analysis.
- Cross-exchange comparisons.
- Historical/Live parity.
- Bootstrap reconciliation.
- Event-time processing.
- Operational diagnostics.

### Recommended remaining work

Establish a precise receive-time contract at the actual
REST ingestion boundary.

Preserve that timestamp through:

```text
REST client
    ↓
ExchangeRestResponse
    ↓
Recovery completion
    ↓
Normalization
    ↓
Canonical provenance
```

Do not describe completion handling time as independently
verified original receive time.

---

## 18. Trade Normalization

The principal trade implementation resides within:

```text
normalization/trades/
```

Relevant types include:

```text
TradeNormalizationCompiler

CompiledTradeNormalizationPlan

TradeExtractionPlan

TradeFieldPlan

TradeDecoder
```

The complete trade normalization process is:

```text
Validate message envelope
          ↓
Extract native trade records
          ↓
Validate instrument identity
          ↓
Extract native financial fields
          ↓
Interpret aggressor side
          ↓
Normalize quantities
          ↓
Construct canonical Trade
```

Both WebSocket and REST trade decoders reuse the
applicable common canonical trade conversion path.

The transport-specific native extraction and validation
contracts remain separate.

---

## 19. Native Trade Fields

The existing field extraction plan maps native records
into an intermediate representation.

Conceptually:

```rust
NativeTradeFields {
    trade_id,
    price,
    native_quantity,
    timestamp_ns,
    native_side,
    sequence,
}
```

At this stage:

- Native quantity may still be signed.
- Aggressor side has not necessarily been interpreted.
- Contract quantity conversion has not occurred.
- Financial identity has not been deduplicated.
- Canonical quantity representations have not yet
  been constructed.

The intermediate representation separates native
financial interpretation from canonical conversion.

---

## 20. Native Trade Identity

The trade decoder can preserve native trade identifiers
as strings.

This supports exchanges whose native identity is:

- Numerical.
- String-based.
- Larger than a signed integer identifier.
- Not a contiguous sequence.

The original native identity must remain distinguishable
from a MarketForge delivery or recording position.

For example:

```text
Native trade ID:
    92837462

Router publication position:
    5321

Future recording offset:
    106543
```

These values belong to different identity domains.

Normalization preserves the available native trade
identity.

The trade integrity layer decides whether that identity
has already been observed or whether a discontinuity
exists.

---

## 21. Trade Instrument Validation

The decoder validates applicable:

- Expected exchange.
- Expected market category.
- Source channel.
- Native record symbol.
- Native message envelope.
- Configured native instrument discriminator.
- Declared native quantity denomination.

For example, an ETHUSDT message must not be accepted
as a BTCUSDT trade merely because both use the same
exchange-native JSON schema.

Native symbols are matched against the authoritative
Source context.

The decoder does not independently construct arbitrary
symbol aliases.

### Native discriminators

Some exchange formats provide an additional symbol-type
or instrument-category discriminator.

The existing `SymbolTypeValidator` supports applicable
configured values and missing-field policies.

This helps prevent mixing instruments that use similar
symbols but different financial classifications.

---

## 22. Aggressor-Side Normalization

The trade-side implementation resides within:

```text
normalization/side.rs
```

Its main authority is:

```rust
AggressorSideNormalizer
```

The existing implementation supports two principal
strategies.

### Explicit native side mapping

The native message supplies a side field.

Examples of native representations include:

```text
"Buy"
"Sell"

"buy"
"sell"

true
false
```

The applicable format determines the financial meaning.

The implementation distinguishes JSON booleans, strings
and integer values rather than treating every similar
textual representation as interchangeable.

### Signed quantity interpretation

Some exchanges represent trade direction through the
sign of native quantity.

Conceptually:

```text
Positive quantity:
    Configured positive aggressor side

Negative quantity:
    Opposite aggressor side
```

The native quantity magnitude is then interpreted as a
positive financial quantity.

The actual sign convention must originate from the
configured exchange contract.

It must not be guessed from the exchange name.

---

## 23. Maker and Taker Semantics

Aggressor side is not necessarily identical to the
native field's literal name.

For example, a native field may indicate whether the
buyer was the maker.

The corresponding canonical aggressor side depends on
the native maker/taker contract.

Conceptually:

```text
Buyer is maker
        ↓
Seller is aggressor
        ↓
Canonical sell trade
```

The inverse relationship applies when the buyer is the
aggressor.

The format configuration must establish the applicable
mapping.

The normalization layer does not infer aggressor side
from price movement or the previous trade.

---

## 24. Canonical Trade Output

The existing canonical trade representation contains
applicable fields including:

```text
Event envelope

Native trade ID

Native sequence

Aggressor side

Price

Base quantity

Quote quantity

Contract quantity

Optional supplementary attributes
```

The decoder constructs canonical financial observations
without directly publishing them to the StreamRouter.

The trade batch first becomes:

```rust
NormalizedTrades
```

The batch retains:

- Source stream identity.
- Normalization source.
- Trade-record semantics.
- Canonical trade observations.

The downstream Source integrity layer owns financial
acceptance.

---

## 25. Atomic Trade Batch Decoding

The trade decoder processes all records in a native
message into a local canonical batch.

Conceptually:

```text
Native message
├── Trade A
├── Trade B
└── Trade C
```

If one record cannot be normalized, the decoder returns
an error rather than returning an apparently complete
partially decoded message.

The current decoder accumulates decoded trades and
returns the normalized batch only after the complete
record-processing operation succeeds.

The downstream financial integrity implementation
determines how the failure affects Source coverage
and subsequent recovery.

This is different from independently dropping malformed
records and continuing without a financial limitation.

---

## 26. Supplementary Trade Attributes

The canonical Trade model supports optional
supplementary financial attributes.

Examples include:

```text
is_rpi

trade_iv

mark_iv

index_price

mark_price
```

Some financial format profiles also declare native
attribute preservation requirements.

However, the inspected individual trade decoder
constructs these supplementary fields as:

```rust
is_rpi: None,
trade_iv: None,
mark_iv: None,
index_price: None,
mark_price: None,
```

This is a confirmed implementation boundary.

### Consequence

The presence of an optional field in the canonical
schema does not prove that the Live normalizer populates
that field.

Similarly, a format-level attribute declaration does not
independently establish that the attribute survives the
current decoder.

### Recommended remaining work

Determine which supplementary attributes are required
for supported current feeds.

Implement their configured decoding where applicable.

Preserve unavailable attributes as unavailable.

Do not populate values merely to satisfy a canonical
schema.

For future financial analytics, attributes such as RPI
classification may have meaningful analytical value.

---

## 27. Aggregated Trade Support

The normalization architecture contains an explicit
distinction between:

```text
Individual executions

Exchange-aggregated trade records
```

The trade format compiler can construct aggregated
trade semantics and retain applicable aggregate identity
field plans.

These may describe:

```text
Aggregate trade ID

First native trade ID

Last native trade ID
```

However, the current `TradeDecoder` constructor explicitly
rejects aggregated trade plans.

The inspected production individual trade decoder only
supports:

```text
TradeRecordSemantics::Individual
```

### Financial significance

An aggregated trade record must not be expanded into
fabricated individual executions.

For example:

```text
Aggregate quantity: 10 BTC

Underlying execution count: 5
```

does not establish the quantity of each individual
execution.

If aggregated trade support becomes necessary, it must
retain its actual native financial semantics.

### Current status

```text
Aggregation configuration:
    Present.

Aggregation plan representation:
    Present.

Production aggregate decoding:
    Not supported.
```

This is an explicit current limitation.

It does not necessarily block the existing individual
trade workload.

---

## 28. Quantity Normalization

Quantity interpretation is one of the principal financial
responsibilities of normalization.

Relevant implementation:

```text
normalization/quantity.rs
```

The central authority is:

```rust
QuantityNormalizer
```

The current quantity representation distinguishes:

```rust
QuantityType::Base

QuantityType::Quote

QuantityType::Contracts
```

The resulting canonical representation contains:

```rust
CanonicalQuantities {
    quantity_base,
    quantity_quote,
    quantity_contracts,
    was_rounded,
}
```

The quantity normalizer preserves the native quantity
representation and derives additional compatible
representations.

It does not determine the quantity denomination from
the instrument symbol alone.

---

## 29. Base-Denominated Quantity

Assume a financial observation contains:

```text
Price:
    60,000 USDT per BTC

Native quantity:
    0.25 BTC
```

The quantity is already expressed in base-asset units.

The canonical result is:

```text
quantity_base:
    0.25 BTC

quantity_quote:
    15,000 USDT

quantity_contracts:
    None
```

The applicable calculation is:

```text
quote quantity = base quantity × price
```

The native base quantity is preserved.

The derived quote quantity is separate.

---

## 30. Quote-Denominated Quantity

Assume a native observation contains:

```text
Price:
    60,000 USDT per BTC

Native quantity:
    15,000 USDT
```

The native quantity is already expressed in quote-asset
units.

The canonical result is:

```text
quantity_quote:
    15,000 USDT

quantity_base:
    0.25 BTC

quantity_contracts:
    None
```

The applicable calculation is:

```text
base quantity = quote quantity / price
```

Unlike multiplication, division may produce a
non-terminating decimal result.

This is particularly important for the current Live
precision policy.

---

## 31. Base-Denominated Contracts

Assume an instrument specification establishes:

```text
Contract value:
    0.01 BTC per contract

Native quantity:
    20 contracts

Price:
    60,000 USDT per BTC
```

The resulting quantities are:

```text
quantity_contracts:
    20

quantity_base:
    0.20 BTC

quantity_quote:
    12,000 USDT
```

The calculations are:

```text
base quantity = contracts × contract value

quote quantity = base quantity × price
```

The original native contract count remains available.

This is important for preserving the instrument's actual
financial denomination.

---

## 32. Quote-Denominated Contracts

Assume an inverse instrument specification establishes:

```text
Contract value:
    100 USD per contract

Native quantity:
    20 contracts

Price:
    60,000 USD per BTC
```

The resulting quantities are:

```text
quantity_contracts:
    20

quantity_quote:
    2,000 USD

quantity_base:
    0.033333333333...
```

The calculations are:

```text
quote quantity = contracts × contract value

base quantity = quote quantity / price
```

The native contract count and quote face value can be
represented exactly.

The derived base quantity cannot be represented as a
finite exact decimal in this example.

This is not corrupt native exchange data.

It is a mathematical consequence of the instrument's
economic denomination.

---

## 33. Contract Denomination Resolution

The Live quantity normalizer determines the contract
conversion path by comparing:

```text
contract_value_asset
```

against the instrument's:

```text
base_asset

quote_asset
```

For example:

```text
Contract value denomination = BTC

Base asset = BTC

Interpret contract face quantity as base-denominated.
```

Alternatively:

```text
Contract value denomination = USD

Quote asset = USD

Interpret contract face quantity as quote-denominated.
```

The implementation rejects unsupported third-asset
contract denominations.

It also rejects missing or invalid contract
specifications.

### Architectural importance

Do not assume that every financial instrument's native
quantity is a contract count merely because the
instrument is a derivative.

Some derivative market-data feeds report native base
or quote quantities directly.

The native feed representation must agree with the
actual instrument and format contract.

---

## 34. Quantity Precision Policy

The existing precision representation is:

```rust
pub enum QuantityPrecisionPolicy {
    Exact,
    Round {
        decimal_places: u32,
    },
}
```

### Exact

The current division implementation calculates a quotient
and attempts to establish exactness by multiplying the
result back by the denominator.

If its exactness check fails, the operation returns:

```text
InexactDivision
```

### Round

The rounding policy permits a derived quotient to be
rounded to the configured number of decimal places.

The current implementation uses an explicit rounding
strategy:

```text
MidpointAwayFromZero
```

The maximum configured decimal places is 28.

The result also reports whether the derived quantity
required rounding.

### Qualification

The existing reverse-multiplication exactness check is
an implemented safeguard.

Its behavior at decimal representation boundaries
requires additional verification.

Do not assume that checked decimal multiplication and
division independently guarantee arbitrary-precision
mathematical exactness.

---

## 35. Confirmed Issue: Production Exactness Versus Test Rounding

This is one of the principal findings of the
normalization review.

The production normalizer defaults are:

```rust
NormalizerLimits {
    max_trade_records: 1024,
    max_depth_levels: 4096,
    precision: QuantityPrecisionPolicy::Exact,
}
```

The normal Live application constructs its Source
initialization limits using defaults.

Consequently, the normal production Source path uses
the exact quantity precision policy.

However, important exchange normalization tests compile
their decoders with:

```rust
QuantityPrecisionPolicy::Round {
    decimal_places: 18,
}
```

This occurs in applicable:

```text
Canonical WebSocket trade fixtures.

WebSocket depth fixtures.

REST trade normalization fixtures.

REST depth normalization fixtures.
```

### Consequence

A financial observation may decode successfully in an
existing exchange fixture test while failing through
the normal production precision policy.

This is particularly relevant for:

- Quote-denominated native quantities.
- Inverse derivative contracts.
- Other quantities requiring non-terminating division.

For example:

```text
Native quote face quantity:
    100 USD

Price:
    3 USD per base unit

Derived base quantity:
    33.333333333333...
```

Rejecting such an observation merely because its derived
quantity cannot be represented exactly may make an
otherwise valid financial feed unusable.

### Required correction

Establish one authoritative precision contract for
derived financial quantities.

The policy should preserve:

- Exact native price.
- Exact native quantity.
- Exact contract count where supplied.
- Exact contract face quantity when representable.
- Explicitly controlled derived-quantity precision.
- Appropriate rounding evidence.

Do not treat native financial values and derived economic
representations as having identical exactness requirements.

The final production precision policy must be exercised
by the exchange fixture tests.

---

## 36. Rounding Provenance

The existing `CanonicalQuantities` intermediate
representation contains:

```rust
was_rounded: bool
```

This allows the quantity normalizer to identify that
a derived financial representation required rounding.

However, the inspected trade and depth decoders transfer
the resulting quantity fields into canonical events
without transferring this flag into those canonical
financial models.

Conceptually:

```text
QuantityNormalizer
├── quantity_base
├── quantity_quote
├── quantity_contracts
└── was_rounded

Canonical event
├── quantity_base
├── quantity_quote
└── quantity_contracts
```

The normalization-stage rounding observation does not
survive this particular canonical construction boundary.

### Current limitation

The existing canonical representation does not establish
per-event rounding provenance through this field.

This matters when defining exact financial compatibility
between Historical and Live observations.

### Recommended remaining work

Determine the appropriate precision evidence contract.

Possible approaches include:

- A documented uniform derived-quantity precision policy.
- Publication-level normalization provenance.
- Event-level precision evidence where required.

Do not automatically add a new field to every canonical
event without evaluating the actual analytical and
storage requirements.

---

## 37. Depth Normalization

The depth normalization implementation resides within:

```text
normalization/depth/
```

Its principal types include:

```text
DepthNormalizationCompiler

DepthLevelPlan

DepthMetadataPlan

DepthDecoder

RestDepthDecoder
```

The depth decoder transforms a complete native
order-book observation into:

```rust
NormalizedDepth
```

The representation preserves the distinction between:

```text
Snapshot

Delta
```

It also retains applicable sequence and timestamp
metadata.

The decoder does not independently commit those
observations into the authoritative order book.

---

## 38. Native Depth Level Representation

Different exchanges represent their native order-book
levels differently.

### Array representation

For example:

```json
[
  ["60000.0", "1.25"],
  ["59999.5", "0.75"]
]
```

### Object representation

For example:

```json
[
  {
    "price": "60000.0",
    "quantity": "1.25"
  }
]
```

The field names are illustrative.

The applicable compiled depth level plan describes:

- Bid location.
- Ask location.
- Native level representation.
- Price field or index.
- Quantity field or index.
- Optional order-count field or index.
- Native numeric representation.

The decoder does not assume that every exchange uses
the same native order-book format.

---

## 39. Snapshot and Delta Classification

The existing WebSocket depth decoder supports multiple
native message classification mechanisms.

Examples include:

```text
Message type field

Native action field

Full-snapshot discriminator

REST-initialized delta-only stream
```

Conceptually:

```text
Bybit-style:
    type = snapshot / delta

OKX-style:
    action = snapshot / update

Other configured profiles:
    Native snapshot discriminator
```

The actual values originate from the format
configuration.

The decoder rejects unknown classification values.

It does not arbitrarily classify a message as an
authoritative snapshot.

### REST-initialized streams

For formats explicitly using REST snapshot
synchronization, WebSocket observations can be
classified as deltas according to the supported
configuration.

The depth integrity layer then coordinates REST
snapshot initialization and incremental sequence
bridging.

---

## 40. Canonical Depth Levels

Each normalized native level becomes an applicable
canonical `L2LevelUpdate`.

The representation includes:

```text
Canonical financial envelope

Book side

Native price

Base quantity

Quote quantity

Contract quantity

Optional order count
```

The decoder preserves native bid or ask identity.

It does not independently calculate cross-exchange
aggregated liquidity.

It also does not replace native price keys with
converted valuation prices.

Those are separate downstream operations.

---

## 41. Zero-Quantity Deletion

Trade and depth quantities have different validity
requirements.

### Trades

The canonical execution quantity must be strictly
positive.

### Depth

A zero quantity can represent a valid price-level
deletion.

For example:

```text
Bid price:
    60,000

Resulting quantity:
    0
```

This means that the corresponding price level should
be removed when the applicable depth update is accepted.

The quantity normalizer explicitly permits zero
depth quantities.

It rejects negative absolute depth quantities.

The downstream authoritative book applies the
corresponding financial update.

---

## 42. Logical Depth Event Boundaries

A depth message may contain multiple bid and ask
operations.

For example:

```text
One native depth observation
├── Bid update
├── Bid deletion
├── Ask update
└── Ask deletion
```

These operations belong to one logical native
financial observation.

The normalized depth representation retains the
applicable complete level population together with
its message classification and sequence metadata.

Conceptually:

```text
NormalizedDepth
├── Snapshot or delta
├── Native sequence evidence
├── Message timestamp
├── Declared depth
└── Canonical level updates
```

The complete message is decoded before being returned.

A malformed price level does not result in a silently
accepted partial normalized depth message.

### Recording significance

The future PostgreSQL recording architecture must
preserve these logical financial event boundaries.

Storing isolated L2 rows without their original
snapshot, delta and sequence context may be
insufficient for later financial reconstruction.

---

## 43. Native Depth Sequence Metadata

The depth decoder preserves applicable native sequence
information.

Depending on the exchange, this may include:

- First update ID.
- Last update ID.
- Previous update ID.
- Native sequence ID.
- Previous sequence ID.
- Cross-sequence information.

Different exchanges establish different sequence
contracts.

Normalization does not need to transform every native
sequence into one fabricated universal consecutive
sequence.

Instead, it preserves the available native evidence.

The depth integrity implementation determines its
applicable continuity meaning.

---

## 44. Depth Coverage

The normalized depth representation can contain an
applicable declared depth.

For example:

```text
Requested depth:
    50 levels per side
```

This is distinct from the number of levels contained
in an individual update.

An incremental update may contain only one changed
price level.

That does not establish that the subscription contains
only one level of retained book coverage.

Similarly, the number of levels in a snapshot does
not independently establish unlimited order-book
coverage.

The normalized representation preserves unavailable
declared-depth information as unavailable.

The authoritative depth integrity subsystem owns
the actual retained coverage contract.

---

## 45. Empty Depth Messages

The normalized depth representation can structurally
represent empty snapshots or deltas.

This is necessary because native exchanges may have
different rules concerning:

- Empty updates.
- Keepalive messages.
- Sequence-only observations.
- Book resets.
- Maintenance behavior.

An empty normalized message must not automatically
be interpreted as:

```text
Delete the entire order book.
```

Nor must it automatically be treated as a harmless
keepalive.

The corresponding financial format and depth
integrity policy determine the actual meaning.

---

## 46. Native Depth Quantity Compatibility

The trade decoder explicitly validates a compiled
declared native quantity type when available.

For example:

```text
Trade format:
    contracts

Instrument context:
    base
```

produces a quantity-unit mismatch.

The inspected WebSocket depth decoder validates its
channel, exchange, market and instrument identity.

However, its inspected context validation does not
contain an equivalent explicit comparison between
the profile's raw quantity denomination and the
instrument context quantity type.

The depth quantity conversion subsequently uses:

```rust
context.quantity_type()
```

### Consequence

The consistency of native depth denomination and
instrument quantity metadata requires particular
attention.

A configured profile can declare a native financial
quantity representation that is not independently
enforced at this decoder boundary.

Other applicable Source compatibility checks must be
examined before establishing the full production
consequence.

### Recommended remaining work

Establish consistent native quantity compatibility
validation for both trade and depth normalization.

Verify that native quantity metadata comes from
authoritative instrument and feed semantics.

---

## 47. Bitget Inverse Normalization

The Bitget inverse depth format currently declares:

```toml
raw_unit = "requires_verification"
```

The corresponding trade format contains provisional
native field-mapping comments.

This establishes a known unresolved financial
representation issue.

### Current risk

If the actual native quantity denomination is not
established, the normalizer cannot reliably determine
the corresponding base, quote and contract quantities.

For example:

```text
Native value:
    100
```

could mean:

```text
100 contracts

100 USD

100 units of the base asset
```

These interpretations are financially different.

### Verification requirement

Use actual native Bitget inverse observations together
with verified instrument specifications.

Establish:

- Native trade quantity denomination.
- Native depth quantity denomination.
- Applicable contract value.
- Contract denomination asset.
- Native instrument identity.
- Snapshot and delta representation.

Do not infer the missing financial semantics from
similar Bitget spot or linear profiles.

---

## 48. REST Trade Normalization

The REST trade normalization implementation resides
within:

```text
normalization/trades/rest/
```

The principal types include:

```text
RestTradeNormalizationCompiler

RestTradeDecoder

RestTradeIngestion
```

REST trade responses can use a different native
record structure from WebSocket messages.

For example:

```text
WebSocket price field:
    p

REST price field:
    price
```

The REST compiler constructs the applicable
endpoint-specific extraction and field plan.

It reuses appropriate canonical trade conversion
infrastructure.

### Identity validation

The REST normalization path validates applicable:

- Request profile.
- Response profile.
- Requested endpoint.
- Response endpoint.
- Expected exchange.
- Expected market.
- Source channel.
- Native requested instrument.

This is important when a REST response does not
contain the instrument identity independently in
every native record.

The caller must preserve the actual request-response
association.

---

## 49. REST Trade Decoder Selection

The current NormalizerFactory selects its REST trade
decoder using:

1. The configured recovery endpoint when it provides
   a trade normalization mapping.

2. Otherwise, the configured recent-trades endpoint
   when it provides an applicable mapping.

This establishes one selected REST trade decoder
for the Source.

### Binance Spot compatibility

The implementation includes special handling for
Binance Spot historical trades.

Where applicable, it reuses the compatible recent
trade normalization mapping for the historical endpoint.

The historical endpoint's own request and application
response configuration are retained.

### Current limitation

The REST normalization facade does not establish
a general independently compiled decoder registry
for every available trade endpoint.

This matters when extending automatic recovery to
additional historical endpoint representations.

The existence of an endpoint in `StreamRestCapabilities`
does not independently prove that `Normalizer` supports
normalizing its returned records.

Future recovery work should preserve this distinction.

---

## 50. REST Depth Normalization

The REST depth implementation resides within:

```text
normalization/depth/rest/
```

Its principal decoder is:

```rust
RestDepthDecoder
```

The decoder constructs a normalized snapshot from:

```text
Native REST response

Normalization context

Trusted supplied local timestamp

Authorized requested depth
```

It validates applicable:

- Exchange and market identity.
- Source channel.
- Positive requested depth.
- Positive supplied local timestamp.
- Native response structure.
- Snapshot identity.
- Native sequence metadata.
- Applicable timestamp metadata.
- Native level representation.
- Bid and ask quantities.

The result is a normalized snapshot.

It is not yet an authoritative synchronized book.

---

## 51. REST Snapshot Depth Validation

The REST depth decoder distinguishes:

```text
Requested depth

Maximum decoder level budget
```

The requested depth determines the authorized
per-side snapshot population.

For example:

```text
Requested depth:
    100
```

can allow:

```text
100 bids

100 asks
```

The decoder explicitly checks each side against
the requested depth.

The level extraction implementation also maintains
its applicable aggregate resource bound.

This avoids confusing a per-side native depth limit
with a combined bid-plus-ask count.

---

## 52. REST Response Representation Boundary

The byte-oriented REST depth decoder expects the
applicable original native JSON representation.

However, the current production Source recovery
integration receives an already parsed JSON response.

It then performs:

```rust
serde_json::to_vec(response.body())
```

before invoking:

```rust
normalize_rest_depth(...)
```

Conceptually:

```text
Original HTTP response bytes
              ↓
Parsed JSON Value
              ↓
Serialized JSON bytes
              ↓
Parsed JSON Value
              ↓
Depth normalization
```

This is a confirmed redundant representation
transition in the inspected production path.

### Numeric correctness qualification

The Engine enables arbitrary-precision JSON number
representation.

Consequently, parsing and reserializing the existing
JSON Value does not automatically establish numeric
precision loss.

No actual precision corruption was demonstrated during
this inspection.

However, the intermediate bytes are not the original
HTTP payload bytes.

### Recommended remaining work

Review the REST response and normalization interfaces.

Prefer a coherent path that preserves the required
native decimal provenance without unnecessary
serialization and parsing.

Retain the existing response-size and financial
validation contracts.

Do not introduce a second independent REST client.

---

## 53. Current Normalization Resource Limits

The production default normalizer limits are:

| Resource | Default |
|---|---:|
| Maximum trade records | 1024 |
| Maximum depth levels | 4096 |
| Quantity precision | Exact |

These limits are supplied through:

```rust
NormalizerLimits
```

They participate in the Source initialization limits.

The current application uses default Source initialization
limits rather than exposing a complete normalization
precision and resource configuration through general TOML.

### Important qualification

The limits constrain specific normalization operations.

They do not establish:

- Complete Source memory consumption.
- Complete WebSocket memory consumption.
- Total canonical publication memory.
- Complete process resource usage.

The future Resource Manager must account for the
appropriate wider workload resources.

---

## 54. Historical and Live Normalization

MarketForge already shares canonical financial models
between Historical and Live execution.

However, sharing canonical structures does not
automatically establish identical normalization behavior.

The inspected quantity implementations reside within:

```text
Historical/shared:

engine/src/shared/normalization/quantity.rs
```

and:

```text
Live:

engine/src/live/infrastructure/normalization/quantity.rs
```

These implementations use similar financial formulas.

However, their current financial contracts are not
identical.

---

## 55. Historical Versus Live Quantity Differences

### Contract interpretation

The shared Historical quantity implementation selects
its contract conversion path using:

```text
ContractKind::Linear

ContractKind::Inverse
```

The Live implementation selects the conversion path
using the contract denomination asset relative to
the base and quote assets.

For correctly classified conventional contracts,
these approaches may produce equivalent results.

However, their validation and source-of-truth
contracts differ.

### Division precision

The inspected shared Historical quantity helper uses:

```rust
checked_div(...)
```

without the Live exactness check and explicit
precision-policy representation.

Live defaults to:

```text
QuantityPrecisionPolicy::Exact
```

and can reject division results that the shared
Historical helper accepts.

### Zero quantity

The shared quantity helper requires strictly positive
raw quantities.

The Live quantity implementation separately permits
zero absolute depth quantities for deletion.

Historical depth processing has additional operation-
specific handling.

Therefore, this comparison concerns the inspected
quantity helpers rather than asserting that all
Historical depth deletion handling is incorrect.

---

## 56. Financial Parity Requirements

Historical and Live normalization should establish
compatible financial interpretations for equivalent
native observations.

For example:

```text
Historical native trade
           ↓
Historical normalization
           ↓
Canonical quantities

Live native trade
           ↓
Live normalization
           ↓
Canonical quantities
```

Where the financial input representation is equivalent,
the resulting financial values should follow a
compatible normalization contract.

This is particularly important for future:

- Historical research.
- Backtesting.
- Live financial processing.
- PostgreSQL recording.
- Bootstrap reconciliation.
- Spectra state initialization.
- Feature generation.

### Required investigation

Compare actual Historical and Live output for
representative observations using:

- Base-denominated quantities.
- Quote-denominated quantities.
- Linear contracts.
- Inverse contracts.
- Fractional native quantities.
- Non-terminating derived divisions.
- Large decimal values.
- Precision boundaries.
- Depth deletion.
- Missing optional quantities.

Prefer shared financial primitives where their
contracts can be made genuinely compatible.

Do not force Historical and Live transport-specific
message decoding to become identical.

---

## 57. Existing Verification Infrastructure

The existing deterministic normalization tests reside
within:

```text
engine/tests/live/integration/normalization/
├── depth_integrity.rs
├── fixtures.rs
├── main.rs
├── rest.rs
└── websocket.rs
```

Exchange-specific normalization contracts reside within:

```text
engine/tests/live/exchanges/contracts/normalization/
├── canonical_fixtures.rs
├── rest_depth.rs
├── trade_compiler.rs
├── trade_fixtures.rs
├── websocket_depth.rs
├── websocket_fixtures.rs
└── mod.rs
```

Relevant Cargo test targets include:

```text
live_normalization

live_exchange_contracts
```

Additional unit verification exists within the
normalization implementation.

The existence of these tests establishes substantial
verification infrastructure.

It does not establish fresh passing results for
the inspected revision.

---

## 58. Existing Trade Fixture Verification

The canonical WebSocket trade verification includes:

```text
decodes_all_real_websocket_trades_to_canonical
```

The test enumerates all fifteen maintained trade
format profiles.

It validates applicable:

- Instrument identity.
- Native trade identity.
- Stream identity.
- Positive price.
- Event timestamps.
- Canonical financial quantities.

The test explicitly uses:

```rust
QuantityPrecisionPolicy::Round {
    decimal_places: 18,
}
```

and a larger trade-record limit than the default
production normalizer.

### Bitget inverse qualification

The inspected fixture test labels its Bitget inverse
instrument context as:

```text
MOCK INSTRUMENT
```

This is significant.

The test's existence does not independently establish
verified Bitget inverse production instrument
metadata.

Actual fixture provenance must remain distinguishable
from simulated instrument context.

---

## 59. Existing Depth Fixture Verification

The existing depth contract tests cover applicable:

- Native WebSocket depth messages.
- REST snapshots.
- Foreign instrument rejection.
- Wrong subscription topic rejection.
- Unsupported message classification.
- Multiple snapshot record rejection.
- Invalid price rejection.
- Invalid quantity rejection.
- Atomic decoding.
- Native order-count preservation.
- Zero-quantity deletion.
- Sequence metadata.
- Timestamp provenance.
- Requested snapshot depth.

Important existing tests include:

```text
rejects_invalid_price_without_partial_output

rejects_invalid_quantity_without_partial_output

preserves_zero_quantity_for_depth_deletion

preserves_okx_native_order_counts

rejects_gateio_futures_foreign_record_symbol

rest_snapshots_without_native_timestamp_use_receive_time

bitget_rest_snapshots_preserve_exchange_timestamp_provenance

preserves_exact_bitget_native_numeric_values
```

These tests provide a substantial foundation for
financial correctness verification.

They should be reused and extended to cover the
actual production Source construction path.

---

## 60. Current Implementation Status

The following classifications describe inspected
source implementation.

| Capability | Status |
|---|---|
| Source-specific normalizer construction | Implemented |
| Immutable normalization context | Implemented |
| Configured native message extraction | Implemented |
| Trade format compilation | Implemented |
| Depth level compilation | Implemented |
| Native instrument validation | Implemented |
| Trade field extraction | Implemented |
| Exact decimal parsing | Implemented with representation limits |
| Lossless native JSON number handling | Implemented in selected paths |
| Canonical nanosecond timestamps | Implemented |
| Aggressor-side normalization | Implemented |
| Signed trade quantity interpretation | Implemented |
| Base quantity normalization | Implemented |
| Quote quantity normalization | Implemented |
| Contract quantity normalization | Implemented |
| Explicit rounding policy | Implemented |
| Production derived-quantity precision policy | Requires correction or verification |
| Rounding provenance through canonical events | Not established |
| Individual trade decoding | Implemented |
| Aggregated trade decoding | Not supported |
| Supplementary trade attribute decoding | Incomplete |
| Atomic trade batch decoding | Implemented |
| WebSocket depth decoding | Implemented |
| REST depth decoding | Implemented |
| Native snapshot/delta classification | Implemented |
| Native depth sequence preservation | Implemented |
| Zero-quantity depth deletion representation | Implemented |
| Native depth quantity compatibility | Requires verification |
| REST trade decoding | Implemented with endpoint restrictions |
| Original transport receive-time preservation | Incomplete at inspected boundaries |
| Bitget inverse financial semantics | Unresolved |
| Historical/Live normalization equivalence | Requires verification |
| Production-path exchange fixture coverage | Requires improvement |

These statuses do not represent newly executed
verification results.

---

## 61. Recommended Remaining Work

The existing normalization architecture should be
preserved.

The principal remaining tasks are targeted financial
correctness and integration improvements.

### Priority 1 — Financial precision contract

Establish one authoritative policy for derived
economic quantity precision.

Preserve exact native financial observations.

Do not reject valid observations solely because
a derived quantity requires finite decimal rounding.

Verify the actual production precision policy.

### Priority 2 — Historical and Live financial parity

Compare equivalent normalization operations against
representative actual financial observations.

Unify shared financial primitives where appropriate.

Establish compatible contract denomination and
derived-quantity semantics.

### Priority 3 — Instrument quantity compatibility

Verify native quantity denomination against the
actual instrument context for both trade and depth.

Resolve provisional Bitget inverse semantics using
actual native observations.

### Priority 4 — Receive timestamp preservation

Establish trusted receive-time ownership at the
actual transport boundary.

Preserve applicable timing information through
normalization and subsequent publication.

Correct the REST recovery completion-time fallback
contract.

### Priority 5 — REST representation efficiency

Remove unnecessary JSON reserialization where the
existing interfaces can preserve financial provenance
directly.

Do not weaken numeric or response validation.

### Priority 6 — Supplementary native attributes

Complete configured native attribute extraction where
required by supported current feeds.

Preserve explicit absence when an attribute is
unavailable.

### Priority 7 — Recovery endpoint compatibility

Verify that every enabled automatic recovery
operation has an appropriate normalization decoder.

Extend the existing REST normalization architecture
where additional endpoint-specific decoding is
genuinely required.

### Priority 8 — Production-path verification

Exercise the normal SourceRuntimeBuilder and
NormalizerFactory configuration.

Do not verify only manually constructed decoders
using different precision or resource limits.

### Deferred capability

Aggregated trade decoding should be implemented
when required by an explicitly supported workload.

It is not necessary to introduce it merely because
the format model already contains aggregate
representations.

---

## 62. Inspection Limitations

This review was performed against the specified
GitHub repository revision.

No fresh compilation was performed.

No normalization tests were executed.

No actual exchange messages were acquired.

No production financial rejection rates were measured.

No actual numerical corruption was demonstrated.

The production exactness versus fixture-rounding
difference is established through inspected
construction and test paths.

The remaining financial consequences must be
quantified through targeted executable verification.

The recommended precision policy is an outstanding
architectural decision rather than an already
implemented correction.

---

## 63. Architectural Conclusion

MarketForge already contains a substantial financial
normalization subsystem.

Its existing capabilities include:

```text
Configured native message interpretation
              ↓
Authoritative instrument context
              ↓
Native numeric validation
              ↓
Financial quantity interpretation
              ↓
Canonical trade and depth observations
              ↓
Source financial integrity
```

The primary remaining work is not to recreate the
normalization architecture.

It is to establish a coherent production financial
contract across:

- Native financial values.
- Derived economic quantities.
- Contract specifications.
- Timestamp provenance.
- Historical and Live execution.
- Financial recovery.
- Future durable recording.

Preserve exact native observations.

Apply explicit precision policies to derived values.

Preserve logical financial message boundaries.

Do not fabricate unavailable native information.

Do not confuse successful normalization with
successful financial integrity verification.
