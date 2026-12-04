# 03 — Recording Export and Financial Reconciliation

## 1. Status

Status: Architectural reference — deferred implementation.

This document describes the principal financial data-processing
responsibility of the standalone Bootstrap executable.

Implementation must begin only after:

- Live PostgreSQL recording has been implemented.
- Recording integrity has been verified.
- Recording positions and continuity contracts have been established.
- Actual financial market data has been recorded.
- Recorded depth reconstruction has been verified.

The actual implemented recording contract must remain authoritative.

Do not prematurely define a PostgreSQL export schema based on
an incomplete recording implementation.

---

## 2. Objective

Bootstrap must combine available Historical financial history with
recent financial observations recorded by MarketForge Live.

The resulting financial history must be suitable for processing
through the existing Historical Pipeline and subsequent initialization
of Live components.

Conceptually:

```text
Historical Pipeline
        │
        ▼
Canonical Historical publications
        │
        │       PostgreSQL recordings
        │                │
        │                ▼
        │        Bootstrap exporter
        │                │
        ▼                ▼
    Financial reconciliation
                │
        Integrity validation
                │
                ▼
    Unified canonical publications
                │
                ▼
        Historical Pipeline
                │
                ▼
     Requested financial output
```

Bootstrap performs export, representation compatibility,
reconciliation and validation.

The Pipeline performs the required financial transformations.

Do not independently orchestrate Merge, Convert or future
financial processing executables inside Bootstrap.

---

## 3. Existing PostgreSQL Infrastructure

The repository inspection baseline is:

```text
1386f43479618e7e565b0e96c06aff985bc67db9
```

Relevant existing implementation:

```text
engine/src/live/recording/
├── mod.rs
├── control.rs
├── worker.rs
└── writer.rs

engine/src/shared/persistence/postgres/
├── config.rs
├── pool.rs
├── schema.rs
├── streams.rs
└── migrations/
```

The existing schema contains:

```text
live.streams
live.trades
live.l2_updates
live.recording_coverage
```

The current recorder defines:

```rust
pub struct RecordingEvent {
    pub stream_key: i64,
    pub log_epoch: u64,
    pub event_offset: u64,
    pub event: CanonicalEvent,
}
```

These identities provide a useful starting point for future
recording export and continuity coordination.

However, the inspected recorder currently handles individual
canonical trades and L2 level updates.

This does not independently establish a complete recording
contract for reconstructable Live financial publications.

Before implementing Bootstrap, inspect the completed recorder
and its actual capabilities.

In particular, verify whether it preserves:

- Complete depth snapshots.
- Atomic depth update boundaries.
- Book invalidations.
- Source and book generations.
- Native sequence metadata.
- Financial integrity observations.
- Durable publication positions.
- Confirmed recording coverage.

Do not assume that the current table names or recording structures
will remain unchanged.

---

## 4. Responsibility Boundaries

### MarketForge Live

Live owns:

- Recording execution.
- Recording positions.
- Committed recording coverage.
- Recording retention.
- Bootstrap session ownership.
- Required recording protection.
- Temporary stream segmentation.
- Continuous handoff.

### Bootstrap

Bootstrap owns:

- Reading authorized recorded history.
- PostgreSQL-to-Parquet serialization.
- Historical and recorded input compatibility.
- Financial overlap reconciliation.
- Combined coverage validation.
- Unified canonical publication preparation.

### Historical Pipeline

The Pipeline owns:

- Historical acquisition.
- Historical normalization.
- Historical configuration resolution.
- Publication discovery and reuse.
- Financial processing.
- Applicable publication registration.

Bootstrap must not reproduce the Pipeline's configuration
or registry architecture.

---

## 5. Recorded Financial History

PostgreSQL provides recent financial history that may not yet
be available from Historical providers.

```text
Past                                                    Present

Historical archive availability
[─────────────────────────────────────]

PostgreSQL recording availability
                           [─────────────────────────────]

Continuous Live
                                               [─────────►]
```

The overlap between these histories is useful for establishing
financial correspondence.

Do not assume that PostgreSQL recordings begin exactly where
Historical archive availability ends.

Both systems may contain:

- Overlapping observations.
- Independent initialization snapshots.
- Different physical representations.
- Different observation boundaries.
- Explicit financial discontinuities.
- Unverified coverage.

Reconciliation must account for these conditions.

---

## 6. Export Request

MarketForge Live supplies Bootstrap with the information required
to export the relevant recorded history.

Conceptually, the request identifies:

- Bootstrap session.
- Required financial Sources.
- Required recording identities.
- Required historical interval.
- Applicable initialization context.
- Authorized database identity.
- Recording retention protection.
- Applicable resource limits.
- Required preparation boundary.

The exact request schema remains deferred.

Bootstrap must not independently decide which additional Live
streams should be activated or recorded.

Those responsibilities belong to Live.

### 6.1 Source Identity

Resolve every exported recording against its actual financial
identity.

Preserve applicable:

- Exchange.
- Native symbol.
- Instrument type.
- Market category.
- Canonical instrument identity.
- Instrument namespace.
- Data channel.
- Recording stream identity.
- Instrument specification provenance.

A native symbol alone is insufficient.

For example:

```text
Bybit BTCUSDT Spot

Bybit BTCUSDT Linear Perpetual
```

These are distinct financial instruments.

Do not reconcile them merely because their native symbols match.

### 6.2 Registry Identity

Testing and production environments must remain distinct.

Do not assume that equal numerical instrument or dataset identifiers
refer to equivalent entities in different registries.

Reuse existing MarketForge identity and registry contracts.

---

## 7. Committed Export Boundary

PostgreSQL recording continues while Bootstrap reads recorded data.

The exporter must establish a finite and consistent boundary
for the data it intends to materialize.

Conceptually:

```text
Committed recording

1 ─────────────────────────────────────────── 1500
                                               │
                                      Export boundary

Newly arriving recordings

                                               1501 ─────►
```

The initial export represents committed observations through
the established boundary.

Subsequent observations belong to catch-up.

### 7.1 Authoritative Positions

The export boundary must use the actual durable recording
position contract.

The current recording identity concepts are:

```text
stream_key
log_epoch
event_offset
```

Reuse these or their verified successors.

Do not establish the boundary solely using:

- Maximum event timestamp.
- Maximum system timestamp.
- Maximum observed database offset.
- Current wall-clock time.
- Current Router sequence.

A maximum offset does not independently establish that all
preceding required observations were committed.

Use the recorder's confirmed coverage and commit evidence.

### 7.2 Multiple Sources

Different financial Sources may have different recording positions.

For example:

```text
Binance trades:  committed through position A
Bybit trades:    committed through position B
Binance depth:   committed through position C
Reference trades: committed through position D
```

The preparation boundary must retain the relevant position for
each required Source.

Do not invent a global recording sequence when the recording
contract is independently scoped per stream.

### 7.3 Consistent Export

The exporter must read a consistent committed population.

Possible implementation mechanisms include:

- A bounded consistent database snapshot.
- Immutable committed recording ranges.
- Recorder-issued export boundaries.
- Explicit recording retention protection.

The actual mechanism must follow the completed recording
architecture.

Avoid unnecessarily long-running database transactions when
stable committed ranges can provide equivalent guarantees.

Concurrent inserts must not cause the export population to
change unpredictably during pagination.

Required recordings must remain protected from retention cleanup.

---

## 8. PostgreSQL-to-Parquet Export

The exporter should be implemented in Rust within the dedicated
Bootstrap subsystem.

```text
PostgreSQL
    │
    ▼
Bounded recording reader
    │
    ▼
Canonical representation adapter
    │
    ▼
Arrow record batches
    │
    ▼
Parquet publication writer
```

Reuse existing MarketForge components wherever appropriate:

- PostgreSQL connection infrastructure.
- Canonical financial domain representations.
- Arrow serialization.
- Exact decimal handling.
- Parquet writing.
- Publication manifests.
- File checksums.
- Bounded resource configuration.

Do not create another general-purpose financial storage engine.

### 8.1 Bounded Reading

Large recorded intervals must not be loaded entirely into memory.

Read using bounded batches and the authoritative recording order.

Prefer position-aware pagination over increasingly expensive
offset-based SQL pagination.

The reader must preserve:

- Deterministic recording order.
- Complete logical event boundaries.
- Stable recording identity.
- Applicable epoch transitions.
- Relevant financial control observations.

Timestamp filtering must not silently exclude observations required
for reconstruction or continuity.

### 8.2 Bounded Writing

Write the exported history progressively into appropriately sized
Parquet parts.

Do not require one physically enormous output file.

Reuse existing publication writing conventions.

The output must remain bounded in:

- Database connections.
- Database read batches.
- Retained financial events.
- Arrow batch size.
- Memory consumption.
- Open files.
- Temporary disk usage.

### 8.3 Exact Financial Representation

Preserve:

- Nanosecond timestamps.
- Exact decimal prices.
- Exact decimal quantities.
- Unsigned sequence and position ranges.
- Nullable financial fields.
- Native financial identities.

Do not pass prices or quantities through floating-point
representations.

Do not replace unavailable financial quantities with zero.

Reject unsupported numeric representations explicitly.

---

## 9. Compatibility With Historical Publications

PostgreSQL recordings already contain canonical accepted
financial observations.

They must not undergo native exchange normalization again.

```text
Historical raw archives
          │
          ▼
Historical normalization
          │
          ▼
Canonical Historical data
```

```text
PostgreSQL recordings
          │
          ▼
Bootstrap serialization
          │
          ▼
Compatible canonical data
```

The two paths should produce compatible financial input
representations wherever their underlying financial contracts
are equivalent.

### 9.1 Existing Publication Formats

Inspect the existing normalized publication formats.

Relevant documentation:

```text
docs/content/reference/data-formats/publication-normalized.md
docs/content/concepts/identity.md
docs/content/concepts/depth.md
docs/content/concepts/ordering.md
```

The existing Historical depth publication format includes
supporting artifacts such as:

```text
events.parquet
segments.json
boundary.json
```

These artifacts describe logical depth events, reconstruction
segments and source-boundary evidence.

Writing compatible Parquet columns alone may therefore be
insufficient.

The exporter must preserve the complete logical information
required by the downstream Pipeline.

### 9.2 Publication Provenance

Do not disguise PostgreSQL recordings as acquired raw archives.

Their provenance must identify their actual origin:

```text
Live PostgreSQL recording
```

rather than:

```text
Historical exchange archive
```

Where the Pipeline requires an extended canonical input contract,
extend that contract within the existing Pipeline architecture.

Do not fabricate archive provenance or registration evidence
merely to satisfy an existing validator.

### 9.3 Reuse Existing Schemas

Prefer existing canonical financial schemas.

Introduce additional Bootstrap-specific metadata only where
necessary to preserve recording identity, coverage or handoff
information that existing schemas cannot express.

Do not establish another unrelated trade or depth format.

---

## 10. Trade Reconciliation

Trade reconciliation establishes a coherent financial history
across Historical and recorded observations.

### 10.1 Overlapping Observations

Illustrative example:

```text
Historical:

100 101 102 103 104 105

PostgreSQL:

            103 104 105 106 107 108

Reconciled:

100 101 102 103 104 105 106 107 108
```

The identities above are illustrative.

Actual trade reconciliation must follow the native identity
semantics of the applicable financial Source.

### 10.2 Financial Identity

Where reliable native trade identities exist, use them to
establish correspondence.

Their scope may depend on:

- Exchange.
- Instrument.
- Native feed.
- Sequence domain.
- Trading session.
- Applicable identity-reset behavior.

Do not assume that every exchange uses globally unique,
consecutive numerical trade identifiers.

Do not deduplicate solely using:

```text
Timestamp + Price + Quantity
```

Distinct legitimate executions may share all three values.

### 10.3 Equivalent Duplicates

When Historical and recorded observations represent the same
native execution, retain one logical financial event.

Preserve reconciliation evidence identifying both contributing
representations.

Compare applicable financial fields under the established
canonical contract.

Receive timestamps and physical publication identifiers may
legitimately differ between acquisition systems.

Such differences do not independently establish conflicting
market executions.

### 10.4 Conflicting Observations

If observations share an authoritative native identity but
contain incompatible financial contents, report the conflict.

Examples include:

- Different execution price.
- Incompatible financial quantity.
- Different instrument identity.
- Incompatible trade side.

Do not arbitrarily prefer the Historical or PostgreSQL
representation without an established reconciliation policy.

### 10.5 Incompatible Trade Populations

Historical and Live feeds may represent different financial
populations.

For example:

```text
Historical aggregated trades

Live individual executions
```

These are not automatically interchangeable.

Do not treat matching timestamps and aggregate volume as proof
of exact event correspondence.

Report the actual compatibility limitation.

### 10.6 Missing Trade Identity

Some Sources may not provide sufficiently reliable native
identities for exact overlap reconciliation.

In those cases, use only supported Source-specific evidence.

An interval ownership policy may establish deterministic
selection between the two datasets.

However, such a policy does not independently prove that all
native executions have been preserved.

Maintain the appropriate coverage classification.

---

## 11. Depth Reconciliation

Depth reconciliation requires more than combining price-level
rows.

Order-book observations represent a stateful financial sequence.

### 11.1 Preserve Logical Events

Preserve applicable:

- Initial snapshots.
- Complete snapshot boundaries.
- Complete incremental updates.
- Native sequence metadata.
- Source operations.
- Book generations.
- Source generations.
- Book invalidations.
- Reconstruction segments.
- Native side and price identity.
- Retained coverage.

Do not treat each individual price-level row as an independent
financial event when it belongs to an atomic depth update.

### 11.2 Different Feed Representations

Historical and recorded depth data may use different
representations.

For example:

```text
Historical:
Periodic order-book snapshots

PostgreSQL:
Incremental order-book updates
```

These representations may describe the same market without
providing equivalent event-by-event histories.

Do not claim exact reconciliation solely because reconstructed
books appear similar at one observed timestamp.

The supported continuity guarantee must reflect the actual
financial representation.

### 11.3 Continuous Depth Boundary

Where compatible native sequencing is available, establish
whether recorded depth observations can continue from the
Historical reconstruction state.

Conceptually:

```text
Historical snapshot
        ↓
Historical updates
        ↓
Verified compatible book state
        ↓
Recorded updates
        ↓
Continuous reconstruction
```

Use existing financial reconstruction and integrity mechanisms
where applicable.

Do not implement a competing order-book integrity engine inside
Bootstrap.

### 11.4 Explicit Reconstruction Reset

Where continuous reconstruction cannot be established, an
authoritative recorded snapshot may establish a new valid book.

```text
Historical book
        ↓
Unresolved discontinuity
        ↓
Authoritative recorded snapshot
        ↓
New valid book
```

This may restore valid current state.

It does not reconstruct the missing financial observations
between the two books.

Preserve the discontinuity explicitly.

This distinction becomes particularly important for future
financial indicators that depend on the evolution of liquidity,
rather than only the final order-book state.

### 11.5 Initialization Context

Include the required historical depth prehistory.

A requested interval may begin after the snapshot necessary to
reconstruct its first financial observations.

Do not truncate the input at the requested market interval if
doing so removes required reconstruction context.

---

## 12. Financial Ordering

Preserve the applicable financial ordering contract throughout
export and reconciliation.

Distinguish:

- Native event timestamps.
- Native sequence.
- Recording positions.
- Router publication positions.
- Historical event ordinals.
- Historical causal timeline sequence.

These identities serve different purposes.

Do not sort every observation globally by timestamp merely
because that is convenient for Parquet serialization.

Historical causal processing may legitimately contain timestamp
regressions.

Recorded depth updates may depend on a preceding snapshot or
another observation with a greater event timestamp.

Preserve required causal dependencies.

The existing Pipeline remains responsible for executing the
requested financial Merge ordering.

Bootstrap must supply compatible Source histories without
inventing another Merge algorithm.

---

## 13. Coverage Reconciliation

Financial coverage must be established independently for every
required Source.

For example:

```text
                     Historical             Recorded

Binance trades       [──────────────────][────────────]

Bybit trades         [───────────────][───────────────]

OKX depth            [───────────]  GAP  [────────────]
```

A complete result for one Source does not establish complete
coverage for the entire requested workload.

### 13.1 Coverage Evidence

Distinguish:

- Requested market interval.
- Nominal archive interval.
- Verified Historical publication population.
- Observed event timestamp extrema.
- Committed recording range.
- Verified recording continuity.
- Applicable native financial continuity.
- Reconstruction context.
- Explicit coverage limitations.

The earliest and latest timestamps do not independently prove
complete coverage between them.

An instrument may legitimately produce no observations during
part of the requested interval.

Conversely, continuous local recording positions do not prove
that the upstream exchange supplied every financial event.

### 13.2 Missing Coverage

When a required interval cannot be established:

- Identify the affected Source.
- Identify the relevant interval or position range.
- Preserve the reason.
- Report whether reconstruction is possible.
- Report whether continuous financial history is possible.

Where existing Historical acquisition can supply missing
observations, request the necessary work through the Pipeline.

Do not implement new exchange acquisition mechanisms inside
Bootstrap.

### 13.3 Coverage Classifications

Conceptually, reconciliation may establish:

| Classification | Meaning |
|---|---|
| Verified | Required continuity established within the supported financial contract |
| Unverified | Available evidence cannot establish the required continuity |
| Incomplete | Required history or initialization context is missing |
| Conflicting | Input observations contain incompatible financial evidence |
| Invalid | Physical or financial input validation failed |

These classifications are illustrative.

Reuse existing MarketForge integrity models where possible.

Do not create a competing integrity classification system
without a demonstrated requirement.

The applicable Live initialization policy determines whether
a particular coverage result is acceptable.

---

## 14. Financial Validation Versus Delivery Validation

Bootstrap must distinguish financial correctness from
successful data transfer.

### 14.1 Initial Reconciliation

Historical and PostgreSQL data originate from separate
acquisition and storage authorities.

Their integration requires establishing:

- Financial identity compatibility.
- Overlap correspondence.
- Coverage compatibility.
- Required depth reconstruction.
- Financial ordering compatibility.
- Applicable integrity evidence.

### 14.2 Already Accepted Live Observations

Subsequent temporary Live segments contain observations
that have already passed their applicable Live integrity
and processing contracts.

These observations should not require complete financial
revalidation merely because they were serialized to Parquet.

Preserve their existing financial evidence.

Verify primarily:

- Correct stream identity.
- Correct recording or publication positions.
- Complete logical event boundaries.
- Generation compatibility.
- Physical segment integrity.
- Delivery continuity.

### 14.3 Preserve Existing Limitations

Previously accepted Live observations may still carry:

- Unverified trade coverage.
- Recovered observations.
- Depth coverage limitations.
- Native sequence discontinuities.
- Reconstruction resets.

Successful export must not convert these limitations into
unconditional financial integrity guarantees.

Serialization does not improve the original financial evidence.

---

## 15. Unified Canonical Publication

The result of reconciliation should be a compatible canonical
financial history.

Conceptually:

```text
Historical canonical input
           │
           ▼
Reconciled Source publication
           ▲
           │
Recorded canonical input
```

The result may consist of multiple immutable physical parts.

Physical concatenation is not inherently required.

Prefer a logical publication inventory when the existing
Pipeline can consume the associated parts coherently.

The publication must preserve:

- Financial Source identity.
- Original Historical provenance.
- Original recording provenance.
- Financial event membership.
- Applicable logical ordering.
- Reconstruction context.
- Reconciliation evidence.
- Coverage conclusions.
- Exported recording boundaries.

Do not lose provenance merely to produce a uniform file
layout.

### 15.1 Illustrative Output

```text
<bootstrap-workspace>/
├── recorded/
│   ├── source-a/
│   └── source-b/
├── reconciled/
│   ├── source-a/
│   └── source-b/
├── manifest.json
├── coverage.json
└── reconciliation.json
```

This structure is illustrative.

Reuse existing publication conventions.

Avoid creating unnecessary intermediate files when a bounded
streaming reconciliation process can produce the same
verified result.

The PostgreSQL export must be logically identifiable even
when export and reconciliation are combined into one physical
execution pass.

---

## 16. Pipeline Handoff

Once compatible canonical histories have been prepared,
Bootstrap supplies them to the existing Pipeline.

```text
Bootstrap
├── PostgreSQL export
├── Historical reconciliation
└── Unified canonical inputs
                │
                ▼
             Pipeline
                │
                ├── Merge
                ├── Convert
                └── Future compatible operations
                │
                ▼
       Initialization publication
```

The Pipeline remains responsible for:

- Financial processing configuration.
- Financial operation execution.
- Reference selection.
- Processing resources.
- Applicable publication registration.
- Operation output verification.

Bootstrap must not directly invoke individual financial
processing binaries.

The required canonical input interface must be established
within the Pipeline architecture described in:

```text
02-historical-preparation.md
```

Future Spectra and feature-engineering operations should
consume compatible Pipeline inputs without requiring changes
to Bootstrap's fundamental export and reconciliation
responsibilities.

Do not implement those future operations during the initial
Bootstrap development.

---

## 17. Preparation Boundary for Live Catch-Up

The final initialization publication must identify the exact
recorded population it represents.

Conceptually:

```text
Historical + recorded initialization
[────────────────────────────────────────]

Temporary Live segments
                                  [─────────────────────►]
```

The overlap between the recorded preparation boundary and
temporary Live segmentation must be coordinated.

For every required input, establish:

- Relevant Source identity.
- Recording epoch.
- Applicable included recording positions.
- Committed recording boundary.
- Relevant runtime generation.
- Applicable integrity evidence.
- Relationship to subsequent temporary segment positions.

Do not assume that a PostgreSQL position is numerically
identical to a Router publication position.

Their correspondence must be established through the actual
recording and publication contracts.

### 17.1 Immutable Preparation

Once committed, the initial Bootstrap publication must remain
immutable.

Additional observations arriving during preparation belong
to the catch-up mechanism.

Do not repeatedly rewrite the complete initialization
publication.

### 17.2 Subsequent Segments

Once the initial Historical-to-recorded reconciliation has
been established, subsequent compatible Live segments should
normally require only position-aware delivery validation.

For example:

```text
Initial publication: through position 1000

Segment 1: positions 1001–2000

Segment 2: positions 2001–3000

Segment 3: positions 3001–4000
```

The positions are illustrative and assume an appropriate
contiguous position contract.

The coordinator must verify that no required observation
is omitted or applied twice.

Do not repeat Historical acquisition, normalization or full
reconciliation for every subsequent segment.

Detailed segmentation and handoff requirements belong to:

```text
04-segmented-stream-buffer.md
07-live-handoff.md
```

### 17.3 Derived Processing Boundary

A confirmed Source recording boundary does not independently
establish the corresponding Derived output frontier.

A Merge or Convert processor may still retain pending
observations.

The initialization publication must not claim a verified
Derived continuation boundary unless the required financial
processing state and output correspondence have been
established.

The relevant continuation architecture belongs to:

```text
06-processing-state-and-dependencies.md
```

---

## 18. Publication Commitment

Bootstrap must produce committed outputs using the existing
MarketForge publication principles.

Conceptually:

```text
Write temporary output
         ↓
Finalize Parquet parts
         ↓
Validate required inventory
         ↓
Commit manifest and evidence
         ↓
Publish completed output
         ↓
Notify MarketForge Live
```

Incomplete output must not become visible as a successfully
prepared initialization publication.

The committed result should identify:

- Bootstrap preparation identity.
- Required financial Sources.
- Input Historical publications.
- Input recorded ranges.
- Financial reconciliation results.
- Coverage conclusions.
- Applicable initialization context.
- Output inventory.
- Physical integrity evidence.
- Preparation boundaries.

Use the existing publication commitment mechanism where
appropriate.

Do not independently invent publication semantics when
existing mechanisms satisfy the requirements.

---

## 19. Resource Ownership

PostgreSQL export and reconciliation must operate within
explicit resource limits.

Account for:

- Database connections.
- Database read transactions.
- Retention protection.
- Export buffers.
- Reconciliation buffers.
- Parquet writers.
- Temporary files.
- Committed publications.
- Processing memory.
- Temporary disk consumption.
- Execution duration.

Live owns the applicable Bootstrap session and overall
preparation constraints.

Bootstrap manages its finite export and reconciliation
resources.

The Pipeline manages its own operation-specific resources.

Large Bootstrap workloads must not unnecessarily compromise
continuous Live acquisition, recording or financial processing.

Exact resource limits must be established using actual
recorded-data measurements.

---

## 20. Failure Handling

Explicitly handle applicable:

- Recording unavailable.
- Missing recording range.
- Recording epoch incompatibility.
- Unconfirmed committed coverage.
- Retention protection lost.
- Database connection failure.
- Database read timeout.
- Invalid recorded financial representation.
- Unsupported numeric representation.
- Historical publication incompatibility.
- Conflicting trade identity.
- Missing depth initialization.
- Unresolved financial discontinuity.
- Parquet write failure.
- Disk capacity exhaustion.
- Publication commitment failure.
- Bootstrap cancellation.

A failed export must not produce a misleading successful
publication.

A failed reconciliation must not silently become a
concatenation operation.

Preserve valid reusable Historical publications.

Release session-owned temporary resources according to the
applicable cleanup contract.

Bootstrap failures must not unnecessarily terminate the
Live recorder or unrelated Live financial execution.

---

## 21. Verification Requirements

When implementation begins, verify the export and reconciliation
mechanisms against actual PostgreSQL recordings.

### 21.1 Export Verification

Verify:

- Correct stream selection.
- Correct recording identity.
- Correct committed export boundary.
- Deterministic recorded ordering.
- Exact financial serialization.
- Nullable financial values.
- Complete trade membership.
- Complete depth event boundaries.
- Preservation of snapshots and invalidations.
- Preservation of financial integrity evidence.
- Bounded database reading.
- Bounded Parquet writing.

Compare the actual exported population against its authorized
committed recording range.

### 21.2 Trade Reconciliation

Verify representative cases involving:

- Non-overlapping compatible intervals.
- Exact overlapping executions.
- Conflicting execution identities.
- Repeated timestamps.
- Legitimate identical trade values.
- Unavailable native trade identities.
- Missing recorded intervals.
- Incompatible trade feed representations.

### 21.3 Depth Reconciliation

Verify representative cases involving:

- Compatible snapshot and update boundaries.
- Continuous native sequence domains.
- Missing depth updates.
- Required reconstruction context.
- Replacement snapshots.
- Book generation changes.
- Explicit invalidations.
- Different Historical and Live observation representations.

Compare equivalent reconstructed book states where possible.

Do not interpret a matching final book as proof of complete
intermediate event history.

### 21.4 Concurrent Recording

Execute export while Live continues recording.

Verify:

- The selected export boundary remains stable.
- New observations do not change the committed export population.
- Required ranges remain protected from retention.
- Recording continues independently.
- Export does not establish unnecessary database contention.
- Subsequent recorded observations remain available for catch-up.

### 21.5 Pipeline Compatibility

Verify that the reconciled output can be consumed through
the supported Pipeline input interface.

Exercise the existing supported financial operations:

- Canonical Source consumption.
- Merge.
- Convert.

Do not require future Spectra or feature-engineering
functionality for initial Bootstrap verification.

### 21.6 Catch-Up Correspondence

Verify that the committed initialization boundary can be
related to subsequent recorded or segmented Live observations.

Do not declare successful continuation solely because
event timestamps overlap.

Detailed end-to-end verification belongs to:

```text
09-verification.md
```

---

## 22. Scope Restrictions

Do not implement:

- Another Historical acquisition system.
- Another normalization engine.
- Another financial catalogue.
- Another dataset registry.
- Another Merge algorithm.
- Another currency conversion algorithm.
- Spectra.
- Feature engineering.
- Machine learning algorithms.
- A second Live integrity authority.
- A competing recording subsystem.
- A separate standalone PostgreSQL export executable.

Reuse existing financial and storage infrastructure.

Keep all Historical processing behind the existing
Pipeline interface.

Temporary segmentation, runtime coordination and final
continuous handoff remain separate Live responsibilities.

---

## 23. Deferred Implementation Decisions

Resolve the following after Live recording is operational:

- Actual PostgreSQL recording schema.
- Durable recording position contract.
- Confirmed committed coverage representation.
- Recording export boundary mechanism.
- Required database query and indexing strategy.
- Compatible Arrow and Parquet representation.
- Required depth reconstruction artifacts.
- Historical and recorded Source identity correspondence.
- Trade reconciliation policies.
- Depth reconciliation policies.
- Canonical Pipeline input acceptance.
- Publication metadata requirements.
- Export-to-segment position correspondence.
- Export batching and memory limits.
- Intermediate file retention and cleanup.

Use actual recorded market data and operational measurements
to resolve these questions.

Do not finalize the Bootstrap export format before inspecting
the completed recording architecture.

---

## 24. Final Architectural Principle

PostgreSQL preserves recent accepted financial observations.

Bootstrap serializes those observations into compatible
canonical publications.

Historical and recorded inputs are reconciled using their
actual financial identities and integrity evidence.

The Pipeline performs the required financial processing.

Live owns recording, temporary segmentation, catch-up and
continuous execution.

Initial reconciliation establishes financial correspondence.

Subsequent accepted Live segments primarily require storage
and delivery continuity validation.

Do not repeat expensive financial processing unnecessarily.

Do not mistake timestamp proximity for financial continuity.

Do not mistake successful serialization for complete
exchange coverage.

Preserve financial identity, reconstruction context,
recording provenance and authoritative preparation boundaries.

---

## 25. Segment References and Preparation Result Contract

This section clarifies the ownership, integrity policy and output
requirements described in the preceding sections.

### 25.1 Live Segment Ownership

MarketForge Live is responsible for producing temporary financial
stream segments during Bootstrap execution.

Live owns:

- Memory buffering.
- Flush thresholds.
- Parquet serialization of temporary segments.
- Segment identity allocation.
- Atomic segment commitment.
- Segment retention.
- Segment cleanup.
- Publication position tracking.

Bootstrap must not duplicate the Live segment writer.

Bootstrap receives structured notifications identifying committed
segments and their applicable financial metadata.

### 25.2 Reference-Based Organization

Bootstrap should organize existing committed publications and
segments through references rather than unnecessarily copying or
rewriting their physical contents.

The logical initialization dataset may reference:

- Verified Historical publications.
- PostgreSQL export publications.
- Reconciled canonical publications.
- Committed Live segments.
- Compatible processed publications.
- Required initialization artifacts.

The ordered inventory establishes the logical financial history.

Physical concatenation into a single Parquet file is not required.

Avoid unnecessary:

- File copying.
- File rewriting.
- Parquet decoding.
- Parquet re-encoding.
- Repeated financial validation.
- Physical data movement.

Where physical relocation is required, establish an explicit
ownership transfer with Live before moving the corresponding
artifacts.

Bootstrap must not independently rename, move or delete files
still owned or required by Live or other consumers.

### 25.3 Segment Notifications

Live supplies Bootstrap with notifications when new temporary
segments become available.

A conceptual notification contains:

```json
{
  "type": "segment_committed",
  "session_id": "bootstrap-001",
  "stream_id": "binance_btc_trades",
  "segment_id": 42,
  "path": "/absolute/path/to/segment-000042.parquet",
  "position": {
    "epoch": 3,
    "first_offset": 100001,
    "last_offset": 150000
  },
  "event_count": 50000
}
```

The schema is illustrative.

The final notification contract must follow the actual recording
and publication position models.

Bootstrap receives file references, not complete financial
payloads through its control communication channel.

### 25.4 Segment Incorporation

Bootstrap may incorporate compatible committed segments into
its prepared publication inventory.

Verify the applicable:

- Stream identity.
- Financial representation.
- Runtime generation.
- Position continuity.
- Segment commitment.
- File integrity.
- Existing financial integrity evidence.

Do not repeat native exchange normalization or financial
integrity processing for previously accepted Live observations
without a demonstrated requirement.

A segment may only be incorporated directly when its financial
representation is compatible with the corresponding publication.

Canonical Source segments must not be blindly appended to
independently processed Derived publications.

Where additional Historical financial processing is required,
delegate it to the Pipeline.

### 25.5 Finite Preparation Boundary

Bootstrap must not remain active indefinitely waiting for all
newly produced Live segments.

Establish an explicit finite preparation boundary in coordination
with Live.

For example:

```text
Historical publication
PostgreSQL export
Segment 001
Segment 002
Segment 003
       │
       └── Preparation boundary

Segment 004
Segment 005
Segment 006
       │
       └── Subsequent Live-managed catch-up
```

Bootstrap reports exactly which observations and segments are
represented by its completed preparation result.

Live remains responsible for subsequent observations.

### 25.6 Configurable Integrity Policy

Bootstrap must not impose one universal financial completeness
requirement on every initialization workload.

Different downstream components may tolerate different financial
coverage limitations.

Support a configurable preparation integrity policy.

Conceptual policies include:

| Policy | Behavior |
|---|---|
| report_only | Prepare usable history and report limitations |
| stop_on_gap | Stop when a configured coverage requirement is violated |
| stop_on_conflict | Stop on incompatible financial observations |
| strict | Require all configured integrity conditions |

Additional thresholds may describe:

- Maximum permitted known gap duration.
- Maximum permitted known missing observations.
- Unverified coverage tolerance.
- Depth reinitialization tolerance.
- Financial conflict tolerance.

Only evaluate thresholds that can be established using actual
financial evidence.

Unknown missing event counts must not be represented as zero.

The proposed default preparation policy is `report_only`.

MarketForge Live and the requesting component determine whether
the prepared history satisfies the applicable initialization
requirements.

Physical corruption, unsupported financial representations and
unsafe processing conditions must remain explicit failures where
valid preparation cannot continue.

A permissive coverage policy must not authorize fabrication,
silent corruption or misleading financial integrity conclusions.

### 25.7 Structured Preparation Result

Bootstrap must return a structured preparation result to Live
whenever controlled execution permits.

The result must distinguish:

- Execution outcome.
- Financial integrity outcome.
- Prepared publication availability.
- Preparation boundary.
- Remaining catch-up requirements.

A conceptual result is:

```json
{
  "schema_version": 1,
  "type": "bootstrap_result",
  "session_id": "bootstrap-001",
  "execution": {
    "status": "completed"
  },
  "integrity": {
    "status": "incomplete",
    "policy": "report_only",
    "gaps_detected": 1,
    "conflicts_detected": 0
  },
  "artifacts": {
    "manifest": "/absolute/path/to/manifest.json",
    "coverage": "/absolute/path/to/coverage.json",
    "reconciliation": "/absolute/path/to/reconciliation.json"
  },
  "preparation_boundary": {
    "streams": [
      {
        "stream_id": "binance_btc_trades",
        "last_incorporated_segment": 42,
        "recording_epoch": 3,
        "last_recording_offset": 150000
      }
    ]
  },
  "handoff": {
    "status": "pending",
    "requires_catchup": true
  }
}
```

The schema is illustrative.

Actual execution results must reference real committed artifacts.

Large file inventories and detailed integrity observations should
reside in referenced manifests and reports rather than being
embedded entirely within IPC messages.

### 25.8 Unsuccessful Preparation

When preparation stops because of an integrity policy, resource
limit, cancellation or execution failure, Bootstrap should return
the available structured diagnostic result.

Preserve references to valid committed artifacts where applicable.

Do not advertise incomplete temporary files as committed outputs.

If the Bootstrap process crashes before returning a result,
Live must detect the abnormal termination and report the
corresponding session failure.

### 25.9 Final Acceptance Authority

Bootstrap prepares and reports.

Live accepts or rejects the initialization result according to
the applicable session and component requirements.

A successful Bootstrap execution does not independently establish:

- Complete exchange coverage.
- Consumer readiness.
- Successful catch-up.
- Successful continuous handoff.

These conclusions belong to the appropriate Live coordination
and downstream component contracts.
