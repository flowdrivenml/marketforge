# Execution Connectivity Extension

## 1. Scope

| Capability | Exchanges |
|---|---|
| Public market-data acquisition | Binance, Bybit, Bitget, OKX, Gate.io |
| Authenticated connectivity | Bybit, OKX, Hyperliquid Testnet (planned) |
| Order execution | Bybit, OKX, Hyperliquid Testnet (planned) |
| Private financial streams | Bybit, OKX, Hyperliquid Testnet (planned) |

Authenticated connectivity and execution for other exchanges remain deferred.

## 2. Connectivity Extensions

| Domain | Required extension |
|---|---|
| HTTP protocol | Authenticated requests and trading endpoints. |
| WebSocket protocol | Authentication, private subscriptions and supported trading operations. |
| Subscription protocol | Private order, execution, account and position streams. |
| Message classification | Order acknowledgments, rejections and execution reports. |
| Rate limiting | Authenticated operation limits and account-specific quotas. |
| Authentication | Exchange-specific signing, credentials and timestamp requirements. |

Reuse existing transport contracts. Authentication and financial operation semantics must remain independent of TCP, TLS, HTTP and WebSocket implementations.

## 3. Execution Component Requirements

Future execution components should support:

- Order submission, amendment and cancellation.
- Order status and execution reports.
- Request correlation and client order identities.
- Partial fills and rejection semantics.
- Reconciliation of uncertain execution outcomes.

Do not interpret transmission success as order acceptance or execution.

REST and WebSocket execution should remain independently selectable where supported.

## 4. Architectural Constraints

- Preserve static specialization and concrete interfaces.
- Keep market-data processing independent of authenticated connectivity.
- Avoid mandatory execution infrastructure in market-data-only instances.
- Keep authentication, subscription management and order execution as distinct capabilities.
- Do not introduce execution-specific requirements into generic transport contracts.

## 5. Implementation Status

Bybit and OKX have simulated components. Preserve their current
evidence. [Stage G](../../../tasks/ROADMAP.md#stage-g--execution)
prioritizes Bybit Testnet and [Hyperliquid Testnet](../execution/hyperliquid.md)
independently. Additional OKX Demo acceptance is deferred. Restrict
new work to the authorized scope of each assignment. A roadmap entry
alone grants no access.

Concrete endpoints, authentication mechanisms, execution contracts and implementation variants remain subject to subsequent design and verification.
