# Recording and State Initialization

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

The collector and trading instances operate independently.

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

Write incomplete segments into staging locations.

Expose segments to readers only after successful finalization and atomic commitment.

For depth, commit level data, event indexes and required reconstruction metadata consistently as one logical segment.

Preserve valid reconstruction boundaries across file rotation. A file boundary does not independently establish a new book initialization.

Do not delete segments required by active bootstrap operations.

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

Do not enable consumers requiring initialized state until their initialization contracts are satisfied.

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