# Offline trade collector

Run `cargo run --frozen --release -p marketforge-collector` without arguments
for the deterministic Binance BTCUSDT individual spot JSON trace. Each
invocation owns a temporary spool and removes it on exit. This target has
no catalogue, exchange session, database or production binding. Run
`cargo test --frozen -p marketforge-collector` to include independent Lab
verification. Only verification targets request Engine's historical feature.

## Ownership and admission

The fixture explicitly supplies stream `fixture.binance.spot.trade`,
instrument 41, specification revision 7 and generation 1. The collector
validates that binding, limits frames to 4096 bytes, decodes one individual
trade and owns its [canonical projection](../live/collector/projection.rs).
Execution time comes from T. System time comes from the supplied local
receipt. Exchange transmit time E cannot substitute for either.

The single owner preallocates two queue slots and checks 4096 live bytes
across queued and claimed batches before C07 admission. Charges include
inline batch storage and owned string capacities. Decoder scratch,
the preallocated backing store, bounded admission history and the
Parquet encoder have separate lifetimes. This budget does not measure RSS.
Even duplicate candidates must fit before classification. Capacity refusal
leaves the ID eligible for later admission. The 64-entry FIFO checks
financial content for retained IDs. Evicted IDs have unknown membership.
The fixture has no outstanding transport callback during blocking writes.

## Storage

Monotonic nanoseconds are injected. The owner drives idle ticks explicitly.
After each complete batch the writer checks a 4096-byte logical target,
which can overshoot by one batch. The fixture uses a 100 ns age and
one-byte row group and file targets to force rollover. Shutdown drains
the queue and publishes the last nonempty segment. A sink error ends
the run and reports accepted and committed positions separately.

Only `committed/1/<ordinal>/` is visible to fixture readers. Each segment
contains closed canonical Parquet files, an empty pin.lock and manifest.json
version 1 with ordered file counts, stream and policy identity, native ID
endpoints and inclusive one-based local positions. Same-filesystem directory
rename publishes the complete staged segment. No fsync durability, continuity,
locking protocol, retention, recovery or concurrent reader safety is claimed.
Use a fresh private directory for each fixture. Never reuse a spool.
