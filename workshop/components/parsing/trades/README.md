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
Trade normalization is deferred.

## Bindings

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

For Bitget 1/v5 template 1003 and [Gate USDT 1/v1 template 2](https://raw.githubusercontent.com/gate/gatews/master/sbe/schemas/prod/gate_fex_ws_latest.xml),
[B04](../../connectivity/subscription/README.md#classification) checks
framing and produces borrowed record slices, root timestamps and signed
exponents. Resolve price and size separately as mantissa × 10^exponent.
Reject reserved minimum signed and maximum unsigned integer values in
the schema layer. The numerical decoder accepts mathematical inputs
independently of these wire reservations.

## Verification

Run the synthetic suite and optional offline B06 replay at the workspace root.

~~~sh
cargo test --locked -p marketforge-numerical -p marketforge-trades
cargo test --locked -p marketforge-live --features trades --test trades
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
cargo run --locked -p marketforge-trades --example replay -- "$MARKETFORGE_B04_FIXTURES"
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
