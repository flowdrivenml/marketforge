# 01 — Observe confirmed subscriptions

## Objective and dependencies

Let the collector observe an accepted subscription on a quiet connection.
Reuse [C04](../../../engine/src/live/live_trades.rs) and the existing
[subscription plan](../../../workshop/components/connectivity/subscription/src/control.rs).
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Subscriptions](../../design/live/networking/subscription-protocol.md)
  §§3, 5–8, [heartbeat](../../design/live/networking/heartbeat.md) §§3–5
  and [WebSocket transport](../../design/live/networking/websocket-transport.md)
  §§5–6.
- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §2.1, [instrumentation](../../design/live/observability/instrumentation.md)
  §§7–8 and [Builder](../../design/workshop/builder/DESIGN.md) §§8.10–8.11, 9.3.

## Skills

Use the [batch skills](README.md#skills) with Rust feature, lifecycle
and integration verification.

## Requirements

Own the shared typed trade loop and focused Live cases. Provide 02 with
a statically selectable way to retain the confirmation from subscription
§6.1 for the single selected binding. Preserve `run`, `run_with`, the
unit [metrics policy](../../../workshop/sdk/src/observability.rs) and
existing delivery semantics. Keep collector types out of Live.

Use the existing control branch and its request correlation, generation
and deadline checks. A successful `ack_if` can apply a negative reply.
Observe the actual resulting state before returning to the receive loop.
Keep the observation available to the owner if a competing stop drops
the future. Leave the existing protocol errors intact.

Preserve [Builder's source inputs](../../../workshop/builder/compile.py).
The trade workspace copies `live_trades.rs` and `session.rs`. The
[declaration exporter](../../../workshop/components/declarations/examples/registry/trades.rs)
also includes the Live module directly. Avoid new dependencies, a second
protocol loop, generic SDK changes and mandatory diagnostic work.

## Acceptance criteria

- [ ] On a literal loopback peer, process a valid reply with no trades.
  Prove the transition before stopping the pending read. Contrast this
  with stopping after dispatch while the reply is outstanding. Synchronize
  on processing evidence, since sending a reply alone proves too little.
- [ ] Early data, Ping/Pong, a mismatched reply, input buffered before
  dispatch, rejection, expiry and Close before confirmation produce no
  acceptance. A valid reply read during the matching flush remains
  eligible. A later error preserves a previously observed acceptance.
  A fresh session starts unconfirmed even with a repeated generation.
- [ ] Exercise the [stale input boundary](../../../engine/src/live/tests/public_receipt.rs),
  [partial and multiplexed cases](../../../engine/src/live/tests/live_trades.rs)
  and [disabled diagnostics](../../../engine/src/live/tests/trade_diagnostics.rs).
  Acceptance of a sibling cannot confirm a pending binding. Preserve
  deadline precedence, generation fencing and the delivered-frame limit.
