# C04 — First end-to-end typed Live trade composition

## Objective and dependencies

Add an opt-in executable path in [Live](../../../engine/src/live/Cargo.toml) using A03, [B01](../../../workshop/components/connectivity/websocket/README.md), [B04](../../../workshop/components/connectivity/subscription/README.md), [B05](../../../workshop/components/connectivity/heartbeat/README.md) and [C03](../../../workshop/components/parsing/trades/README.md#normalization). Start with current public trades and supplied instrument settings. No dependency on C07 or E02.

## References

[WebSocket](../../design/live/networking/websocket-transport.md) §§4–6, [subscriptions](../../design/live/networking/subscription-protocol.md) §§3–8, [heartbeats](../../design/live/networking/heartbeat.md) §§2–5, [native decoding](../../design/live/parsing/native-decoding.md) §§1–8 and [trade normalization](../../design/live/normalization/trade-normalization.md) §§2–6.

## Skills

`tasks` for planning only.

## Requirements

- Hand-compose actual socket I/O, request and acknowledgment handling, liveness, classification, trade decoding, normalization and a typed consumer. Bind venue, market, instrument revision, feed and representation before I/O. Admit the first eligible observation without waiting for history or a reference stream.
- Support dedicated and compatible multiplexed subscriptions, JSON and eligible Bitget/Gate SBE with text controls. Route only where necessary. Reuse classification and borrowed frame metadata, preserve observation order and validate all rows before publication. Avoid per-subscription reparsing, universal routing and mandatory intermediate trees.
- Define early-data, partial rejection, backpressure, interrupted write, uncertain transmission and shutdown behavior. Preserve independent absolute deadlines across blocked I/O and fence obsolete connections. Keep transport Ping/Pong separate from exchange heartbeats.

## Acceptance criteria

- [ ] Run the executable against deterministic peers for one and multiple selections in both encodings. Exercise all five venues' JSON trade bindings and both eligible binary templates. Compare typed results, identities, units and aggregate semantics with independent expectations from pinned samples.
- [ ] Prove no cross-routing or partial delivery for malformed tails, ambiguous identities, rejected subscriptions and stale generations. Exercise stalled reads and writes, deadline ties, cancellation and clean shutdown.
- [ ] Demonstrate static substitution of compatible field representations and a narrow consumer. Measure bounded frame-to-consumer work separately from peer delays. Preserve default offline startup.

## Out of scope

Generated pipelines, historical catch-up and mandatory integrity or conversion services. Apply [batch exclusions](README.md#out-of-scope).
