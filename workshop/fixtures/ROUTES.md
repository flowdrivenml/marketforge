# Public fixture routes

The [inventory](src/routes.rs) expands the [exchange catalog](../components/connectivity/exchanges/README.md) at acquisition time. The public specifications below were checked on 2026-12-14. Routes are experimental. A variant identifies a request shape. The exact URL, subscription, acquisition revision and captured bytes identify each observation.

## Selection

Use a BTC spot pair and a BTC perpetual instrument for each applicable linear and inverse profile. Linear samples target USDT. Instrument metadata, listing state, product restrictions and regional availability still need to be checked against each run. The same OKX SWAP liquidation scope can include linear and inverse instruments. An index ID can occur across profiles. Bitget liquidation selects the entire product. Keep actual identities and never infer native symbol filtering.

1. Acquire SBE trades, JSON trades and REST trade pages first.
2. Acquire the other binary feeds and corresponding JSON candidates. Match by market, instrument, channel semantics and depth. Cadence can differ, particularly Bitget BBO. Independently acquired messages can cover different events.
3. Acquire REST snapshots and metadata, then remaining JSON feeds. Treat aggregated trades, RPI liquidity, bounded images and incremental updates as distinct observations. Exclude catalog gaps and system status routes.

### Schema pins

| Public binary target | SHA-256 of reviewed XML |
|---|---|
| [Bitget 1 version 5](https://www.bitget.com/docs/uta/websocket/sbe/sbe-intro) | `ca3c54ec37ffa790314df48b9e9c995710a7f35a59542987d5e8c92b51a8e99f` |
| [Gate USDT futures 1 version 1](https://raw.githubusercontent.com/gate/gatews/master/sbe/schemas/prod/gate_fex_ws_latest.xml) | `0d781bcc0959c200edbbb5b99f6e6909022ad8a5f9280511872f24c49ec36b06` |

For Bitget, hash the UTF-8 XML code block's decoded text from the XML declaration through the closing schema tag, with LF line endings and no trailing newline. For Gate, hash the complete downloaded file. Check observed framing against the [pinned templates](../components/connectivity/subscription/README.md). Gate spot remains excluded because its guide and XML disagree. Private and privileged feeds are excluded throughout.

## Public trade history

Each GET requests a single bounded page. The UTC anchor is fixed for the run. Time ranges use the preceding complete minute. Neither a full page nor an empty one establishes historical completeness.

- Binance [spot REST](https://github.com/binance/binance-spot-api-docs/blob/master/rest-api.md#old-trade-lookup) lists old trade lookup without a security type. Use the public default on the catalog host with `fromId=1`. Omit futures old trade lookup because [MARKET_DATA requires a key](https://developers.binance.com/docs/derivatives/usds-margined-futures/general-info). Sample recent trades and historical aggregates across all categories. Aggregates cannot recover individual fills.
- Bybit [V5 recent trades](https://bybit-exchange.github.io/docs/v5/market/recent-trade) supplies a recent page without a historical cursor.
- Bitget [V3 recent trades](https://www.bitget.com/docs/catalog/market/market-data) and V2 historical fills for [spot](https://www.bitget.com/legacy-docs/classic/spot/market/Get-Market-Trades) and [futures](https://www.bitget.com/docs/catalog/classic-contract-market/classic-contract-market) have distinct product parameters and endpoints. V2 time bounds use milliseconds.
- OKX [market data](https://www.okx.com/docs-v5/en/#order-book-trading-market-data) provides recent and older trades. History uses a millisecond cursor with `type=2` and `after`. The two WebSocket channels distinguish grouped trades from individual trades.
- Gate [spot](https://github.com/gateio/gateapi-python/blob/master/docs/SpotApi.md) and [futures](https://github.com/gateio/gateapi-python/blob/master/docs/FuturesApi.md) use the same public trades path per profile for recent and historical requests. Historical queries add Unix seconds. Request single-instrument metadata to avoid dependence on list pagination.

## Limits

Use one owner per exchange across every market and transport, with one outstanding attempt and at least 1,100 ms between starts including failures. This permits at most 273 starts in five minutes. Use one subscription per connection. Account for IP budgets shared with other processes. Stop on rate or access refusal and respect server cooldowns before any future run.

| Venue | Reviewed constraints relevant to this inventory |
|---|---|
| [Binance](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md#websocket-limits) | 300 spot connections per five minutes per IP. Spot permits five control messages per second. Futures permit ten. These GETs cost at most 25 weight per request, or 1,375 per minute at this spacing. Check current exchange information and response headers. |
| [Bybit](https://bybit-exchange.github.io/docs/v5/rate-limit) | 500 connections per five minutes, 1,000 concurrent market connections per category and default 600 HTTP requests per five seconds per IP. After an IP frequency ban wait at least ten minutes. |
| [Bitget](https://www.bitget.com/docs/uta/quick-start) | 300 connection requests per five minutes, 100 concurrent per IP and 240 subscriptions per hour per connection. The selected GETs allow at least ten requests per second per IP. |
| [OKX](https://www.okx.com/docs-v5/en/#overview-websocket) | Three connections per second per IP and 480 subscription or login operations per hour per connection. The selected GETs allow at least ten requests per two seconds. |
| [Gate](https://www.gate.com/docs/developers/apiv4/en/) | At most 300 connections per IP. Stay below the [catalog](../components/connectivity/exchanges/README.md) public budget of 200 requests per ten seconds per endpoint even where newer limits are higher. |

Run `cargo test --locked -p marketforge-fixtures routes::tests` for offline coverage of request planning, exclusions, history units and priority.

## Inventory revisions

Run formats 1 and 2 retain the rejected Bitget inverse `BTCUSD` request for
reproducible replay. Format 2 adds an unfiltered public COIN-FUTURES
instrument directory. Its 2026-12-14 response identified the online
BTC perpetual as `BTCUSD_CM`, used from format 3. Recheck listing status
before new captures. A product-only acknowledgment cannot establish symbol filtering.

## Supplemental ticker snapshots

Inventory version 4 appends one public single-symbol GET per profile after all existing ordinals. Use the 24-hour ticker on [Binance spot](https://github.com/binance/binance-spot-api-docs/blob/master/rest-api.md#24hr-ticker-price-change-statistics), [USDⓈ-M](https://developers.binance.com/docs/derivatives/usds-margined-futures/market-data/rest-api/24hr-Ticker-Price-Change-Statistics) and [COIN-M](https://developers.binance.com/docs/derivatives/coin-margined-futures/market-data/rest-api/24hr-Ticker-Price-Change-Statistics). Use category and symbol for [Bybit](https://bybit-exchange.github.io/docs/v5/market/tickers) and [Bitget](https://www.bitget.com/legacy-docs/uta/public/Tickers), instrument ID for [OKX](https://www.okx.com/docs-v5/en/#order-book-trading-market-data-get-ticker), and the currency pair or settlement-specific contract for [Gate](https://www.gate.com/docs/developers/apiv4/en/). Each response is an independent sample. Compare only fields with matching definitions.

Version 5 appends two derivative samples per settlement category. Binance publishes current open interest for [USDⓈ-M](https://developers.binance.com/docs/derivatives/usds-margined-futures/market-data/rest-api/Open-Interest) and [COIN-M](https://developers.binance.com/docs/derivatives/coin-margined-futures/market-data/rest-api/Open-Interest) separately from the ticker. Gate's [public liquidation history](https://github.com/gateio/gateapi-python/blob/master/docs/FuturesApi.md#list_liquidated_orders) supplies one page of at most ten orders per contract. These samples cannot verify WebSocket behavior or completeness.
