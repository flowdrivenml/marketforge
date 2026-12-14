# Public exchange definitions

Revision `2026-12-14.2` covers the [target inventory](../../../../.agents/design/live/networking/exchange-endpoints.md#4-target-feed-inventory) across 15 spot, linear and inverse profiles. The compiled resources expand to 272 WebSocket variants and 70 market-specific JSON GET definitions.

Call `Catalog::load()` once at initialization. It checks unique identities, endpoint references, template presence, encoding compatibility and basic parameter validity. Each profile lists native market identifiers, protocol constraints, feed semantics, REST parameters and exclusions. `availability` reports family-level documentation status. A missing entry conveys no information. `websocket` matches name, market, data encoding including schema ID and version, depth and interval exactly. `None` means there is no fixed setting in that definition. An interval describes the documented cadence or aggregation window and does not guarantee delivery. Control encoding and application heartbeat are independent of data encoding.

Both `websocket` and `rest` return **experimental selections** only. The caller supplies instruments and checks category, symbol and product eligibility. Typed subscription families and limits constrain [subscription preparation](../subscription/README.md). Remaining notes describe operational constraints for consumers. No subscription construction, HTTP parameter validation, protocol execution, decoding or I/O occurs here. There is no native support state or configuration override. Establish native availability **and** subscription acceptance per variant, identity, payload, sequence continuity and snapshot alignment before claiming WebSocket support.

## Evidence and limits

Reviewed 2026-12-14 against the public sections and linked official sources in [A04](../../../../.agents/tasks/01-stage-a-foundation/04-exchange-research-results.md). Each profile also points to its protocol guide. The following details refine or limit that evidence.

- Binance [USD-M](https://developers.binance.com/en/docs/catalog/core-trading-derivatives-trading-usd-s-m-futures/api/ws-streams/market) and [COIN-M](https://developers.binance.com/docs/derivatives/coin-margined-futures/websocket-market-streams) use different ticker cadences. [Linear REST](https://developers.binance.com/docs/derivatives/usds-margined-futures/market-data/rest-api) includes a separate RPI depth snapshot. Historical trade entitlement remains unresolved. Aggregate trades cannot recover individual fills.
- Bybit [full depth](https://bybit-exchange.github.io/docs/v5/websocket/public/full-ob) requires its own bootstrap. SBE schema 1 version 0 requires privileged access.
- Bitget [SBE](https://www.bitget.com/docs/uta/websocket/sbe/sbe-intro) pins schema 1 version 5, templates 1001–1003. JSON controls coexist with binary data. [Market depth](https://www.bitget.com/docs/catalog/market-market-data/market-orderbook) distinguishes RPI and ordinary books. Historical pagination remains unresolved.
- OKX [market data](https://www.okx.com/docs-v5/en/#order-book-trading-market-data) keeps grouped and individual trades on different endpoints. Funding applies to swaps in these profiles. Restricted depth and authenticated SBE schema 1 version 0 are excluded.
- Gate [production schemas](https://github.com/gate/gatews/tree/master/sbe/schemas/prod) establish futures ID 1 version 1 for USDT. The [spot guide](https://www.gate.com/docs/developers/apiv4/ws/en/) gives ID 1 while the latest spot XML gives ID 2 version 2. Both spot choices remain blocked pending resolution. Inverse SBE, inverse RPI eligibility, USD1 coverage and WebSocket quotas remain unresolved. The [spot](https://github.com/gateio/gateapi-python/blob/master/docs/SpotApi.md#list_trades) and [futures](https://github.com/gateio/gateapi-python/blob/master/docs/FuturesApi.md#list_futures_trades) references distinguish page and offset pagination. Maximum futures page size and depth limits remain unresolved.
- No exchange-wide status route is asserted for Binance, Bitget or Gate. Confirm current route budgets and regional access before acquisition.

## Offline verification

Run from the repository root.

```sh
cargo test --locked -p marketforge-exchanges
cargo test --locked -p marketforge-live --features exchanges --test exchanges
cargo bench --locked -p marketforge-exchanges --bench inventory
```

Unit cases corrupt references, identities and encodings. Inventory cases check family coverage, counts, exact selection, exclusions and REST bounds. Live exercises JSON, mixed SBE and REST independently of transport. The optimized workload validates once before timing 500 complete load, validate and drop cycles on one thread. Timing includes allocation and destruction, excludes reporting and provides no evidence of message throughput or exchange availability.
