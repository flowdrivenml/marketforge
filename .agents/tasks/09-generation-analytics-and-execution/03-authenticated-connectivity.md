# G01 — Authenticated REST and WebSocket connectivity

## Objective and dependencies

Compose Bybit Demo and Testnet and OKX Demo connectivity using [A04 Bybit](../01-stage-a-foundation/04-exchange-research-results.md#bybit-execution-environments), [A04 OKX](../01-stage-a-foundation/04-exchange-research-results.md#okx-demo-trading), [B01](../../../workshop/components/connectivity/websocket/README.md) and [B02](../../../workshop/components/connectivity/http/README.md). Start with synthetic credentials and opaque payloads independently of G02.

## References

[Execution connectivity](../../design/live/networking/execution-connectivity.md) §§1–5, [testing environments](../../design/live/execution/testing-environments.md) §§1–6, [HTTP](../../design/live/networking/http-transport.md) §§2–4 and [WebSocket](../../design/live/networking/websocket-transport.md) §§4–7, 9. Apply the [authorization boundary](README.md#integration-boundaries).

## Skills

`tasks` for planning only.

## Requirements

- Pin documented environment, region, endpoint, credential kind, session capability and rate-limit scope per venue. Keep Bybit Demo distinct from Testnet and private streams distinct from WS Trade. Enforce OKX simulation on its shared REST host and the matching demo socket. Reject unsupported combinations, redirects and production fallback before sending credentials.
- Keep signers, clock synchronization and session logic independently selectable above generic transports. Use established cryptography. Implement applicable native signatures, encodings, expiry and receive windows over exact transmitted method, path, query and body or WS login material. Bound clock uncertainty, stale offsets, deadlines and synchronization attempts.
- Authenticate before private subscriptions. Handle correlated replies, per-channel readiness, rejection, heartbeat, quotas, disconnect, reauthentication and retired generations. Preserve bounded buffering, backpressure, cancellation and transmission certainty. No transparent replay after ambiguous writes.
- Supply credentials externally at runtime. Exclude secrets, signed requests and sensitive headers from generated code, configuration snapshots, traces, errors, persistence and artifacts. Test only with disposable synthetic values and loopback peers.

## Out of scope

Financial event interpretation, order operations, real credentials, authenticated exchange requests and [batch exclusions](README.md#out-of-scope).

## Acceptance criteria

- [ ] Verify each supported signing mode against pinned independent vectors and captured loopback wire bytes. Exercise escaping, query order, empty and exact JSON bodies, timestamp units, window edges, skew, expiry and incorrect key or environment.
- [ ] Drive actual REST and WS transports through local success, refusal, blocked writes, cancellation, timeout, quota exhaustion and reconnect. Verify session fencing, no unsafe retry and no credential disclosure using synthetic markers.
- [ ] Demonstrate each transport without G02 or a market-data pipeline. Document official sources, unsupported combinations and unverified native availability. Local tests establish no exchange acceptance.
