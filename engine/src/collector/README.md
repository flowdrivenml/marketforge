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

Only complete directories under `committed/<epoch>/<ordinal>/` are
visible to fixture readers. Each segment contains closed canonical
Parquet files, an empty pin.lock and manifest.json version 1 with
ordered file counts, stream and policy identity, native ID endpoints
and inclusive one-based local positions. Same-filesystem directory
rename publishes the complete staged segment.

## Writer lifetime and restart

Use one private temporary spool per fixture stream on a local Linux
filesystem. The CLI still creates and removes its own spool. The library
entry point `fixture(root)` requires an absent or empty directory.
`restart_fixture(root)` explicitly repeats the synthetic trace under
a new epoch in a matching initialized spool. Both return epoch-local
accepted and committed positions. The repeated history is synthetic.
Use the epoch and position together. A restart resets the admission
window and provides no continuity or duplicate protection across epochs.

The writer holds an exclusive nonblocking lock on `writer.lock` for
its lifetime. The file also binds the fixture format and source identity.
Initialization, restart and publication use `inventory.lock` for inventory
changes. Both lock files keep stable identities. A partial initial
binding or a mismatched spool fails closed. Use a fresh temporary
directory for an interrupted first initialization or an older fixture.

Reserve the epoch by creating a permanent numbered directory under
`committed/` before staging. Empty epoch directories are valid and
must survive retention. Only segment directories count as publications.
Restart checks contiguous reservations, removes an empty prior staging
directory or moves an unfinished one to `trash/staging-<epoch>`. It
never promotes pending data or replaces an occupied destination.
Inspect detached files separately. The test owner removes its temporary
spool after all participants exit.

## Pinned fixture replay

Use `discover(root)` and choose a nonempty subset of its snapshots in
epoch and ordinal order. Pass those exact entries to `pin(root, &selection)`.
Keep the returned handle until every reader of `paths()` has closed.
Do not cache paths as authority. Discovery alone holds no protection.

The [reader](src/replay.rs) takes the inventory lock, rechecks fixture
binding, membership, manifest bytes and member identities and acquires
shared nonblocking locks on the existing pin files. It releases inventory
before decoding. Partial lock acquisition or any decoding failure drops
all pins without returning any paths. Every payload must reproduce
its positions in the five-row synthetic trace. The [Lab tests](tests/readback.rs)
check the same stored rows independently with explicit expected values.

The [manifest parser](src/manifest.rs) limits each original document to
64 KiB. Payloads are limited to 1 MiB per file at replay. Selection costs
scale with inventory and request size, with one descriptor per pinned
segment. These checks assume trusted local fixture directories and
cooperating participants. They provide no authentication or protection
against hostile filesystem changes.

## Explicit retention

Use `retire(root, &candidates)` only on isolated fixture spools. It checks
the whole candidate set under inventory, skipping contested segments
and returning them in `blocked`. Eligible segments move under the original
exclusive pin to `trash/segment-<epoch>-<ordinal>`. Deletion runs after
inventory unlock. Successful removals appear in `removed`. A rename or
cleanup error may leave a partially retired set. Rediscover before
continuing. Detached data stays invisible across restart. The temporary
spool owner handles leftovers after participants exit.

[Writer tests](src/spool/tests.rs), [process tests](src/process_tests.rs)
and [retention tests](src/retention.rs) cover the offline coordination
contract. No scheduled cleanup, native capture, power-loss durability,
financial continuity or live activation is established.
