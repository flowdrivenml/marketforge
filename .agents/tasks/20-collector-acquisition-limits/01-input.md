# 01 — Bound input in the typed trade loop

## Objective and dependencies

Let [02](02-lifecycle.md) stop acquisition before processing a message
outside the agreed limits. Reuse [C04](../../../engine/src/live/live_trades.rs),
the [B01 receive path](../../../workshop/components/connectivity/websocket/src/lib.rs)
and E04.9 confirmation. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Transport §5.1](../../design/live/networking/websocket-transport.md#51-accounting-for-received-messages),
  §§5–7.3, [collector §§2.2–2.3](../../design/live/infrastructure/collector-implementation.md#22-limits-for-one-acquisition),
  [subscription](../../design/live/networking/subscription-protocol.md)
  §§3, 5–8 and [heartbeat](../../design/live/networking/heartbeat.md) §§3–5.
- [Instrumentation](../../design/live/observability/instrumentation.md)
  §§7–8 and [Builder](../../design/workshop/builder/DESIGN.md) §§8.10–8.11, 9.3.

## Skills

Use the [batch skills](README.md#skills) with Rust specialization,
lifecycle and integration verification.

## Requirements

Own the shared typed trade loop and focused Live tests. Provide a
statically selected policy for the collector with caller-owned state
that survives cancellation. Apply the limits to all receive branches,
including those that continue without delivery. Keep limit outcomes
distinguishable from transport errors, backpressure and peer Close.
Use the same per-attempt deadline as 02. Preserve receipt timing,
generation checks and [protocol clocks](../../../engine/src/live/session.rs).

Keep the existing `run`, `run_with`, `run_observed`, configuration,
metrics and delivered-frame limit usable unchanged. Keep collector
types out of Live. [Builder](../../../workshop/builder/compile.py)
copies `live_trades.rs` and `session.rs`. The [declaration exporter](../../../workshop/components/declarations/examples/registry/trades.rs)
also includes the module directly. Preserve both consumers without
introducing a second loop, runtime policy switch, new dependencies,
SDK changes or transport changes.

## Acceptance criteria

- [ ] A peer sends a fragmented message, empty Ping, Pong, early data
  and a correlated acknowledgment. Check charges from the original
  payloads. Read-ahead and repeated control notification during a
  cancelled receive cannot double-charge. Close keeps its terminal
  semantics.
- [ ] Exercise an exact last message, exact last byte and both together.
  A final allowed acknowledgment confirms without another read. One
  byte short refuses it before confirmation. An in-budget malformed
  or rejected final input retains its failure even at exact exhaustion.
- [ ] Advance a controlled clock with buffered input ready and between
  decode and dispatch. At equality a reply cannot confirm and a trade
  cannot reach the consumer. Cancel pending I/O and preserve earlier
  protocol expiry, stale reply rejection and generation retirement.
- [ ] Recheck [receipt ordering](../../../engine/src/live/tests/public_receipt.rs),
  [multiplexed and blocked I/O cases](../../../engine/src/live/tests/live_trades.rs)
  and [disabled diagnostics](../../../engine/src/live/tests/trade_diagnostics.rs)
  on the ordinary path. Coordinate generated verification with 03.
