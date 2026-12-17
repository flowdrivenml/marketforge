# Batch 14 — E04.5 archived spot replay

Base `b4701350f8084238891361b97235090cab00b503`. Extend the
[variable loopback](04-variable-loopback.md) with one offline replay of
existing B04 Binance spot BTCUSDT individual JSON trades. Use only a
read-only fixture directory and fresh temporary spools.

## Scope

Apply [AGENTS.md](../../../AGENTS.md) §4, the [E04 references](03-loopback-handoff.md#boundaries)
and [collector verification order](../../design/live/infrastructure/collector-implementation.md)
§5. Use tasks for execution and independent review, testing for Rust,
integration, lifecycle and replay, git locally and documentation for
development records. Split archive provenance and pin/reader review
after fixing the evidence contract. Serialize shared Cargo builds.

## Acceptance

1. Reproduce the startup regression with the new [stop tests](../../../engine/src/collector/src/loopback/variable/startup.rs)
   against the original writer, then verify the correction. A stop or
   sender loss observed before spawn must create no spool or connection.
   While the worker is queued, close the producer, cancel initialization
   and still join the submitted worker. Preserve sink precedence, the
   existing dropped-future test and reserved epochs after startup.
2. Run the synthetic tests unconditionally. Assert both ten-row schedules
   (5/3/2 with the idle seal and 5/5 without it) and the original row
   groups. Check every pin permits exclusive reacquisition after corrupt
   or missing tail rejection. Keep the independent full-prefix Lab checks.
3. Validate [B04 provenance](../04-fixtures-registry-and-depth/RESULT.md#native-evidence),
   the selected matrix, manifest, [record integrity](../../../workshop/fixtures/FORMAT.md)
   and the explicit subscription before any spool or peer. Reject pending
   captures, altered bytes and self-consistent replacements with stale
   pins. Use the existing [fixture reader](../../../workshop/fixtures/src/lib.rs).
   Keep fixture and hashing dependencies test-only.
4. Send original inbound ACK and trade text in ordinal order, excluding
   control traffic. Compare independent expectations for trade ID, maker
   side, exact price and base size, checked trade time T and original
   **loopback** C04 receipt time. Preserve early exclusion. Keep capture
   UTC and transmit time E separate. The supported sample requires unique
   confirmed IDs. Reject unsupported evidence before opening the spool.
5. Run the [offline suite](../../../scripts/engine/testing/README.md#offline-component-checks),
   default and loopback collector tests in debug and release, scoped
   Clippy, formatting, docs and runtime graph isolation. With the original
   archive available, explicitly run the [ignored test](../../../engine/src/collector/README.md#archived-spot-replay)
   in both profiles. Missing files leave archived verification pending.
   Investigate mismatches against the pinned source without weakening
   integrity checks. Never fetch, replace or commit an archive.
6. Record implementation and tested revisions, commands, controls and
   actual counts in [results](RESULT.md) and [review](REVIEW.md).
   Distinguish portable and archived evidence. Report early, suppressed,
   accepted, committed and Lab rows, peak events and bytes, retirement
   reason and observed maximum commit lag. Regenerate the scoped local diff.

Keep the synthetic declaration, unknown coverage and false durability.
This exercise cannot satisfy §5 step 3. No public connection, credentials,
orders, deployment, bootstrap activation or performance claims.
