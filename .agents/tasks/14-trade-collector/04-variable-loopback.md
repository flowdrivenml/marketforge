# Batch 14 — E04.4 variable trades over loopback

Base `c6308e68583c5ee3e13fc8b45d2c3556cdfacddb`. Extend the
[E04.3 handoff](03-loopback-handoff.md) to record and independently
replay a bounded, variable stream of synthetic individual spot trades.
Keep both fixed fixtures and their strict negative controls.

## Scope and references

Follow [AGENTS.md](../../../AGENTS.md) §4. Use `tasks` for execution
and independent review, `testing` for Rust, lifecycle, replay and integration,
`git` locally and `documentation` for technical docs. Use relevant
[design sections](03-loopback-handoff.md#boundaries) and
[representation ownership](../../design/live/normalization/canonical-representations.md)
§§1–2. In particular, apply the [collector design](../../design/live/infrastructure/collector-implementation.md)
§§1–4 and §5 steps 1–2. Keep §5 step 3 pending.

## Acceptance

1. Confirm the queued cancellation regression against the real collector.
   Exercise cancellation before the writer starts and cooperative stop
   after admission. In the latter case stop acquisition, wake and join
   the writer, and return the reason, counters and receipt evidence.
   Test with one claimed and one queued row, an idle peer and a sink
   failure. A dropped caller cannot observe successful drain.
2. Before spool creation or connection, resolve one BTCUSDT individual
   Binance spot JSON route with the [offline resolver](../../../engine/src/live/collector/spot.rs).
   Use [Shared metadata](../../../engine/src/shared/domain/instrument/catalog.rs)
   and a trusted, explicit synthetic declaration of canonical ID, stream
   and terms revision. Check the [historical mapping](../../../forge/historical/normalization/mapping.py)
   for identity conventions. Catalogue version, database row number,
   terms revision and acquisition generation have distinct meanings.
   Neither a positive ID nor a schema version proves native applicability.
   Reject missing or mismatched bindings and invalid peers without effects.
3. Reuse [C04](../../../engine/src/live/live_trades.rs), projection, C07,
   the [bounded writer](../../../engine/src/collector/src/loopback.rs)
   and the existing spool. Isolate fixed-trace expectations from variable
   admission. Trade IDs, prices, sizes, sides and timestamps must come
   from the input. Preserve the two existing formats. Reject incompatible
   bindings on replay. No unbounded receipt, lag or expected-row history.
4. Send more than seven accepted trades with varying exact quantities,
   both sides, equal event times, nonconsecutive IDs, a retained duplicate,
   and separate conflict and stale-generation cases. Hold the writer to
   exercise saturation and control frames. Force idle, size and final
   seals. Account for queued and in-flight capacity before C07 mutation.
5. Provide independent expected observations and the original C04 receipt
   evidence to a fresh reader after writer shutdown. Keep evidence bounded
   and local to the test. Pin the complete selected prefix before decoding.
   Reuse [Lab checks](../../../engine/src/collector/tests/support/financial.rs)
   where applicable. Compare identities, policy, ordered positions, schema,
   nulls, units, exact decimals and clocks across segments and row groups.
   Reject reordered, modified, extra or missing rows and stale evidence
   without partial results. Prove an interrupted tail remains invisible.
6. Record early, suppressed, accepted, committed and independently read
   counts, peak events and bytes, monotonic commit lag and retirement
   reason. Preserve unknown coverage and false durability. Confirm the
   accepted prefix, final publication and failed-sink behavior separately.

Agree on binding and evidence contracts before splitting acquisition,
writer and independent reader work. Serialize shared Cargo targets.
Run the [offline suite](../../../scripts/engine/testing/README.md#offline-component-checks),
default and loopback collector tests in debug and release, scoped Clippy,
formatting, docs, dependency graphs and default Live isolation. Update
[results](RESULT.md) and [review](REVIEW.md) with revision and limits.

Only literal loopback and private synthetic spools. No external capture,
account access, credentials, database, user data or deployment. No E05,
bootstrap activation, new venue or performance claims.
