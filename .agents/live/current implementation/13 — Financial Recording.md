 # 13 — Financial Recording

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the currently implemented
MarketForge Live financial recording infrastructure.

It examines:

- PostgreSQL recording schema.
- Canonical financial recording representation.
- Recording identity.
- Asynchronous recording admission.
- Recording worker execution.
- Transactional batch persistence.
- Recording resource limits.
- Failure handling.
- Recording coverage.
- Recording metrics.
- Missing Router integration.
- Order-book reconstruction requirements.
- Historical compatibility.
- Future Bootstrap integration.

The findings are based on source inspection.

No PostgreSQL database was contacted.

No compilation, recording tests or throughput measurements
were performed.

---

## 2. Purpose

Financial recording establishes a durable representation
of financial observations acquired through MarketForge Live.

The intended architecture is:

```text
Native exchange acquisition
             ↓
Financial normalization
             ↓
Financial integrity
             ↓
Authoritative financial publication
             ↓
Recording custody
             ↓
PostgreSQL commitment
             ↓
Durable financial history
```

Recorded Live data will eventually support:

- Historical financial analysis.
- Recovery investigation.
- Financial continuity verification.
- Historical and Live reconciliation.
- Bootstrap preparation.
- Stateful financial processor initialization.
- Operational auditing.

Recording must preserve enough financial information
to reconstruct the intended financial dataset.

Writing individual numeric values into PostgreSQL
is not independently sufficient.

---

## 3. Source Organization

The principal recording implementation resides within:

```text
engine/src/live/recording/
├── control.rs
├── worker.rs
├── writer.rs
└── mod.rs
```

The recording metrics implementation resides within:

```text
engine/src/live/metrics/recording.rs
```

The existing PostgreSQL recording schema resides within:

```text
engine/src/shared/persistence/postgres/
└── migrations/
    ├── 0001_create_live_tables.sql
    └── 0002_create_stream_definitions.sql
```

Supporting financial representations reside within:

```text
engine/src/shared/domain/canonical/
engine/src/live/stream/router/
engine/src/live/integrity/
engine/src/live/stream/persistence/
```

Production application integration would belong within:

```text
engine/src/live/application/
```

The existing recording module is relatively small
compared with the complete Live financial execution
architecture.

---

## 4. Current Production Status

The recording subsystem exists as a reusable component.

However, automatic financial recording is explicitly
unsupported by the normal Live application.

Both the daemon entrypoint and application validation
reject:

```toml
[recording]
enabled = true
```

Relevant implementation:

```text
engine/src/bin/marketforge-live.rs

engine/src/live/application/runtime.rs
```

The rejection identifies two principal missing components:

```text
A faithful Router recording adapter.

A durable recording identity allocator.
```

Consequently:

```text
Persistent stream definitions:
    Integrated.

PostgreSQL recording tables:
    Implemented.

Standalone recording worker:
    Implemented.

Automatic production financial recording:
    Not integrated.
```

This distinction must remain explicit.

The presence of recording configuration and PostgreSQL
tables does not establish operational recording.

---

## 5. Existing Recording Architecture

The currently implemented standalone execution path is:

```text
Caller
   │
   ▼
RecordingEvent
   │
   ▼
RecordingControl
   │
   ▼
Bounded Tokio mpsc channel
   │
   ▼
Recording worker
   │
   ├── Collect pending records
   ├── Evaluate batch size
   ├── Evaluate batch deadline
   └── Flush batch
            │
            ▼
      RecordingBatchWriter
            │
            ▼
      PostgresBatchWriter
            │
            ▼
      PostgreSQL transaction
```

The current caller is responsible for constructing
the RecordingEvent and assigning its recording identity.

The existing worker does not independently subscribe
to financial Sources or allocate durable positions.

---

## 6. Architectural Ownership

| Component | Current responsibility |
|---|---|
| RecordingEvent | Canonical event with externally assigned recording identity |
| RecordingControl | Queue admission and configuration updates |
| PostgresRecorder | Construct recording worker |
| RecordingBatchWriter | Abstract asynchronous batch persistence |
| PostgresBatchWriter | PostgreSQL transaction execution |
| RecordingReservation | Pending-record accounting ownership |
| RecordingMetrics | Operational recording observations |
| StreamRepository | Persistent instrument-backed stream registration |

The following production responsibilities remain
unimplemented or incomplete:

```text
Recording subscription ownership

Financial publication adaptation

Durable identity allocation

Recording continuity management

Commit acknowledgment propagation

Recording coverage maintenance

Recording recovery

Recording export
```

These should be integrated into the existing architecture.

They do not require replacing every existing recording
component.

---

## 7. Persistent Recording Registration

The existing table:

```text
live.streams
```

establishes persistent financial recording identities.

Its principal fields are:

```text
id

stream_id

instrument_id

stream_kind

created_at
```

The registration identifies an instrument-backed
financial stream.

Supported stream kinds are:

```text
1 = Trade

2 = L2
```

The registered stream key is already associated with
persistent Source definitions.

For example:

```text
Logical Source:
    binance-btcusdt-trades

Registered recording key:
    42

Catalogue instrument:
    BTCUSDT
```

The recording system should reuse this existing
registered identity.

It should not allocate a new unrelated registration
for every physical reconnect or runtime restart.

---

## 8. RecordingEvent

The current recording representation is:

```rust
pub struct RecordingEvent {
    pub stream_key: i64,
    pub log_epoch: u64,
    pub event_offset: u64,
    pub event: CanonicalEvent,
}
```

Relevant implementation:

```text
engine/src/live/recording/writer.rs
```

The source explicitly describes this representation
as a canonical event with an externally assigned
recording identity.

The caller must provide:

- Existing registered stream key.
- Recording log epoch.
- Recording event offset.
- Canonical financial payload.

The writer does not independently allocate these
identities.

The source also states that offsets must remain
stable across retries.

This is a useful intended contract, but the actual
allocator and retry mechanism are not implemented
by the existing writer.

---

## 9. CanonicalEvent Representation

The shared canonical event model is:

```rust
pub enum CanonicalEvent {
    Trade(Trade),
    L2LevelUpdate(L2LevelUpdate),
}
```

Relevant implementation:

```text
engine/src/shared/domain/canonical/event.rs
```

The existing recorder therefore supports two
individual financial record types.

### Trade

An individual canonical execution.

### L2LevelUpdate

An absolute quantity observation for one
native order-book price level.

The representation does not independently contain
the complete logical order-book publication model.

This becomes a significant limitation when
integrating the recorder with the existing
depth integrity and Router infrastructure.

---

## 10. Durable Recording Identity

Both existing financial recording tables use:

```sql
PRIMARY KEY (
    stream_key,
    log_epoch,
    event_offset
)
```

This is a useful foundation for durable
recording identity.

Conceptually:

```text
Registered stream:
    42

Recording epoch:
    7

Event offset:
    1000
```

identifies a particular recorded financial row.

The identity is distinct from:

- Native trade ID.
- Native depth sequence.
- Runtime generation.
- WebSocket acquisition generation.
- Book generation.
- Router publication sequence.
- Processor admission ordinal.

The existing schema can represent a stable
recording position independently of transient
runtime authority.

However, allocation of that position remains
the caller's responsibility.

---

## 11. Unsigned Recording Positions

PostgreSQL BIGINT is signed.

The existing schema uses:

```sql
NUMERIC
```

for recording epochs, offsets and applicable
unsigned native sequence fields.

The constraints require integral values within:

```text
0 <= value < 18446744073709551616
```

This represents the complete unsigned 64-bit
integer range.

The writer converts applicable u64 values into
decimal strings and binds them through SQL
numeric casts.

This avoids truncating large unsigned recording
identities into signed PostgreSQL BIGINT values.

The existing PostgreSQL tests explicitly exercise:

```rust
u64::MAX
```

for applicable recording and sequence fields.

Those tests were not executed during this review.

---

## 12. Missing Durable Identity Allocator

The current schema contains recording positions.

However, the inspected recording subsystem does
not contain an authoritative mechanism that
allocates them durably.

Consider:

```text
Live process starts.

Records offsets 1–10000.

Live process terminates.

Replacement process starts.
```

The replacement process must establish:

- Whether the previous recording epoch is closed.
- Whether its final transaction committed.
- Which offsets are durably present.
- Which recording position may be allocated next.
- Whether an earlier recording interruption exists.

A new process must not independently begin
writing the same durable recording positions
without validating existing ownership.

### Required implementation

Establish a durable allocator with explicit:

```text
Recording stream ownership

Recording epoch lifecycle

Offset allocation

Committed boundary

Restart behavior

Ambiguous transaction resolution
```

Do not use the transient runtime generation
as a substitute for a durable recording epoch.

Do not derive a globally safe next position
from an unprotected MAX(event_offset) query.

---

## 13. Recording Epoch Semantics

The existing schema does not independently define
the operational meaning of a recording epoch.

A future recording contract must determine when
an epoch is created, continued or closed.

Possible relevant transitions include:

```text
Recorder startup

Recorder replacement

Recording disable and re-enable

Database interruption

Process restart

Unresolved recording discontinuity

Recording ownership transfer
```

These do not necessarily correspond directly to
physical exchange reconnects.

For example:

```text
WebSocket reconnects successfully.

Recorder remains continuously operational.

Recording epoch may remain valid.
```

Alternatively:

```text
WebSocket remains healthy.

Recorder fails.

Recording continuity is interrupted.
```

The recording epoch must represent the actual
durable recording authority rather than blindly
mirror transport lifecycle.

The exact epoch policy remains undecided.

---

## 14. Trade Recording Schema

The existing table is:

```text
live.trades
```

Its principal fields are:

| Column | PostgreSQL type |
|---|---|
| stream_key | BIGINT |
| log_epoch | NUMERIC |
| event_offset | NUMERIC |
| event_timestamp_ns | BIGINT |
| system_timestamp_ns | BIGINT, nullable |
| trade_id | TEXT, nullable |
| sequence | NUMERIC, nullable |
| side | SMALLINT |
| price | NUMERIC |
| quantity_base | NUMERIC, nullable |
| quantity_quote | NUMERIC, nullable |
| quantity_contracts | NUMERIC, nullable |
| is_rpi | BOOLEAN, nullable |
| trade_iv | NUMERIC, nullable |
| mark_iv | NUMERIC, nullable |
| index_price | NUMERIC, nullable |
| mark_price | NUMERIC, nullable |

The representation preserves important native
financial values.

It is a useful initial trade recording schema.

However, it does not independently retain all
the financial publication provenance currently
available through the Router.

---

## 15. Trade Side Inconsistency

The existing canonical trade model supports:

```rust
TradeSide::Buy

TradeSide::Sell

TradeSide::Unknown
```

The PostgreSQL writer maps these values to:

```text
Buy     = 1

Sell    = 2

Unknown = 3
```

However, the existing database constraint is:

```sql
CHECK (side IN (1, 2))
```

Consequently, a canonical trade with an unknown
aggressor side cannot be persisted successfully
through the current schema.

The writer attempts to represent it as 3, but
PostgreSQL rejects that value.

### Required correction

Establish a consistent canonical trade-side
recording contract.

If Unknown is a valid canonical financial
representation, the recording schema must
preserve it.

Alternatively, explicitly reject that representation
before recording admission when the supported
financial contract requires a known aggressor.

Do not silently convert an unknown aggressor
into Buy or Sell.

The inconsistency is confirmed from the writer
and schema.

Its frequency in currently supported Live feeds
was not measured.

---

## 16. Financial Quantity Validation

The trade table requires at least one quantity
representation to be present.

Its quantity constraints require applicable
values to be nonnegative.

However, the schema permits a trade whose
available quantities are all zero.

The current Live trade normalizer requires
positive execution quantities.

This means the database constraint is weaker
than the ordinary production trade normalization
contract.

The existing writer does not independently
repeat that complete financial validation.

A future recorder adapter must preserve the
authoritative accepted financial observation
contract.

The database should also enforce appropriate
defensive constraints where financially valid.

Trade quantity validation and L2 deletion
validation must remain distinct.

---

## 17. L2 Recording Schema

The existing table is:

```text
live.l2_updates
```

Its principal fields are:

| Column | PostgreSQL type |
|---|---|
| stream_key | BIGINT |
| log_epoch | NUMERIC |
| event_offset | NUMERIC |
| event_timestamp_ns | BIGINT |
| system_timestamp_ns | BIGINT, nullable |
| side | SMALLINT |
| price | NUMERIC |
| quantity_base | NUMERIC, nullable |
| quantity_quote | NUMERIC, nullable |
| quantity_contracts | NUMERIC, nullable |
| order_count | NUMERIC, nullable |

The table records individual absolute L2
price-level updates.

The side representation is:

```text
1 = Bid

2 = Ask
```

The current schema does not contain a native
depth sequence field.

It also does not contain a logical snapshot
or delta identity.

This is a major difference from the existing
Live depth publication model.

---

## 18. Zero Versus NULL Quantity

The existing schema correctly preserves the
distinction between:

```text
Zero quantity

Unavailable quantity representation
```

For example:

```text
quantity_base = 0
```

can represent a valid absolute price-level
deletion.

Meanwhile:

```text
quantity_quote = NULL
```

means that the quote quantity representation
is unavailable.

It does not independently mean deletion.

The PostgreSQL writer preserves these optional
values rather than replacing NULL with zero.

This is an important established financial
representation contract.

The existing database test:

```text
postgres_l2_preserves_zero_and_null
```

explicitly exercises this distinction.

---

## 19. Confirmed Recording Identity Validation Gap

The current writer receives both:

```text
Recording stream key
```

and:

```text
Canonical event envelope
```

The canonical envelope contains applicable:

```text
Stream identity

Instrument identity

Exchange

Native symbol
```

However, the inspected writer inserts the supplied
recording stream key without independently comparing
those envelope fields against the corresponding
registered financial stream.

The database foreign key establishes that the
registration exists.

It does not independently establish that the
canonical event belongs to that registration.

### Example

```text
Recording key:
    BTCUSDT trades

Canonical payload:
    ETHUSDT trade
```

The writer does not persist the original envelope
instrument or stream identity as separate row fields.

An incorrect caller could therefore associate
financial values with the wrong registered
instrument.

Similarly, the existing tables do not independently
enforce that a trade row references a trade-kind
registration or that an L2 row references an
L2-kind registration.

### Required correction

Establish authoritative recording binding validation.

The recorder should receive a trusted recording
registration associated with the actual Source
publication authority.

Validate:

```text
Stream identity

Instrument identity

Financial channel

Recording registration

Applicable definition/specification provenance
```

Avoid performing redundant catalogue queries for
every high-rate financial record.

The appropriate binding can be validated and
retained under authorized recording ownership.

---

## 20. Per-Table Recording Identity

The existing trade and L2 tables independently
enforce their primary keys.

They do not establish one shared recording identity
constraint spanning both tables.

Consequently, the same tuple:

```text
stream_key

log_epoch

event_offset
```

could structurally exist in both tables unless
the applicable stream-kind and recording admission
contracts prevent it.

The intended instrument-backed registration model
normally separates trade and depth recording.

The future recording identity contract should make
this separation explicit and enforceable.

Do not assume independent table primary keys
establish global uniqueness across different
financial recording representations.

---

## 21. RecordingControl

The asynchronous recording admission interface is:

```rust
RecordingControl
```

Relevant implementation:

```text
engine/src/live/recording/control.rs
```

The control owns:

```text
Recording command sender

Recording configuration watch sender

Shared RecordingMetrics
```

The principal interfaces are:

```rust
submit(event)

update_config(config)

config()

metrics()

shutdown()
```

The control does not independently execute
PostgreSQL transactions.

It submits work to the recording worker.

---

## 22. Recording Admission

The existing submission interface is:

```rust
pub async fn submit(
    &self,
    event: RecordingEvent,
) -> Result<(), RecordingError>
```

Its execution flow is:

```text
Check recording enabled
          ↓
Wait for bounded queue reservation
          ↓
Recheck recording enabled
          ↓
Increment pending-record accounting
          ↓
Transfer event to recording queue
          ↓
Return successful queue admission
```

The second enabled-state check prevents an
ordinary waiting submission from blindly using
an earlier configuration observation.

However, the configuration check and final send
do not form an explicit atomic recording-session
transition.

Precise enable/disable boundary semantics still
require verification.

### Important guarantee

Successful submit means:

```text
Recording event accepted into the queue.
```

It does not mean:

```text
Recording event durably committed.
```

The existing source explicitly documents this
distinction.

---

## 23. Recording Queue Capacity

The recording worker is constructed with a
caller-supplied:

```text
queue_capacity
```

This establishes a bounded Tokio mpsc channel.

The current constructor rejects a zero queue
capacity.

However, the capacity counts recording commands,
not their complete retained byte population.

The current general RecordingConfig does not
contain a complete recording queue configuration.

The normal application does not construct the
recorder, so there is no established production
queue capacity through that path.

### Resource qualification

The bounded channel does not independently bound:

- Records retained in the current batch.
- Events owned by callers waiting for admission.
- SQL encoding allocations.
- Database transaction buffers.
- Financial payload byte sizes.

The future recording subsystem requires a broader
resource admission contract.

---

## 24. Recording Backpressure

The current submit operation waits asynchronously
for queue capacity through:

```rust
sender.reserve().await
```

The method does not define its own bounded
queue-admission deadline.

If the database writer becomes blocked and the
queue fills, additional submissions can remain
waiting.

### Integration consideration

Connecting this method directly to the
authoritative Source execution loop could
propagate database pressure into:

```text
Source processing

Native input queues

WebSocket acquisition

Financial integrity
```

That might be appropriate for a deliberately
selected strict recording policy.

However, it must not occur accidentally.

The future recorder must explicitly establish
what happens when durable recording cannot
keep pace with live financial acquisition.

---

## 25. Recording Configuration

The current general configuration contains:

```rust
pub struct RecordingConfig {
    pub enabled: bool,
    pub batch_max_records: usize,
    pub batch_max_delay_ms: u64,
}
```

An existing configuration fixture uses:

```toml
[recording]
enabled = false
batch_max_records = 10000
batch_max_delay_ms = 100
```

These are representative configured values,
not verified production throughput settings.

The current validation requires:

```text
batch_max_records > 0

batch_max_delay_ms > 0
```

The inspected validator does not establish
additional upper bounds for these values.

### Required resource improvements

Review appropriate limits for:

- Maximum queued records.
- Maximum queued bytes.
- Maximum batch records.
- Maximum batch bytes.
- Maximum batching delay.
- Maximum transaction duration.
- Maximum pending admission workload.

These should integrate with the future
Live Resource Manager.

---

## 26. Dynamic Recording Configuration

The standalone RecordingControl supports:

```rust
update_config(...)
```

It validates and publishes new settings through
a Tokio watch channel.

The worker can observe changes to:

```text
Recording enabled state

Batch record limit

Batch delay
```

The worker reevaluates pending batch flush
conditions after applicable configuration updates.

For example, reducing the maximum batch delay
can make the existing pending batch immediately
eligible for flushing.

### Important qualification

This standalone configuration mechanism is
implemented.

The normal Live application does not yet provide
operational recording enable/disable management
through this worker.

Do not interpret the available watch channel
as complete production recording lifecycle
integration.

---

## 27. Recording Worker Construction

The existing worker factory is:

```rust
PostgresRecorder
```

Its principal constructors are:

```rust
start(...)

start_with_writer(...)
```

The ordinary constructor receives:

```text
PostgreSQL pool

RecordingConfig

Queue capacity
```

It returns:

```text
RecordingControl

Worker JoinHandle
```

The alternate writer constructor accepts an
implementation of:

```rust
RecordingBatchWriter
```

This provides an existing dependency-injection
boundary for deterministic recording tests.

The worker executes as an asynchronous Tokio
task.

It does not create a separate dedicated
database writer thread pool.

---

## 28. RecordingBatchWriter

The abstract batch writer interface is:

```rust
pub trait RecordingBatchWriter:
    Send + Sync + 'static
{
    fn write_batch<'a>(
        &'a self,
        events: &'a [RecordingEvent],
    ) -> Pin<
        Box<
            dyn Future<
                Output = Result<
                    BatchWriteResult,
                    RecordingError
                >
            > + Send + 'a
        >
    >;
}
```

This separates worker lifecycle and batching from
actual PostgreSQL execution.

For example, controlled tests can provide a writer
that:

- Delays a transaction.
- Returns a write failure.
- Confirms a complete batch.
- Returns an inconsistent confirmation count.

The existing worker checks the reported batch
result before recording successful commitment.

This abstraction should be preserved.

---

## 29. Batch Construction

The worker maintains:

```text
Pending RecordingEvent vector

Pending accounting reservations

Batch start timestamp
```

When the first record enters an empty pending batch,
the worker establishes the batch start time.

Additional records are collected until an applicable
flush condition becomes true.

Conceptually:

```text
Receive record 1
        ↓
Start batch timer
        ↓
Receive record 2
        ↓
Receive record 3
        ↓
Flush condition reached
        ↓
Execute database transaction
```

The worker processes one batch write at a time.

The existing implementation does not concurrently
execute independent recording transactions for
multiple batches.

---

## 30. Batch Flush Conditions

The worker flushes a nonempty pending batch when:

```text
Pending record count reaches configured limit.

Or:

Configured batching delay expires.

Or:

Recording becomes disabled.
```

It also flushes the remaining pending population
when its input channel finishes.

### Important distinction

The configured batching delay is a trigger for
starting a flush.

It is not a maximum database commitment latency.

For example:

```text
Batch delay:
    100 ms

PostgreSQL execution:
    2 seconds
```

The records may remain uncommitted for longer
than the configured batching delay.

The transaction duration requires its own
operational limit and measurement.

---

## 31. Recording Disable Behavior

The existing standalone worker can continue
processing records already accepted before
recording becomes disabled.

A disabled configuration causes an applicable
nonempty pending batch to be flushed.

Subsequent ordinary submissions are rejected
by RecordingControl.

This is broadly consistent with preserving
previously accepted recording work.

However, the current implementation does not
independently create:

- A durable recording stop boundary.
- A closed recording epoch.
- An explicit recording discontinuity.
- A confirmed final committed position.

The future production management integration
must establish those semantics.

---

## 32. PostgreSQL Batch Writer

The actual PostgreSQL implementation is:

```rust
PostgresBatchWriter
```

Relevant implementation:

```text
engine/src/live/recording/writer.rs
```

Its main interface is:

```rust
write_batch(&[RecordingEvent])
```

An empty batch returns a successful zero-record
result.

For a nonempty batch, the writer:

```text
Begins PostgreSQL transaction
             ↓
Iterates recording events
             ↓
Inserts each trade or L2 record
             ↓
Commits transaction
             ↓
Returns confirmed batch record count
```

The transaction can contain applicable
records from multiple registered streams.

The current writer does not independently
partition its batch by instrument or
financial channel.

---

## 33. Transaction Atomicity

The current writer places the complete supplied
batch within one PostgreSQL transaction.

Consider:

```text
Record 1:
    Valid trade.

Record 2:
    Invalid negative price.
```

The second insert fails.

The complete transaction must not commit its
first valid record independently.

The writer returns the database error.

PostgreSQL transaction rollback protects the
applicable batch from partial row commitment.

The existing test:

```text
postgres_failed_batch_rolls_back_every_record
```

explicitly verifies this intended behavior.

### Qualification

Transaction atomicity establishes all-or-none
database state.

It does not independently establish that the
caller always knows which outcome occurred
when the connection fails around commitment.

---

## 34. Commit Acknowledgment

The existing result is:

```rust
pub struct BatchWriteResult {
    pub records_written: usize,
}
```

The production writer returns the successful
batch record count only after:

```rust
transaction.commit().await?
```

The worker additionally checks that the
reported count equals the complete pending
batch population.

If the writer reports fewer records than
expected, the worker treats this as failure.

### Missing acknowledgment information

The current result does not contain:

```text
Per-stream committed position

Committed recording epoch

Batch identity

Coverage interval

Per-record confirmation

Commit uncertainty classification
```

The caller submitting an individual event
does not receive an asynchronous durable
commit receipt for that event.

The future recording subsystem needs an
authoritative committed-frontier observation.

---

## 35. Current SQL Insertion Strategy

The inspected writer executes one SQL INSERT
for every RecordingEvent.

For example:

```text
Batch contains 10000 records.

Writer performs 10000 individual INSERT executions.

Transaction commits after all inserts.
```

This reduces transaction-commit frequency
relative to committing each record separately.

However, it is not a bulk multi-row insertion
implementation.

The inspected writer does not use:

- PostgreSQL COPY.
- Multi-row VALUES insertion.
- Array-based bulk insertion.
- Dedicated staging tables.

### Performance consideration

High-rate order-book recording can produce
substantially more individual L2 rows than
logical financial depth messages.

Executing individual SQL statements for every
row may become an important throughput
limitation.

No actual database throughput was measured.

The future implementation should benchmark
appropriate bulk insertion strategies while
preserving logical event and transaction
boundaries.

Do not select a bulk-write architecture solely
from theoretical performance expectations.

---

## 36. Duplicate Recording Positions

The existing writer uses ordinary INSERT
statements.

It does not use an idempotent:

```sql
ON CONFLICT ...
```

recording reconciliation mechanism.

A duplicate recording identity therefore
produces a primary-key conflict.

The existing database test:

```text
postgres_duplicate_identity_is_rejected
```

explicitly expects a repeated recording
position to fail.

This protects existing recorded financial
rows from accidental overwrite.

However, it does not establish safe retry
behavior after an uncertain transaction
outcome.

---

## 37. Confirmed Commit Uncertainty Gap

Consider:

```text
Recorder sends COMMIT.

PostgreSQL commits the transaction.

Network connection fails before the
recorder receives confirmation.
```

The writer can return an error even though
the records were durably committed.

If the same batch is submitted again using
its original recording positions, the
existing writer can encounter duplicate
primary keys.

If the batch is instead submitted using
new recording positions, duplicate
financial history may be created.

### Current limitation

The inspected implementation does not
provide a complete mechanism for resolving
ambiguous commitment.

### Required contract

The recorder must distinguish:

```text
Confirmed committed

Confirmed not committed

Commit outcome uncertain

Existing identical recorded event

Existing conflicting recorded event
```

A safe retry must reuse stable recording
identity and verify the applicable
financial contents.

Do not blindly ignore duplicate-key
conflicts.

An identical replay and a conflicting
financial record are different conditions.

---

## 38. Worker Failure Behavior

When a batch write fails, the worker:

```text
Increments write failure metrics.

Returns the corresponding RecordingError.

Terminates its ordinary worker execution.
```

The existing implementation does not
automatically retry the failed batch.

It also does not retain a durable failure
journal or disk-backed spool.

When the worker terminates, its pending
batch and remaining receiver-owned queue
contents are released.

The current recording metrics can show
that pending work no longer remains
retained.

This does not establish that the released
work was successfully persisted.

### Required improvement

Establish explicit terminal dispositions
for recording work:

```text
Committed

Abandoned

Rejected

Indeterminate

Retained for verified recovery
```

The existing processing runtime's tracked
work ownership provides useful architectural
precedent.

Do not necessarily reuse its exact mailbox
implementation if recording has different
durability requirements.

---

## 39. Failure Isolation Across Streams

The current recording worker can collect
multiple registered streams into one batch.

For example:

```text
Trade records from Source A.

Trade records from Source B.

L2 records from Source C.
```

A database constraint failure affecting
one record can reject the complete batch.

The worker then terminates.

Consequently, one invalid financial
record can affect recording of otherwise
independent Sources sharing that worker.

### Outstanding policy

Determine the appropriate recording failure
isolation boundary.

Possible approaches include:

```text
One global recording worker.

Partitioned workers.

Stream-specific admission and validation.

Separate transaction populations.
```

The appropriate design depends on actual
database throughput, resource ownership and
financial durability requirements.

Do not create one database connection or
worker per Source without measuring the
resulting workload.

---

## 40. Graceful Recording Shutdown

The current recording control exposes:

```rust
shutdown().await
```

The shutdown command instructs the worker to:

```text
Close recording input admission.

Drain accepted recording commands.

Flush remaining financial records.
```

The control receives an acknowledgment
when the worker processes the shutdown
command and closes the receiver.

The acknowledgment does not independently
certify final database commitment.

The existing source explicitly requires the
worker JoinHandle to return successfully
as well.

### Correct interpretation

```text
Shutdown acknowledged:
    Admission closure requested and processed.

Worker successfully joined:
    Remaining worker execution completed.
```

These are separate boundaries.

The normal application must eventually own
and verify both.

---

## 41. Missing Recording Shutdown Deadline

The current standalone shutdown interface
does not independently impose a complete
deadline on:

- Sending the shutdown command.
- Waiting for acknowledgment.
- Draining the queue.
- Completing a database transaction.
- Joining the worker.

For example, if the recording queue is
full and a database operation is blocked,
the shutdown command can remain waiting
for channel admission.

The future application recording owner must
establish bounded shutdown observation and
preserve truthful completion status.

A timed-out shutdown must not be reported
as a confirmed durable drain.

---

## 42. Recording Metrics

The existing RecordingMetricsSnapshot
contains:

```rust
pub struct RecordingMetricsSnapshot {
    pub available: bool,
    pub records_written_total: u64,
    pub write_failures_total: u64,
    pub pending_records: u64,
    pub last_successful_write_at_ns: Option<i64>,
}
```

Relevant implementation:

```text
engine/src/live/metrics/recording.rs
```

The metrics correctly distinguish:

```text
Confirmed committed records

Failed write attempts

Current pending records

Latest locally observed commit time
```

This is a useful existing foundation.

The committed-record counter is not increased
merely because a record entered the queue.

---

## 43. Pending Recording Reservations

The existing implementation associates each
accepted queued record with:

```rust
RecordingReservation
```

The reservation increments pending ownership
through recording admission.

Its Drop implementation releases the
pending-record count.

The worker retains the corresponding
reservations while records remain in
the pending transaction batch.

Consequently, pending accounting covers:

```text
Queued records

Records retained in the current batch

Records undergoing database execution
```

A record does not cease being pending merely
because the worker extracted it from the
ordinary command channel.

### Limitation

Dropping the reservation on worker failure
also removes the record from pending accounting.

This does not independently classify the
record as committed, abandoned or uncertain.

A zero pending-record gauge is not proof of
successful complete recording.

---

## 44. Recording Availability Limitation

The existing worker startup activates its
RecordingMetrics availability flag.

The inspected worker termination path does
not independently deactivate that flag.

The metrics structure explicitly describes
itself as a measurement component rather
than the recorder lifecycle authority.

Consequently, the available flag must not
be interpreted as a verified current
database-health or worker-readiness signal.

The production application currently
constructs a separate inactive
RecordingMetrics instance because recording
is not integrated.

### Required improvement

Establish actual recorder lifecycle
observations, for example:

```text
Disabled

Starting

Recording

Backpressured

Recovering

Failed

Stopping

Stopped
```

Keep lifecycle authority separate from
individual cumulative metrics.

---

## 45. Recording Metrics Still Required

The future recording manager should expose
additional applicable observations:

```text
Queued bytes

Current batch records

Current batch bytes

Oldest pending record age

Transaction duration

Commit throughput

Recording admission failures

Abandoned records

Indeterminate records

Recording epoch

Per-stream committed frontier

Recording lag

Recording discontinuity count

Database availability

Recovery state
```

These observations are not all currently
implemented.

They are proposed operational requirements.

The actual metric population should be
bounded and integrated with the existing
Live metrics architecture.

Avoid unnecessary high-cardinality labels.

---

## 46. RecordingCoverage Table

The first Live migration creates:

```text
live.recording_coverage
```

Its principal fields are:

```text
stream_key

log_epoch

first_offset

last_offset

verified_at
```

The primary key is:

```sql
PRIMARY KEY (
    stream_key,
    log_epoch,
    first_offset
)
```

The schema requires:

```text
Valid unsigned recording epoch.

Valid unsigned first offset.

Valid unsigned last offset.

last_offset >= first_offset.
```

The representation provides a starting point
for expressing verified recording-position
intervals.

---

## 47. Coverage Is Not Currently Maintained By The Writer

The inspected PostgresBatchWriter writes:

```text
live.trades

live.l2_updates
```

It does not write or update:

```text
live.recording_coverage
```

The existing recording worker also does not
maintain this table after successful batches.

Consequently, the table's existence does not
establish an operational recording coverage
verification mechanism.

There is no complete coverage-maintenance
contract in the inspected recording execution
path.

### Required implementation

Define:

- How recording coverage becomes verified.
- When coverage is advanced.
- How gaps are represented.
- How intervals are merged or separated.
- How ambiguous commits affect coverage.
- How coverage is invalidated.

Coverage must not advance beyond confirmed
durable financial commitment.

---

## 48. Coverage Interval Limitations

The existing coverage table stores recording
offset intervals.

It does not independently enforce that:

- Every offset inside an interval exists.
- Intervals are nonoverlapping.
- Intervals accurately represent committed data.
- The corresponding financial observations
  establish complete exchange history.

For example:

```text
First recorded offset:
    1

Last recorded offset:
    100
```

does not establish that all offsets between
1 and 100 are present.

Similarly, consecutive recording offsets
do not prove that every native trade or depth
operation was originally received.

The future coverage verifier must establish
the actual evidence supporting each recorded
interval.

---

## 49. Financial Coverage Versus Recording Coverage

This distinction is essential.

### Financial acquisition coverage

Whether the original exchange financial
observations were received or successfully
recovered.

### Recording coverage

Whether the selected accepted financial
observations were durably persisted.

Consider:

```text
Exchange Source loses native trade IDs
1001–1050.

Source resumes from 1051.

Recorder successfully writes every
subsequently accepted trade.
```

The recorder may have complete recording
coverage for its accepted publication
population.

The original exchange financial history
still contains an unresolved acquisition
discontinuity.

Conversely:

```text
Source receives every required native event.

Recorder fails to persist a batch.
```

The Source may remain financially healthy
while recording coverage becomes incomplete.

These conditions must be represented
separately.

Bootstrap will require both forms of evidence.

---

## 50. Missing Router Recording Adapter

The current recorder accepts:

```rust
RecordingEvent
```

The existing StreamRouter publishes:

```rust
RouterPublication
```

The principal Router representations include:

```text
Trades

Depth

Derived

ReplayComplete
```

A production adapter must translate the
appropriate authoritative publication
population into durable recording
representations.

This requires more than iterating through
financial records and invoking submit.

The adapter must preserve:

```text
Source authority

Original financial identity

Publication boundaries

Applicable recovery evidence

Recording identity

Financial continuity evidence

Durable recording custody
```

The normal application explicitly recognizes
that this faithful adapter is missing.

---

## 51. Trade Publication Recording Gap

The Router trade publication contains
information beyond the individual Trade
payload.

For example:

```rust
RouterPublication::Trades {
    records,
    recovered,
    integrity,
}
```

The current RecordingEvent stores only
the individual canonical event and
externally assigned durable position.

The current trade row schema does not
independently retain:

- Recovered publication classification.
- Source acquisition generation.
- Router publication identity.
- Publication record ordinal.
- Coverage-review association.
- Accepted trade integrity baseline.
- Identity-history truncation evidence.
- Financial ordering observations.

Some of this information may belong
in companion durable metadata rather
than every individual trade row.

The exact recording representation
remains an architectural decision.

Do not discard all integrity provenance
merely because the individual canonical
trade fields can already be persisted.

---

## 52. Critical Depth Recording Representation Gap

The existing authoritative Live depth
publication model distinguishes:

```rust
RouterDepthEvent::Snapshot

RouterDepthEvent::Delta

RouterDepthEvent::Invalidated
```

Each snapshot or delta carries applicable:

```text
Source acquisition generation

Book generation

Accepted native sequence baseline

Complete logical level population

Timestamp composition

Timestamp provenance
```

The existing recording representation is:

```rust
CanonicalEvent::L2LevelUpdate
```

The current database table stores one
absolute price-level operation per row.

It does not contain the complete logical
depth event representation.

### Missing information

```text
Snapshot versus delta classification

Logical depth event identity

Complete operation boundary

Book generation

Source acquisition generation

Native sequence baseline

Invalidation

Snapshot source

Recovery classification

Timestamp composition and provenance
```

This is a critical recording limitation.

The current schema cannot independently
reconstruct the full existing authoritative
Live depth publication contract.

---

## 53. Why Snapshot Boundaries Matter

Consider an existing order book:

```text
Bid 100 → 5

Bid 99  → 4
```

A replacement authoritative snapshot
contains:

```text
Bid 101 → 2

Bid 100 → 3
```

Applying these two rows as ordinary
absolute updates produces:

```text
Bid 101 → 2

Bid 100 → 3

Bid 99  → 4
```

The previous price level at 99 remains.

That is incorrect.

The replacement snapshot actually
establishes:

```text
Bid 101 → 2

Bid 100 → 3
```

The missing previous level must no longer
remain authoritative.

Without the snapshot boundary, the
recorded row population cannot reliably
distinguish complete replacement from
ordinary incremental mutation.

---

## 54. Why Atomic Delta Boundaries Matter

Consider one native logical depth delta:

```text
Delete bid 100.

Insert bid 101.

Replace ask 102.
```

All three level operations belong to
one accepted native financial observation.

The current L2 writer can persist the
three individual rows.

However, their shared logical event
boundary is not independently recorded.

The ordinary database batch configuration
can also divide individual submitted
rows across different transactions.

A downstream reader may observe an
incomplete logical operation unless
the recording architecture preserves
its complete boundary.

### Financial consequence

Reconstructing the book after each
individual row can produce intermediate
states that were never authoritative
financial observations.

This can corrupt subsequent:

- Spread calculations.
- Liquidity measurements.
- Order-flow analysis.
- Absorption detection.
- Feature generation.
- Backtesting.

The recorder must preserve complete
logical depth operations.

---

## 55. Empty Depth Events

A logical depth observation may contain
no changed price levels.

For example:

```text
Native sequence progresses.

No retained price level changes.
```

The existing authoritative financial
publication model can represent an
applicable empty delta.

An empty snapshot can also be a distinct
financial initialization operation.

The current L2 row representation cannot
independently represent a logical operation
with zero rows.

Consequently, flattening logical depth
events into individual level rows can
silently lose sequence progression and
initialization evidence.

The future recording model must preserve
logical operations even when their level
population is empty.

---

## 56. Invalidation Cannot Be Represented As Deletion

Book invalidation means:

```text
The previous retained book is no longer
authoritative.
```

It does not necessarily mean:

```text
Every exchange price level was deleted.
```

The existing recording schema contains
only absolute L2 level updates.

It does not contain an explicit book
invalidation representation.

Representing invalidation by fabricating
zero-quantity deletion rows would
change the financial meaning of the
original observation.

The future recording schema must retain
explicit invalidation and replacement
initialization boundaries.

---

## 57. Untimed Current-Book Handoff

The existing internal Source initialization
mechanism can publish:

```text
CurrentBookHandoff
```

This is a transfer of an already
authoritative retained book.

It is not necessarily a new native
exchange snapshot.

It intentionally has no invented native
event timestamp.

The current L2 recording representation
requires:

```sql
event_timestamp_ns BIGINT NOT NULL
```

The current CanonicalEvent envelope
also requires a signed event timestamp.

Consequently, a faithful direct recording
of every Router depth publication cannot
be achieved merely by constructing
ordinary L2LevelUpdate rows.

### Required decision

Internal initialization handoffs should
be distinguished from actual recorded
financial history.

The recorder may need to exclude them
from ordinary market observation recording
or preserve them through a separate
initialization representation.

Do not fabricate a native timestamp
to satisfy the existing column requirement.

---

## 58. Accepted State History Versus Native Observation History

This decision is especially important
before recording implementation continues.

### Accepted state history

Records authoritative Source publications
after financial integrity processing.

It can include:

```text
Accepted trades

Accepted depth snapshots

Accepted depth deltas

Invalidations

Recovered current book states
```

### Native observation history

Records original normalized native
observations and their financial
message boundaries.

It may preserve additional information
that is transformed or suppressed during
authoritative Source processing.

For example, REST depth recovery can
combine:

```text
REST snapshot

Buffered delta A

Buffered delta B

Buffered delta C
```

into one reconstructed authoritative
snapshot.

The reconstructed snapshot is sufficient
to establish current book state.

It does not reproduce all intermediate
native book evolution.

### Outstanding decision

MarketForge must explicitly establish
which recording product is required.

It may require one or both of these
representations.

Do not describe an accepted reconstructed
state history as complete native exchange
history unless the corresponding evidence
actually exists.

---

## 59. Proposed Logical Depth Storage Model

The following is an architectural proposal,
not the current database schema.

A reconstructable recording representation
could separate:

```text
Logical depth events

Associated price-level rows
```

Conceptually:

```text
Recorded depth event
├── Durable event identity
├── Source and recording identity
├── Snapshot/delta/invalidation kind
├── Acquisition generation
├── Book generation
├── Native sequence evidence
├── Timestamp provenance
├── Recovery metadata
└── Declared level population

Associated level records
├── Event identity
├── Level ordinal
├── Book side
├── Native price
├── Base quantity
├── Quote quantity
├── Contract quantity
└── Order count
```

A logical depth event can exist even when
its level population is empty.

The event metadata and complete applicable
level population must cross the durable
commitment boundary coherently.

### Architectural advantage

This follows the logical financial event
boundaries already present in:

```text
Live depth integrity

Router depth publication

Historical depth reconstruction
```

The final SQL table names, primary keys,
partitioning and storage layout remain
undecided.

---

## 60. Recording Custody Versus Ordinary Router Subscription

An ordinary Router subscription has a
volatile delivery contract.

The existing Router can:

- Reject consumer queue admission.
- Terminate slow consumers.
- Discard queued publications.
- Revoke producer authority.
- Cancel undelivered work during shutdown.

Consequently, an ordinary recording
subscription cannot independently guarantee
that every accepted financial publication
becomes durably recorded.

### Example

```text
Source accepts financial observation.

Router accepts publication.

Recorder subscription queue fills.

Recorder subscription fails.

Queued publications are discarded.
```

The Source may have successfully acquired
and published the financial observation.

The recorder did not persist it.

### Required recording contract

Establish an explicit durable recording
custody boundary.

Recording failure must become observable
recording discontinuity rather than silent
financial loss.

---

## 61. Recording Failure Policy

The future recording architecture must
establish what happens when PostgreSQL
cannot accept financial data.

There are several possible policies.

### Strict recording

Financial publication cannot continue
unless the required recording custody
is established.

This can protect a strong recording
guarantee but can also propagate database
failure into Live acquisition.

### Independent recording

Live financial execution can continue
when recording fails.

Recording coverage becomes explicitly
incomplete.

### Durable buffered recording

A bounded persistent intermediate
representation retains accepted recording
work while PostgreSQL is unavailable.

This requires additional durable storage,
retention and recovery ownership.

### Outstanding decision

The existing implementation does not
establish a complete production policy.

The appropriate policy must be selected
explicitly.

Do not accidentally implement strict
recording by awaiting a full recorder
queue inside the Source actor.

Do not accidentally implement best-effort
recording while claiming complete durable
history.

---

## 62. Source Versus Derived Recording

The current PostgreSQL registration schema
is instrument-backed.

Source definitions have recording keys.

Derived definitions do not currently have
their own recording registrations.

The current recorder accepts:

```text
Canonical trade

Canonical L2 level update
```

It does not accept the complete DerivedEvent
representation.

Consequently, the current architecture is
primarily oriented toward Source recording.

### Recommended initial scope

Complete reliable Source recording before
introducing general durable Derived
publication storage.

Source recordings can support later
recomputation of compatible financial
operations.

However, exact recomputation also requires
compatible ordering, valuation and
specification contracts.

Recording actual Derived valuations may
eventually require additional durable
provenance.

That remains a separate architectural
decision.

---

## 63. Recording Demand Ownership

The existing DemandRegistry supports:

```rust
DemandOwner::Recording {
    recorder_id,
}
```

This establishes an existing integration
point for recording-driven activation.

For example:

```text
OnDemand Source has no external consumer.

Recording policy requires this Source.

Recorder establishes independent demand.

Source becomes required.
```

However, this variant does not independently
establish operational recording.

The production recording owner must
coordinate:

- Recording configuration.
- Authorized Source registration.
- Demand acquisition.
- Subscription/custody establishment.
- Recording readiness.
- Recording shutdown.
- Demand release.

A recording owner must not disappear
while leaving its Source demand retained
indefinitely.

---

## 64. Instrument Specification Provenance

As established in Document 12, Source
definitions retain instrument economic
metadata.

The current recording row schema references
the registered instrument through
`stream_key`.

It does not independently retain a
versioned instrument specification
reference.

Consider:

```text
Recording begins with:

Contract multiplier:
    0.01 BTC

Instrument specification later changes:

Contract multiplier:
    0.001 BTC
```

Previously recorded canonical quantities
must retain their original financial
meaning.

A later exporter must not reinterpret
historical contract observations using
only the current catalogue specification.

### Required contract

Preserve the applicable economic
specification provenance.

This may involve versioned specification
identity or recording-epoch metadata.

The exact representation remains
undecided.

---

## 65. Timestamp Provenance

The current recording tables retain:

```text
event_timestamp_ns

system_timestamp_ns
```

This is a useful initial representation.

However, previous reviews identified that:

- Canonical Live system timestamps can
  remain unavailable.
- Source processing receipt differs
  from original socket reception.
- REST snapshot fallback time can be
  captured at completion handling.
- Reconstructed depth operations carry
  timestamp composition and provenance.

The recording schema must preserve the
actual meaning of its timestamps.

Do not record a local completion timestamp
as an exchange event timestamp.

Do not fabricate unavailable timestamp
precision.

Future recording export must preserve
the corresponding time semantics.

---

## 66. Recording Storage And Retrieval Performance

The current schema contains ordinary
PostgreSQL tables with recording-position
primary keys.

The inspected initial Live migration
does not define:

- Time-based table partitioning.
- Dedicated event-timestamp indexes.
- Recording retention policies.
- Automatic partition lifecycle.
- Historical export indexes.

A recording-position primary key is
valuable for ordered position retrieval.

However, Bootstrap and research workflows
may also request financial data by time
interval.

For example:

```text
BTCUSDT trades between 10:00 and 11:00.

Depth initialization before 10:00.

All committed operations through a
stable recording frontier.
```

The actual retrieval workload should
determine appropriate indexes and
partitioning.

Do not prematurely select a complex
database storage extension without
representative measurement.

---

## 67. Recording Resource Management

The existing recorder has local limits
for queue count and batch size.

The future resource model must account
for the complete recording workload.

Applicable resource categories include:

```text
Retained financial payload memory

Recording admission capacity

Transaction batch memory

Database connections

SQL execution concurrency

Disk write pressure

PostgreSQL WAL generation

Database storage growth

Recording export workloads
```

The existing PostgreSQL connection pool
provides local connection ownership.

It does not establish a complete recording
resource reservation.

The future Live Resource Manager should
coordinate these resources.

It should not replace PostgreSQL
transaction semantics or introduce a
competing database owner.

---

## 68. Recording Retention

The current recording subsystem does not
establish an operational retention policy.

Recorded financial populations can
potentially grow continuously.

The future retention contract must
consider:

- Available database storage.
- Required research history.
- Recording coverage.
- Committed exports.
- Active Bootstrap readers.
- Required order-book initialization
  context.
- Durable export confirmation.

### Important requirement

Retention must not delete financial
records required by an active Bootstrap
session or an unfinished export.

Deleting a persistent stream definition
must also remain distinct from deleting
its recorded financial history.

Retention is a separate explicit
maintenance operation.

---

## 69. Relationship With Bootstrap

Bootstrap will require reliable recent
recorded Live history.

The intended preparation inputs include:

```text
Historical Pipeline output

Committed PostgreSQL recording population

Applicable recent in-memory Live tail
```

The current recording subsystem must
eventually provide Bootstrap with:

```text
Authoritative recorded Source identity

Stable committed recording position

Financial event boundaries

Applicable acquisition generations

Financial coverage evidence

Recording coverage evidence

Instrument specification provenance

Compatible timestamp representation
```

Without these contracts, Bootstrap cannot
reliably determine which recorded
observations are complete, reconstructable
and compatible.

---

## 70. Stable Committed Export Boundary

Future PostgreSQL export must establish
a finite committed boundary.

Consider:

```text
Live continuously records events.

Bootstrap requests recent recorded history.
```

The exporter cannot simply treat the
current maximum observed event timestamp
as proof of the complete committed
population.

It needs an authoritative position
boundary associated with confirmed
recording commitment.

Conceptually:

```text
Recording stream 42

Recording epoch 7

Committed through offset 150000

Export only authorized committed population
through that boundary.
```

The boundary must respect complete
logical depth operations.

It must also preserve applicable gaps
and coverage evidence.

The existing recording subsystem does
not yet expose this committed-frontier
contract.

---

## 71. PostgreSQL-To-Parquet Export

The inspected recording module does not
contain a complete recording export
implementation.

The future export operation must preserve:

- Exact financial values.
- Optional quantity representations.
- Original financial identities.
- Durable recording positions.
- Logical depth operation boundaries.
- Snapshot and invalidation semantics.
- Timestamp provenance.
- Coverage evidence.

The resulting Parquet representation must
be compatible with the applicable
Historical financial reconstruction and
Bootstrap reconciliation contracts.

Do not create a separate independent
financial identity system for recording
exports.

The previously planned Bootstrap
architecture will consume this durable
recording foundation after Live recording
is completed.

---

## 72. Existing Worker Verification

The recording worker contains unit tests
including:

```text
default_batch_limits_are_positive

smaller_runtime_batches_are_valid

batch_delay_preserves_millisecond_units
```

The recording control contains tests
including:

```text
rejects_invalid_runtime_settings

accepts_runtime_batch_changes

disabled_control_rejects_events_before_queueing
```

These provide basic configuration and
admission verification.

They do not independently establish
complete production recording lifecycle
correctness.

The writer-injection interface provides
an existing foundation for extending
deterministic worker verification.

---

## 73. Existing PostgreSQL Recording Verification

The principal actual database tests reside
within:

```text
engine/src/live/recording/writer.rs
```

The inspected tests are:

```text
postgres_trade_roundtrip_preserves_exact_values

postgres_l2_preserves_zero_and_null

postgres_failed_batch_rolls_back_every_record

postgres_duplicate_identity_is_rejected
```

These tests are explicitly ignored
unless executed with an appropriate
isolated PostgreSQL test database.

They establish intended verification
for:

- Exact canonical decimal storage.
- Unsigned recording positions.
- Optional financial quantities.
- L2 deletion representation.
- Transaction rollback.
- Duplicate durable identity rejection.

No fresh execution results were obtained.

---

## 74. Required Deterministic Recording Tests

The existing writer seam should be used
to verify the worker independently of
an actual PostgreSQL server.

Required scenarios include:

```text
Queue admission does not count as commitment.

Batch-size-triggered flushing.

Timer-triggered flushing.

Configuration changes during active batching.

Recording disabled while admission is waiting.

Worker failure with queued work.

Incomplete writer confirmation.

Commit uncertainty classification.

Shutdown during an outstanding transaction.

Shutdown acknowledgment versus final commitment.

Bounded retained recording bytes.

Slow database backpressure.

Explicit recording work disposition.
```

These scenarios should extend the
existing recording infrastructure.

Do not create an unrelated testing
framework merely to exercise the worker.

---

## 75. Required Actual PostgreSQL Verification

The production database writer should be
verified against an explicitly authorized
testing database.

The verification should cover:

```text
Trade identity and economic binding.

Supported canonical trade sides.

Zero and NULL financial quantity semantics.

Stable recording identity allocation.

Concurrent recording ownership.

Complete batch commitment.

Duplicate identical retry.

Conflicting duplicate identity.

Ambiguous transaction outcome resolution.

Complete logical depth event persistence.

Empty depth operation persistence.

Snapshot replacement reconstruction.

Invalidation persistence.

Coverage interval verification.

Committed-frontier restoration.

Process restart.

Retention-safe export.
```

The schema and writer must be exercised
together.

A successful unit test of a mock writer
does not establish PostgreSQL financial
recording correctness.

---

## 76. Required Production Recording Integration Test

The most important future verification
must exercise the actual production Live
execution path.

Conceptually:

```text
Start Live application
          ↓
Restore registered Source
          ↓
Acquire controlled native messages
          ↓
Normalize financial observations
          ↓
Establish Source integrity
          ↓
Admit authorized Router publications
          ↓
Transfer recording custody
          ↓
Commit PostgreSQL recording
          ↓
Read committed recording
          ↓
Reconstruct financial population
          ↓
Compare with authoritative Source evidence
```

The test must not independently construct
arbitrary RecordingEvents and treat that
as complete production recording integration.

The standalone writer tests remain valuable,
but the actual Source-to-recording boundary
requires its own verification.

---

## 77. Required Real Exchange Verification

After deterministic and database integration
verification, representative actual exchange
recording workloads should be exercised.

The verification population should include:

```text
Trades

L2 snapshots

L2 deltas

Spot instruments

Linear derivatives

Inverse derivatives

High-rate financial Sources

Quiet financial Sources

Reconnects

Trade recovery

Depth recovery

Recording interruption

Database pressure
```

The verification must establish:

- Recorded financial identity.
- Actual recording throughput.
- Retained queue pressure.
- Recording lag.
- Snapshot reconstructability.
- Logical operation atomicity.
- Truthful coverage.
- Durable restart behavior.

Do not claim complete Live recording
readiness solely from controlled synthetic
database inserts.

---

## 78. Performance Verification

The future recording implementation should
measure representative:

```text
Canonical trade records per second

Logical depth events per second

Depth level rows per second

Database transaction throughput

Batch duration

Queue admission latency

Recording commit latency

Recording lag

Database CPU usage

PostgreSQL WAL generation

Database storage growth

Export throughput
```

These are different measurement units.

For example:

```text
1000 logical depth messages per second
```

can represent substantially more individual
price-level rows per second.

The recorder's capacity must be evaluated
against the actual row and logical event
populations.

No throughput target is established by
this source inspection.

---

## 79. Current Implementation Status

These classifications describe inspected
implementation rather than freshly executed
verification.

| Capability | Current status |
|---|---|
| Persistent Source recording registration | Implemented |
| Trade recording table | Implemented |
| Individual L2 recording table | Implemented |
| Recording coverage table | Implemented |
| Canonical RecordingEvent representation | Implemented |
| Externally assigned recording identity | Implemented |
| Durable recording identity allocator | Missing |
| Recording epoch lifecycle | Missing |
| Bounded recording command queue | Implemented |
| Asynchronous recording control | Implemented |
| Pending record accounting | Implemented |
| Batch size flushing | Implemented |
| Batch delay flushing | Implemented |
| Dynamic standalone recorder configuration | Implemented |
| Abstract batch writer | Implemented |
| PostgreSQL transactional writer | Implemented |
| Exact canonical decimal persistence | Implemented |
| Unsigned position representation | Implemented |
| Zero versus NULL quantity preservation | Implemented |
| Complete canonical trade-side compatibility | Contains inconsistency |
| Recording stream identity validation | Incomplete |
| Duplicate recording position rejection | Implemented |
| Idempotent recording retry | Missing |
| Ambiguous commitment resolution | Missing |
| Per-stream committed frontier | Missing |
| Logical depth event storage | Missing |
| Snapshot/delta boundary persistence | Missing |
| Book invalidation persistence | Missing |
| Empty depth event persistence | Missing |
| Complete recording provenance | Missing |
| Operational coverage maintenance | Missing in inspected writer/worker |
| Recording failure journal | Missing |
| Recording work disposition accounting | Incomplete |
| Automatic recording recovery | Missing |
| Graceful standalone recorder shutdown | Implemented |
| Bounded production recording shutdown | Missing |
| Recording metrics | Partially implemented |
| Router recording adapter | Missing |
| Automatic recording demand ownership | Missing |
| Production recording integration | Explicitly unsupported |
| Bulk database insertion | Not implemented |
| Recording retention management | Missing |
| PostgreSQL-to-Parquet recording export | Missing |
| Bootstrap recording integration | Deferred |

---

## 80. Recommended Implementation Order

The existing recording writer and worker
should be preserved where compatible with
the final recording contract.

The following implementation order is
recommended.

### Phase 1 — Financial Recording Contract

Establish the intended recorded financial
product.

Resolve:

```text
Accepted state history versus native
observation history.

Source recording versus Derived recording.

Strict versus independent recording failure
policy.

Required financial integrity provenance.

Internal initialization handoff treatment.
```

Do not begin production integration before
these financial boundaries are established.

### Phase 2 — Recording Schema

Complete the durable representation of:

```text
Canonical trades

Logical depth events

Associated depth levels

Snapshot and delta boundaries

Invalidation

Recording epoch metadata

Committed positions

Financial coverage

Recording coverage

Instrument specification provenance
```

Add new migrations rather than rewriting
already-applied migration history.

Correct the confirmed trade-side and
registration-binding inconsistencies.

### Phase 3 — Durable Recording Identity

Implement the authoritative allocator.

Establish recording ownership, epoch
lifecycle, stable positions and
restart behavior.

### Phase 4 — Transactional Persistence

Extend the existing batch writer to
preserve complete logical financial
operations.

Establish:

```text
Commit confirmation

Idempotent retry

Conflicting identity rejection

Ambiguous commitment resolution

Committed-frontier advancement
```

### Phase 5 — Recording Worker Hardening

Complete:

```text
Byte accounting

Work dispositions

Transaction deadlines

Bounded retry

Failure isolation

Lifecycle supervision

Bounded shutdown

Operational metrics
```

Preserve existing useful queue and
writer abstractions.

### Phase 6 — Router And Application Integration

Establish the authoritative recording
custody boundary.

Connect recording demand, Source identity,
Router publication and application
lifecycle.

Only then permit operational:

```toml
[recording]
enabled = true
```

### Phase 7 — Production Verification

Verify actual Source-to-PostgreSQL
execution using deterministic and
representative real financial workloads.

Measure sustained recording throughput
and resource usage.

### Phase 8 — Export And Retention

Establish stable committed export
boundaries and compatible Parquet
representations.

Implement explicit retention ownership.

### Phase 9 — Bootstrap Readiness

Verify that recorded Live populations
can participate in the planned
Historical/Live reconciliation and
initialization contracts.

Do not begin general Bootstrap execution
against an unverified recording foundation.

---

## 81. Inspection Limitations

This document is based on source inspection
of the specified GitHub repository revision.

No PostgreSQL database was contacted.

No actual financial recording transaction
was executed.

No recording migrations were applied.

No real exchange financial observations
were recorded.

No recorder failure scenario was reproduced.

No recording throughput benchmark was
performed.

The confirmed recording schema limitations,
trade-side inconsistency, missing binding
validation and incomplete production
integration are grounded in the inspected
implementation.

The proposed logical depth storage model,
recording failure policy, durable identity
allocation and retention architecture
remain outstanding design decisions.

---

## 82. Architectural Conclusion

MarketForge already contains a useful
initial financial recording infrastructure.

The implemented foundation is:

```text
Registered instrument-backed stream
                ↓
Canonical RecordingEvent
                ↓
Bounded asynchronous admission
                ↓
Batch collection
                ↓
PostgreSQL transaction
                ↓
Confirmed recording metrics
```

However, the complete required financial
recording architecture is not yet operational.

The principal missing responsibilities are:

```text
Faithful financial publication representation

Durable recording identity

Logical depth event persistence

Recording custody

Commit uncertainty resolution

Recording coverage

Production lifecycle integration

Stable committed export
```

These responsibilities must be completed
before automatic recording can become
a trustworthy foundation for Bootstrap.

Preserve the existing instrument catalogue.

Preserve persistent Source registration.

Preserve exact native financial values.

Preserve logical financial event boundaries.

Preserve the distinction between native
acquisition coverage and durable recording
coverage.

Do not confuse queue admission with commitment.

Do not confuse a reconstructed current book
with complete historical depth evolution.

Do not confuse the existence of PostgreSQL
tables with an operational recording system.

Complete and verify recording before
building dependent historical initialization
mechanisms.
