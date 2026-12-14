# C03 — Trade normalization and representation compatibility

## Objective and dependencies

Normalize [C02 native trades](../../../workshop/components/parsing/trades/README.md) from WebSocket frames and REST pages across all five venues. Own trade normalization, compatible representation bindings and the common arithmetic handoff in the [batch plan](README.md#shared-constraints).

## References

[Trade normalization](../../design/live/normalization/trade-normalization.md) §§1–6, [canonical representations](../../design/live/normalization/canonical-representations.md) §§1–2, 5–6, [native decoding](../../design/live/parsing/native-decoding.md) §§1–3, 5–8 and [Shared Trade](../../../engine/src/shared/domain/canonical/trade.rs).

## Skills

`tasks` for planning only.

## Requirements

- Bind instrument, market, stream and specification to the actual request or subscription. Interpret maker flags, native sides and signed sizes according to the feed. Preserve unknowns, individual versus grouped semantics, ranges, counts, IDs, links, sequences, RPI flags and original order where available. Never invent constituent fills.
- Convert event times with checked units and precision. Preserve distinct source, request and receipt times. Resolve Gate fractional timestamp fields from evidence. Keep shared metadata once per message.
- Select price, quantity, optional metadata and native/base/quote/contract outputs independently. Use authoritative multipliers and applicable trade price for spot, linear and inverse instruments. Require exact conversion and compatible settings. Reject unavailable inputs, unsupported combinations, overflow and rounding.
- Support native passthrough, separated normalization and direct fused output. Share C02 validation without requiring a native vector or canonical object in fused paths. Bind invariant context externally only when unambiguous.

## Acceptance criteria

- [ ] Verify all 770 captured trades across 23 WS and 27 successful GET variants using independent exact expectations for normalized values and identities. Exercise JSON and eligible Bitget/Gate SBE. Keep Bitget inverse history rejection separate.
- [ ] Prove promised fields agree across strategies and compatible representations. Include sign extremes, exponent and tick boundaries, aggregate ranges, timestamp ambiguity, mismatched instruments, inexact ratios and a malformed late row with no partial publication.
- [ ] Exercise narrow static consumers and rejected bindings. Measure preloaded transformation and consumption separately from I/O. Preserve direct native use and D02 conversion regressions. Exclude deduplication and recovery.
