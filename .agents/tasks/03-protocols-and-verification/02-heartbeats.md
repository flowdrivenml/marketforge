# B05 — Exchange heartbeats and liveness

## Objective and context

Provide statically selected application heartbeat policies and liveness state per physical connection. B01 already handles WebSocket Ping/Pong and allows a pending receive to yield to a send.

## References

[Heartbeat](../../design/live/networking/heartbeat.md) §§1–5, [transport](../../design/live/networking/websocket-transport.md) §§4–7, [endpoints](../../design/live/networking/exchange-endpoints.md) §§4–8 and [subscription classification](../../design/live/networking/subscription-protocol.md) §§3, 7.

## Skills

`tasks` for planning only.

## Dependencies and ownership

B01 and B03. Own `workshop/components/connectivity/heartbeat/`, matching SDK interfaces and Live cases. Agree on shared inspection with B04 per [batch coordination](README.md). Drive isolated cases directly with messages and controlled time.

## Requirements

- Replace heartbeat prose as an execution input with typed policy, trigger, permitted timing and response rules. Reuse no-application, text, structured JSON and channel policies where compatible. Select independently of data encoding. Add binary controls only if specified.
- Support applicable periodic, idle and server-initiated triggers. Define monotonic deadline transitions, relevant activity, response matching and timeout precedence. Expose due actions and typed failures to the caller. Handle delayed writes, cancellation and uncertain delivery without blind replay. Reset state on connection replacement.
- Keep transport control replies with B01. Share classification work, preserve unrelated messages and eliminate unnecessary timers, state and branches for endpoints without application heartbeats.

## Acceptance criteria

- [ ] Map Binance, Bybit, Bitget, OKX and Gate.io JSON and eligible SBE variants to sourced policies. Assert exact control bytes, including text or JSON alongside binary data. Exercise optional versus required behavior and reject invalid settings before I/O.
- [ ] Deterministically test just before, at and after deadlines, sustained activity, silence, wrong or stale replies, unsolicited controls and stalled sends. Transport Pong cannot satisfy an application response requirement. Test disabled behavior and inspect optimized code.
- [ ] Live uses local B01 peers to exercise idle-read interruption and liveness during bursts. Verify one heartbeat sequence for multiple subscriptions, independent state across connections and bounded failure without wall-clock race assertions.

## Out of scope

Reconnect strategy, financial freshness, transport reimplementation and runtime scheduling infrastructure.
