# Public WebSocket subscriptions

Live uses `Plan::ack_if` to validate receipt order for the matched request
before changing confirmation state. Callers using the raw SDK acknowledgment
interface must establish dispatch order themselves.

`Plan<V, N>` binds one experimental [catalog](../exchanges/README.md) venue, market, endpoint and data encoding to N ordered selections. Select the exact depth and cadence in each key. The caller supplies authoritative native symbols and verifies listing, product and regional eligibility. The implementation accepts alphanumeric symbols with underscores and hyphens, requires uppercase Binance symbols and defaults Bitget linear to USDT. Select `usdc-futures` explicitly when appropriate.

Construction rejects duplicate and ambiguous identities, incompatible endpoints, unsupported schema versions and oversized requests before transport begins. Local defaults are 1,024 subscriptions, ten arguments per batch, 64 KiB per request and ten seconds for confirmation. Tighter catalog bounds win. Oversized requests fail instead of silently choosing another feed. Gate uses a single positional payload per request and reserves space for the maximum Unix timestamp. The caller must enforce connection and message rate budgets, accounting for transport control traffic.

## Lifecycle

- Use the SDK `Requests` interface to begin each request once before polling the transport send. Pass a monotonic duration from the same origin for the entire connection and Unix seconds for Gate. On cancellation after polling, report `Transmission::Uncertain`. No automatic replay occurs.
- Use `Acknowledgments` to expire pending entries at the earliest absolute deadline, even when a read or write yields. Reject clock regression for requests and replies. A deadline wins ties. Match the request and, where required, its individual argument. An uncorrelatable reply leaves pending entries to time out. Inspect each state after handling a reply, including partial rejection. An OKX error identifying only the request rejects the remaining pending entries.
- Use `replace` before restoring the fixed set on a new socket. Discard old input and tag acknowledgments with their originating generation. Request IDs are scoped to one socket. A successful Binance URL handshake establishes `UrlBound` only. Neither classification nor successful transmission establishes financial readiness or native support.

## Classification

This reference implementation shares one `serde_json::Value` across control handlers and `Classify`. The component enables `arbitrary_precision` on serde_json so parsing directly from JSON preserves long decimals and large integers. Earlier floating-point rounding cannot be reversed. The SDK permits alternative representations, including borrowed input slices. Preserve numeric precision and envelope semantics in each implementation.

Each hit carries `metadata` alongside its observation. JSON retains the full borrowed envelope and extracts shared fields once, including stream or argument, update kind and native timestamps where present. Binary observations retain the frame, root block, schema identity and native microsecond timestamps. [Bitget](https://www.bitget.com/docs/uta/websocket/sbe/sbe-intro) supplies unsigned `sts` and [Gate](https://github.com/gate/gatews/blob/master/sbe/schemas/prod/gate_fex_ws_latest.xml) signed `time`. Book timestamps are frame-wide. Trade creation timestamps remain in each borrowed trade. Signed price and size exponents are shared except for Gate tickers, where the scale fields belong to each record.

Plain application controls and transport Ping/Pong remain separate. Use the original binary frame for SBE. Hold on to both the frame and the selection set while processing borrowed observations. The callback receives the original subscription index and observation ordinal. The caller decides how to handle data arriving before acceptance. A malformed later row can return an error after a valid prefix, so discard partial work when atomicity is required.

JSON emits one hit per top-level record. OKX liquidation scopes use SWAP or FUTURES and retain the instrument and its entire ordered details array together. Check the actual instrument's contract type before downstream use because these scopes can span markets. Gate ticker records can identify different subscriptions. SBE trades and Gate tickers emit one borrowed record at a time. Book frames stay intact. This layer checks routing fields and framing, leaving financial decoding to consumers.

## Protocol evidence

Reconciled on 2026-12-14 against [A04](../../../../.agents/tasks/01-stage-a-foundation/04-exchange-research-results.md) and official sources. The protocol cases use synthetic data. See the [trade](../../parsing/trades/README.md) and [depth](../../parsing/depth/README.md) replay guides for scoped evidence from captured messages. A decoded payload alone cannot establish subscription acceptance.

- [Binance](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md) supports URL and method requests here. Raw indistinguishable updates require separate connections or combined stream names. For merged futures messages use the [field definitions](https://developers.binance.com/en/docs/catalog/core-trading-derivatives-trading-usd-s-m-futures/api/ws-streams/market) for numeric st (1 UM, 2 CM) over conflicting CM examples. Reject mismatches pending native verification.
- [Bybit](https://bybit-exchange.github.io/docs/v5/ws/connect) uses request IDs and topics. [OKX](https://www.okx.com/docs-v5/en/#overview-websocket) and [Bitget](https://www.bitget.com/docs/uta/quick-start) use argument-based replies. For [Bitget liquidations](https://www.bitget.com/docs/uta/websocket/public/Liquidation-Channel), supply a symbol or explicitly select the entire product with `*` (omits the symbol from the request). The [legacy guide](https://www.bitget.com/legacy-docs/uta/websocket/public/Liquidation-Channel) describes product scope. The current guide documents an optional symbol but shows a product-only acknowledgment. The plan rejects ambiguous subscriptions within a product and validates every record against any requested symbol. Native filtering remains unverified.
- [Gate spot](https://www.gate.com/docs/developers/apiv4/ws/en/) and [futures](https://www.gate.com/docs/developers/futures/ws/en/) use channel events. Binary eligibility is limited to [Bitget 1 version 5](https://www.bitget.com/docs/uta/websocket/sbe/sbe-intro) and [Gate USDT futures 1 version 1](https://github.com/gate/gatews/tree/master/sbe/schemas/prod). Other binary routes retain the catalog exclusions, including conflicting Gate spot schema identities. Gate SBE OBU assumes the full stream name as in JSON and requires a matching channel.

## Verification

Run the following from the repository root.

```sh
cargo test --locked -p marketforge-subscription
cargo test --locked -p marketforge-live --features subscription --test subscription
```

`tests/protocol.rs` checks request preparation over the catalog, identity and lifecycle cases. `tests/frames.rs` checks shared JSON headers and precision. `tests/sbe.rs` checks each eligible template, root fields, groups, truncation and mixed controls. The Live test uses dedicated and multiplexed local sockets.
