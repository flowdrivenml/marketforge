# 04 — Segmented Stream Buffer

## 1. Status

Status: Architectural reference — deferred implementation.

This document describes the temporary segmented financial data
buffer required to support potentially long-running Bootstrap
sessions.

Implementation must begin after Live PostgreSQL recording has
been implemented, verified and exercised using actual financial
market data.

The actual Live publication, recording and resource ownership
contracts must remain authoritative.

---

## 2. Objective

Allow MarketForge Live to continuously retain financial observations
required by active Bootstrap sessions without accumulating an
unbounded amount of data in memory.

Newly accepted financial observations are temporarily buffered
in memory and periodically materialized into immutable Parquet
segments.

These segments remain available while Bootstrap prepares the
initial historical dataset and while downstream components consume
their initialization history.

The segmented buffer must support:

- Long-running historical preparation.
- Large financial workloads.
- Incremental catch-up.
- Multiple downstream consumers.
- Independent consumer processing speeds.
- Bounded memory consumption.
- Bounded disk consumption.
- Explicit delivery continuity.
- Coordinated transition into continuous Live execution.

This mechanism is not a replacement for permanent PostgreSQL
recording.

---

## 3. Architectural Ownership

MarketForge Live owns the complete segmented buffer lifecycle.

```text
MarketForge Live
├── StreamRouter
├── Processing runtime
├── PostgreSQL recorder
└── Bootstrap infrastructure
    └── Segment Manager
        ├── Memory buffering
        ├── Flush coordination
        ├── Parquet serialization
        ├── Segment commitment
        ├── Segment inventory
        ├── Consumer ownership
        ├── Retention
        └── Cleanup
```

The standalone Bootstrap executable does not own segment production.

Bootstrap receives references to existing committed segments.

It may incorporate compatible segments into its initialization
publication inventory without rewriting their contents.

### Responsibility separation

| Responsibility | Owner |
|---|---|
| Financial publication | Live |
| Temporary buffering | Live Segment Manager |
| Parquet serialization | Live Segment Manager |
| Segment naming | Live Segment Manager |
| Segment commitment | Live Segment Manager |
| Authoritative segment inventory | Live Segment Manager |
| Segment notifications | Live |
| Preparation artifact organization | Bootstrap |
| Preparation result reporting | Bootstrap |
| Consumer acknowledgments | Live |
| Segment retention and deletion | Live |
| Final handoff | Live |

Do not introduce another standalone executable for segment
production.

---

## 4. Relationship With PostgreSQL Recording

Permanent PostgreSQL recording and temporary Parquet segmentation
serve different purposes.

```text
Accepted Live publications
             │
             ├── PostgreSQL recorder
             │       └── Durable recent financial history
             │
             └── Segment Manager
                     └── Temporary Bootstrap catch-up
```

### PostgreSQL recording

Provides durable recent financial history that may not yet be
available from Historical providers.

Its lifecycle is independent of individual Bootstrap sessions.

### Temporary segments

Provide efficient disk-backed delivery of observations accumulating
during active Bootstrap sessions.

Their lifecycle depends on the applicable initialization and
consumer requirements.

Completing a Bootstrap session must not stop permanent recording.

Do not automatically materialize every PostgreSQL recording into
temporary Parquet segments when no consumer requires them.

---

## 5. Segment Production Activation

Temporary segmentation should normally be activated only when
required by an authorized Bootstrap session.

Conceptually:

```text
Bootstrap request
        │
        ▼
Live resolves required streams
        │
        ▼
Acquire required stream demand
        │
        ▼
Establish recording protection
        │
        ▼
Establish segment capture boundary
        │
        ▼
Activate temporary segmentation
        │
        ▼
Start Bootstrap preparation
```

Segment capture must begin early enough to protect the observations
that will be required after initial Historical preparation.

Do not begin segmentation only after Bootstrap has finished.

Historical preparation may already have taken hours by that point.

### 5.1 Initial Capture Boundary

The initial segment capture boundary must be coordinated with the
applicable PostgreSQL export boundary.

For example:

```text
PostgreSQL committed history
[──────────────────────────────]

Temporary segment capture
                        [─────────────────────────────►]
```

An intentional overlap may exist.

The architecture must ensure that observations between the initial
recorded history and temporary segment capture remain available.

Starting a segment writer does not independently establish that
the recorder has committed every preceding observation.

The initial boundary must use authoritative recording and
publication position evidence.

### 5.2 Shared Source Acquisition

Activating segmentation must not require a new exchange connection
when the required Source is already running.

Reuse existing Source demand and Router publication infrastructure.

---

## 6. Segmentation Scope

Live may eventually contain numerous processing stages.

```text
Source
   ↓
Merge
   ↓
Convert
   ↓
Spectra
   ↓
Feature engineering
   ↓
ML inference
```

Temporary segmentation must not automatically duplicate every
publication from every processing stage.

The Bootstrap Manager determines which stream boundaries require
temporary retention.

### 6.1 Canonical Source Segments

Canonical Source segments preserve accepted financial observations
before additional Derived processing.

Advantages include:

- Reuse across multiple financial configurations.
- Preservation of original market observations.
- Compatibility with different downstream operations.
- Reduced duplication of equivalent financial history.

### 6.2 Derived Segments

Selected Derived outputs may also be segmented where useful.

For example:

```text
Source A ─────┐
              ├── Merge ─── Convert ─── Temporary segments
Source B ─────┘
```

This may avoid repeating expensive financial transformations
during consumer initialization.

However, Derived segments are reusable only when their:

- Financial representation.
- Processing configuration.
- Runtime generation.
- Original provenance.
- Output ordering.
- Processing-state boundary.

are compatible with the prepared initialization history.

Do not concatenate canonical Source segments directly onto
converted or otherwise transformed financial publications.

### 6.3 Initial Implementation

The initial implementation must target the existing verified
Source, Merge and Convert capabilities.

Spectra, feature engineering and ML are future extensions.

Do not implement those processing operations as part of segmented
buffer development.

The Segment Manager should remain sufficiently independent of
financial operation implementation to support compatible future
publication types.

---

## 7. Segment Manager

Introduce a reusable segmentation capability within the existing
Live infrastructure.

Conceptually:

```text
SegmentManager
├── Stream segment writers
├── Bounded memory buffers
├── Flush policies
├── Segment identity allocation
├── Asynchronous serialization
├── Commit coordination
├── Ordered segment inventories
├── Consumer position tracking
├── Resource accounting
└── Retention management
```

The Segment Manager must not become another financial processing
engine.

Its responsibility is to retain already accepted observations
without changing their financial meaning.

Do not duplicate:

- Exchange normalization.
- Trade integrity processing.
- Depth reconstruction.
- Trade recovery.
- Merge.
- Convert.
- Stream lifecycle management.
- Router publication authority.

Reuse existing Live infrastructure and shared Parquet storage
components wherever appropriate.

---

## 8. Publication Capture

The Segment Manager should receive accepted publications through
an appropriate existing Live publication boundary.

Conceptually:

```text
StreamRouter
     │
     ├── Existing consumers
     │
     ├── Existing processing components
     │
     └── Temporary segmentation
```

The segment capture path must preserve the complete financial
representation required for subsequent initialization.

For depth, this may include:

- Full authoritative snapshots.
- Incremental updates.
- Atomic depth event boundaries.
- Book invalidations.
- Source and book generations.
- Native sequence metadata.
- Existing financial integrity evidence.

Do not use an external projection that deliberately omits required
financial state as the authoritative segment input.

The existing streaming protocol's snapshot omission behavior must
not cause incomplete recorded depth history.

### 8.1 Accepted Publications

Capture publications that have crossed their applicable financial
acceptance boundary.

Do not record a calculated but rejected publication as successfully
accepted financial output.

Preserve the distinction between:

```text
Calculated
Accepted by Router
Accepted by Segment Manager
Committed to disk
Consumed by component
```

These are separate ownership and delivery states.

### 8.2 Original Financial Evidence

Already accepted Live observations should carry their existing
financial integrity and processing evidence.

The Segment Manager must preserve that evidence without repeating
the complete financial validation process.

An accepted publication may still carry explicit unverified
coverage or other integrity limitations.

Do not remove those limitations during serialization.

---

## 9. Bounded Memory Buffer

Each applicable segment writer retains newly accepted financial
observations in a bounded memory buffer.

```text
Incoming publications
         │
         ▼
Memory buffer
         │
         ├── Publication A
         ├── Publication B
         └── Publication C
```

When a configured threshold is reached, the current buffer is
sealed for serialization.

Subsequent publications may enter another bounded buffer while
the sealed batch is written.

```text
Active buffer
      │
      ▼
Sealed buffer ──────► Parquet writer
      │
      ▼
New active buffer
```

The memory budget must include all retained financial payloads,
not only the currently active buffer.

Account for:

- Active buffers.
- Sealed buffers.
- Pending serialization work.
- In-flight Parquet writes.
- Retained publication references.
- Intermediate Arrow representations.
- Pending commit operations.

Do not allow slow disk serialization to create an unbounded queue
of sealed buffers.

---

## 10. Flush Thresholds

Segment production should support configurable flush conditions.

Conceptually:

| Threshold | Purpose |
|---|---|
| Maximum buffered bytes | Bound memory consumption |
| Maximum buffered events | Bound segment population |
| Maximum buffer age | Flush low-volume streams |
| Maximum segment size | Bound physical file size |
| Explicit flush request | Establish a coordination boundary |
| Handoff barrier | Finalize required catch-up observations |
| Controlled shutdown | Finalize applicable pending data |

An illustrative configuration could be:

```toml
[bootstrap.segments]
max_buffer_bytes = 67108864
max_buffer_events = 100000
flush_interval_ms = 5000
max_disk_bytes = 21474836480
```

These values and configuration names are illustrative.

They are not established production defaults.

Actual limits must be determined using recorded financial
workloads and resource measurements.

### 10.1 Multiple Conditions

A segment may be sealed whenever any applicable flush condition
is reached.

Do not require all thresholds to be satisfied simultaneously.

### 10.2 Logical Financial Boundaries

A flush threshold must not cause an atomic financial publication
to be divided into independently applicable partial events.

For example, a complete depth snapshot must not become visible as
a partially initialized book.

Physical segmentation must preserve logical financial boundaries.

Where a single publication exceeds the supported limits, handle
it explicitly according to the established resource contract.

Do not silently truncate it.

### 10.3 Time-Based Flushing

Use an appropriate monotonic elapsed-time mechanism for
time-based flushing.

A quiet stream must not require new financial observations
before its existing buffered data can be committed.

Do not create artificial market events to trigger segment
production.

---

## 11. Asynchronous Serialization

Parquet serialization must not unnecessarily block latency-sensitive
Live execution.

Conceptually:

```text
Live acquisition and processing
             │
             ▼
Bounded segment admission
             │
             ▼
Dedicated or appropriately managed serialization work
             │
             ▼
Committed segment
```

Reuse existing execution infrastructure where appropriate.

The actual serialization implementation must account for:

- CPU usage.
- Memory usage.
- Disk bandwidth.
- Compression overhead.
- Open files.
- Pending writes.
- Commit latency.

Live acquisition must not perform an unbounded synchronous
Parquet write directly inside its financial publication path.

Do not introduce an unlimited number of background serialization
tasks.

Segment production must remain observable and resource-bounded.

---

## 12. Segment Identity

Each committed segment must have an explicit identity.

Conceptually, the identity may include:

```text
Stream identity
Capture identity
Runtime generation
Segment ordinal
First included position
Last included position
```

The segment ordinal identifies a physical storage unit.

It is not automatically equivalent to:

- Native trade identity.
- Native sequence.
- Router publication sequence.
- PostgreSQL event offset.
- Historical event ordinal.
- Consumer acknowledgment position.

Preserve the distinctions between these identities.

### 12.1 Publication Positions

Every segment must identify the actual financial publication
range that it contains.

For example:

```text
Segment 001: positions 1–100000
Segment 002: positions 100001–200000
Segment 003: positions 200001–300000
```

The example assumes contiguous positions within an applicable
position domain.

The actual position contract must follow the verified Live and
recording implementation.

Do not introduce a separate counter that hides missing original
publications.

### 12.2 Generation Changes

A runtime generation or recording epoch change must remain
explicit.

Do not concatenate positions across incompatible generations
merely because their segment ordinals are consecutive.

A segment may contain multiple book generations or other financial
control transitions only where its representation preserves the
complete required semantics.

---

## 13. Physical File Organization

Temporary segment files should reside within a managed storage
area owned by Live.

An illustrative structure is:

```text
data/.live/bootstrap/
├── sessions/
│   └── <session-id>/
│       ├── session.json
│       └── preparation-result.json
└── segments/
    └── <capture-id>/
        ├── manifest.json
        ├── segment-000000.parquet
        ├── segment-000001.parquet
        └── segment-000002.parquet
```

This structure deliberately separates session metadata from
segment storage.

It allows compatible consumers to reference the same segments
where sharing is supported.

For the initial implementation, session-specific segment
directories may be sufficient.

Do not introduce complex shared-storage infrastructure without
a demonstrated requirement.

### 13.1 Filename Allocation

Live allocates segment filenames.

Bootstrap must not independently allocate names for Live-owned
segments.

Physical filenames should remain stable once committed.

Do not rename previously committed files to reflect a consumer's
current catch-up progress.

### 13.2 Authoritative Ordering

The order of filenames alone must not establish financial
publication order.

Use the authoritative segment inventory and financial position
metadata.

Do not discover catch-up history merely by sorting every file
found in a directory.

---

## 14. Atomic Segment Commitment

A segment must become available only after its financial payload
and required metadata have been successfully written.

Conceptually:

```text
segment-000042.parquet.tmp
            │
            ▼
Write financial payload
            │
            ▼
Finalize Parquet writer
            │
            ▼
Establish physical integrity evidence
            │
            ▼
Commit final segment file
            │
            ▼
Commit authoritative inventory entry
            │
            ▼
Notify Bootstrap
```

A consumer must never be instructed to read an unfinished segment.

### 14.1 Immutable Files

Once committed, a segment's financial contents must remain
immutable.

Do not append additional observations to an already committed
segment.

Create a subsequent segment instead.

### 14.2 Inventory Commitment

A physically complete file that has not yet been committed to
the authoritative inventory must not be treated as an available
segment.

The implementation must account for interruption between:

- Temporary file creation.
- File finalization.
- Final filename commitment.
- Inventory commitment.
- Consumer notification.

Unreferenced or incomplete files must remain distinguishable from
successfully committed segments.

### 14.3 Crash Durability

Atomic file visibility and crash durability are different guarantees.

If segment recovery across process or system failure is supported,
establish the required file synchronization and inventory recovery
contract explicitly.

Do not claim crash-durable segment availability solely because
a file was renamed atomically.

Cross-process restart recovery remains a deferred architectural
decision.

---

## 15. Segment Metadata

Every committed segment must contain or reference sufficient
metadata to establish its actual contents.

An illustrative inventory entry is:

```json
{
  "segment_id": 42,
  "capture_id": "capture-001",
  "stream_id": "binance_btc_trades",
  "runtime_generation": 7,
  "path": "segment-000042.parquet",
  "schema_version": 1,
  "positions": {
    "domain": "recording",
    "epoch": 3,
    "first_offset": 100001,
    "last_offset": 150000
  },
  "statistics": {
    "events": 50000,
    "physical_rows": 50000,
    "bytes": 8388608
  },
  "integrity": {
    "physical_status": "verified",
    "financial_evidence": "preserved"
  },
  "status": "committed"
}
```

The schema is illustrative.

Do not finalize it before inspecting the completed recording
and Live publication contracts.

Required metadata should identify applicable:

- Financial stream.
- Capture identity.
- Runtime generation.
- Segment identity.
- Physical artifact location.
- Financial schema.
- First and last included positions.
- Logical event population.
- Physical row population.
- Stored byte size.
- Existing integrity evidence.
- Physical integrity evidence.

Where a segment uses a Router publication position rather than
a durable recording position, identify that domain explicitly.

Do not describe a process-local Router position as durable.

---

## 16. Financial Representation

The segmented buffer should reuse existing MarketForge financial
publication representations wherever possible.

For native trades, preserve:

- Original instrument identity.
- Original trade identity.
- Event and system timestamps.
- Exact price.
- Exact quantities.
- Aggressor side.
- Native sequence.
- Applicable optional financial fields.

For depth, preserve:

- Original Source identity.
- Snapshot boundaries.
- Incremental update boundaries.
- Native price-level identities.
- Native quantities.
- Level deletions.
- Book generations.
- Source generations.
- Invalidations.
- Applicable coverage evidence.

For Derived publications, preserve:

- Original Source provenance.
- Derived stream identity.
- Immediate upstream identity.
- Processing configuration identity.
- Financial ordering information.
- Existing valuations.
- Conversion reference evidence.
- Applicable integrity observations.

Do not perform new financial transformations during segmentation.

The Segment Manager serializes accepted publications.

It does not reinterpret their financial meaning.

### 16.1 Logical Events and Physical Rows

Logical financial event counts and physical Parquet row counts
may differ.

For example:

```text
One logical depth snapshot
    = Multiple native price levels
    = Multiple physical canonical rows
```

Do not compare row counts directly with publication positions
without accounting for their actual population.

Preserve financial control and initialization observations
even when they contain no ordinary market-event payload.

---

## 17. Segment Inventory

Live maintains the authoritative inventory of committed segments.

Conceptually:

```text
Capture inventory
├── Segment 001 — committed
├── Segment 002 — committed
├── Segment 003 — committed
├── Segment 004 — committed
└── Segment 005 — currently writing
```

Only committed entries are available to Bootstrap and consumers.

The inventory must support:

- Ordered committed-segment discovery.
- Position-range lookup.
- Stream identity lookup.
- Generation compatibility checks.
- Consumer retention ownership.
- Cleanup eligibility.
- Applicable integrity observations.

Avoid requiring consumers to scan the complete filesystem
inventory repeatedly.

### 17.1 Bounded Metadata

Long-running Bootstrap sessions may produce many segments.

The inventory itself must remain resource-bounded.

Inspect appropriate mechanisms for retaining and compacting
segment metadata without losing the authoritative coverage
required by active consumers.

Do not introduce unbounded in-memory manifest history.

### 17.2 Live Inventory Versus Bootstrap Report

Distinguish:

```text
Live segment inventory
```

from:

```text
Bootstrap preparation inventory
```

The Live inventory continues evolving as segments are produced.

The Bootstrap preparation inventory describes a finite collection
of artifacts included in a particular committed result.

Bootstrap must not mutate the authoritative Live inventory.

---

## 18. Notifications to Bootstrap

When a new segment becomes committed, Live informs the applicable
Bootstrap process or session.

Conceptually:

```text
Live Segment Manager
         │
         │ SEGMENT_COMMITTED
         ▼
Bootstrap
         │
         ▼
Update applicable preparation inventory
```

An illustrative notification:

```json
{
  "type": "segment_committed",
  "session_id": "bootstrap-001",
  "capture_id": "capture-001",
  "stream_id": "binance_btc_trades",
  "segment_id": 42,
  "path": "/absolute/path/to/segment-000042.parquet",
  "runtime_generation": 7,
  "positions": {
    "domain": "recording",
    "epoch": 3,
    "first_offset": 100001,
    "last_offset": 150000
  }
}
```

The message contains a file reference and relevant metadata.

Do not transmit the complete financial payload through the
Bootstrap control channel.

### 18.1 Notification Reliability

A notification is an availability message.

The committed inventory remains authoritative.

A missed, delayed or duplicate notification must not independently
cause a financial gap or duplicate segment incorporation.

The communication contract must allow Bootstrap to recover its
applicable committed inventory.

Process notifications idempotently.

Do not require an unlimited queue containing every historical
segment notification.

The detailed IPC contract belongs to:

```text
08-communication-protocol.md
```

---

## 19. Bootstrap Incorporation

Bootstrap receives committed segment references and may include
them in its preparation inventory.

```text
Bootstrap preparation
├── Historical publication references
├── PostgreSQL export references
├── Reconciled canonical publications
├── Compatible Live segment references
└── Coverage and integrity reports
```

Bootstrap must not automatically:

- Copy every segment.
- Rewrite every segment.
- Decode every financial observation.
- Re-encode every Parquet file.
- Rename Live-owned files.
- Physically concatenate all available parts.

Prefer reference-based organization.

The ordered inventory establishes the logical financial history.

### 19.1 Direct Incorporation

A segment may be referenced directly when its financial
representation and position range are compatible with the
prepared initialization output.

Where additional transformations are required, use the existing
Pipeline or the applicable Live processing continuation.

Do not append Source publications to incompatible Derived
financial outputs.

### 19.2 Ownership Transfer

Physical relocation is permitted only when an explicit ownership
transfer is established.

Bootstrap must not independently move or delete files still
required by Live or another consumer.

Normally, the original committed paths should remain stable.

### 19.3 Finite Preparation Boundary

Bootstrap must not continuously extend its initial workload
indefinitely.

Live may produce additional segments throughout preparation.

Bootstrap reports the finite set of artifacts and positions
actually represented by its result.

Subsequent segments remain available for Live-managed catch-up.

```text
Initial preparation
├── Historical data
├── PostgreSQL data
├── Segment 001
├── Segment 002
└── Segment 003
        │
        └── Preparation boundary

Remaining catch-up
├── Segment 004
├── Segment 005
└── Subsequent Live observations
```

---

## 20. Segment Continuity Validation

Temporary segments contain previously accepted financial
observations.

Do not repeat the complete financial normalization, recovery
or processing validation for every segment.

The Segment Manager primarily establishes storage and delivery
continuity.

Verify applicable:

- Committed file availability.
- Physical integrity.
- Financial schema compatibility.
- Stream identity.
- Runtime generation.
- Complete logical event boundaries.
- Original publication positions.
- Position continuity.
- Preserved financial integrity evidence.

### 20.1 Segment Sequence Example

```text
Segment 001: positions 1–100000
Segment 002: positions 100001–200000
Segment 003: positions 200005–300000
```

The example contains an unexplained missing position range:

```text
200001–200004
```

The actual conclusion depends on the applicable position contract.

Where those positions represent required observations, the
continuity problem must remain explicit.

Do not conceal it by renumbering subsequent segments.

### 20.2 Financial Versus Delivery Integrity

Distinguish:

```text
Complete delivery of accepted observations
```

from:

```text
Complete exchange market coverage
```

A segment may contain every accepted Live publication while
the underlying exchange coverage remains unverified.

Preserve existing financial limitations.

### 20.3 Integrity Policy

Bootstrap receives and reports segment continuity limitations.

The applicable initialization policy determines whether preparation
may continue with usable partial data or must stop.

The policy is described in:

```text
03-recording-export-and-reconciliation.md
```

Do not impose one universal financial coverage tolerance on
every downstream component.

However, missing or corrupt observations must not be represented
as successfully delivered.

---

## 21. Multiple Bootstrap Sessions

The architecture must support independent initialization sessions.

For example:

```text
BTC market stream
        │
        ▼
Segment Manager
        │
        ├── Bootstrap session A
        ├── Bootstrap session B
        └── Bootstrap session C
```

Each session may have:

- Different historical requirements.
- Different preparation boundaries.
- Different consumer speeds.
- Different integrity requirements.
- Different resource limits.

### 21.1 Shared Segments

Where compatible sessions require the same financial publications,
segment sharing may avoid unnecessary serialization and disk usage.

Conceptually:

```text
Segment 042
├── Required by session A
├── Required by session B
└── Required by session C
```

A segment remains retained until all applicable ownership
requirements have been released.

However, segment sharing is not mandatory for the initial
implementation.

Start with the simplest correct ownership model.

### 21.2 Session Isolation

A failed or stalled Bootstrap session must not unnecessarily
terminate another session.

One consumer's retention requirements must not automatically
force unlimited resource consumption by all other consumers.

Account for shared resource exhaustion explicitly.

---

## 22. Consumer Progress

Live must track consumer progress using the actual position
domain of the retained publications.

Conceptually:

```text
Committed through:   position 500000
Delivered through:   position 450000
Applied through:     position 420000
```

These positions describe different states.

Reading a file does not establish that its financial contents
have been successfully applied by the consuming component.

### 22.1 Acknowledgment

Consumers should acknowledge the applicable consumed and applied
position according to their initialization contract.

Live uses those acknowledgments to determine:

- Remaining backlog.
- Segment retention requirements.
- Catch-up progress.
- Cleanup eligibility.
- Handoff eligibility.

Acknowledgments must identify the relevant stream and generation.

A consumer must not acknowledge positions that were never
authorized or delivered to it.

### 22.2 Independent Processing Speeds

Consider:

```text
Merge:      applied through 500000
Convert:    applied through 490000
Spectra:    applied through 350000
Features:   applied through 200000
```

Different components may progress independently.

The Segment Manager must retain the appropriate inputs until
their actual owners have released them.

Do not require every component to consume every raw segment.

Each component depends on its declared upstream publication
boundary.

---

## 23. Retention and Cleanup

Live owns temporary segment retention and deletion.

Bootstrap and downstream consumers must not independently remove
Live-owned segments.

A segment may become eligible for cleanup when:

- No active Bootstrap preparation references it.
- No applicable consumer requires it.
- No active reader retains ownership.
- No pending handoff depends on it.
- No approved recovery or retention requirement protects it.

### 23.1 Preparation Result References

A committed Bootstrap report may contain references to Live-owned
segments.

Those references must remain usable for the authorized lifetime
of the preparation result.

Live must protect the required files while the applicable result
or consumer retains ownership.

Do not return file paths that may disappear immediately after
Bootstrap exits.

### 23.2 Cleanup After Handoff

Once the applicable consumer has successfully completed its
handoff, Live may release temporary segment ownership for that
consumer.

Shared segments remain retained if another session still needs
them.

### 23.3 Cancelled Sessions

When a session is cancelled:

- Stop retaining new segments solely for that session.
- Release its applicable segment ownership.
- Cancel its pending segment operations where appropriate.
- Preserve files required by independent consumers.
- Preserve permanent PostgreSQL recording.
- Preserve reusable Historical publications.

Do not delete an actively read file merely because the requesting
session has changed its state.

---

## 24. Resource Limits

Temporary disk-backed buffering extends the available catch-up
capacity.

It does not make that capacity unlimited.

Account for:

- Per-stream memory.
- Total segmentation memory.
- Pending serialization work.
- Per-segment size.
- Total retained segment bytes.
- Session-specific disk usage.
- Total temporary disk usage.
- Concurrent writers.
- Concurrent readers.
- Open files.
- Segment inventory size.
- Maximum retained backlog.

Actual limits must be configurable and established through
operational measurements.

### 24.1 Disk Exhaustion

When temporary disk capacity is exhausted, do not silently delete
required financial history.

Possible responses include:

- Rejecting further segment retention for the affected session.
- Cancelling the affected initialization.
- Recovering from durable PostgreSQL recordings where supported.
- Applying an approved resource allocation change.
- Reporting an explicit delivery continuity failure.

Do not indefinitely block healthy market acquisition because an
unrelated Bootstrap consumer is too slow.

### 24.2 Non-Converging Consumers

A consumer may process observations more slowly than Live
produces them.

In that case, temporary segment retention may continue increasing
without reaching a successful handoff.

The Segment Manager supplies backlog and resource observations
to the Bootstrap Manager.

The Bootstrap Manager owns the resulting convergence and
cancellation decisions.

Do not discard observations merely to reduce the reported backlog.

---

## 25. Final Handoff Coordination

The Segment Manager participates in the final transition into
continuous Live execution.

Conceptually:

```text
Bootstrap Coordinator
         │
         │ REQUEST_HANDOFF
         ▼
Segment Manager
         │
         ├── Establish final capture boundary
         ├── Seal final required segment
         ├── Commit final segment
         └── Preserve subsequent observations
         │
         ▼
Consumer receives final segment reference
         │
         ▼
Consumer applies remaining observations
         │
         ▼
Consumer acknowledges required positions
         │
         ▼
Live verifies handoff
         │
         ▼
Continuous delivery
         │
         ▼
Release temporary segmentation ownership
```

The final boundary must coordinate segment production and
subsequent Live delivery without an unprotected interval.

Do not perform:

```text
Stop segmentation
        ↓
Wait for consumer
        ↓
Start Live delivery
```

Financial observations may be lost between these operations.

### 25.1 Final Buffer

Once the remaining backlog is sufficiently small, Live may retain
subsequent observations in a bounded final memory buffer.

The consumer completes the final committed segment and then
transitions into the buffered continuous observations.

If the final buffer cannot retain the required observations,
return to a valid disk-backed catch-up path where supported,
or report explicit failure.

Do not silently skip overflowed observations.

### 25.2 Stop Condition

Temporary segment production must stop only when:

- Its capture responsibility has been transferred or released.
- The applicable handoff has been established.
- No independent session requires continued segmentation.

The Bootstrap executable finishing its preparation is not
sufficient reason to stop segment production.

The detailed handoff protocol belongs to:

```text
07-live-handoff.md
```

---

## 26. Failure Handling

Explicitly handle applicable:

- Segment admission failure.
- Memory capacity exhaustion.
- Serialization failure.
- Parquet writer failure.
- Disk capacity exhaustion.
- Segment commitment failure.
- Inventory commitment failure.
- Missing committed file.
- Physical file corruption.
- Position discontinuity.
- Incompatible generation transition.
- Consumer cancellation.
- Consumer disconnection.
- Bootstrap process failure.
- Live shutdown.

A failed segment must not be advertised as committed.

If a required accepted publication cannot be retained, report
the affected delivery continuity explicitly.

Preserve existing financial evidence.

A temporary segmentation failure should remain isolated from
unrelated Live execution wherever possible.

### 26.1 Bootstrap Process Failure

If the standalone Bootstrap process fails, Live remains the
owner of temporary segments.

Live determines whether the applicable session should:

- Retry preparation.
- Resume from verified artifacts.
- Retain temporary data for a bounded recovery period.
- Cancel initialization and release resources.

Do not allow Bootstrap child-process termination to orphan
unmanaged segment files.

### 26.2 Live Process Failure

Define the supported recovery behavior explicitly during
implementation.

Do not assume that temporary segment files and session metadata
are sufficient for automatic recovery across a Live restart.

The initial implementation may terminate affected sessions and
recover through verified PostgreSQL history where supported.

Persistent Bootstrap session recovery is a separate architectural
decision.

---

## 27. Observability

Integrate segment observations with existing MarketForge Live
metrics and management infrastructure.

Potential observations include:

```text
Active segment captures
Active segment writers
Buffered events
Buffered bytes
Pending serialization batches
Segments committed
Segments failed
Segment bytes written
Total retained segment bytes
Oldest retained segment
Serialization throughput
Commit latency
Consumer backlog
Consumer applied positions
Retention ownership
Cleanup failures
Available disk capacity
```

The exact metric names remain deferred.

Distinguish cumulative counters from currently retained
resource measurements.

Do not fabricate event counts or coverage conclusions when
the corresponding information is unavailable.

Future Ratatui management views may expose:

```text
Bootstrap Sessions
├── Preparation progress
├── Segment production
├── Retained disk usage
├── Consumer catch-up
├── Integrity observations
└── Handoff status
```

Do not introduce another monitoring server solely for
segment management.

---

## 28. Proposed Source Organization

The following organization is illustrative:

```text
engine/src/live/bootstrap/
├── manager/
├── sessions/
├── segments/
│   ├── mod.rs
│   ├── buffer.rs
│   ├── writer.rs
│   ├── inventory.rs
│   ├── ownership.rs
│   ├── retention.rs
│   └── metrics.rs
├── catchup/
└── handoff/
```

Bootstrap preparation may contain the corresponding reference
organization:

```text
engine/src/bootstrap/
├── export/
├── reconciliation/
├── publication/
│   └── inventory.rs
└── control/
```

The authoritative writer and segment inventory belong to Live.

Bootstrap's publication inventory describes its finite
preparation result.

Reuse existing shared Parquet and publication utilities.

Do not move functioning modules merely to reproduce this
illustrative directory structure.

---

## 29. Verification Requirements

When implementing the segmented buffer, establish the following
properties.

### 29.1 Segment Production

Verify:

- Activation for an authorized Bootstrap session.
- Correct stream selection.
- Authoritative capture boundary.
- Correct byte-based flushing.
- Correct event-count flushing.
- Correct time-based flushing.
- Explicit barrier flushing.
- Complete financial event boundaries.
- Deterministic segment identity.

### 29.2 Financial Preservation

Compare accepted Live publications against their serialized
segment contents.

Verify:

- Exact financial quantities.
- Native financial identity.
- Complete depth snapshots.
- Atomic depth updates.
- Native sequence metadata.
- Book invalidations.
- Original provenance.
- Existing integrity evidence.
- Applicable Derived valuation evidence.

Do not validate financial preservation using only row counts.

### 29.3 Commitment

Verify:

- Incomplete files remain unavailable.
- Committed files remain immutable.
- Inventory entries reference actual committed files.
- Failed writes remain distinguishable from committed outputs.
- Duplicate notifications do not duplicate financial observations.
- Interrupted commitment is handled explicitly.

### 29.4 Continuity

Verify:

- Consecutive segment ranges.
- Missing position detection.
- Duplicate range detection.
- Incompatible generation detection.
- Recording-to-segment correspondence.
- Initial preparation boundary correspondence.
- Final handoff boundary correspondence.

### 29.5 Resource Management

Verify:

- Bounded active buffers.
- Bounded sealed buffers.
- Bounded serialization work.
- Slow disk behavior.
- Disk exhaustion.
- Multiple consumers.
- Stalled consumers.
- Session cancellation.
- Segment retention.
- Segment cleanup.

### 29.6 Long-Running Preparation

Simulate a Bootstrap preparation that remains active while Live
continuously produces financial observations.

Verify that:

- Live acquisition continues.
- Permanent recording continues.
- Temporary segments are committed.
- Bootstrap receives valid segment references.
- Memory remains bounded.
- Disk usage remains accounted for.
- The resulting logical financial history remains coherent.

### 29.7 Final Handoff

Verify that segment production stops only after the appropriate
handoff or cancellation contract permits its retirement.

Confirm that existing independent consumers and permanent
PostgreSQL recording remain unaffected.

The complete integrated verification campaign belongs to:

```text
09-verification.md
```

---

## 30. Scope Restrictions

Do not implement within the Segment Manager:

- Historical acquisition.
- Historical normalization.
- PostgreSQL export.
- Historical reconciliation.
- Merge algorithms.
- Currency conversion algorithms.
- Spectra.
- Feature engineering.
- ML inference.
- Computational checkpoint algorithms.
- A competing financial integrity engine.
- A competing stream registry.
- A separate standalone segmentation executable.

Do not duplicate the entire permanent recording subsystem
using temporary Parquet files.

Do not introduce automatic segmentation of every Live stream
without an actual Bootstrap requirement.

Preserve existing Live publication and execution authorities.

---

## 31. Deferred Implementation Decisions

Resolve the following using the completed Live recording
infrastructure and actual operational measurements:

1. Exact segment capture boundary.
2. Recording-to-Router position correspondence.
3. Segment physical schema.
4. Native and Derived publication compatibility.
5. Source versus Derived segmentation policies.
6. Buffer allocation strategy.
7. Serialization execution strategy.
8. Segment size and compression.
9. Flush thresholds.
10. Temporary disk budgets.
11. Segment inventory representation.
12. Shared segment ownership.
13. Consumer acknowledgment granularity.
14. Crash durability.
15. Session recovery behavior.
16. Cleanup and retention policies.
17. Final handoff buffering.
18. Resource isolation from continuous Live processing.

Do not establish arbitrary production defaults before measuring
representative financial workloads.

---

## 32. Final Architectural Principle

MarketForge Live produces and owns temporary financial segments.

Bootstrap receives committed artifact references.

Already accepted financial observations retain their existing
financial integrity evidence.

Segment validation establishes storage and delivery continuity
without unnecessarily repeating financial processing.

The authoritative inventory establishes logical financial order.

Physical filenames remain stable storage identifiers.

Consumers acknowledge their actual applied positions.

Live retains required segments until their applicable ownership
has been released.

Temporary segmentation continues until the coordinated handoff
or cancellation contract permits its retirement.

Permanent PostgreSQL recording remains independent.

Do not repeatedly serialize the complete internal state of
financial processors.

Do not repeatedly concatenate or rewrite committed Parquet files.

Keep memory bounded.

Keep disk usage bounded.

Preserve financial observations.

Preserve existing Live execution.
