# Exchange Execution Testing

## 1. Scope

Each environment requires separate explicit authorization before credential
access, connection or execution. Current work is offline. The
[paper workflow](../../../../docs/content/research/replay.md) has no path to
an exchange and earns no Demo or Testnet acceptance.

Develop and verify execution components using exchange-operated Demo Trading and Testnet environments exclusively.

| Exchange | Target environment |
|---|---|
| Bybit | Demo Trading / Testnet |
| OKX | Demo Trading, additional acceptance deferred |
| Hyperliquid | Testnet, one candidate perpetual under G08 |

Production order execution and real funds are excluded.

## 2. Instrument Coverage

Test the instrument categories in each approved venue assignment.
For G08 evaluate one perpetual first under the [Hyperliquid plan](hyperliquid.md).
Other G08 markets remain deferred.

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

Exchange-specific environment capabilities and instrument coverage must be verified before implementation.

The [G08 offline evidence review](../../../tasks/13-hyperliquid-testnet-integration/README.md)
can proceed without an account. It grants no implementation or native
access. Keep review, public Testnet verification and authenticated
acceptance distinct. [G05 entry conditions](../../../tasks/12-bybit-testnet-integration/G05-A.md#entry-decision-for-b)
remain in force.

Production execution remains outside the authorized scope.
