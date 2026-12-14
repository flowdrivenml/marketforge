# Recording and State Initialization

Status: Design agreed. Implementation pending.

## 1. Objective

Recording primarily supports state initialization from historical observations, particularly future Spectra indicators.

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
