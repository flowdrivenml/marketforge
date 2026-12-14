# B06 — Native WebSocket and REST fixtures

## Objective and dependencies

Build and run an explicitly invoked Workshop acquisition utility. Compose B01/B02 transports, B03 catalog, B04 plans and B05 liveness using the [Live example](../../../engine/src/live/tests/protocols.rs). Native acquisition requires public network access, eligible instruments and bounded local storage. Ordinary tests stay offline.

## References

- [Native decoding](../../design/live/parsing/native-decoding.md) §§4–6, [Conformance](../../design/workshop/conformance/DESIGN.md) §§7, 11–12.
- [Endpoints](../../design/live/networking/exchange-endpoints.md) §§2–8, [REST](../../design/live/networking/rest-acquisition.md) §§2–6, [WebSocket](../../design/live/networking/websocket-transport.md) §§4–7, [HTTP](../../design/live/networking/http-transport.md) §§2–4, [subscriptions](../../design/live/networking/subscription-protocol.md) §§3–6 and [heartbeat](../../design/live/networking/heartbeat.md) §§2–5.
- [A04](../01-stage-a-foundation/04-exchange-research-results.md), [catalog limits](../../../workshop/components/connectivity/exchanges/README.md) and [protocol evidence](../../../workshop/components/connectivity/subscription/README.md).

## Skills

`tasks` for planning only.

## Requirements

- Map the catalog to current official public specifications and pinned schema hashes. Cover Binance, Bybit, Bitget, OKX and Gate.io across applicable spot, linear and inverse markets. Start with Bitget 1:5 and Gate USDT futures 1:1, retaining the Gate spot exclusion pending authoritative resolution. Prioritize every eligible SBE feed and comparable JSON stream on matching instruments, then remaining JSON families. Account for all variants and explain differences in grouping, cadence or coverage. Keep restricted routes and unresolved schema conflicts excluded.
- Use only public market-data endpoints. Capture representative sequences, bursts, snapshots, increments, mixed text controls and binary data. Acquire applicable public REST depth snapshots and instrument definitions, retaining request parameters, status, relevant headers and exact body even on application errors. Check product and symbol eligibility. Never assume Bitget liquidation filtering.
- Preserve complete application bytes before classification, including unknown or rejected messages. Record boundaries, direction, kind, connection/generation and ordinal, UTC and monotonic send/receive timestamps, endpoint, environment, instrument, subscription/request settings and outcomes. Distinguish application messages from observable transport controls. Keep raw data independent of optional annotations.
- Use explicit per-run limits for elapsed time, connections and concurrency, requests, messages, bytes and retries. Respect venue weights, rate limits and backoff. Preserve independent acknowledgment and heartbeat deadlines and uncertain transmissions under backpressure. Stop safely on interruption, quota or sink failure and identify incomplete runs.
- Store immutable, checksummed fixtures and versioned provenance manifests outside Git and PostgreSQL. Include tool/catalog revisions and portable B09 fixture references. Keep authentic, modified and synthetic assets distinct. Document acquisition and offline replay.

## Acceptance criteria

- [ ] Local peers prove byte-for-byte replay and ordering across fragmentation, multiplexing, reconnects, malformed payloads, REST errors and blocked I/O. Exercise limits, cancellation, corruption detection and classifier failure without losing captured bytes.
- [ ] Deliver authentic captures and a per-variant matrix linking attempts to artifacts. Separately record availability, acknowledgment or URL binding, observed data identity and payload compatibility against independent specifications. Distinguish rejection, silence, inaccessible routes and unattempted variants. Report missing required captures as incomplete.
- [ ] Replay captured JSON, eligible SBE and REST offline. Confirm boundaries, hashes, native envelope and schema fields where applicable. No blanket support claim from a handshake, acknowledgment or sample.

## Out of scope

Credentials, privileged feeds, bypassing access restrictions, continuous recording, financial decoding, sequence reconciliation, recovery and automatic support promotion.
