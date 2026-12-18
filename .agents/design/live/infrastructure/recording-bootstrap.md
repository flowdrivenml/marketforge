# Recording and State Initialization

The [offline trade collector](../../../../engine/src/collector/README.md)
implements rolling trade segments, explicit restart, pinned replay and
retention on private fixture spools. The [offline handover](../../../../engine/src/collector/README.md#run-the-offline-handover)
combines bounded historical and recorded trades with independent loopback
admission, initializes Spectra bars and restores a separate synthetic depth
stream. Public capture, native coverage guarantees and general initialization
across feeds remain open.

## 1. Objective

Recording primarily supports state initialization from historical observations, including Spectra bars.

Do not impose continuous recording on ordinary trading instances.

Support an independently compiled lightweight collector that bridges the interval between available historical datasets and current live observations.

## 2. Collector Architecture

Compose the collector from existing Workshop capabilities:

    Exchange connectivity
            ↓
    Native decoding
            ↓
    Financial normalization
            ↓
    Arrow batch construction
            ↓
    Parquet recording

The collector is a statically compiled instance, not a separate infrastructure framework.

The collector owns its acquisition, rotation, retention, and shutdown. It seals its accepted prefix on orderly shutdown. Live startup, activation, and shutdown do not control the collector.

Use the filesystem as their shared data boundary. Do not introduce PostgreSQL, IPC protocols or dedicated communication services.

## 3. Parquet Persistence

Reuse applicable implementations under:

    engine/src/shared/persistence/parquet/

Existing reusable capabilities:

- ParquetTradeWriter.
- ParquetDepthWriter.
- Arrow batch builders.
- Parquet schema definitions.
- Configurable row-group and file sizes.
- Compression.
- Depth event indexes and reconstruction manifests.

Preserve existing historical schemas and Lab compatibility.

Convert selected Workshop representations directly into compatible Arrow columns wherever possible.

Do not impose historical Decimal256 representations on live financial computations.

Defer custom binary journals unless Parquet performance proves insufficient.

## 4. Rolling Recording

Adapt existing persistence implementations for continuous acquisition.

| Parameter | Responsibility |
|---|---|
| Instruments and feeds | Selected recording coverage. |
| Row-group size | Batch construction and encoding granularity. |
| Segment duration | Maximum time before segment finalization. |
| Segment size | Maximum target file size. |
| Compression | Algorithm and compression level. |
| Durability | Filesystem synchronization policy. |
| Retention | Required rolling historical coverage. |

Support both time-based and size-based segment rotation.

### Segment commitment and coverage

Stage each logical segment privately. Finalize all payloads and the manifest before publishing the immutable segment. On the initial local-filesystem deployment, publish by renaming the complete segment directory into the committed namespace on the same filesystem. Readers discover committed manifests only. The durability policy specifies which file and directory synchronization steps are required for crash recovery.

For depth, commit level data, event indexes, and required reconstruction metadata together. Preserve valid reconstruction boundaries across rotation. A file boundary does not independently establish a new book initialization.

Identify each segment by stream, writer epoch, and segment ordinal. A collector restart uses a fresh writer epoch and preserves committed segments. Recover abandoned staging separately from the committed inventory.

The manifest records the stream and event granularity, schema and applicable normalization revision, ordered files and event counts, available native identity and sequence bounds, known gaps or resets, and the coverage the collector can verify under the feed contract. A finalized segment can contain observations beyond its verified coverage frontier. Neither commit time nor the largest observed identity establishes coverage on its own.

### Retention protection

Coordinate replay range selection and pin acquisition with retention so deletion cannot race a reader between discovery and open. Pin the exact committed segments before relying on them. Release pins when the session no longer needs those segments. Support multiple readers and release a reader's protection on process exit. Keep retention coordination outside Live event admission.

### 4.1 Reading across writer epochs

The [variable reader](collector-implementation.md#41-variable-replay-across-epochs)
implements this contract for the offline spot fixture.
Keep three kinds of evidence separate when a replay spans a restart.

| Evidence | What a reader can establish |
|---|---|
| Stream, writer epoch and segment ordinal | Which immutable publication the reader pinned and where it belongs in storage order. |
| Inclusive accepted positions within an epoch | Which local rows remain available. Positions start again at one in a new epoch. |
| Acquisition generation within the writer epoch and native observations | Which acquisition produced each row. Financial order, overlap and completeness require the applicable feed contract. |

Preserve the association between each selected interval and its ordered
payloads through readback. A consumer must be able to distinguish the
last row of one epoch from the first row of the next even if the native
ID, timestamps and financial content agree. A file or row-group boundary
within a segment has no such meaning.

An empty reservation can follow interrupted startup, an idle run or
removal of every segment in the epoch. A gap in a selection can also
come from the caller's choice of segments. Preserve the observed coordinates
without inferring a cause, a zero-trade interval or a missing-trade count. A
writer that dies after admission may leave no evidence of its unpublished
tail in the committed inventory.

Replay in storage order preserves observations from both sides of a
restart. Any consumer requiring a single continuous financial trace must
establish continuity across each boundary it uses, including boundaries
inside the recorder input. Apply [trade integrity](../integrity/trade-liquidation-integrity.md)
§§3–5, 8 and [Bootstrap Lifecycle](bootstrap-lifecycle.md) §2 before
collapsing overlap or advancing a verified frontier. Conflicting observations
in a shared identity domain preclude an exact join.

### 4.2 Source evidence on reuse

**Implemented for v2 loopback recordings.**
The [canonical trade](../../../../engine/src/shared/domain/canonical/trade.rs)
carries the instrument ID through its envelope. Interpreting that ID
requires the namespace and mapping used at acquisition. Interpreting the
values requires the applicable terms. Keep both associations with the
publication across rotation, restart, selection and retention. The
[collector contract](collector-implementation.md#12-instrument-and-specification-evidence)
defines the evidence for one spot stream.

The reader selects the expected source independently of the files it is
about to inspect. Compare the root binding on each inventory operation.
Check segment evidence at discovery and revalidate every selected snapshot
under inventory protection before use. A matching root alone cannot detect
a foreign segment with the same numeric instrument ID and revision.

| Operation | Response to incompatible evidence |
|---|---|
| Restart | Refuse a different root binding before changing the spool. Leave earlier reservations and publications intact. |
| Discovery and pinning | Reject an incompatible manifest. Check the selected rows against the resolved instrument, units and event-time bounds under pins. Release the entire selection on failure. |
| Retention | Recheck the binding and candidate snapshots before moving any segment. A foreign or stale candidate invalidates the request. A valid segment with a busy pin remains protected. |

Preserve the association between each pinned file, its segment and the
resolved evidence when handing rows to Lab. Apply the original terms even
when replay occurs after their validity interval. A newer observation of
the instrument cannot reinterpret stored rows. Successful validation
establishes compatibility with the expected source. Exact row equality
still requires the independent trace in [collector §4.1](collector-implementation.md#41-variable-replay-across-epochs).
Use §4.1 above for continuity across runs.

### 4.3 Verifying a capture

**Implemented for finite v2 verification runs.** An observed
[capture](../../../../engine/src/collector/src/loopback/capture.rs)
can retain original accepted messages in memory. The
[test oracle](../../../../engine/src/collector/src/loopback/variable/oracle.rs)
can then check the projection and storage path after shutdown even if
the trade values were unknown before acquisition.

Use the [original message bytes](../../../../workshop/components/parsing/trades/src/lib.rs)
and receipt from the same [C04 callback](../../../../engine/src/live/live_trades.rs).
Copy borrowed input before returning, keyed by its accepted position
within the run in [collector §2.1](collector-implementation.md#21-evidence-from-one-capture).
Keep verification input outside the spool and the writer queue. Bound
both retained messages and bytes up front. If a complete message cannot
be retained, identify the first missing position and stop extending the
evidence prefix. Leave admission, duplicate handling and publication
unchanged. Ordinary captures need no such copies.

The caller supplies the byte capacity of a single payload buffer,
including unused space. Reserve it before submitting the writer. A
fixed table holds up to 32 message ends. The same positions index
the existing C04 receipt vector. Copy after releasing the handoff lock
without extending either the queue or its byte allowance. Keep raw
inputs out of logs, manifests and Parquet.

After writer exit, compare the reported committed prefix with the exact
epoch in the original spool under the independently resolved source.
Check the entire interval from position one through the committed
position before relying on per-row comparisons. A valid selection can
omit a retired segment. For a reserved epoch with zero committed rows,
check for unexpected publications without requesting empty pins. An
absent reservation supplies no epoch to inspect.

Independently interpret retained messages and compare all canonical
fields, nulls and original receipts in physical order under pins.
Report missing evidence, missing publications and content disagreement
separately. Never claim a full comparison by shortening the expected
prefix to available rows. A failure to verify leaves the writer's
publication result intact.

Agreement establishes fidelity for the compared admissions. Checking
which inputs should have been admitted still requires independent peer
expectations. An ordinary reader needs neither those expectations nor
the capture report. Keep v1 and v2 immutable and preserve unknown
coverage and false durability.

## 5. Historical-to-Live Initialization

Support the following input composition:

    Historical Parquet
            ↓
    Collector Parquet
            ↓
    Buffered live observations
            ↓
    Ordinary live processing

Initialization procedure:

1. Establish live connectivity and retain required incoming observations.
2. Determine required historical coverage from downstream component contracts.
3. Replay available historical datasets.
4. Replay committed collector segments.
5. Reconcile overlapping historical, collector and live observations.
6. Establish valid computational state.
7. Transition into ordinary live processing.

Preserve ordering, identity, financial semantics and applicable reconstruction guarantees.

Timestamps alone do not establish exact continuity.

Handle missing coverage through compatible recovery, extended warm-up or explicitly permitted approximate initialization.

Do not enable consumers requiring initialized state until their initialization contracts are satisfied. See [Bootstrap Lifecycle and Steady-State Execution](bootstrap-lifecycle.md) for the splice and activation contracts.

## 6. State Checkpointing

Support future optional computational state persistence to reduce repeated historical replay.

Checkpoint compatibility must account for:

- Component implementation and version.
- Component configuration.
- Numerical representation.
- State schema.
- Corresponding input position.
- Applicable financial coverage guarantees.

Checkpoint implementation remains deferred until required by stateful consumers.

## 7. Execution and Specialization

Recording, replay and initialization must remain independently selectable.

Builder resolves compatible implementations and execution topology.

Do not impose recording overhead on instances that do not require recording.

Avoid mandatory intermediate canonical materialization, serialization, synchronization and processing pools.

Keep collector encoding and filesystem operations independent of latency-sensitive trading instances.

## 8. Verification

Verify:

- Historical schema compatibility.
- Segment rotation and commitment.
- Interrupted writes and incomplete segments.
- Concurrent recording and replay.
- Retention safety.
- Depth reconstruction across segments.
- Historical-to-live reconciliation.
- Bootstrap coverage and initialization correctness.

Benchmark recording throughput, encoding cost, compression, memory consumption, storage footprint and replay performance.

Preserve existing historical persistence behavior and consumers.
