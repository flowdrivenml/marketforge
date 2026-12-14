# L2 depth representations

The [SDK contracts](../../sdk/src/depth.rs) describe an independently owned
book and the capabilities a consumer may request. This package supplies
message layouts. The [L2 stores](../books/README.md) consume them independently of
[depth decoding](../parsing/depth/README.md).

## Contract revision 1

| ID | Guarantee | Check |
| --- | --- | --- |
| D01.1 | One batch retains the message identity, operation, coverage and ordering across sides. | `representations` |
| D01.2 | Bind price, quantity, denomination and instrument settings before comparison or mutation. | `representations`, `shared` |
| D01.3 | Apply only supported operations. Reject a bad message atomically. | `shared`, SDK `depth` |
| D01.4 | Reads distinguish known absence from unknown liquidity and preserve coverage. | `shared` |
| D01.5 | Views respect book and buffer lifetimes. Consumers need only the capabilities they use. | `representations`, SDK `depth` |

### Message and units

`Batch<O, H, R>` selects an operation type, a header and a layout. Borrow a
slice for the duration of a visit, reuse the buffer after releasing views,
or use an owned vector. `Flat` keeps cross-side interleaving. `Split` visits
bids then asks and is appropriate only when this preserves source semantics.
Each `Level` carries a price, an amount and optional metadata such as an order
count. The default metadata type `()` occupies no bytes.

Bind the instrument including venue, market and specification revision in
`Context`. Supply validated field settings for the selected representations.
Retain the native unit even when quantities are not converted. Include the
delta scale separately if it differs from the resting amount scale. Keep
each [integer output](../numerical/README.md) with its scale or tick size.
`Context::compare` returns no ordering across differing contexts. Within
one context use lossless keys such as `TickIndex::ticks` or `FixedPoint::units`.
The caller supplies the original settings. They cannot be recovered from
the numbers alone.

`Header` stores source and receipt times as separate Unix nanoseconds.
Preserve absent fields, zero and native sequence sentinels. Use `extra` for
stream and event identifiers, checksums and borrowed native bytes needed
for reconstruction or optional verification. Supply a specialized header
when a feed requires other information. Exchange continuity, recovery and
checksum evaluation stay outside storage.

For example, the [Binance catalog](../connectivity/exchanges/src/binance.rs)
distinguishes top-N `partialDepth` snapshots from `depth` absolute updates.
The latter need the update range and, where applicable, the previous ID.
The [Bitget catalog](../connectivity/exchanges/src/bitget.rs) describes
separate RPI and ordinary sequences. Carry that stream distinction with
the instrument identity when validating a batch.

### Mutation and reads

- A `Snapshot` initializes or replaces authoritative state within declared
  coverage. Require positive prices and occupied quantities. An empty full
  snapshot establishes a known empty book. `Clear` returns to uninitialized.
- A bounded `Observation` supplies evidence only for its declared subset.
  A BBO or top-N sample alone cannot initialize a full book. Never truncate
  an incremental book simply because a reader asks for N levels.
- `Absolute` sets the resulting quantity and zero deletes. `Relative` adds a
  signed delta and zero changes nothing. A known missing level starts at
  zero. Reject a delta without a known baseline, overflow or a negative
  result. A zero result removes the level.
- Updates require initialization. Reject incompatible context or coverage,
  duplicate side and price keys, invalid amounts and capacity violations
  before publishing any state, metadata or changes. Preserve input order
  among effective updates. The associated change type can be `()`.
- `Exact` and `Best` return present, absent or unknown. A bounded image
  establishes absence only from the best through the declared inclusive
  edge. Outside it and before initialization, missing liquidity is unknown.
  Traverse bids descending and asks ascending. Both price limits are
  inclusive. A reversed range is empty. `Window::complete` indicates whether
  the request is fully answered, including where fewer than N levels exist.

## Verification

Run the following from the repository root.

```sh
cargo test --locked -p marketforge-depth
cargo test --locked -p marketforge-sdk --test depth
cargo test --locked -p marketforge-engine --test book_batch --test book_store --test book_emit --test book_sequence --test depth_relative
cargo tree --locked -p marketforge-depth -e normal,build
```

The [test adapter](tests/shared.rs) calls the existing
[BookStore](../../../engine/src/shared/domain/book/) for snapshots and absolute
batches, then checks results against hand-written expectations. It uses
whole-unit base amounts, a four-row message cap and an explicit coverage
guard. It stages checked signed deltas as absolute changes. Shared's
[historical relative helper](../../../engine/src/shared/formats/depth/relative.rs)
instead accepts a positive magnitude and an add or subtract action and
performs normalization. Its regression tests run separately. Engine and
the numerical examples are development dependencies only.
