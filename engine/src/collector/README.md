# Offline trade collector

Run `cargo run --frozen --release -p marketforge-collector` without arguments
for the deterministic Binance BTCUSDT individual spot JSON trace. Each
invocation owns a temporary spool and removes it on exit. This target has
no catalogue, exchange session, database or production binding. Run
`cargo test --frozen -p marketforge-collector` to include independent Lab
verification. Only verification targets request Engine's historical feature.

## Run the offline handover

Use a private working directory on a local filesystem. The two processes
share files only. Each opens its own temporary loopback peer. No exchange,
database, endpoint configuration or credentials are needed. From the
repository root, use a cached Rust toolchain and dependencies.

~~~sh
cargo build --frozen -j 1 -p marketforge-collector -p marketforge-live --features marketforge-live/bootstrap-fixture --bins
work=$(mktemp -d)
target/debug/marketforge-collector record-fixture "$work/example"
target/debug/marketforge-live bootstrap-fixture "$work/example"
target/debug/marketforge-live bootstrap-fixture "$work/example"
~~~

The [collector command](src/loopback/walkthrough.rs) requires an absent
destination. It writes one historical file, five individual trades under
`trades/` and two reconstructed depth segments under `depth/`. A successful
writer reports five accepted and five committed trades. The completion
record `complete-v1` is published last. The original acquisition receipts
are local to each capture, so independent recordings need not be byte
identical. The example uses fixture terms and establishes no exchange
coverage or power-loss durability.

The [Live command](../live/README.md#offline-bootstrap) opens another
connection, replays the files under pins and checks the complete financial
trace. Both Live commands should report the same ordered IDs, book
fingerprint and consumer values. Each exits after a controlled WebSocket
close. The example leaves the files under `$work` for inspection.

Trying the recording again at the same path must fail without replacing
files. For a failed or incomplete capture use a new destination. A
missing marker, retired input, altered publication or conflicting
financial row must prevent a successful bootstrap report. A busy inventory
fails promptly. Retry after the competing operation ends. Do not repair
a recording by editing manifests or creating a marker manually. The
[regression test](tests/walkthrough.rs) exercises these failure paths.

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

## Optional loopback handoff

Run the offline acquisition tests with cached dependencies.

~~~sh
cargo test --frozen -p marketforge-collector --features loopback --lib loopback:: -- --nocapture --test-threads=1
~~~

The optional [loopback composition](src/loopback.rs) exposes `run` for a
fresh private temporary spool and an explicit literal loopback socket.
Missing, non-loopback or zero-port destinations fail before startup.
Without arguments the CLI runs the original five-row fixture. No catalogue or venue
connection is available through this fixed trace.

The synthetic stream `fixture.loopback.binance.trade` uses generation 7,
instrument 41 and revision 7. After subscription confirmation, each new
trade must extend the ordered ID trace `[u64::MAX, 17, 82, 3, 101, 66, 8]`.
The first trade is a sell and sides alternate. All seven share execution
time, price and base size. C04 supplies actual receipt nanoseconds. C07
compares retained IDs. Early rows are counted outside admission.

The single blocking writer owns the spool and all Parquet operations.
The callback checks the projection, trace and available capacity before
changing admission. One preallocated queue and the writer's claimed row
share seven events and 8192 live bytes. This fixture also bounds its
accepted trace at seven rows. The charge includes each Pending slot and
owned string capacities. Queue backing storage, fixed receipt and timing
evidence, C07 history and encoder buffers are separate. No filesystem
operation runs under the queue mutex. Saturation declines the frame and
retires the socket. An idle writer failure also retires acquisition.
Closing the producer wakes the writer for final drain.

If the caller drops the run before the queued writer starts, the writer
checks for cancellation before opening the spool. Once initialization
starts, an epoch may already be reserved. Dropping the future does not
wait for the writer or return receipt evidence. Keep the spool alive
and await the run to observe its result.

Elapsed rotation uses a monotonic one-second deadline. Tests inject
a controlled clock for rotation. Actual lag uses a separate monotonic
clock from acceptance just before enqueue to the writer's observation of
successful publication after append or seal. Report the maximum over
committed rows only. This includes queueing and encoding. It measures
neither exchange latency nor crash durability.

Pass the recorded receipt prefix through the committed position to
`loopback::pin_trace`. Keep the returned handle until all Lab reads finish.
The loopback reader requires one complete contiguous committed prefix in
epoch 1 and verifies every file against the prescribed trace and supplied
receipt evidence. The original discovery and retention APIs remain limited
to the fixed fixture. Fixed loopback restart and retention stay outside this test.
Native capture remains deferred. The offline handover uses the v2 variable
source below. The fixed fixture reports unknown coverage and no durability.

## Variable loopback trades

[variable::run](src/loopback/variable.rs) accepts an explicit loopback peer,
Shared catalogue, synthetic declaration and one-shot stop receiver.
The [resolver](../live/collector/spot.rs) checks the BTCUSDT spot key and
BTC/USDT units before opening a fresh spool or connecting. The declaration
binds ID 4 and terms revision 23 to `binance.spot.spot.BTCUSDT.trades`.
Catalogue version 1 and acquisition generation 7 are independent.

Each accepted row carries the peer's ID, side, event time, price and base
size plus the actual C04 receipt time. The writer shares eight events and
8192 charged bytes with the queue. The run retains at most 32 accepted
rows of timing evidence. Admission retires on exhaustion.

Send stop and await the run to observe final publication. Closing the
sender also requests shutdown and has a distinct retirement reason.
Dropping the run future forfeits the outcome. A sink error takes precedence
over stop. Use only the committed receipt prefix for replay.

Supply independent ordered expectations and matching receipt nanoseconds
to `variable::pin_prefix`. Keep the returned pins alive throughout readback.
The reader checks the full committed prefix in epoch 1 before returning
paths. The evidence stays with the caller. This synthetic binding provides
no native authority, coverage remains unknown and durability is false.

### Restart an independent run

Use `variable::run` for the first capture and `variable::restart` for
each subsequent capture. Both take the same arguments. Await the prior
writer's exit and supply a new stop receiver. Restart requires the original
binding and at least one reservation. Writer contention or a malformed
reservation sequence prevents connection. The [writer lifecycle](#writer-lifetime-and-restart)
also applies to variable capture. Payload validation happens on replay.

Check `Outcome.reason` even when the future returns `Ok`. A sink refusal
before reservation leaves `Outcome.epoch` empty. Once reserved, the epoch
is reported even if startup stops or staging creation fails. Keep receipts
with their epoch. Only the first `committed` receipts describe published
rows. A writer that exits abruptly may leave fewer rows than it admitted.
Restart detaches its unfinished staging and never reuses a reservation.

Each run gets a fresh admission window, queue and 32-row allowance. The
v1 binding retains generation 7. Use the writer epoch and local position
together to identify a stored observation. The same trade ID can occur
in multiple runs, even with different content. Storage order across runs
provides no evidence of financial continuity.

## Recording with explicit source evidence

The optional `loopback` feature also supports v2 recordings. Use this
format to associate each segment with the instrument namespace, exact
terms and time interval of one reviewed spot fixture. Keep the fixture
reference independently of both the request and the recording. The
collector checks agreement with that reference. The caller is responsible
for its origin.

1. Supply the Shared catalogue, reference and requested
   [`evidence::Definition`](src/evidence.rs) to `Source::resolve`, along
   with the requested execution interval. Use half-open ranges in Unix
   nanoseconds. Both endpoints must fit nonnegative `i64` and the
   specification must cover the entire nonempty request.
2. Use `source.run` on a fresh spool or `source.restart` for another
   independent epoch. Supply a literal loopback socket with a nonzero port
   and a stop receiver. Await completion and inspect the retirement reason
   and committed count as for v1.
3. In the reader, resolve the same source independently. Use
   `variable::Reader::for_source(&source)` for discovery, pinning and
   retirement. Keep the source and selections with the pinned paths during
   Lab reads. Replay checks each execution against the original interval
   even after the terms have expired.

The only supported evidence kind is `fixture`. The namespace and provenance
each take 1–256 UTF-8 bytes with no control characters or surrounding
whitespace. Bind a positive canonical ID and nonzero revision to
`binance/spot/spot/BTCUSDT`, stream `binance.spot.spot.BTCUSDT.trades`,
individual JSON trades, BTC base quantity, USDT quote and spot terms with
a positive decimal tick and no contract sizing. Generation remains 7.
Exact prices and quantities are preserved without order-entry rounding.

Execution time `T` determines interval membership. An out-of-range
confirmed row retires acquisition with `Retirement::Binding` before C07
admission. The writer drains the accepted prefix. A sink failure takes
precedence. The [process test](src/loopback/variable/tests/sources.rs)
exercises the excluded upper bound, a matching restart and pinned replay
of both runs.

The v2 root and segment manifests carry the full binding. Use a different
spool for a different namespace, specification or requested interval.
The two formats refuse each other even when ID, stream, revision and
generation agree. The canonical Parquet layout and resource limits are
unchanged. Neither format establishes native authority, verified coverage
or crash durability.

### Observing one v2 capture

Use `source.run_observed(root, peer, stop, byte_limit)` for a fresh spool
or `source.restart_observed` for a new epoch. Await the
[`Capture`](src/loopback/capture.rs) and keep the original private spool
available until comparison finishes. Restart resets every observation.
Dropping the future or losing the process can forfeit the report.

- `started` records entry to C04. `confirmed` records acceptance on this
  connection, including a quiet subscription. `outcome.epoch` identifies
  the reservation, if any.
- `delivered` counts accepted trades and suppressed duplicates. C04 counts
  early rows separately. A callback refusal contributes to neither count.
- `acquisition` retains a stop, Close, protocol error or callback refusal.
  Initialization failure or writer loss alone leaves it empty. `writer`
  reports whether initialization was skipped, the writer finished or it
  failed. A sink error takes precedence in `outcome.reason`. A worker join
  error returns an I/O error.
- Subtract `outcome.committed` from `outcome.accepted` to count unpublished
  admissions. Only published positions contribute to maximum commit lag.

Choose a separate in-memory budget for original JSON. The collector
reserves the entire payload capacity before submitting the writer and
uses 32 fixed end offsets. Zero disables copies. The handoff still shares
eight events and 8,192 bytes including in-flight work. `messages()` yields
whole accepted inputs in receipt order. `retained_bytes()` measures their
total length. At the first message that cannot fit, `first_missing()`
records its one-based position and copying stops for this run. Admission
and publication continue. Ordinary captures allocate no message buffer.

The [verification tests](src/loopback/variable/tests/observed.rs) resolve
the source independently, require every committed position in the same
epoch and compare pinned Lab rows with the original JSON and receipts.
Missing input for an unpublished trade leaves all committed rows
comparable. Missing input inside the committed prefix makes the comparison
incomplete. Replay of surviving segments still works independently.

### Limiting one v2 acquisition

Use `source.run_limited(root, peer, stop, byte_limit, limits)` for a fresh
spool or `source.restart_limited` for another epoch. Both return the
observed capture above. The literal loopback requirement still applies.
Supply positive values for all three fields of
[`loopback::AcquisitionLimits`](src/loopback/limits.rs).

| Field | What consumes the allowance |
|---|---|
| `duration` | Monotonic time from setup through writer startup, connection, subscription and acquisition |
| `messages` | Complete incoming Text, Binary, Ping and Pong messages, including empty payloads |
| `bytes` | Their cumulative payload lengths in bytes, excluding framing and outgoing traffic |

The deadline must fit the monotonic clock. The separate `byte_limit`
argument controls retained JSON and can still be zero. Restart resets
all usage and can select different limits under the same source binding.
The limits remain local to the attempt.

Inspect `capture.limits`, `capture.usage` and `capture.acquisition`
together. An acknowledgment, an early trade and a suppressed duplicate
each consume one message. Close follows the terminal protocol path
without a charge. An input that fits exactly can still confirm, deliver
or fail. Successful exhaustion retires before another receive with
`Retirement::Limit` and `Messages`, `Bytes` or `MessagesAndBytes`.
If a complete payload would exceed the remaining bytes, `refused_bytes`
gives its size. Both totals exclude it and it cannot reach admission.
The transport can already have read ahead or sent an automatic reply.

For example, the [portable replay](src/loopback/variable/tests/limits.rs)
starts with an early trade and an acknowledgment. A two-message limit
confirms the subscription after 95 bytes with no publication. A third
message brings the total to 184 bytes and publishes one trade.

`Limit::Deadline` stops acquisition even during a quiet read. The
collector finishes any synchronous admission in progress and awaits
the blocking writer. Final publication can extend past the deadline.
If the sink fails, check `outcome.reason` for that failure and
`acquisition` for the original cutoff. Keep the spool alive and await
the report. An outer timeout that drops the future can lose this evidence.

## Independent variable replay

Construct a [variable::Reader](src/loopback/variable/reader.rs) with the
trusted catalogue and synthetic declaration for v1 or the resolved source
for v2. Choose the policy before discovery.

| Constructor | Accepted inventory |
|---|---|
| `Reader::new` | v1, epoch 1 only. Like `variable::pin_prefix`, this refuses even an empty second epoch. |
| `Reader::multi_epoch` | v1, one or more contiguous reservations, including empty ones. Positions are bounded at 32 in each epoch. |
| `Reader::for_source` | v2, the same multi-epoch rules under the full source binding. |

A fresh process can call `discover(root)`, select a nonempty ordered
subset and call `pin(root, &selection)` without the peer trace or a receipt
file. Hold the returned handle until all Lab readers of `paths()` close.
For each selection in order, consume one pinned path for each count from
`file_rows()`. Advance through the segment's inclusive `positions()` as
you read. Retain the epoch and ordinal alongside these coordinates.
Discovery scales with inventory size. Each pinned segment holds one
descriptor until release.

Pass candidates to `retire(root, &candidates)` in discovery order.
Retirement skips pinned segments and follows the fixed fixture's locking
and cleanup rules. Rediscover after retirement and preserve gaps. The
[process tests](src/loopback/variable/tests/epochs.rs) replay five rows
from an interrupted writer and ten from its successor. Removing the
second run's middle segment leaves positions 1–5 in the first epoch and
1–5 and 9–10 in the second.

Before exposing any paths the reader validates the schema, [spot fields](src/loopback/variable/rows.rs),
exact decimal representability and manifest ID endpoints. Lab locates ranges
by row group, so replay checks the footer against each flat column count
and the decoded rows in each group as well as the file total. IDs must be
unique among selected rows of the same epoch, including across gaps.
Neither ID order nor cross-clock order is required. A plausible changed
value can still pass these checks. For exact equality compare independent
peer rows and C04 receipts by epoch and position before retention. The
[Lab oracle](src/loopback/variable/oracle.rs) demonstrates this comparison
across runs. The `variable::pin_prefix` helper checks one complete v1
prefix only. For v2 use `Reader::for_source` and compare the pinned rows
with independent expectations and receipts even for a single epoch.

## Archived spot replay

Stop and sender loss also apply during writer startup. If already
observed before submission, neither the spool nor the connection opens.
While queued, the writer checks that its startup receiver is still open.
The caller still waits for a submitted worker to exit. Initialization
that has already started can reserve an epoch.

The ordinary loopback tests include a temporary synthetic B04 archive.
The separate [archive test](src/loopback/variable/archive.rs) reads the
existing [pinned B04 files](../../../.agents/tasks/04-fixtures-registry-and-depth/RESULT.md#native-evidence).
Run from the workspace root with a local dependency cache.

~~~sh
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
cargo test --frozen -p marketforge-collector --features loopback --lib b04_spot_archive_round_trip -- --ignored --nocapture
cargo test --frozen --release -p marketforge-collector --features loopback --lib b04_spot_archive_round_trip -- --ignored --nocapture
~~~

The explicit test fails on absent or inconsistent evidence. Only the
selected Binance spot BTCUSDT attempt is replayed. Its original ACK and
trade text pass through a local peer in recorded order. C04 supplies fresh
receipt times. Pacing follows writer progress. The test uses neither
archived interarrival times nor a venue connection.

Before opening a peer or spool, the test verifies the index, matrix,
manifest, sidecar and ordered record hashes. It requires the accepted
subscription and one untruncated hit on selection zero per trade.
Only confirmed trades with distinct IDs enter the expected prefix.
Trade time comes from T. Neither transmit time E nor the archive's UTC
clock replaces the receipt timestamp. The synthetic terms declaration,
unknown coverage and false durability still apply.

## Offline splice and handover

With `loopback`, the [Live startup owner](../live/bootstrap.rs) accepts
one independently resolved v2 spot source. The offline publisher supplies
a complete ordered population of 3–32 distinct executions covering the
consumer's initialization interval. Keep this authority independent of
the three acquisitions. The population is a fixture contract. Neither ID
arithmetic nor the union of observed rows establishes Binance coverage.

1. Construct `Population::from_publisher` and `Startup::new` with the active
   generation, event and byte limits and a startup deadline. Admit confirmed
   individual frames on the final connection owner before asking for replay.
2. Run `Request::read` on a temporary worker with the complete canonical
   history file, required row count, private v2 spool and first admitted ID.
   The reader checks the history prefix, pins the committed inventory and
   checks all publication rows. Startup allows at most 32 reserved epochs
   including empty ones, 32 publications and 32 recorder rows in total.
   Each epoch must overlap the verified frontier. Within an epoch the
   observations follow the publisher order.
   Compare all canonical fields except the source-local receipt time.
3. On `Ok(None)`, wait for another commitment within the startup budget.
   Never signal a seal to the collector. Reject other read failures. Join
   the worker and drop outstanding requests before activation. `fence`
   captures the current Live admission count while later arrivals remain
   buffered. `activate` requires agreement through the cut by the fence,
   applies the remaining suffix once and returns the initialized consumer.
   The walkthrough keeps buffering until the publisher's required horizon
   and the replay result are both available. Either may arrive first.
   A failed worker prevents handover.
4. Continue with `Live::next` on the same connection. The finite ordinary
   integrity window rejects late IDs, obsolete generations and exhaustion.
   Restart a failed acquisition with fresh state. Do not retain an earlier
   state as current after failure.

The initialization report includes the ordered financial trace, splice
IDs, peak charged bytes, backlog, duplicates, elapsed time and drain
interval. The steady-state value owns the source, generation, integrity
window and count, buy count and high price. It owns no reader or startup
buffer. This path does not establish a performance advantage, bound
blocking filesystem calls or enable arbitrary multi-input initialization.
See the [independent socket test](src/loopback/variable/tests/bootstrap.rs).

## Offline depth publications

[Depth recording](src/depth.rs) uses a separate private spool for a finite
synthetic BTCUSDT spot feed with consecutive source sequence numbers.
Every `Recorder::publish` takes one complete two-sided snapshot and up to
31 absolute updates. The caller chooses logical rotation at authoritative
snapshots. Row-group and file budgets control physical rollover inside
a segment. The writer stages canonical levels, event indexes, segments,
boundary states, payload digests and pin together, then publishes by
directory rename. The manifest must be a named JSON object within 4096
bytes. Discovery, replay and retirement reject positional arrays.
A failed stage stays invisible. Restart with a fresh
writer epoch. Retain the returned epoch and ordinal for selection or
use `depth::discover` on a fresh process. Discovery scans at most 32 epoch
reservations and 32 publication hints under the inventory lock. Larger
inventories fail startup. Payload verification happens after selection
under shared pins with the inventory lock released. Explicit
`depth::retire` skips pinned segments, checks payload digests under an
exclusive pin and reacquires the inventory lock to detach the segment.

`depth::resume` takes an ordered chain of up to 32 committed coordinates,
pins before reading, checks payload digests and requires equal terminal
and initial snapshots across joins. The checked final boundary restores
the authoritative book. Require one to 32 buffered updates from one active
generation. Each must continue the sequence and preserve the bounded,
uncrossed two-sided state. `Book::advance` consumes the previous book, so
a failed update cannot return a partially modified state. This contract
covers the synthetic feed only. No venue snapshot authority, automatic
depth retention, power-loss durability or deployment is claimed.

Run both contracts from the repository root with a local dependency cache.

~~~sh
cargo test --frozen -p marketforge-collector --features loopback --lib bootstrap:: -- --test-threads=1
cargo test --frozen -p marketforge-collector --lib depth:: -- --test-threads=1
~~~
