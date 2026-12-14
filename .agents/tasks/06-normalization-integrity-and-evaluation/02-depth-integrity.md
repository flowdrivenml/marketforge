# D08 — Depth integrity and synchronization policies

## Objective and dependencies

Establish stream-local validity for [D02 depth messages](../../../workshop/components/parsing/depth/README.md) independently of [book storage](../../../workshop/components/books/README.md). Own Workshop depth integrity policies and focused metadata extensions.

## References

[Depth integrity](../../design/live/integrity/depth-integrity.md) §§1–9, [depth normalization](../../design/live/normalization/depth-normalization.md) §§4–8, [order book](../../design/live/market-state/order-book.md) §§5, 9–11 and [recovery boundary](../../design/live/recovery/recovery.md) §§5–6.

## Skills

`tasks` for planning only.

## Requirements

- Map policies by venue, market, stream and encoding using official rules. Check Binance spot and Gate ranges, futures previous-ID requirements, Bitget and OKX predecessor chains, Bybit update and cross sequences, and feed-specific exceptions. Monotonicity alone cannot prove completeness.
- Distinguish independent observations, authoritative snapshots within coverage and baseline-dependent deltas. Support applicable WebSocket initialization and snapshot bridges, including caller-supplied REST images and buffered updates. Bound retention by bytes, count and monotonic deadline. Require explicit proof of compatible REST/WS bindings despite different D02 route identities. Preserve ordinary versus RPI isolation.
- Fence generations and reject obsolete results. Handle overlaps, stale duplicates, conflicts, gaps, resets, linked decreases and keepalives according to protocol. Prevent duplicate delta application. Keep pending, valid, invalid and unverified states distinct.
- Verify applicable checksums using exact native formatting and required ordering. Commit book, sequence and checksum state together only after success. Prevent exposure of failed tentative changes, invalidate affected authority and signal recovery externally. Specialize away optional work only when guarantees permit.

## Acceptance criteria

- [ ] Replay applicable B06 JSON/SBE sequences and independent scripted transitions for every policy. Verify exact decisions, coverage, state and baselines before and after each step. Label incomplete native bridges and the 20 missing depth variants unverified.
- [ ] Test checksum vectors and corruption, missing inputs, wrong stream, stale generation, interrupted synchronization, overflow, expiry, reset, invalid late mutation and failed reconciliation. Prove no partial reads or emissions and no cross-stream invalidation.
- [ ] Demonstrate equivalent results across compatible stores and permitted disabled policies. Reject disabling mandatory checks. Exercise offline Live composition and bounded policy workloads. No REST client, retry loop, reconnect or recovery orchestration.
