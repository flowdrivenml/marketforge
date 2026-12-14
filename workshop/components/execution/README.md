# Simulated execution contracts

The [SDK](../../sdk/src/execution.rs) separates financial identities, intents, request results, order reports, executions and account observations. This component validates typed fields after a caller identifies their native meaning. It has no client, credentials, signing, order submission, event stream parser or order state.

## Binding and scope

Currency codes follow [Shared Currency](../../../engine/src/shared/domain/instrument/currency.rs).
Use one or more uppercase ASCII letters or digits for terms, fees, balances and margins.

Bind one account, category, symbol and metadata revision with `Binding::new`. Derive `Terms` from trusted instrument data using [Shared instrument semantics](../../../engine/src/shared/domain/instrument/spec.rs). Change revision if any term changes. Keep expiry in Unix milliseconds and option strike, call or put, multiplier and settlement explicit. For futures, a linear multiplier is in base and an inverse multiplier in quote. A `Contract` carries the effective amount per contract, including any contract multiplier. No implicit size conversion occurs.

Supply the applicable tick and quantity step, plus a separate quote increment for spot market value. Resolve any price-dependent tick bands before binding. The validator assumes one applicable grid. Choose independent [exact decoders](../numerical/README.md) for price, quantity and each money field. Retain the decoder settings with their outputs. The grid check requires exact signed 64-bit counts of increments even with Decimal outputs. Nonzero orders and fills must be positive. Precision and range failure return errors.

## Documented candidates

The following subset uses V5 documentation checked on 2026-12-14. All cases are synthetic. Account permissions, instruments, regional availability and acceptance in each environment remain **unverified**. Resolve current native terms before relying on any category. The projection deliberately omits hedge mode, margin borrowing, conditional orders, risk checks, minimum notional, maximum size, option IV and alternative price conventions.

| Environment and profile | Native size and execution restrictions |
| --- | --- |
| [Bybit Demo](https://bybit-exchange.github.io/docs/v5/demo) and [Bybit Testnet](https://bybit-exchange.github.io/docs/v5/guide), Unified one-way | [Spot](https://bybit-exchange.github.io/docs/v5/order/create-order) limits in base, market in base or quote via explicit `marketUnit`. Market follows IOC semantics. No spot reduce-only. Demo has no WS Trade. |
| Both Bybit profiles, [perpetual and expiry](https://www.bybit.com/en/help-center/article/Order-Cost-USDT-Contract) | Linear base size, inverse USD size with coin settlement. [Option](https://www.bybit.com/en/help-center/article/Bybit-Option-Fees-Explained) underlying size and USDT settlement. This profile selects priced option limits only and requires `orderLinkId`. Uniqueness is a caller obligation. |
| [OKX Demo](https://www.okx.com/docs-v5/en/#overview-demo-trading-services), [Spot and Futures modes](https://www.okx.com/docs-v5/en/#order-book-trading-trade-post-place-order) | Cash spot. Spot mode admits option buys in cash and excludes swaps and futures. Futures mode uses cross for derivatives. |
| OKX Demo, multi-currency and portfolio margin | Cross spot and derivatives. Spot limits in base, spot market in explicit `tgtCcy` with optional `banAmend`. Linear and inverse SWAP and FUTURES and [coin-settled options](https://www.okx.com/help/whats-options-trading) use contracts. Only native option `px` limits. Net reduce-only restricted to SWAP and FUTURES in Futures or multi-currency mode. |

The linear profile limits matching quote and settlement currencies to USDT and [USDC](https://www.bybit.com/help-center/article/USDC-Contract-FAQ). For [OKX USD-margined products](https://www.okx.com/en-gb/help/faq-on-usd-margined-futures-contracts) it also admits USD quotes settled in USDC or USDG. A permitted pair alone establishes no listing or regional availability.

The two intent types preserve separate parameter sets. Price-bearing orders support GTC, IOC, FOK and post-only. `validate` checks the selected subset without transmission. Exchange identification, account mode, numerical settings and membership in the instrument catalogue are externally supplied. Validation cannot prove listing, uniqueness or entitlement.

## Interpreting observations

Keep Bybit envelope milliseconds separate from OKX gateway microseconds and optional item milliseconds. The validator rejects success codes on failure items and preserves ambiguous results as unresolved. An empty item list establishes no individual outcomes.

- [Bybit batch replies](https://bybit-exchange.github.io/docs/v5/order/batch-place) can contain item errors under `retCode=0`. Treat [timeouts](https://bybit-exchange.github.io/docs/v5/error) `10000`, `170007`, `170146`, `170147` and `170310` as unresolved on both Demo and Testnet. This applies to the envelope and each item independently.
- [OKX batch replies](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-place-multiple-orders) use `0` for success, `2` for partial success and other nonzero codes for failure. Reject definitive refusals under success and acknowledgments under failure. Partial success conflicts with an entirely acknowledged or entirely rejected list. An unresolved row supplies neither fact.
- [OKX errors](https://www.okx.com/docs-v5/en/#error-code-rest-api) explicitly leave outcomes `50004` and `51149` indeterminate. The validator also conservatively treats request timeout `51054` as unresolved. Code `51412` has conflicting cancellation descriptions, so the caller must distinguish a timeout from an explicit refusal using independent context. RFQ and balance-conversion errors are outside this order profile.

- A [transport failure](../../sdk/src/lib.rs) never supplies a financial rejection. `check_reply` checks the expected request, generation, environment, account and item shape. Return success means correlation and well-formed fields. Retain the envelope code and each classified result, including unresolved native timeouts. Review the [OKX batch response](https://www.okx.com/docs-v5/en/#order-book-trading-trade-post-place-multiple-orders) per item. Never infer a fill from acknowledgment.
- Financial identities survive connection changes. Keep the category with the symbol even if two markets share a ticker. Preserve message order, text IDs, repeated [Bybit order reports](https://bybit-exchange.github.io/docs/v5/websocket/private/order) and separate [executions](https://bybit-exchange.github.io/docs/v5/websocket/private/execution). A [filled OKX report](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-order-channel) can lack an identified last execution. Keep cumulative quantity separate from incremental fills. Spot fills use base units even after a quote-sized request. Supply only per-fill fees with their native sign and independently expected asset.
- A [Bybit wallet](https://bybit-exchange.github.io/docs/v5/websocket/private/wallet) subscription supplies no opening snapshot. Preserve absent, explicitly unchanged and zero fields. Treat [Bybit position](https://bybit-exchange.github.io/docs/v5/websocket/private/position) size as a magnitude with direction, using Net exactly when the explicit size is zero. Preserve absent and unchanged sizes. [OKX net positions](https://www.okx.com/docs-v5/en/#trading-account-websocket) retain signed size. Account-level margin carries its own reporting currency. Never deduce missing balances from an update.

## Local verification

[Contract cases](tests/contract.rs) cover G02.1 identity and the product matrix, G02.2 numerical and fill semantics and G02.3 request and account boundaries. [Compile probes](../../sdk/tests/execution.rs) verify type separation. The [wallet example](examples/account.rs) consumes a sparse update without authentication or order tracking.

~~~sh
cargo test --locked -p marketforge-execution -p marketforge-sdk
cargo run --locked -p marketforge-execution --example account
cargo tree --locked -p marketforge-execution -e normal,build
~~~
