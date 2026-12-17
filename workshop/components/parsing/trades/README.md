# Native public trades

`marketforge-trades` decodes one complete public data frame or REST page.
Choose a JSON `Route` from the exact request, or reuse the subscription
`Plan` for binary data. Keep the connection, selection, receipt timestamp,
instrument specification, quantity denomination and both field settings
bound to that input. Check HTTP status and acquisition completeness first.
Controls, partial records and generated replies are separate inputs.

Typed Serde projections borrow native strings. Gate numeric fields use
`RawValue` to retain tokens, including fractional timestamps. Each
`Message` borrows the exact original bytes and stores its header once.
The vector retains native order and is published only on complete success.
Use the frame for auxiliary fields outside this projection. IDs retain
their text or integer representation. Native quantity units and signs,
maker flags, group semantics and timestamp units survive decoding.
Enable the optional `normalize` feature for [trade normalization](#normalization).

## Bindings

Binance trade messages and pages must agree with the selected instrument.
Where present, `symbol`, `s`, `ps` and `st` must match the applicable symbol,
pair and market. Omit optional fields instead of sending null. A single
conflict rejects the whole message or page before publication.
Recent and historical pages contain individual trades. An aggregate ID
(`a`) or either aggregate range endpoint (`f`, `l`) in any row rejects the
entire page, even when the field is null.

Cover the applicable spot, linear and inverse [B06 routes](../../../fixtures/ROUTES.md)
with independent [C01 settings](../../numerical/README.md) for price and size.
Use a signed size decoder for Gate futures. Bind each JSON call to one
known route, including the raw or combined Binance envelope. Reject a
conflicting row identity. Binary plans return the matched subscription
index. A decoded message alone establishes neither subscription acceptance
nor exchange-wide support.

| Source | Native projection |
|---|---|
| [Binance](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md) | Individual and aggregate streams, recent, historical and aggregate pages. Keep the buyer-maker flag and inclusive aggregate range. |
| [Bybit](https://bybit-exchange.github.io/docs/v5/websocket/public/trade) | Ordered public trades and recent pages. IDs can be nonnumeric. |
| [Bitget](https://www.bitget.com/docs/uta/websocket/sbe/sbe-intro) | Public trades, V3 recent and V2 historical fills. Select the USDC stream explicitly. Keep execution links separately. |
| [OKX](https://www.okx.com/docs-v5/en/#websocket-api-public-channel-trades-channel) | Grouped trades retain count, source and last ID. Keep trades-all and REST pages distinct. |
| [Gate](https://www.gate.com/docs/developers/apiv4/ws/en/) | Spot ranges, market IDs and signed futures sizes. Preserve both native time tokens. Captured futures REST create_time_ms repeats fractional seconds from create_time. |

JSON envelopes, argument objects and trade records require named fields
across native, separated, fused and Live decoding. REST lists and batched
updates retain their array boundaries. Gate spot sends a single result
object while Gate futures sends an array of objects.
Gate spot supports ordinary trades with absent or zero `trade_mode`.
When supplied, `stock` and `money` must match the bound base and quote.
Reject other modes and contradictory assets before normalization or
admission. Gate string IDs must be literal JSON strings without escapes.
Opaque IDs retain their spelling, including leading zeroes.

For Bitget 1/v5 template 1003 and [Gate USDT 1/v1 template 2](https://raw.githubusercontent.com/gate/gatews/master/sbe/schemas/prod/gate_fex_ws_latest.xml),
[B04](../../connectivity/subscription/README.md#classification) checks
framing and produces borrowed record slices, root timestamps and signed
exponents. Resolve price and size separately as mantissa × 10^exponent.
Reject reserved minimum signed and maximum unsigned integer values in
the schema layer. The numerical decoder accepts mathematical inputs
independently of these wire reservations.

## Normalization

Bind `normalize::Settings` to the actual request or subscription, using an
authoritative `Instrument` and revision. Keep the connection, generation
and external acquisition identity with that binding. The route must agree
with the instrument's exchange, symbol, market and wire unit. A service
that omits identity cannot prove this binding on its own. Use the standard
millisecond JSON feeds in the table above. Microsecond JSON extensions
are outside this selection.

- Direct `json` and `binary` calls construct normalized rows during native
  validation. `native_json` and `native_binary` retain the bound native
  message for later `normalize()`. Existing unbound native calls remain
  available without the feature. Both strategies publish only a complete
  message and preserve shared frame metadata, original bytes and row order.
- Use `Native(decoder)` for magnitudes in wire units. Signed Gate futures
  require a signed decoder. Fixed point and integer ticks stay in their
  selected representations. `Converted(Destination(unit, decoder))` uses
  [exact conversion](../../conversion/README.md) with the execution price
  when crossing base and quote. Pass nested destination pairs to request
  multiple outputs. A failed conversion rejects the entire message.
- Select `identities()`, `sequences()`, `detailed()` or no additional row
  metadata. Detailed rows retain native IDs, links, flags, source, times
  and sequence where available. Missing flags stay unknown. Binance
  aggregate non-RPI quantity remains a borrowed native token. Do not
  infer constituent fills from IDs or counts. Normalization performs no
  deduplication, cross-source matching or recovery.

| Binding | Interpretation |
|---|---|
| [Binance](https://raw.githubusercontent.com/binance/binance-spot-api-docs/master/web-socket-streams.md) | Buyer maker implies a sell aggressor. Keep aggregate ID and inclusive range apart from individual fills. Spot and linear quantities are base, inverse quantities are contracts. |
| [Bybit](https://bybit-exchange.github.io/docs/v5/websocket/public/trade) | Use the taker side and preserve block and RPI flags. Spot and linear amounts are base, inverse amounts are quote. |
| [Bitget](https://www.bitget.com/legacy-docs/uta/websocket/public/New-Trades-Channel) | Preserve the fill side and execution link. Coin futures use quote on V3 recent and WebSocket feeds. [V2 history](https://www.bitget.com/docs/catalog/classic-contract-market/classic-contract-market) specifies base coin, including the unverified inverse binding. Other products use base. The pinned SBE schema maps 0 to buy and 1 to sell. |
| [OKX](https://www.okx.com/docs-v5/en/#websocket-api-public-channel-trades-channel) | Keep the count, last ID and source for grouped observations. Derivatives use contracts and spot uses base. |
| [Gate](https://www.gate.com/docs/developers/futures/ws/en/) | Positive futures size is a buy, negative a sell. Keep the absolute number of contracts. Spot carries base amount and an explicit side. Retain the native range or its absence. |

Execution, server send, request and receipt times remain distinct. All
normalized times use i128 nanoseconds. Gate spot fractional milliseconds
must agree with whole seconds. Captured Gate futures GETs repeat fractional
seconds in both fields. Accept that exception only when both fractions are
present and equal. Reject inconsistent fields or sub-nanosecond precision.

## Verification

Run the synthetic suite and optional offline B06 replay at the workspace root.

~~~sh
cargo test --locked -p marketforge-numerical -p marketforge-trades
cargo test --locked -p marketforge-live --features trades --test trades
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
cargo run --locked -p marketforge-trades --example replay -- "$MARKETFORGE_B04_FIXTURES"
cargo test --locked -p marketforge-trades --features normalize
cargo run --locked --release -p marketforge-trades --features normalize --example replay -- "$MARKETFORGE_B04_FIXTURES"
cargo test --locked -p marketforge-live --features normalize --test normalize
cargo test --locked -p marketforge-live --features trades --test trades
~~~

The [replay](examples/replay.rs) pins the Batch 04 trade index, matrices,
schemas, selected manifests and ordinal record digests. It compares all
770 observations in 146 JSON messages, 29 binary messages and 27 REST
pages against independently read reference fields, then exercises a bounded
preloaded workload. JSON expectations use a verification-only tree and
exact Decimal parsing. Binary expectations use fixed XML offsets and
independent decimal scaling. The replay verifies the Bitget inverse history
error separately. A successful response for that variant remains unverified.
The Gate inverse sample ended after two updates. B06 coverage does not
extend to continuous operation, complete history or privileged endpoints.

[Conformance](tests/conformance.rs) exercises equivalent synthetic events,
truncation, mixed signs, precision, identity and atomic rejection. Live uses
synthetic projections by default and original B06 records when the fixture
environment variable is present.


The [normalization replay](examples/replay/normalization.rs) adds exact
native-unit checks across 23 WebSocket and 27 successful GET variants.
It checks both strategies against the independently verified native fields,
then verifies quote outputs using exact decimal multiplication and pinned
instrument responses for contract sizes. The captured Gate inverse
`BTC_USD` metadata reports a zero multiplier. Only native contracts are
verified there and cross-unit requests fail closed. The revision identifier
is a local fixture index prefix, without a claim about exchange versioning.
Eight preloaded passes time transformation, fused execution and consumption
separately. These diagnostics do not establish comparative performance.

## Multiplexed Live inspection

With `normalize` enabled, `text` and `binary_selected` return a control
projection or a validated frame with its subscription index. Keep settings
in B04 plan order. Text uses one venue-specific Serde pass with borrowed
trade fields. Only control fields need JSON values for B04/B05. Binary
reuses B04's single classification and selects the decoders for that
group. All rows must agree on one identity and validate before delivery.

[Live](../../../../engine/src/live/README.md) negotiates
`X-Gate-Size-Decimal: 1` for Gate futures JSON. Its trade inspection rejects
numeric sizes because [integer pushes](https://www.gate.com/docs/developers/futures/ws/en/)
can silently truncate fractional contracts. The original C02 and C03
single-route decoders continue to preserve captured tokens exactly.
Those integer fixtures cannot establish the untruncated contract quantity.
