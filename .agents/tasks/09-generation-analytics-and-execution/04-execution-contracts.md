# G02 — Order, execution and account event contracts

## Objective and dependencies

Extend [A02 SDK Core](../../../workshop/sdk/src/lib.rs) with narrow financial capabilities informed by [A04 Bybit](../01-stage-a-foundation/04-exchange-research-results.md#bybit-execution-environments) and [A04 OKX](../01-stage-a-foundation/04-exchange-research-results.md#okx-demo-trading). Use typed examples and synthetic events independently of G01.

## References

[Execution testing](../../design/live/execution/testing-environments.md) §§1–5, [execution boundaries](../../design/live/networking/execution-connectivity.md) §§2–4, [SDK](../../design/workshop/sdk/DESIGN.md) §§2–5, 7–9, 12 and [financial representations](../../design/live/numerical/numerical-representation.md) §§1–3, 5–6.

## Skills

`tasks` for planning only.

## Requirements

- Map documented capabilities by venue, environment, instrument and account mode. Cover applicable spot, linear and inverse perpetual and expiry products, and options. Preserve [Shared instrument semantics](../../../engine/src/shared/domain/instrument/spec.rs), revision, multiplier, settlement, expiry, strike and option side where relevant. Keep listing and permission uncertainty explicit.
- Separate typed order intent and parameters, request and item responses, order reports, executions, balances, positions and margin events. Preserve native identifiers and correlation scopes, timestamps, order kind, side, price, quantity unit, time in force and applicable execution restrictions. Validate combinations against the selected capability.
- Distinguish transport certainty, acknowledgment, rejection and financial execution. Represent partial and complete fills, execution identity, incremental versus cumulative quantity, fees and fee asset. Preserve multi-item boundaries, duplicate reports, snapshots versus updates and absent, unchanged and zero values without deriving account state.
- Select exact price, size and monetary representations independently using [existing numerical contracts](../../../workshop/sdk/src/numerical.rs). Reject incompatible instrument, currency, denomination, precision or range. Keep venue-specific fields available without a mandatory universal event or transport dependency.

## Out of scope

Signing, network clients, order submission, amendment or cancellation, tracking, deduplication, reconciliation and [batch exclusions](README.md#out-of-scope).

## Acceptance criteria

- [ ] Provide reusable positive cases and independent expected values for both venues across applicable categories. Include spot base/quote sizing, contract units, option restrictions, mixed batch outcomes, repeated reports, partial fills and sparse account updates.
- [ ] Exercise compatible alternative representations and negative cases for unsupported parameters, wrong identities, units, precision and overflow. Use compile-pass and compile-fail probes for static distinctions and explicit validation failures for runtime constraints.
- [ ] Demonstrate a standalone typed consumer without credentials, socket, G01 or order state. Verify that uncertain transmission cannot imply rejection, acknowledgment cannot imply a fill and a missing initial snapshot cannot imply an empty account.
