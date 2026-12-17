# Batch 14 — E04.3 offline acquisition and writer handoff

Extend [E04.2](02-spool-lifecycle.md) at `851b769f193f4c78575c29b6f63a3ccde3704ff0`.
Use `tasks` for execution and independent review, `testing` for Rust,
lifecycle, integration and replay, `git` locally and `documentation` for
affected technical docs. Apply [AGENTS.md](../../../AGENTS.md) §4.

## Boundaries

Keep one explicitly bound synthetic Binance BTCUSDT individual spot JSON
stream. Start from the [C04 loopback test](../../../engine/src/live/tests/collector_projection.rs)
and [collector](../../../engine/src/collector/README.md). C04 and C07
supply typed delivery and admission. E04.2 supplies the writer, pins,
retention and independent Lab checks.

Read the [collector design](../../design/live/infrastructure/collector-implementation.md)
§§1–5, [recording contract](../../design/live/infrastructure/recording-bootstrap.md)
§§2–4, [subscription lifecycle](../../design/live/networking/subscription-protocol.md)
§6, [trade normalization](../../design/live/normalization/trade-normalization.md)
§§3, 6, [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
§§3, 4.4, 5, 8 and [latency semantics](../../design/live/observability/instrumentation.md)
§5. Keep [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md)
§§1–2 outside this assignment.

## Acceptance

1. Reuse [typed delivery](../../../engine/src/live/live_trades.rs) against
   a literal loopback peer only. Reject missing or non-loopback peer
   configuration before connection. Keep the fixture CLI offline. Reuse
   the borrowed batch, [projection](../../../engine/src/live/collector/projection.rs)
   and C07 gate. Do not reparse or fabricate receipt times. Check generation,
   subscription, terms and capacity before changing admission state.
2. Keep blocking writes off acquisition. Transfer owned accepted batches
   through one bounded handoff. Charge queued and in-flight events and
   bytes until completion. With the writer held, prove protocol progress,
   saturation, refusal without partial effects and explicit retirement.
   Verify duplicate suppression, conflict rejection and stale generations.
3. Exercise an idle seal without an arriving frame, size rotation, orderly
   drain and a failed sink. Drive a controlled monotonic clock and bounded
   synchronization. Record retirement reason, early rows, accepted and
   committed positions, independent readback count, event and byte high-water
   marks and commit lag with defined endpoints and units. Keep coverage
   unknown and durability false. Preserve the committed prefix on failure.
4. Distinguish the existing five-row fixture from loopback receipts.
   [Replay](../../../engine/src/collector/src/replay.rs) reconstructs fixed
   IDs and receipt times. Preserve its strict checks. Establish the new
   binding and independent expected trace before extending replay. Never
   treat an arbitrary row as valid because it matches its own manifest.
   Pin before Lab reads. Compare ordered IDs, timestamps, exact values,
   units and nulls across files and row groups. Include equal event times,
   nonconsecutive IDs, a partial tail and a changed-row negative control.
5. Establish handoff and replay contracts before splitting implementation.
   Review the combined path independently. Serialize shared Cargo targets.
   Run the [component checks](../../../scripts/engine/testing/README.md#offline-component-checks),
   affected debug/release suites, scoped Clippy, formatting and docs checks.
   Recheck default Live isolation and test-only Lab dependencies. Update
   [results](RESULT.md) and [review](REVIEW.md) with actual evidence.

No external venue, credentials, production data, deployment or publication.
Public capture in collector design §5.3 remains separate. No E05 or F-stage
implementation. An offline pass leaves native acceptance open.
