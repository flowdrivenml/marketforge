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

`tasks` for planning only.

## Dependencies

No Stage A predecessor. Access current official exchange documentation and versioned schemas independently of the repository migration.

## Requirements

- Deliver `04-exchange-research-results.md` in this batch. Use official specifications and schemas exclusively. Do not inspect legacy Live code, configuration, fixtures or tests.
- Map the five exchanges and spot, linear and inverse markets against exchange connectivity §§2, 4–7. Cover JSON and public binary variants, restrictions, endpoints, feed semantics, limits, subscription acceptance and classification, mixed control frames, heartbeat and REST operations per the cited sections.
- Separately document Bybit Demo Trading and Testnet and OKX Demo Trading. Cover instrument eligibility, signing and timing, available operations, private events, correlation, uncertain outcomes and limits for G01 and G02.
- Cite official URLs, review dates and applicable schema versions. Distinguish documented, restricted, unsupported and unresolved cases. Record discrepancies and native checks still needed.

## Out of Scope

Endpoint implementation, network probes, fixture capture, credentials, authenticated requests and trading.

## Verification

Cross-check findings against the target inventory and primary sources. Check links, schema revisions and gaps by market and variant.

## Acceptance Criteria

- [ ] Every target market and feed variant has evidence or an explicit gap. B03 can trace WebSocket and REST requirements to official sources.
- [ ] G01 and G02 receive environment-specific findings without claims of observed availability, subscription acceptance or authenticated verification.
