# Batch 14 — Trade collector

## E04.1 scope

Build the first offline storage path for [E04](../ROADMAP.md#stage-e--analytics-persistence-and-observability)
against baseline `1576847a`. [C04 and C07](../07-live-trades-integrity-and-recovery/RESULT.md)
supply typed acquisition and admission. No venue execution dependency.
Follow the [collector design](../../design/live/infrastructure/collector-implementation.md)
and [recording contract](../../design/live/infrastructure/recording-bootstrap.md).
Keep [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md) separate.

## Starting point

Use the [projection](../../../engine/src/live/collector/projection.rs) and
[synthetic vectors](../../../engine/src/live/tests/collector_projection.rs).
The vectors cover the input boundary only. They exercise the same typed
normalizer as [Live](../../../engine/src/live/live_trades.rs), exact
[canonical trades](../../../engine/src/shared/domain/canonical/trade.rs)
and a content-aware [TradeGate](../../../workshop/components/admission/src/trades.rs).
Run the [offline suite](../../../scripts/engine/testing/README.md#offline-component-checks)
before and after integration.

## Implementation and acceptance

1. Compose a separately buildable `marketforge-collector` for one configured
   Binance BTCUSDT individual spot JSON stream. Start with deterministic
   fixture input. Reuse the production projection, admission and storage
   path. Pass an explicit stream, instrument ID and specification revision.
   Test bindings have no authority for a native run. Keep Engine and Parquet
   optional for ordinary Live. Keep Lab-only dependencies on verification
   targets. Check the actual Cargo graphs and default executable.
2. Validate every frame and reserve bounded event and byte capacity before
   admission changes. Include queued and writer-owned batches. Transfer
   accepted rows into owned storage before returning. Suppress proven
   duplicates, reject conflicts, stale generations and mismatched terms.
   A rejected frame must have no partial effects. Prove a refused ID can
   still be accepted on valid input with capacity. Report accepted and
   committed positions separately.
3. Reuse [ParquetTradeWriter](../../../engine/src/shared/persistence/parquet/trade_writer.rs)
   and the [18-field schema](../../../engine/src/shared/persistence/parquet/schema.rs).
   Rotate by size and controlled monotonic time only between complete
   batches. Force idle sealing, final drain and physical file rollover.
   No empty segment. Stage files and a versioned manifest with ordered
   membership, counts, identity, revision, generation and inclusive
   positions. Publish the entire directory atomically on one local
   filesystem. Report durability separately. Inject finalization failures
   and prove unfinished segments remain invisible. Keep coverage unknown.
4. Independently count every file's rows before selecting ranges through
   the [Lab reader](../../../engine/src/lab/merge/materialize/readers/reader.rs).
   Verify schema, nulls and exact ordered rows across boundaries. Check
   both sides, equal event times, distinct transmit and receipt clocks,
   maximum unsigned ID, scale 28, base units and missing sequence. Reject
   extra, missing or reordered rows, changed values and stale bindings.
   Compare against explicit expectations independent of the writer.
5. Verify the affected locked debug and release targets, formatting,
   lint, disabled graphs and offline startup. Record identities, counts,
   limitations and independent review. Separate writer and readback
   work once the shared fixture and manifest contract are fixed.

## E04.2 offline spool lifecycle

[Spool lifecycle](02-spool-lifecycle.md) covers restart, reader protection
and retention. Use its acceptance conditions alongside the E04.1 oracle.

## E04.3 offline acquisition

[Loopback and writer handoff](03-loopback-handoff.md) extends the
confirmed-frame projection check through bounded storage and pinned
Lab readback. See the [verification record](RESULT.md) for scope and limits.

## E04.4 variable trades

[Variable loopback](04-variable-loopback.md) checks catalogue preflight,
queued cancellation, bounded variable trades, cooperative shutdown and
independent pinned replay. See the [offline evidence](RESULT.md).

## E04.5 archived spot replay

[Archived spot replay](05-archive-replay.md) covers stop before startup,
independent rotation schedules and a pinned local B04 archive. See the
[verification limits](RESULT.md) before interpreting the evidence.

## E04.6 independent variable replay

[Independent replay](06-independent-replay.md) covers discovery, pinned
readback and retention of variable segments after writer exit. The
[verification record](RESULT.md) separates isolated checks from Lab runs.

## Later E04 verification

Keep fixture output in isolated temporary spools. See the [results](RESULT.md)
for process interruption evidence and remaining limits. Defer native acquisition, account
access, depth, F-stage activation, deployment and performance claims.
A successful fixture round trip alone does not close E04.
