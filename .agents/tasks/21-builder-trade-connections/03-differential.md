# 03 — Compare generated and handwritten sessions on loopback

## Objective and dependencies

Establish the exact per-subscription behavior of the dedicated pair.
Prepare expectations from the [Bitget fixtures](../../../engine/src/live/tests/support/bitget.rs)
and handwritten C04. Integrated comparisons need [01](01-allocation.md)
and [02](02-generation.md). Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#1-trade-diagnostics)
  §§1–1.2 and [Builder](../../design/workshop/builder/DESIGN.md) §§7.11,
  8.11, 10.8, 11.4–11.8 and 11.10–11.11.
- [Trade normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 5–6, [subscription](../../design/live/networking/subscription-protocol.md)
  §§3, 6–6.1 and [heartbeat](../../design/live/networking/heartbeat.md)
  §§1–4.

## Skills

Use the [batch skills](README.md#skills) with Python, Rust, differential,
integration and lifecycle verification.

## Requirements

Own the [Builder release cases](../../../workshop/builder/test_artifact.py)
and [Live differential driver](../../../engine/src/live/tests/combined/generated.rs)
with directly related test helpers. Exercise BTCUSDT and ETHUSDT on
Bitget spot for JSON and SBE, each with Decimal and with the existing
distinct fixed scales. Run the actual assessed binary outside the source
tree. Compare against two handwritten single-binding sessions and explicit
peer expectations independent of Builder's mapping and formatting.

Accept both sockets on the same local listener. Identify each by its
actual one-symbol request. Hold back the replies until both requests
arrive. Use protocol barriers, bounded waits and child cleanup on every
exit. Drain output concurrently except in intentional writer failures.
Exercise invalid destinations through argument validation without risking
a real connection. Never probe a public endpoint to prove refusal.

## Acceptance criteria

- [ ] Send one two-row early frame on each socket. Confirm logical 1
  first, deliver its two-row frame and finish it at limit one while
  logical 0 is pending. Then confirm and finish 0. Expect one delivered
  frame, two rows and two early rows **per symbol**, generation zero,
  distinct logical indices and no controls in either trace. Verify Ping
  and Pong on the correct connection. Reverse the configured order.
- [ ] Compare every frame and row, including exact prices, base sizes,
  scales, domain, revision, sides, native IDs, event and send timestamps.
  Bound each receipt by its own run and validate timing fields separately.
  Use distinguishable frames to check order within each socket. Compare
  the two-symbol shared trace under equivalent inputs and sufficient
  aggregate allowance. Never require a common interleaving across sockets.
- [ ] After both confirm, send two frames for one symbol first. Show
  that a shared cap of two can end there. With two dedicated caps of two,
  the other symbol can still deliver its own two frames. Separately,
  verify a confirmed Close below the limit and a pending Close.
- [ ] Cover both a sibling's reply and its payload on the wrong connection,
  rejection, acknowledgment expiry despite activity on the other socket,
  and a malformed second row. Compare C04 error categories and logical
  attribution. No partial or misrouted frame escapes. A pending sibling
  is released on failure without waiting for its own timeout. Include
  failure after an earlier valid delivery.
- [ ] Close the stdout reader, trigger one diagnostic write and hold
  the sockets idle. The writer failure must interrupt the pair. Separately
  stall stdout and drive enough input to surface backpressure with bounded
  exit. Check successful drain after unequal completion times. Reap both
  successful and failing child processes.

## Integrated verification

After implementation, use locked offline Cargo and the locked Forge
`dev` environment with the existing Linux GNU build prerequisites.

1. Run focused resolution and construction cases, then the
   [non-database Builder suite](../../../workshop/builder/README.md#verification)
   including existing trade selections, depth, timing and cache regressions.
   Explicitly select the artifact-dependent Rust cases through pytest for
   every new release selection. Check the actual case count and exit code.
2. Exercise `marketforge-live` with `live-trades` and the `live_trades`
   target, including existing control, generation and timing cases.
   Check the declaration exporter, ordinary offline startup and disabled
   Live feature graph. Inspect generated source, dependencies and artifact
   contents. Preserve existing structural checks. No performance claim.
3. Run Ruff formatting and linting, strict Pyright for affected Python,
   Rustfmt and scoped Clippy. Check links and the final diff. Update the
   [Builder guide](../../../workshop/builder/README.md) and implemented
   design status, including allocation, peer restrictions, runtime limits,
   diagnostic ordering and failure semantics.
4. Bind each case to the actual fixture and suite sources, driver, allocation,
   plan, assessment, build and executable digests through C06's existing
   evidence path. Record the implementation revision, commands, results,
   skips, observed traces and limits in the task report with a cumulative
   diff. Keep unexecuted database, external and performance checks explicit.
