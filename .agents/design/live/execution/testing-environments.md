Use API key for exchange provided in .secrets/bybit.env and .secrets/okx.env. You are authorized to do so.

# Exchange Execution Testing

## 1. Scope

Develop and verify execution components using exchange-operated Demo Trading and Testnet environments exclusively.

| Exchange | Target environment |
|---|---|
| Bybit | Demo Trading / Testnet |
| OKX | Demo Trading |

Production order execution and real funds are excluded.

## 2. Instrument Coverage

Test all available instrument categories supported by the selected testing environments.

| Category | Coverage |
|---|---|
| Spot | Spot trading. |
| Linear | Stablecoin-margined perpetual and expiry futures. |
| Inverse | Coin-margined perpetual and expiry futures. |
| Options | Supported option instruments. |

Verify regional eligibility, instrument availability and supported API operations.

Unavailable categories remain explicitly documented as unsupported or TODO.

## 3. Execution Coverage

- REST and WebSocket order submission where supported.
- Market and limit orders.
- Supported order parameters and execution policies.
- Order amendment and cancellation.
- Acknowledgments, rejections and execution reports.
- Partial and complete fills.
- Position, balance and margin updates.
- Private financial subscriptions.
- Request correlation and uncertain execution outcomes.
- Reconnection and state reconciliation.
- Rate-limit enforcement.

## 4. Environment Isolation

- Use dedicated testing credentials and endpoints.
- Reject production trading endpoints.
- Prevent automatic fallback to production connectivity.
- Keep credentials outside source code and distributable artifacts.
- Explicitly identify the execution environment in configuration and metadata.

## 5. Verification Constraints

Use actual exchange APIs and native responses rather than mocked exchange integrations for acceptance testing.

Maintain reusable conformance cases across exchanges, instrument categories and execution implementations.

Demo and Testnet results establish protocol compatibility and execution correctness within tested conditions.

Do not extrapolate simulated fills, matching-engine latency, slippage, liquidity or strategy profitability to production markets.

## 6. Implementation Status

Planned.

Exchange-specific environment capabilities and instrument coverage must be verified before implementation.

Production execution remains outside the authorized scope.
