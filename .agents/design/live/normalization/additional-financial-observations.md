# Additional Financial Representations and Normalization

## 1. Scope

| Financial family | Responsibility |
|---|---|
| Liquidations | Forced liquidation observations. |
| Open interest | Outstanding derivative exposure observations. |
| Funding | Funding rates and settlement information. |
| Reference prices | Mark and index price observations. |
| BBO | Best bid and ask observations. |
| Tickers | Market prices, volumes and statistical observations. |

Options are excluded. Execution, account and position representations are specified separately.

## 2. Common Representation Requirements

Implement new representations and normalization policies within `workshop/components`. Define reusable contracts within `workshop/sdk`.

Preserve existing shared canonical types and dependent components.

Introduce one compact, generically parameterized representation per financial family initially.

Support independently selectable:

- Numerical representations.
- Required financial fields.
- Additional metadata.
- Quantity denominations.
- Normalization transformations.
- Integrity capabilities.

Use zero-sized types for statically excluded metadata.

Support native, separated and fused decoding-normalization strategies.

Do not require canonical materialization or financial conversion when native representations satisfy consumer contracts.

## 3. Liquidations

### Representation

| Field | Semantics |
|---|---|
| Price | Native liquidation-related price and its specific meaning. |
| Quantity | Native or normalized liquidation quantity. |
| Side | Liquidated position direction or liquidation order side, as defined by the source. |
| Timestamp | Applicable liquidation event timestamp. |
| Metadata | Identity, sequence and additional required fields. |

### Normalization

Reuse applicable trade normalization and quantity conversion capabilities.

Support native, base, quote and contract quantity policies.

Distinguish liquidation order price, execution price and bankruptcy price where provided.

Do not interpret liquidation orders as confirmed executions unless established by the native protocol.

### Integrity

Reuse applicable policies from trade and liquidation integrity.

Preserve individual, aggregated, sampled and bounded reporting semantics.

Do not infer complete liquidation coverage from successful connectivity or observation continuity.

## 4. Open Interest

### Representation

| Field | Semantics |
|---|---|
| Value | Outstanding exposure in the declared denomination. |
| Timestamp | Observation or calculation timestamp. |
| Metadata | Applicable instrument, denomination and source information. |

### Normalization

Support native, base, quote and contract denominations where conversion is financially valid.

The end user selects whether conversion is performed.

Use authoritative contract multipliers and applicable reference prices where required.

Preserve the distinction between contract count, asset quantity and monetary value.

Do not interpret open interest as traded volume.

### Integrity

Support applicable identity, ordering, freshness and numerical validation.

Do not impose consecutive sequence checks without native guarantees.

Missing independent observations do not necessarily invalidate subsequent observations, but may compromise historical coverage.

## 5. Funding

### Representation

| Field | Semantics |
|---|---|
| Rate | Signed funding rate. |
| Rate classification | Indicative, predicted, realized or otherwise protocol-defined. |
| Funding timestamp | Applicable funding or settlement time. |
| Observation timestamp | Time associated with the observation. |
| Funding interval | Applicable settlement interval where required. |

### Normalization

Support native rate preservation and normalized dimensionless ratios.

Distinguish percentage values from fractional rates.

Do not mandate annualization or conversion between funding intervals.

Annualized funding calculations belong to independently selectable analytics.

Do not assume funding intervals remain constant.

### Integrity

Support applicable freshness, timestamp ordering and settlement identity checks.

Distinguish updates to an indicative funding rate from distinct funding settlements.

Do not deduplicate observations solely because their numerical rates are equal.

## 6. Reference Prices

### Representation

| Field | Semantics |
|---|---|
| Price | Native or normalized reference price. |
| Reference type | Mark, index or another explicitly defined reference. |
| Timestamp | Applicable observation timestamp. |
| Metadata | Additional required reference information. |

### Normalization

Reuse compatible numerical decoding and representation capabilities.

Preserve reference price semantics and currency denomination.

Do not assume mark or index prices conform to executable price ticks.

### Integrity

Support applicable numerical validity, ordering and freshness checks.

Cross-source consistency checks remain optional diagnostics.

Do not treat differences between mark, index and execution prices as integrity violations without an applicable contract.

## 7. Best Bid and Offer

### Representation

Support a compact parameterized BBO representation containing:

- Best bid price and quantity.
- Best ask price and quantity.
- Applicable timestamps.
- Required metadata.

Support absent sides where permitted by the native protocol.

### Normalization

Reuse depth price, quantity and side normalization capabilities.

Support native quantity preservation.

Distinguish native BBO observations from BBO derived from reconstructed order books.

### Market State and Integrity

Maintain BBO state directly where the selected source provides sufficient information.

Do not reconstruct full depth solely to consume authoritative native BBO observations.

Support independent replacement observations and partial updates according to native semantics.

Apply required synchronization, ordering and freshness policies.

Crossed-book detection remains an optional diagnostic unless required by the consumer contract.

## 8. Tickers

### Representation

Support independently selectable groups of fields:

| Group | Applicable fields |
|---|---|
| Prices | Last, open, high, low and reference prices. |
| Volume | Native trading volume and turnover. |
| Changes | Absolute and relative price changes. |
| Derivative statistics | Funding and open interest observations. |
| Temporal metadata | Observation timestamps and statistical windows. |

Avoid one universally populated ticker structure.

Reuse dedicated financial representations where ticker fields provide equivalent observations.

### Normalization

Preserve statistical measurement units, denominations and observation windows.

Do not assume rolling and fixed-period statistics are equivalent.

Perform numerical and financial conversions only where selected.

### Market State and Integrity

Distinguish complete ticker snapshots from partial field updates.

Where reconstruction is required, distinguish:

- Missing field.
- Unchanged field.
- Explicitly unavailable field.
- Numerical zero.

Maintain only the selected ticker fields and their required state.

Do not impose stateful reconstruction when consumers only require independent observations.

## 9. Static Specialization

Resolve representation, normalization and integrity policies according to native feed contracts and downstream requirements.

Eliminate unused:

- Field extraction.
- Metadata storage.
- Numerical and financial conversions.
- Integrity checks.
- Stateful reconstruction.
- Intermediate representations.

Preserve mandatory financial semantics independently of optional transformations.

Support both WebSocket and REST observations.

Do not impose unconditional `Send`, `Sync` or `'static` bounds.

## 10. Verification

Establish reusable conformance suites covering applicable:

- Financial field semantics.
- Native quantity preservation.
- Denomination and rate conversions.
- Numerical precision and range.
- Timestamp semantics.
- Missing and partially updated fields.
- Identity and ordering guarantees.
- Coverage limitations.
- Equivalent native and normalized observations.

Use official exchange documentation and independently captured native fixtures.

Benchmark compatible implementations under equivalent financial guarantees.

Concrete representation structures and protocol-specific requirements must emerge from representative implementations rather than speculative abstraction.
