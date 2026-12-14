# A04 — Research exchange protocols and endpoints

## Objective

Provide source-backed protocol evidence for B03 endpoint and feed definitions and the exchange-specific inputs to G01 and G02.

## Context

A04 delivers research only. The target inventory describes intended coverage. Native availability and subscription acceptance remain unverified until separately exercised.

## References

- [Exchange connectivity](../../design/live/networking/exchange-endpoints.md), §§2, 4–8.
- [Subscription protocol](../../design/live/networking/subscription-protocol.md), §§2–4, 6.
- [Heartbeat](../../design/live/networking/heartbeat.md), §§1–4.
- [REST acquisition](../../design/live/networking/rest-acquisition.md), §§2–3, 6.
- [Execution connectivity](../../design/live/networking/execution-connectivity.md), §§1–4.
- [Execution testing environments](../../design/live/execution/testing-environments.md), §§1–5.

## Skills

- `tasks` for planning. No additional specialized skills selected.

## Dependencies

- No Stage A predecessor.
- Current official exchange documentation and versioned binary schemas where available. Any native verification needs separate authorization for external probes and access to the relevant public endpoints. The documentation-only handoff can proceed without that access.

## Requirements

- Deliver `04-exchange-research-results.md` in this batch directory, organized by exchange and market. Cover Binance, Bybit, Bitget, OKX and Gate.io across spot, linear and inverse markets, using the design’s target inventory for JSON and publicly available binary feeds. Derive research from official sources independently of legacy Live code, configuration and tests.
- Record WebSocket URLs and environment, native feed identifiers and variants, auth or eligibility restrictions, subscription request/response semantics, message classification, heartbeat/liveness rules, batching and limits. Distinguish transport Ping/Pong from application heartbeats and JSON control frames from binary payloads. Include encoding/schema version, depth, cadence, snapshot/delta, aggregation, RPI visibility, auto-culling and sequence guarantees where applicable. Track Bitget and Gate.io SBE variants and explicitly flag restricted variants in §4.
- Record applicable public REST endpoints for snapshots, trade history, instrument metadata and exchange status. Include method, parameters, pagination, application errors and weight/limits where documented.
- For Bybit Demo Trading and Testnet and OKX Demo Trading, distinguish environment endpoints, regional eligibility, spot, linear and inverse perpetuals and futures, options coverage, signing and timestamp requirements, order operation and private stream availability, order/account event semantics, correlation and rate limits. Distinguish transmission, acknowledgment, rejection, partial fills and uncertain outcomes. Use published sources. Keep credentials and authenticated requests outside the research task.
- Cite official URLs and review date or schema version for each material finding. Label entries as documented, independently observed if authorized evidence exists, restricted, unsupported or unresolved. Flag mismatches with the planned inventory and identify what later acquisition must confirm.

## Out of Scope

- Endpoint configuration or runtime implementation, fixture acquisition pipelines, authenticated connections, orders and production trading. Subsequent connectivity work owns native availability and subscription-acceptance validation for support claims.

## Verification

Cross-check each market against exchange-endpoints §4, including depth, frequency and encoding variants. Verify links against official specifications and schema revisions. Separate gaps in documentation from confirmed lack of support. List the native checks still needed for each unresolved support claim.

## Acceptance Criteria

- [ ] Every exchange/market pair and target feed family is covered or explicitly marked with its evidence gap or restriction.
- [ ] Public REST and WebSocket findings provide enough protocol detail for the downstream definitions, with specific unknowns recorded.
- [ ] Bybit and OKX Demo/Testnet notes give G01 and G02 traceable inputs without credentials or claims of authenticated verification.
- [ ] Review the matrix against the target inventory and check source URLs, dates, schemas and documented versus observed status.
