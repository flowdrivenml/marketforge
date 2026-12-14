# B03 — Exchange endpoint and feed definitions

## Objective

Deliver validated, versioned public endpoint and feed resources with traceable eligibility and evidence for downstream protocol work.

## Context and references

- [Exchange connectivity](../../design/live/networking/exchange-endpoints.md) §§1–8, [REST acquisition](../../design/live/networking/rest-acquisition.md) §§2–3, 6, [subscription](../../design/live/networking/subscription-protocol.md) §§3–4 and [heartbeat](../../design/live/networking/heartbeat.md) §§2–3.
- [A04](../01-stage-a-foundation/04-exchange-research-results.md), public sections for all five exchanges. Follow [batch ownership](README.md).

## Skills

`tasks` for planning only.

## Dependencies

A04 and current official specifications and schemas. A03 for offline selection. No transport, decoder or registry prerequisite.

## Requirements

- Account for every §4 variant across Binance, Bybit, Bitget, OKX and Gate.io spot, linear and inverse markets. Define documented public JSON, accessible binary and applicable REST resources. Separate endpoints, variants, protocol parameters and constraints from instance instrument choices.
- Reconcile A04 against dated official sources. Preserve schema identities, financial semantics, limits and compatibility restrictions. Flag conflicting or unknown mappings, including Gate spot SBE schema IDs. Keep restricted, unsupported and unresolved entries out of eligible selections.
- Add only the typed loading and validation needed by consumers. Distinguish documentation from observation. Require native availability and subscription acceptance evidence before claiming WebSocket support. No promotion by configuration alone.

## Verification and acceptance criteria

- [ ] Inventory checks account for each market and variant by definition or explicit sourced gap. Verify REST methods, parameters, pagination and limits where documented. Record unresolved details.
- [ ] Offline cases reject duplicate identities, dangling endpoints, incompatible markets, encodings, schema versions and invalid depth or cadence. Never silently substitute weaker financial guarantees.
- [ ] Live resolves representative JSON, binary and REST candidates without opening sockets. A restricted or ambiguous candidate fails explicitly. Verify mixed control/data encodings independently. Exercise full-inventory loading and validation as a repeatable initialization workload.

## Out of scope

Legacy sources, native verification, protocol execution, message capture, decoding, authenticated access and per-message configuration lookup.
