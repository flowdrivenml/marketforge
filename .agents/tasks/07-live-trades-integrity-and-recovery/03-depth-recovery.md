# D09 — REST snapshot acquisition and depth recovery

## Objective and dependencies

Restore current book authority after invalidation using [B02 HTTP](../../../workshop/components/connectivity/http/README.md), B03 endpoints, [D02 decoding](../../../workshop/components/parsing/depth/README.md), [D03 BTreeBook](../../../workshop/components/books/README.md) and [D08 synchronization](../../../workshop/components/integrity/README.md#bridges-and-checksums). Start with an injected stream of current updates and a local HTTP peer. C04 and C07 are independent.

## References

[REST acquisition](../../design/live/networking/rest-acquisition.md) §§1–6, [HTTP](../../design/live/networking/http-transport.md) §§2–4, [depth integrity](../../design/live/integrity/depth-integrity.md) §§2–9 and [recovery](../../design/live/recovery/recovery.md) §§1–3, 5–8.

## Skills

`tasks` for planning only.

## Requirements

- Implement selectable public snapshot recovery and disabled behavior. Build exact native requests and validate status, exchange envelope, complete body, identity, requested limit and coverage. Respect endpoint weights, shared budgets and refusals. Keep HTTP single-attempt semantics.
- Invalidate affected authority, start bounded buffering before acquisition and keep processing updates and monotonic deadlines during I/O. Bound retained bytes including backing frames, count, response size, attempts, backoff and total elapsed time. Correlate each result to stream, generation, request and attempt. Handle cancellation, uncertain sends, late responses and interruption explicitly.
- Use [D08 Bridge](../../../workshop/components/integrity/src/bridge.rs) for compatibility, ordered replay and commit. Cover applicable Binance spot and futures, Gate V1 and Bybit full routes. Isolate RPI, reject incompatible depth or units and exclude WebSocket-only initialization routes. A failed retry must re-establish a valid buffer and baseline.

## Acceptance criteria

- [ ] Drive actual B02 requests through D02 and D08 to a typed book. Verify request parameters, exact levels, sequence, coverage and subsequent update acceptance for each supported bridge. Include Bybit full reset and Gate full replacement during buffering.
- [ ] Test malformed and truncated successes, exchange errors, rate limits, stalled requests, expiry, overflow, exhausted retries, obsolete attempts and generations, and a bad replay tail. No invalid, disabled or pending path exposes authority or tentative changes. Another stream remains unaffected.
- [ ] Verify deterministic Live integration and a bounded recovery workload. Separate scripted bridge proof from independently captured snapshots and updates. Report restored current coverage without claiming missing historical observations.

## Out of scope

Historical replay services, continuous polling and D10 connection orchestration. Apply [batch exclusions](README.md#out-of-scope).
