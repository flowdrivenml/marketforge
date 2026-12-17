# G05 — Bybit Testnet capability register

## Timing repeat

The [2026-12-17 repeat](RESULT.md#timing-repeat--2026-12-17-utc) confirmed
the same public BTCUSDT terms at capture only. G01 cold 845.886773 ms
and diagnostic request 736.747486 ms both failed the 500 ms limit.
No qualified clock, continuing listing authority or G05-B approval.

## Public observation

On 2026-12-17 UTC the [public run](RESULT.md#public-testnet-observation--2026-12-17)
and independent replay covered only the global Bybit Testnet unsigned
REST time and BTCUSDT spot listing routes. Each returned HTTP 200 and
retCode 0. [Review and expiry](REVIEW.md#public-observation-review)
limit use to historical evidence.

| Capability | Observed value | Decision |
| --- | --- | --- |
| Public server time | 00:16:19.795536963 UTC, envelope delta 0 ms | Consistent response. RTT 826.735581 ms exceeded 500 ms, G01 clock unqualified |
| BTCUSDT spot | One Trading row, BTC / USDT | Listed at 00:16:21.393 UTC. No account eligibility inferred |
| Base and quote precision | 0.000001 BTC and 0.0000001 USDT | Exact public metadata |
| Price tick | 0.1 USDT | Differs from synthetic 0.01 |
| Minimum order amount | 5 USDT | No active minimum quantity inferred from deprecated fields |
| Limit and market quantity maxima | 10 BTC each | Separate current fields observed. No operation verified |

G05-B remains gated. The following historical inventory concerns
execution and private capabilities and retains its original scope.

## Original offline assessment

Reviewed 2026-12-16. Scope is the global V5 Testnet candidate with
Unified one-way account assumptions from G02. No account or listing was
inspected. Use [the manifest](G05-A.md#manifest-v1) for actual observations.
Each matrix entry below inherits the date and source identity in [RESULT.md](RESULT.md).
The product, route, operation, batch form and topic dimensions are
independent. Expand grouped cells separately before any acceptance decision.
All native replay and observed Testnet cells have **no evidence**. Empty
coverage means unverified, never denied or unsupported by inference.

## Repository inventory

Reviewed tracked Workshop sources, examples and tests, Bybit paths,
fixture routes and repository data files at `265f9366`, then the new
11.3 tests. No search of private storage or credential directories.
No admitted native private or order-history capture found. Public market
feeds, Forge archive listing HTML, historical pipeline settings, numerical
examples and benchmark rows supply no private proof. See the
[public routes](../../../workshop/fixtures/ROUTES.md). Do not ingest
unredacted private traffic with that recorder.

| ID | Synthetic evidence and boundary |
| --- | --- |
| F1 | [Contract tests](../../../workshop/components/execution/tests/contract.rs) — product_matrix covers all six products at specification 7. Other typed cases test units, account fields, fees, repeated reports and timeout classification. No native decoder. |
| F2 | [Auth preparation](../../../workshop/components/connectivity/auth/tests/orders.rs) — explicit_spot_market_units_are_carried_to_native_fields, inverse_limit_rejects_base_and_preserves_contract_or_quote_size and bybit_batch_costs_distinguish_option_requests_and_spot_items. Revision 7. Preparation and budget only. |
| F3 | [Fixed Testnet terms](../../../workshop/components/connectivity/auth/src/sample.rs) and [REST wire](../../../workshop/components/connectivity/auth/src/rest_tests.rs) — g03_order_signatures_cover_exact_closed_routes checks method, payload and signature. g04_rest_mixed_and_timeout_items adds item outcomes. Balance signing, time, cancellation and cooldown probes establish local transport behavior only. |
| F4 | [Trade wire](../../../workshop/components/connectivity/auth/src/ws/tests.rs) — g03_socket_orders_use_authenticated_owners_and_disjoint_ids, trade_expiry_fences_queued_success, stale_trade_reply_without_marks. [Receipt matrix](../../../workshop/components/connectivity/auth/src/ws/lifecycle.rs) uses a completion barrier. Its lost-write and pre-dispatch cancellation scenarios using OKX do not qualify Bybit. |
| F5 | Private refusal and environment mismatch in the WS suite. Demo positive controls do not establish Testnet financial decoding. |
| F6 | [Tracker suite](../../../workshop/components/execution/tests/lifecycle/mod.rs), [bridge](../../../workshop/components/connectivity/auth/src/tracked.rs) and [resource examples](../../../workshop/components/connectivity/auth/examples/) exercise typed evidence and local costs. No native source ordering or coverage. |

## Product and transport decisions

Each triplet is create / amend / cancel. W = synthetic wire test,
P = preparation or budget only, — = no corresponding wire or preparation
claim. F1 covers typed products independently. F3/F4 use BTCUSDT revision
1, GTC limit placement in base units, one item or two homogeneous slots.
F2 preparation uses separate revision 7 terms and must stay distinct.
For both spot and options the cancellations helper constructs Trade WS
single and batch requests before budget admission. The batch reservation
returns a quota error. Preparation alone says nothing about transmission.

| Product | REST single | REST batch | Trade single | Trade batch | Evidence and remaining checks |
| --- | --- | --- | --- | --- | --- |
| Spot | W/W/W | —/—/P | W/W/W | —/—/P | F2–F4. REST market unit encoding separately prepared. Confirm base versus quote, IOC outcomes and fee asset |
| Linear perpetual | —/—/— | W/W/W | —/—/— | W/W/W | F3–F4. Validate settlement, leverage mode, reduce-only and limits |
| Linear expiry | —/—/— | —/—/— | —/—/— | —/—/— | F1. Require listing, delivery boundary and multiplier |
| Inverse perpetual | P/—/— | —/—/— | —/—/— | —/—/— | F2 BTCUSD quote-sized post-only reduce-only. Verify coin settlement |
| Inverse expiry | —/—/— | —/—/— | —/—/— | —/—/— | F1. Verify contract unit, expiry and settlement |
| Options | —/—/— | —/—/P | —/—/P | —/—/P | F2 cancellation budget. Verify right, strike, expiry, link ID, size, fee currency and permissions |

For every row separately assess limit GTC, IOC, FOK, post-only, market,
amend total, price or both, and cancellations. Preserve existing exclusions
such as market options and hedge mode. Test the actual combinations
permitted by G02/G03. Do not copy a limit result to a market cell.

## Read and subscription decisions

These coverage gaps apply independently to every product above. Treat
positions as applicable only to supported derivative accounts and wallet
as account-scoped. No private payload below has an admitted native fixture.
V5 references checked 2026-12-16 are dated documentation observations,
not immutable upstream revisions. Recheck changes before native use.

| V5 source | Documented constraint and required test | Local status |
| --- | --- | --- |
| [Environment and signing](https://bybit-exchange.github.io/docs/v5/guide), [server time](https://bybit-exchange.github.io/docs/v5/market/time), [WS connection](https://bybit-exchange.github.io/docs/v5/ws/connect) | Pin environment, region, account, clock uncertainty, permitted endpoints and key origin. Separate private and Trade login | F3–F5 synthetic only |
| [Instrument list](https://bybit-exchange.github.io/docs/v5/market/instrument) | Spot lacks cursor pagination. Exhaust derivative listings by category. Verify status, price and quantity filters, settlement and metadata revision | F1–F4 fixed terms only |
| [Realtime orders](https://bybit-exchange.github.io/docs/v5/order/open-order) | Verify exact selectors separately from open listings. Recent closed results are capped at 500 and resettable. Page size 1–50. Verify returned binding after selector precedence | No scoped read |
| [Order history](https://bybit-exchange.github.io/docs/v5/order/order-list) | Delayed visibility, windows at most seven days, pages 1–50. From Dec 3 the default excludes cancelled, rejected and deactivated orders. Explicit requests involving those statuses face a 24-hour restriction and 10,000-result cap. Cancelled filtering can omit partial fills. Older than seven days only fill-bearing orders are covered. Test separate status partitions and exact IDs | No scoped read |
| [Execution history](https://bybit-exchange.github.io/docs/v5/order/execution) | Windows at most seven days, pages 1–100. Verify order ID priority, tied execution times and opaque nextPageCursor. A two-year query horizon does not certify complete membership | No scoped read |
| [Private order](https://bybit-exchange.github.io/docs/v5/websocket/private/order) | Preserve repeated Filled messages and cancel-race reasons. Check original, amended and cumulative fields separately | F5 controls, F6 typed reports |
| [Private execution](https://bybit-exchange.github.io/docs/v5/websocket/private/execution) | Validate all rows, execution type, ID, signed fee, currency and quantity. Sequence may group transactions and repeat across symbols | F6 typed fills |
| [Private position](https://bybit-exchange.github.io/docs/v5/websocket/private/position), [position list](https://bybit-exchange.github.io/docs/v5/position) | Reconcile account mode, side, index, units, margin, sparse changes and zero size separately | F1 typed only, no scoped position read |
| [Private wallet](https://bybit-exchange.github.io/docs/v5/websocket/private/wallet), [balance](https://bybit-exchange.github.io/docs/v5/account/wallet-balance) | No initial wallet snapshot. Obtain independent scoped balance evidence and preserve omitted assets | F3 balance probe, no private financial decoder |

For [create](https://bybit-exchange.github.io/docs/v5/order/create-order),
[amend](https://bybit-exchange.github.io/docs/v5/order/amend-order) and
[cancel](https://bybit-exchange.github.io/docs/v5/order/cancel-order)
require independent financial effects after asynchronous acknowledgments.
The REST [batch create](https://bybit-exchange.github.io/docs/v5/order/batch-place),
[amend](https://bybit-exchange.github.io/docs/v5/order/batch-amend)
and [cancel](https://bybit-exchange.github.io/docs/v5/order/batch-cancel)
pages list spot 10, linear and inverse 20, options 5. The
[Trade guide](https://bybit-exchange.github.io/docs/v5/websocket/trade/guideline)
lists 20 for options. Preserve the existing five-item implementation
ceiling. Do not expand it or infer identical transport behavior. Verify
[quotas](https://bybit-exchange.github.io/docs/v5/rate-limit) per account,
operation, category and IP, including item versus request charging.
Local admission, cooldown and a single outstanding Trade operation can
constrain a documented batch further. Actual limits remain unknown.
