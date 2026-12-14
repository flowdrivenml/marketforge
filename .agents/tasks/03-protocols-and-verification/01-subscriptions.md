# B04 — Subscription protocols and native message classification

## Objective and context

Turn B03 subscription and classification descriptions into executable policies for a fixed subscription set per physical connection. Use B01's ordered messages and transmission outcomes.

## References

[Subscription protocol](../../design/live/networking/subscription-protocol.md) §§1–8, [endpoints](../../design/live/networking/exchange-endpoints.md) §§3–8, [dispatch specialization](../../design/workshop/builder/dispatch-specialization.md) Specialization, Constraints and Verification, [SDK](../../design/workshop/sdk/DESIGN.md) §§3–4, 7–8.

## Skills

`tasks` for planning only.

## Dependencies and ownership

B01 and B03. Own `workshop/components/connectivity/subscription/`, matching SDK interfaces and Live cases. Follow [shared coordination](README.md) for catalog edits and the B05 boundary. No heartbeat implementation prerequisite.

## Requirements

- Bind typed request forms, correlation, limits and classification to compatible venue, endpoint, market and feed definitions. Cover URL, method, operation and channel/event forms as applicable. Reuse equivalent mechanisms. Validate batching, byte limits, instrument identity and distinguishability before I/O. Prepare invariant bytes once.
- Separate request preparation, acknowledgment handling and steady-state classification. Track acceptance per subscription, including partial batches, explicit rejection, deadlines and only documented implicit acknowledgment. On a replacement connection invalidate stale state and restore the fixed set. Keep transport, acceptance and financial readiness distinct.
- Specialize dedicated and multiplexed paths statically. Validate identity even on a dedicated stream. Inspect only necessary envelope, topic, channel, instrument or SBE header/template fields. Preserve borrowed bytes or parsing state for downstream use. Handle unknown and malformed input explicitly. Reject ambiguous combinations without guessing.

## Acceptance criteria

- [ ] Exercise Binance, Bybit, Bitget, OKX and Gate.io across applicable markets. Check exact requests against independent examples, raw and wrapped JSON, mixed text controls and binary data for eligible Bitget and Gate variants. Reject wrong schemas, templates, lengths, instruments, restricted variants and unresolved Gate spot SBE.
- [ ] Test individual and batched requests, out-of-order, duplicate, missing and stale replies, partial failure, early data, timeout, unsent versus uncertain transmission and replacement sessions. No acceptance from write success alone.
- [ ] Live demonstrates direct single-subscription and minimal multi-feed or multi-instrument classification with local B01 peers. Verify no extra routing queue, repeated full parsing or runtime registry. Inspect optimized representative paths against direct wiring.

## Out of scope

Dynamic subscription changes, connection allocation, generated dispatch, reconnect scheduling and financial field decoding.
