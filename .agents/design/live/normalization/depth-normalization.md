# Depth Normalization

## 1. Component Model

Depth normalization consists of independently selectable financial and structural transformations.

Support native, separated and fused decoding-normalization strategies.

Do not require conversion into a fully populated canonical depth representation.

## 2. Normalization Capabilities

| Capability | Responsibility |
|---|---|
| Identity | Resolve exchange, instrument and stream identity. |
| Price | Produce the selected numerical representation. |
| Quantity | Preserve or convert native quantity denomination. |
| Side | Interpret bid/ask semantics. |
| Operation | Interpret snapshot, absolute and relative update semantics. |
| Coverage | Preserve declared depth coverage. |
| Timestamp | Normalize temporal representation. |
| Sequence | Preserve reconstruction and integrity metadata. |
| Order count | Preserve where required. |
| Checksum | Preserve information required for verification. |

Transformations must be independently selectable wherever contractual requirements permit.

## 3. Quantity Policies

Reuse quantity conversion capabilities defined in trade normalization.

| Policy | Output |
|---|---|
| `NativeQuantity` | Preserve native quantity and denomination. |
| `BaseQuantity` | Base-asset quantity. |
| `QuoteQuantity` | Quote-asset quantity. |
| `ContractQuantity` | Contract-denominated quantity where applicable. |

The end user selects the required quantity policy.

Support multiple denominations only when requested.

Preserve denomination, numerical precision and applicable instrument metadata even when conversion is disabled.

## 4. Operation Policies

| Policy | Output |
|---|---|
| `NativeOperation` | Preserve native update semantics. |
| `AbsoluteOperation` | Absolute resulting level quantities. |
| `RelativeOperation` | Signed quantity changes. |

Preserve snapshot, incremental update and bounded observation distinctions.

Prefer direct consumption of native operations by compatible order book implementations.

Conversions between absolute and relative updates require existing book state.

Do not introduce mandatory stateful normalization or maintain redundant order book state solely for operation conversion.

Introduce stateful adapters only where required.

## 5. Structural Policies

Support independently selectable representations:

- Native exchange representations.
- Compact depth batches.
- Compact depth batches with order counts.
- Existing canonical representations.

Preserve message boundaries, ordering, operation semantics and coverage.

Store shared metadata once per message where applicable.

## 6. Integrity and Reconstruction

Statically exclude unused integrity metadata extraction and transformations where permitted.

Preserve information required for:

- Snapshot synchronization.
- Correct order book reconstruction.
- Enabled sequence and checksum verification.
- Required message ordering.
- Native numerical precision and formatting where required by checksum semantics.

Disabling optional integrity verification must not disable mandatory reconstruction requirements.

## 7. Implementation Constraints

- Resolve normalization policies statically.
- Support native quantity and operation passthrough.
- Independently select price and quantity representations.
- Avoid unnecessary numerical conversions, allocations and materialization.
- Avoid universal intermediate representations.
- Preserve existing canonical types and historical normalization behavior.

Place implementations within Workshop and reusable contracts within SDK.

## 8. Verification

Verify quantity preservation, denomination conversions, operation semantics, depth coverage, numerical precision and required metadata preservation.

Verify state-dependent conversions against independently established book states.

Benchmark individual transformations and complete composed pipelines.
