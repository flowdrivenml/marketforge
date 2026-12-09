# Trade Normalization

## 1. Component Model

Trade normalization consists of independently selectable financial transformations.

Do not require conversion into a fully populated canonical trade representation.

Support native, separated and fused decoding-normalization strategies.

## 2. Normalization Capabilities

| Capability | Responsibility |
|---|---|
| Identity | Resolve exchange and instrument identity. |
| Side | Interpret native trade-side semantics. |
| Price | Produce the selected numerical representation. |
| Quantity | Preserve or convert native quantity denomination. |
| Timestamp | Normalize time units and timestamp semantics. |
| Aggregation | Preserve individual versus aggregated trade semantics. |
| Sequence | Preserve identifiers required by integrity policies. |
| Trade identity | Preserve identifiers required by downstream consumers. |

Individual transformations must be independently selectable wherever contractual requirements permit.

## 3. Quantity Policies

| Policy | Output |
|---|---|
| `NativeQuantity` | Preserve the source quantity and denomination without financial conversion. |
| `BaseQuantity` | Base-asset quantity. |
| `QuoteQuantity` | Quote-asset quantity. |
| `ContractQuantity` | Contract-denominated quantity where applicable. |

The end user selects the required quantity policy.

Support multiple output denominations when explicitly requested.

Do not require base, quote or contract conversion when native quantity is sufficient.

Preserve denomination, numerical precision and applicable instrument metadata even when conversion is disabled.

Native quantities must be directly consumable by compatible downstream components.

## 4. Financial Conversion

Implement reusable quantity conversion capabilities applicable to trades, depth, liquidations, open interest and execution.

Conversion semantics depend on:

- Native quantity denomination.
- Instrument and market category.
- Contract multiplier and denomination.
- Applicable price.
- Numerical representation and precision policy.

Do not assume equivalent conversion formulas across spot, linear and inverse instruments.

Use explicit rounding and overflow policies.

## 5. Static Specialization

Resolve normalization policies statically.

Eliminate unused transformations, metadata extraction and numerical conversions wherever contractual requirements permit.

Support identity and passthrough policies without unnecessary allocation or arithmetic.

Do not impose a universal intermediate representation.

Preserve mandatory financial interpretation independently of optional transformations.

## 6. Implementation and Verification

Place normalization implementations within Workshop and reusable contracts within SDK.

Preserve existing canonical representations and historical normalization behavior.

Verify native quantity preservation, denomination semantics, conversion correctness, numerical precision and applicable metadata requirements.

Benchmark individual transformations and composed normalization pipelines.
