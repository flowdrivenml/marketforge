# Financial Representation Variants

## 1. Ownership

| Domain | Responsibility |
|---|---|
| `engine/shared` | Existing canonical definitions and representations. |
| `workshop/sdk` | Financial semantics, representation contracts and compatibility requirements. |
| `workshop/components` | New financial representations, numerical implementations and adapters. |

Preserve existing canonical types, interfaces and dependent components.

Canonical financial semantics are mandatory. Canonical memory layout is independently selectable.

## 2. Trade Representations

Introduce a compact, generically parameterized trade representation.

```rust
struct Trade<P, Q, M> {
    price: P,
    quantity: Q,
    timestamp: i64,
    side: TradeSide,
    metadata: M,
}
```

| Parameter | Responsibility |
|---|---|
| `P` | Price representation. |
| `Q` | Quantity representation. |
| `M` | Required additional metadata. |

Support metadata specializations for:

- No additional metadata (`()`).
- Sequence identifiers.
- Trade identifiers.
- Reception timestamps.
- Combined metadata capabilities.

Use compile-time exclusion rather than runtime optionality when metadata requirements are statically known.

Use runtime optionality where field availability genuinely varies between messages.

Preserve individual versus aggregated trade semantics and quantity denomination.

Resolve invariant exchange, instrument, stream and numerical metadata externally where their association remains unambiguous.

## 3. Depth Representations

Preserve existing `L2LevelUpdate`, `DepthProcessingOutcome` and associated canonical types.

Introduce compact message-oriented depth representations.

```rust
struct PriceLevel<P, Q> {
    price: P,
    quantity: Q,
}

struct CountedPriceLevel<P, Q, C> {
    price: P,
    quantity: Q,
    order_count: C,
}

struct DepthBatch<'a, L, M> {
    metadata: M,
    bids: &'a [L],
    asks: &'a [L],
}
```

Support borrowed, owned and reusable-buffer representations.

Store common timestamps, sequence identifiers and operation metadata once per message rather than per level.

Represent side implicitly through bid/ask collections where ordering semantics permit.

Support flat ordered batches where source ordering must be preserved.

### 3.1 Depth Operations

| Operation | Semantics |
|---|---|
| Snapshot | Replace state within declared coverage. |
| Absolute update | Set the resulting quantity at a level. |
| Relative update | Apply a signed quantity change. |
| Bounded observation | Replace or observe a declared subset of levels according to native semantics. |

Distinguish source operations from reconstruction boundaries.

Absolute zero quantity represents deletion. Relative zero quantity represents no change.

Relative-to-absolute conversion requires existing book state.

Implement relative updates where required by actual exchange protocols.

Reuse compatible level storage across operation variants.

### 3.2 Integrity Metadata

Support specialized metadata for:

- Sequence continuity.
- Checksum verification.
- Snapshot synchronization.
- Source and reception timestamps.
- Source event identification.

Distinguish optional integrity checks from mandatory reconstruction requirements.

Disabling optional integrity verification must not eliminate metadata required for correct book reconstruction.

## 4. Additional Financial Representations

Introduce one compact, numerically parameterized representation per additional financial family initially.

| Family | Core semantics |
|---|---|
| Open interest | Value, denomination, observation timestamp. |
| Funding | Signed rate, funding time, rate classification. |
| Reference prices | Price, reference type, timestamp. |
| BBO | Bid/ask prices and quantities, timestamp. |
| Tickers | Applicable price, volume and statistical observations. |
| Liquidations | Price, quantity, direction, timestamp. |
| Execution | Order and execution observations. |
| Account and positions | Balances, margin and position observations. |

Options are excluded.

Authenticated financial coverage remains restricted to Bybit and OKX Demo/Testnet.

Introduce additional structural variants only when required by financial contracts or justified by performance evidence.

## 5. Ownership and Thread Safety

Do not impose unconditional `Send`, `Sync` or `'static` bounds on representation contracts.

Allow concrete representations to derive applicable auto traits from their constituent types.

Support borrowed and owned representations without mandatory allocation, synchronization or atomic reference counting.

Thread-safety requirements depend on the selected execution topology.

## 6. Verification

Verify financial equivalence, required metadata availability, numerical correctness, ownership constraints and applicable depth operation semantics.

Benchmark representation size, construction, transformation and downstream consumption.

Avoid independently maintained structures for every numerical and metadata combination.

Concrete type names and signatures must emerge from representative implementations.
