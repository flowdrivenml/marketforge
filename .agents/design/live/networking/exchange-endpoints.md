# Exchange Connectivity

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Connectivity |
| Family | Exchange connectivity |
| Implementations | Exchange-specific protocol implementations. |
| Configuration | Versioned endpoint and native feed definitions. |
| Dependencies | Compatible WebSocket transport and protocol interfaces. |

Endpoint and feed definitions are declarative resources, not independently executable components.

Reuse exchange protocol implementations across compatible markets, endpoints and feed variants. Do not introduce separate Rust implementations for every feed.

## 2. Scope

Support Binance, Bybit, Bitget, OKX and Gate.io across spot, linear and inverse markets.

Implement both JSON and binary feeds wherever publicly accessible without authentication.

Authentication-dependent or restricted-access feeds remain TODO. Do not implement authentication infrastructure at this stage.

Use official exchange documentation and native message verification. Do not inspect or inherit legacy Live implementations, configurations or tests.

## 3. Organization

```text
workshop/components/connectivity/exchanges/
├── binance/
├── bybit/
├── bitget/
├── okx/
└── gateio/
```

Maintain independently identifiable market profiles and reusable protocol implementations.

Workspace owns instrument selection and instance-specific parameters.

## 4. Target Feed Inventory

Support all applicable depth, frequency and encoding variants within the following inventory.

### JSON

| Exchange | Native feeds |
|---|---|
| Binance | `trade`, `aggTrade`, `bookTicker`, incremental depth, partial depth, `ticker`, `miniTicker`, `markPrice`, `forceOrder`, RPI depth. |
| Bybit | `publicTrade`, `orderbook` (1/50/200/1000 levels), `orderbook.full`, `orderbook.rpi`, `tickers`, `allLiquidation`. |
| Bitget | `publicTrade`, `books1`, `books5`, `books50`, `books`, `rpi-books1`, `rpi-books5`, `rpi-books50`, `rpi-books`, `ticker`, `liquidation`. |
| OKX | `trades-all`, `trades`, `bbo-tbt`, `books5`, `books`, `books-rpi`, `bbo-rpi-tbt`, `tickers`, `open-interest`, `funding-rate`, `mark-price`, `index-tickers`, `liquidation-orders`. |
| Gate.io | `trades`, `book_ticker`, `order_book`, `order_book_update`, `obu`, `rpi_order_book`, `rpi_obu`, `tickers`, `public_liquidates`, `contract_stats`, using applicable market namespaces. |

### Binary

| Exchange | Encoding | Target feeds |
|---|---|---|
| Bitget | SBE | `books1`, `books50`, `publicTrade`. |
| Gate.io | SBE | Trades, BBO, snapshots, incremental depth, OBU and tickers on supported markets. |

Include additional documented, unauthenticated binary variants where available.

Use official versioned binary schemas. Support mixed JSON control messages and binary market-data messages.

### TODO

| Exchange | Deferred capability |
|---|---|
| Binance | SBE feeds requiring API keys. |
| Bybit | SBE feeds requiring MMWS access. |
| OKX | Authenticated SBE and restricted high-frequency depth feeds. |
| All | Authenticated or restricted-access endpoints. |

## 5. Configuration

Separate endpoint definitions from native feed variants.

Illustrative profile:

```toml
[endpoints.public]
url = "wss://stream.bybit.com/v5/public/linear"
protocol = "bybit_v5"

[feeds.depth_1]
endpoint = "public"
subscription = "orderbook.1.{symbol}"
encoding = "json"
depth = 1
interval_ms = 10
update_mode = "snapshot"

[feeds.depth_50]
endpoint = "public"
subscription = "orderbook.50.{symbol}"
encoding = "json"
depth = 50
interval_ms = 20
update_mode = "snapshot_delta"
```

Declare applicable feed properties:

- Native market and instrument restrictions.
- Endpoint and subscription parameters.
- Encoding and decoder/schema references.
- Financial observation contracts.
- Depth coverage and publication cadence.
- Snapshot, incremental and aggregation semantics.
- Sequence and completeness guarantees.
- RPI visibility and auto-culling.
- Exchange resource and subscription limits.

Keep definitions minimal. Do not embed processing algorithms in configuration.

## 6. Subscription Composition

Exchange connectivity must support single and multiple native subscriptions per physical connection, subject to endpoint and exchange compatibility constraints.

Declare applicable:

- Maximum subscriptions per connection.
- Compatible feed and market combinations.
- Subscription request batching capabilities.
- Native message identification mechanisms.
- Subscription and connection resource limits.

Support dedicated, multiplexed and hybrid connection allocation.

Builder determines subscription grouping and generates connection-specific dispatch logic.

Do not introduce a mandatory runtime router, intermediate routing queues or additional parsing stages.

Multiple subscriptions do not imply multiple threads.

Downstream parsing, normalization and computation composition remain independent of connection allocation.

See [Connection-Specific Dispatch Specialization](../../workshop/builder/dispatch-specialization.md).

## 7. Compatibility and Selection

JSON and binary feeds may coexist as independently selectable variants.

Builder may optimize endpoint, encoding and feed selection only among contractually compatible candidates.

Lower latency must not silently reduce required depth, completeness, precision or financial information.

Verify native availability and subscription acceptance before declaring support.

## 8. References

- Binance: https://github.com/binance/binance-spot-api-docs
- Binance Derivatives: https://developers.binance.com/docs/derivatives
- Bybit: https://bybit-exchange.github.io/docs/v5/intro
- Bitget: https://www.bitget.com/docs/uta/intro
- OKX: https://www.okx.com/docs-v5/en/
- Gate Spot: https://www.gate.com/docs/developers/apiv4/ws/en/
- Gate Futures: https://www.gate.com/docs/developers/futures/ws/en/
