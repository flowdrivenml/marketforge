# Public WebSocket heartbeat

Select one `Active<P>` or `Disabled` per physical connection. Pass the
endpoint's `protocol.heartbeat` to the constructor. The policy checks
compatibility and deadlines before I/O. Use the same instance across all
subscriptions on that socket. Discard it on replacement.

## Policy selection

Source review on 2026-12-14 covers [catalog](../exchanges/README.md) public
spot, linear and inverse candidates. These are experimental selections.
No native availability, acceptance or timing was tested.

| Public endpoints | Policy and wire behavior |
|---|---|
| Binance [spot](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md), [linear](https://developers.binance.com/docs/derivatives/usds-margined-futures/websocket-market-streams/Connect) and [inverse](https://developers.binance.com/docs/derivatives/coin-margined-futures/websocket-market-streams/Connect) | `Disabled`. B01 echoes server Ping payloads. Server cadence and Pong limits are 20/60 seconds on spot and 180/600 seconds on derivatives. Configure transport timeouts accordingly. |
| [Bybit](https://bybit-exchange.github.io/docs/v5/ws/connect) | `Bybit` adopts the recommended 20-second JSON ping. Match successful `op=ping`, `ret_msg=pong` with absent or empty request ID. The separate `op=pong` examples apply to options and private channels outside this inventory. |
| [Bitget](https://www.bitget.com/docs/uta/quick-start) including [SBE](https://www.bitget.com/docs/uta/websocket/sbe/sbe-intro) | `Bitget` sends literal text `ping` every 30 seconds and expects `pong`, also during continuous data. The documented idle disconnect limit is two minutes. |
| [OKX public and business](https://www.okx.com/docs-v5/en/#overview-websocket) | `Okx` sends text `ping` after N idle seconds, where N is less than 30. Expect text `pong` within N seconds. |
| Gate.io [spot](https://www.gate.com/docs/developers/apiv4/ws/en/) and [futures](https://www.gate.com/docs/developers/futures/ws/en/) including eligible linear SBE | B01 handles server Ping. Select `Disabled` or opt into periodic `GateSpot` or `GateFutures`. Supply Unix seconds for the JSON channel probe. Match the corresponding `.pong` channel. The caller chooses the interval. |

No listed endpoint requires a server-initiated **application** ping
response. WebSocket Ping, Pong and Close remain transport events.
SBE market data does not require binary heartbeat controls.

## Progress and failure

Drive `marketforge_sdk::heartbeat::Heartbeat` with absolute monotonic
`Duration` offsets from a single connection origin. Keep independent
acknowledgment and heartbeat deadlines. Wake at the earliest deadline,
including while sending. A pending B01 read can yield to a due request.

- Call `poll` at each wake. Send the one returned request and call `sent`
  with the write outcome. Wall time is used only in Gate's wire field.
- Pass plain text or the borrowed JSON inspection to `observe`. A matched
  response returns true. Route other messages normally and pass
  `Input::Activity` once for a validated application message. Only an
  idle-triggered policy awaiting its next request can rearm on activity.
- A positive response budget at most one interval starts at the due
  instant. This local bound includes scheduling delay and write time.
  Periodic cadence remains anchored to scheduled instants. At equality
  the due action takes precedence over activity and expiry over replies.
- Missing dispatch, write failure, response timeout and clock errors
  retire the policy. Treat interrupted in-progress sends as uncertain.
  Do not automatically replay. The owner closes the affected connection.
- There is no request nonce in these selected wire forms. The state rejects
  replies outside a pending response window. An identical duplicate inside
  a later window cannot be distinguished. Never forward old socket events
  into replacement state. Liveness does not establish financial freshness.

## Verification

Run the deterministic policy cases and [two-connection Live case](../../../../engine/src/live/tests/heartbeat.rs)
from the workspace root.

```bash
cargo test --locked -p marketforge-heartbeat
cargo test --locked -p marketforge-live --features heartbeat --test heartbeat
```

The first suite checks catalog coverage, exact messages, boundary times,
clock errors and cancelled writes. The second uses a local peer and
synthetic streams. Both connections receive data bursts and WebSocket
controls. Only the one receiving a matching application reply stays live.

## Peer Close

Use `CloseDeadline::scheduled_expiry` to distinguish a probe still scheduled
at Close observation. Only a Close before that expiry cancels its send
obligation. For outstanding writes, responses or an already expired probe,
`check_close` checks the existing budget without counting activity.
