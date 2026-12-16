# Hyperliquid Execution Integration

Status: Planned.

## 1. Objective

Integrate Hyperliquid Testnet as an additional execution venue alongside Bybit Testnet.

Preserve existing OKX implementations and specifications. Defer authenticated OKX integration and acceptance testing.

Production execution and real funds remain excluded.

## 2. Environment

| Interface | Endpoint |
|---|---|
| HTTP | https://api.hyperliquid-testnet.xyz |
| WebSocket | wss://api.hyperliquid-testnet.xyz/ws |
| Information | POST /info |
| Execution | POST /exchange |

Maintain explicit environment identity throughout configuration, signing, transport and verification.

Reject production execution endpoints and environment mismatches.

Never automatically fall back to Mainnet.

## 3. Architectural Integration

Implement reusable Hyperliquid capabilities within Workshop components.

Reuse applicable existing contracts for:

- HTTP transport.
- WebSocket transport.
- Subscription management.
- Native decoding.
- Numerical representations.
- Financial normalization.
- Execution operations.
- Order lifecycle tracking.
- Uncertain-outcome reconciliation.

Extend contracts only where concrete venue requirements establish incompatibility.

Preserve static specialization and independent component selection.

Keep venue-specific signing and execution semantics outside generic transport implementations.

## 4. Authentication

Hyperliquid uses wallet-based transaction signing.

Distinguish:

- Trading account address.
- Signing wallet address.
- Delegated API wallet.
- Subaccount identity.
- Environment identity.

Public market-data access requires no signing credentials.

Prefer dedicated Testnet API wallets for authenticated automated execution.

Keep signing credentials outside source code, fixtures, logs, build artifacts and distributable configurations.

Avoid requiring primary wallet private keys.

Use established cryptographic libraries and authoritative protocol specifications.

Verify applicable signing schemes, serialization requirements, environment separation and signature compatibility against independent reference vectors.

Maintain nonce ownership per signer.

Account for concurrent requests, process restarts, clock discrepancies and multiple execution instances.

Keep signing implementations independently selectable from transport and order management.

## 5. Instrument Coverage

Begin with one supported perpetual instrument.

Subsequently evaluate:

- Spot.
- Additional perpetual instruments.
- Other supported market configurations.

Resolve instrument identities from authoritative exchange metadata.

Preserve:

- Asset identifiers.
- Symbol mappings.
- Price precision.
- Quantity precision.
- Minimum order constraints.
- Tick and significant-digit restrictions.
- Position and margin semantics.

Avoid assuming compatibility with centralized exchange instrument conventions.

## 6. Execution Operations

Implement and verify applicable:

- Limit orders.
- Marketable limit orders with explicit price protection.
- Immediate-or-cancel orders.
- Good-till-cancelled orders.
- Post-only orders.
- Reduce-only orders.
- Order modification.
- Individual cancellation.
- Batch operations.
- Client order identifiers.
- Order status queries.
- Open-order discovery.
- Position and balance inspection.
- Fill acquisition.
- Account-event subscriptions.

Verify actual venue capabilities before exposing operations.

Preserve native order semantics where canonical representations cannot express them without loss.

## 7. Lifecycle and Reconciliation

Integrate with existing G02–G04 execution contracts.

Distinguish:

- Request construction.
- Signing.
- Transmission.
- Exchange response.
- Order acceptance.
- Resting order state.
- Partial execution.
- Complete execution.
- Cancellation.
- Rejection.
- Uncertain outcome.

Handle:

- Interrupted requests.
- Lost acknowledgments.
- Duplicate observations.
- Reordered execution events.
- WebSocket reconnection.
- Missing execution reports.
- Conflicting REST and WebSocket observations.
- Nonce rejection.
- Rate-limit exhaustion.

Never assume an unsuccessful transport operation establishes that an order was rejected.

Verify account state and order identity before retrying uncertain submissions.

## 8. Verification

### 8.1 Offline verification

Develop independently of account availability.

Cover:

- Deterministic native fixtures.
- Serialization.
- Signing reference vectors.
- Numerical constraints.
- Order construction.
- Response decoding.
- Lifecycle transitions.
- Reconciliation.
- Environment isolation.

Use synthetic credentials for deterministic tests.

### 8.2 Public Testnet verification

Verify without signing credentials:

- HTTP connectivity.
- WebSocket connectivity.
- Market metadata.
- Order book observations.
- Trade observations.
- Subscription lifecycle.
- Reconnection.

### 8.3 Authenticated Testnet verification

Require explicitly authorized Testnet credentials and sufficient simulated balances.

Verify:

- Account discovery.
- Signing and request acceptance.
- Order placement.
- Modification and cancellation.
- Execution reports.
- Account reconciliation.
- Recovery after interruption.
- Cleanup of outstanding test orders.

Use real Testnet responses for exchange acceptance evidence.

Record unavailable account prerequisites as blocked verification.

Never report offline or public connectivity verification as successful authenticated execution verification.

## 9. Performance Evaluation

Measure independently:

- Request construction.
- Native serialization.
- Signature generation.
- Nonce allocation.
- Response decoding.
- Lifecycle processing.
- Reconciliation cost.
- End-to-end Testnet request latency.

Compare HTTP and WebSocket execution where supported.

Separate local computational measurements from network and exchange processing measurements.

Avoid extrapolating Testnet matching behavior or network latency to production.

## 10. Testnet Account Constraints

Testnet faucet eligibility may require previous Mainnet account activity.

Do not require real-fund deposits to complete development tasks.

Permit implementation and deterministic verification independently of funded Testnet availability.

Keep authenticated acceptance pending until prerequisites are independently satisfied.

## 11. References

- [API documentation](https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api)
- [Exchange endpoint](https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/exchange-endpoint)
- [Signing](https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/signing)
- [Nonces and API wallets](https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/nonces-and-api-wallets)
- [Testnet faucet](https://hyperliquid.gitbook.io/hyperliquid-docs/onboarding/testnet-faucet)
