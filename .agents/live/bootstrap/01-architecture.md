# 01 — Bootstrap Architecture

## 1. Status

Status: Architectural reference — deferred implementation.

Bootstrap development must begin only after the Live PostgreSQL
recording infrastructure has been implemented, verified and exercised
using actual financial market data.

This document describes the intended architecture.

Implementation details must be adapted to the actual MarketForge
architecture available when development begins.

---

## 2. Objective

Bootstrap provides a general initialization mechanism for stateful
financial processing components.

It allows a component to consume historical financial observations,
establish its required computational state, catch up with newly
arriving observations and transition into continuous Live execution.

The architecture must support initialization of:

- Trade consumers.
- Order-book consumers.
- Merge processors.
- Conversion processors.
- Spectra processors.
- Financial indicators.
- Feature generation pipelines.
- Machine learning inference pipelines.
- Trading strategies.
- Future stateful processing components.

Bootstrap must not be designed around a specific financial operation.

It is a general capability of the MarketForge execution environment.

---

## 3. Fundamental Architectural Decisions

The following decisions establish the intended architectural direction.

| Decision | Architecture |
|---|---|
| Runtime authority | MarketForge Live |
| Historical preparation | Standalone Bootstrap executable |
| Historical orchestration | Existing Forge Pipeline |
| Recent financial history | PostgreSQL recordings |
| Large dataset representation | Parquet publications |
| Temporary catch-up storage | Segmented stream publications |
| Session ownership | MarketForge Live |
| Process supervision | MarketForge Live |
| External communication | Through MarketForge Live |
| Internal communication | Existing Rust runtime interfaces |
| Financial integrity | Existing financial integrity authorities |
| Delivery integrity | Bootstrap coordination infrastructure |
| Final transition | Explicit handoff barrier and acknowledgment |

These decisions should remain stable unless implementation evidence
establishes a reason to reconsider them.

Exact schemas, interfaces, resource limits and physical storage
details remain subject to later investigation.

---

## 4. System Overview

```text
                      Downstream components
                               │
                      Bootstrap requests
                               │
                               ▼
                  ┌─────────────────────────┐
                  │    MarketForge Live     │
                  │                         │
                  │  Bootstrap Manager      │
                  │  Session Registry       │
                  │  Segment Manager        │
                  │  Handoff Controller     │
                  └────────────┬────────────┘
                               │
                       Spawn / Control / Stop
                               │
                               ▼
                  ┌─────────────────────────┐
                  │  marketforge-bootstrap  │
                  │                         │
                  │  Historical preparation │
                  │  PostgreSQL export      │
                  │  Reconciliation         │
                  │  Validation             │
                  │  Publication            │
                  └────────────┬────────────┘
                               │
                  ┌────────────┴─────────────┐
                  ▼                          ▼
          Historical Pipeline           PostgreSQL
                  │                          │
                  ▼                          ▼
          Historical data              Recorded data
                  │                          │
                  └────────────┬─────────────┘
                               ▼
                    Bootstrap publication
                               │
                               ▼
                       MarketForge Live
                               │
                     Segmented catch-up
                               │
                       Handoff barrier
                               │
                               ▼
                    Continuous execution
```

The architecture separates finite historical preparation from
continuous runtime coordination.

The Bootstrap executable prepares financial history.

MarketForge Live manages the transition into continuous execution.

---

## 5. Architectural Authorities

The system must preserve clearly defined ownership boundaries.

### 5.1 Historical Pipeline

The existing Historical Pipeline remains authoritative for:

- Historical acquisition.
- Historical archive management.
- Historical normalization.
- Historical publication generation.
- Historical dataset integrity.
- Historical financial processing.

Bootstrap must reuse this infrastructure.

It must not introduce a second Historical Pipeline.

### 5.2 PostgreSQL Recorder

The Live recorder remains authoritative for:

- Accepted financial recording.
- Durable recording identities.
- Committed recording positions.
- Recorded financial integrity evidence.
- Recording continuity.
- Recording retention.

Bootstrap reads the recorded history.

It must not independently redefine the recording contract.

### 5.3 Bootstrap Engine

The standalone Bootstrap Engine is responsible for:

- Executing prepared initialization workloads.
- Invoking the existing Historical Pipeline.
- Exporting required PostgreSQL recordings.
- Resolving compatible financial representations.
- Reconciling Historical and recorded observations.
- Establishing applicable financial coverage.
- Reusing compatible financial processing.
- Producing committed initialization publications.

It is a finite preparation worker.

It is not the continuous runtime authority.

### 5.4 MarketForge Live

MarketForge Live remains authoritative for:

- Current stream definitions.
- Current runtime generations.
- Financial publication authority.
- Required stream demand.
- Bootstrap session ownership.
- Bootstrap process supervision.
- Temporary segment production.
- Consumer coordination.
- Initialization progress.
- Catch-up.
- Final handoff.
- Runtime readiness.
- Cancellation and cleanup.

No Bootstrap component may establish a competing Live runtime.

### 5.5 Downstream Components

Each downstream component remains authoritative for its own
computational state.

For example:

- Spectra owns its financial analytical state.
- A feature processor owns its rolling feature windows.
- An ML component owns its model-specific inference state.
- A strategy owns its strategy initialization and execution state.

MarketForge Live coordinates these components.

It does not automatically assume ownership of their internal
financial algorithms.

---

## 6. Standalone Bootstrap Executable

Introduce a dedicated Rust executable:

```text
marketforge-bootstrap
```

The executable should have its own implementation area within
the Rust Engine.

Its entrypoint should remain thin.

The actual preparation functionality should reside in reusable
Bootstrap modules.

Conceptually:

```text
marketforge-bootstrap
        │
        ▼
Bootstrap job execution
        │
        ├── Historical Pipeline integration
        ├── PostgreSQL export
        ├── Reconciliation
        ├── Financial validation
        ├── Compatible financial processing
        └── Publication generation
```

The binary must be independently executable for:

- Development.
- Debugging.
- Verification.
- Prepared-job execution.
- Controlled offline preparation.

During managed Live operation, its lifecycle belongs exclusively
to MarketForge Live.

Independent execution must not imply independent ownership of
a running Live bootstrap session.

---

## 7. Executable Responsibilities

The Bootstrap executable should perform finite preparation work.

Potential responsibilities include:

| Operation | Responsibility |
|---|---|
| Export | Materialize PostgreSQL recordings into compatible publications |
| Reconcile | Combine Historical and recorded financial observations |
| Validate | Establish physical and financial compatibility |
| Prepare | Execute the complete finite preparation workflow |

These operation names are illustrative.

The final command-line interface must follow the established
MarketForge Engine executable conventions.

Do not introduce a separate executable for every internal
Bootstrap responsibility.

The initial architecture requires only one new standalone
Bootstrap executable.

---

## 8. Live-Managed Process Ownership

MarketForge Live starts and supervises the Bootstrap executable.

```text
MarketForge Live
        │
        ├── Create job
        ├── Allocate workspace
        ├── Spawn Bootstrap process
        ├── Observe execution
        ├── Receive progress
        ├── Receive publication result
        ├── Cancel when necessary
        └── Reap process
```

The Bootstrap process must not become an independently managed
background daemon.

Live must retain sufficient ownership to:

- Determine whether the process is running.
- Identify the associated Bootstrap session.
- Observe preparation progress.
- Request cancellation.
- Detect unexpected process termination.
- Verify successful preparation.
- Terminate the process when required.
- Release process resources.

Any Historical Pipeline subprocesses started during Bootstrap
execution must also remain within an explicitly owned process
lifecycle.

Cancelling Bootstrap must not leave uncontrolled acquisition,
normalization or processing subprocesses running indefinitely.

The exact process supervision mechanism belongs to:

```text
05-bootstrap-coordination.md
```

---

## 9. Bootstrap Process and Session Lifetimes

A Bootstrap process and a Bootstrap session are distinct entities.

### Bootstrap process

The standalone executable performs finite preparation.

Its lifetime may end as soon as a valid initialization publication
has been committed and its result has been communicated to Live.

### Bootstrap session

The session includes the complete transition from initialization
request to continuous execution.

Its lifetime may continue long after the Bootstrap executable
has terminated.

```text
Time ─────────────────────────────────────────────────────────►

Bootstrap process
[ Historical preparation ][ Publication ]
                                        │
                                        └── Process exits

Bootstrap session
[ Preparation ][ Initialization ][ Catch-up ][ Handoff ]
                                                       │
                                                       └── Live

Temporary segments
[ Segment 1 ][ Segment 2 ][ Segment 3 ] ... [ Final ]
                                                    │
                                                    └── Release

Permanent recording
[─────────────────────────────────────────────────────────────]
```

Do not retain an idle Bootstrap process merely because a downstream
component is still consuming historical data.

Live owns the remaining session lifecycle.

---

## 10. Historical Pipeline Integration

Bootstrap must reuse the existing Forge Historical Pipeline.

Conceptually:

```text
MarketForge Live
        │
        ▼
marketforge-bootstrap
        │
        ▼
Existing Forge Pipeline
        │
        ├── Acquisition
        ├── Archive resolution
        ├── Normalization
        └── Verified Historical publications
```

The Bootstrap executable may invoke existing Forge orchestration
through a controlled subprocess interface.

The actual integration mechanism must be established after
inspecting the available Pipeline interfaces.

Prefer a machine-readable prepared-job and result contract
over scraping human-readable terminal output.

Do not duplicate:

- Historical acquisition configuration.
- Financial catalogue resolution.
- Exchange archive discovery.
- Historical normalization.
- Historical publication registration.
- Existing Historical execution infrastructure.

Ordinary MarketForge Live operation must remain independent
of Python.

Requesting Bootstrap may require Forge and its associated
Historical Pipeline dependencies.

Missing Bootstrap prerequisites must not prevent ordinary
Live operation.

The detailed integration belongs to:

```text
02-historical-preparation.md
```

---

## 11. Financial History Architecture

Bootstrap draws financial history from three complementary sources.

```text
Past                                                     Present
 │                                                          │
 ▼                                                          ▼

Historical publications
[──────────────────────────────────────]

PostgreSQL recordings
                         [──────────────────────────────]

Current Live publications
                                             [───────────────►]
```

These sources may overlap.

Their financial coverage may differ by:

- Exchange.
- Instrument.
- Data channel.
- Native sequence domain.
- Available historical archives.
- Recording availability.
- Source integrity.
- Book reconstruction requirements.

Do not establish a single global timestamp boundary and assume
that it is valid for every financial Source.

Determine coverage and reconciliation independently for each
required financial input.

The resulting Bootstrap publication must represent the requested
logical financial history with explicit coverage evidence.

---

## 12. PostgreSQL Integration

PostgreSQL provides the rolling recent financial history required
to bridge Historical archive availability and continuous Live
execution.

Bootstrap must read the actual implemented recording schema.

The recording architecture is expected to preserve sufficient
information for:

- Trade reconstruction.
- Depth reconstruction.
- Native financial identity.
- Atomic event boundaries.
- Recording positions.
- Financial integrity observations.
- Relevant runtime and book generations.
- Applicable instrument specifications.

Do not assume that the current recorder already provides every
required property.

Recording development and verification must establish the actual
supported contract before Bootstrap implementation begins.

Bootstrap must not access PostgreSQL through uncontrolled queries
that ignore recording retention, transaction boundaries or
committed coverage.

The detailed export and reconciliation requirements belong to:

```text
03-recording-export-and-reconciliation.md
```

---

## 13. Initial Bootstrap Preparation

The initial preparation workflow conceptually operates as follows.

```text
Bootstrap request
        │
        ▼
Resolve required financial inputs
        │
        ▼
Prepare Historical Pipeline workload
        │
        ├─────────────────────────┐
        ▼                         ▼
Historical publications    PostgreSQL export
        │                         │
        └────────────┬────────────┘
                     ▼
             Source reconciliation
                     │
             Financial validation
                     │
             Compatible processing
                     │
                     ▼
             Bootstrap publication
```

Reconcile financial inputs before applying transformations wherever
necessary to preserve financial correctness.

Do not assume that independently merged or converted intervals
can be concatenated without affecting:

- Event ordering.
- Book reconstruction.
- Conversion reference eligibility.
- Conversion values.
- Financial state.
- Original event membership.

Where the existing Historical and Live contracts are compatible,
reuse the established Merge and Convert implementations.

Where they differ, establish an appropriate continuation
mechanism before declaring financial equivalence.

---

## 14. Bootstrap Publication

The finite preparation result should be represented as a managed
financial publication.

The publication should reuse existing MarketForge conventions
where appropriate:

- Prepared jobs.
- Immutable committed outputs.
- Manifest-defined file inventories.
- Parquet financial representations.
- Publication checksums.
- Original Source provenance.
- Explicit validation evidence.

An illustrative structure is:

```text
<bootstrap-publication>/
├── manifest.json
├── bootstrap-job.json
├── coverage.json
├── reconciliation.json
├── integrity.json
├── publication-checksums.json
└── timeline/
    ├── part-000000.parquet
    ├── part-000001.parquet
    └── part-000002.parquet
```

The final structure must be derived from the existing publication
architecture.

Do not introduce duplicate metadata files when existing manifests
can express the required information correctly.

A Bootstrap publication must identify the financial inputs,
processing configuration and positions it actually represents.

It must not claim to represent newly arriving observations beyond
its established preparation boundary.

---

## 15. Continuous Live Execution During Preparation

Bootstrap preparation may require a substantial amount of time.

For example:

```text
12:00 — Bootstrap requested

12:00–13:00
    Historical acquisition
    Historical normalization
    PostgreSQL export
    Reconciliation
    Financial processing

13:00 — Initial publication ready
```

During the entire preparation period, MarketForge Live continues
receiving financial observations.

These observations must remain available to the initialization
session.

The architecture must not assume that preparation finishes quickly
enough for the remaining observations to fit in memory.

Do not pause market acquisition while preparing historical data.

Do not pause unrelated financial processing.

Do not require existing consumers to wait for a new consumer's
initialization.

---

## 16. Temporary Segmented Stream Buffer

MarketForge Live may temporarily retain relevant accepted stream
publications and materialize them into immutable disk segments.

```text
Accepted Live publications
             │
             ▼
     Bounded memory buffer
             │
       Flush threshold
             │
             ▼
       Parquet segment
             │
             ▼
     Committed inventory
```

The temporary segment infrastructure exists to support catch-up
during potentially long-running initialization.

It must preserve applicable:

- Stream identity.
- Runtime generation.
- Financial publication positions.
- Original financial event boundaries.
- Financial integrity evidence.
- Physical segment integrity.
- Segment ordering.
- Consumer ownership.

Only newly accepted observations should be segmented.

Do not repeatedly dump a component's complete internal memory.

Computational state checkpoints and financial stream segments are
different architectural concepts.

Temporary segment production should be restricted to the streams
or processing boundaries required by active Bootstrap sessions.

The detailed segment lifecycle belongs to:

```text
04-segmented-stream-buffer.md
```

---

## 17. Logical History Instead of Physical Concatenation

The initialization dataset may consist of multiple independently
committed physical publications.

```text
Initial Bootstrap publication
             │
             ▼
      Recorded segment 1
             │
             ▼
      Recorded segment 2
             │
             ▼
      Recorded segment 3
             │
             ▼
      Final Live buffer
             │
             ▼
      Continuous Live
```

These components form one logical financial history when their
boundaries have been established correctly.

It is not necessary to repeatedly concatenate all Parquet files
into one increasingly large physical file.

Prefer ordered publication inventories and position-aware readers.

Physical file boundaries must not independently establish:

- Financial event boundaries.
- Source generations.
- Book generations.
- Processing resets.
- Conversion reference resets.
- Consumer readiness.

A file is a storage unit.

A financial stream is a logical execution contract.

---

## 18. Financial and Delivery Integrity

The architecture distinguishes two integrity responsibilities.

### 18.1 Financial Integrity

Existing MarketForge financial components establish applicable:

- Native event identity.
- Trade continuity.
- Depth synchronization.
- Financial recovery.
- Quantity correctness.
- Financial ordering.
- Conversion correctness.
- Source provenance.

Bootstrap must reuse these authorities.

### 18.2 Delivery Integrity

Bootstrap establishes whether previously accepted observations
have been:

- Recorded.
- Exported.
- Materialized.
- Transferred.
- Consumed.
- Applied.

without unexplained omissions, duplication, corruption or
incompatible authority changes.

Previously accepted Live observations should not require repeated
exchange normalization and full financial validation merely
because they have been written into a temporary segment.

However, their original financial integrity evidence must remain
available.

Delivery integrity must not be interpreted as proof of complete
exchange coverage.

An internally coherent stream can still contain explicitly
unverified market coverage.

Preserve this distinction throughout the architecture.

---

## 19. Processing Graph Architecture

MarketForge Live may eventually manage a graph containing many
different stateful processing components.

```text
                         Exchange Sources
                                │
                         Normalized Sources
                                │
                              Merge
                                │
                             Convert
                                │
                             Spectra
                                │
                       Feature Generation
                                │
                            ML Inference
                                │
                         Trading Strategy
```

Individual components may have different:

- Initialization requirements.
- Upstream dependencies.
- Required observation intervals.
- Processing-state requirements.
- Computational costs.
- Consumption rates.
- Readiness conditions.

Bootstrap must support these differences.

Do not require every component to request or process the entire
raw financial history independently when compatible upstream
initialization results can be reused.

Do not assume that all downstream components use the same
historical lookback interval.

The coordinator must determine the applicable initialization
requirements of the requested processing graph.

---

## 20. Internal and External Components

The architecture must support components executing both inside
and outside the MarketForge Live process.

### Internal components

```text
MarketForge Live
├── StreamRouter
├── Merge
├── Convert
├── Spectra
├── Feature processor
└── Bootstrap Manager
```

Internal components should reuse existing Rust execution and
communication infrastructure.

Do not introduce unnecessary socket serialization between
components already sharing the same process.

### External components

```text
MarketForge Live
        │
    Existing IPC
        │
        ├── External Spectra
        ├── Python feature pipeline
        ├── ML inference service
        └── Trading strategy
```

External components communicate with MarketForge Live.

They must not communicate directly with the Bootstrap executable
during managed operation.

Both integration models must follow equivalent financial
initialization and continuity requirements.

---

## 21. Communication Architecture

Separate control communication from financial data delivery.

```text
Control plane:

Downstream component
        │
        ▼
MarketForge Live
        │
        ▼
Bootstrap process
```

```text
Financial data plane:

Bootstrap publication ─────┐
                           │
Temporary segments ────────┼── Live-managed consumption
                           │
Continuous publications ──┘
```

The control plane coordinates:

- Initialization requests.
- Prepared jobs.
- Progress.
- Publication availability.
- Consumer readiness.
- Cancellation.
- Handoff.
- Failures.
- Cleanup.

The financial data plane delivers:

- Initial financial history.
- Subsequent recorded observations.
- Temporary segments.
- Continuous financial publications.

Large financial payloads should not unnecessarily pass through
the Bootstrap process control channel.

Reuse Parquet for large local financial datasets where appropriate.

The detailed communication contracts belong to:

```text
08-communication-protocol.md
```

---

## 22. Live Bootstrap Manager

Introduce a Bootstrap management capability within the existing
MarketForge Live application.

Its conceptual responsibilities are:

```text
Bootstrap Manager
├── Request admission
├── Session allocation
├── Dependency resolution
├── Required demand ownership
├── Recording retention protection
├── Bootstrap process supervision
├── Publication acceptance
├── Segment ownership
├── Consumer progress
├── Catch-up coordination
├── Handoff coordination
├── Cancellation
└── Cleanup
```

The Bootstrap Manager must integrate with existing Live authorities.

It must not create an independent replacement for:

- StreamGraph.
- DemandRegistry.
- StreamRuntimeRegistry.
- LifecyclePlanner.
- StreamRouter.
- ProcessingService.
- LiveApplication.

It coordinates initialization using those existing components.

Do not duplicate their lifecycle or publication responsibilities.

---

## 23. Bootstrap Session Ownership

Every managed initialization operation belongs to an explicit
Bootstrap session.

A session should identify its applicable:

- Requesting component.
- Requested financial streams.
- Required upstream dependencies.
- Requested historical coverage.
- Pinned definition revisions.
- Resource ownership.
- Bootstrap preparation process.
- Committed publication references.
- Segment inventory.
- Consumer progress.
- Handoff state.
- Failure state.

The precise session model remains deferred.

Session identity must remain distinct from:

- Persistent stream identity.
- Runtime generation.
- Historical dataset identity.
- Recording position.
- Bootstrap publication identity.
- Consumer subscription identity.

Do not overload one identifier to represent all of these concepts.

---

## 24. Catch-Up and Convergence

Bootstrap must support accelerated consumption of newly accumulated
observations.

The initial preparation process should not be repeatedly executed
merely because additional Live observations have arrived.

Use committed recordings and temporary segments to provide
incremental catch-up.

```text
Historical preparation
          │
          ▼
Historical initialization
          │
          ▼
Recorded catch-up
          │
          ▼
Temporary segment consumption
          │
          ▼
Final buffered observations
          │
          ▼
Continuous execution
```

Catch-up is not guaranteed to converge.

For a consumer to approach continuous execution, its effective
processing capacity must exceed the incoming workload over an
appropriate period.

The coordinator must support explicit failure or cancellation when
a session cannot converge within its applicable resource limits.

Do not discard required financial observations merely to make
the reported backlog smaller.

---

## 25. Final Handoff

The final transition into continuous execution must be coordinated
by MarketForge Live.

It must establish an authoritative boundary between:

```text
Initialization and catch-up observations
```

and:

```text
Subsequent continuous Live publications
```

The handoff must account for:

- Required input identities.
- Relevant runtime generations.
- Applicable recording positions.
- Financial event boundaries.
- Pending processing observations.
- Consumer-applied positions.
- Existing delivery ownership.

A successful handoff requires more than notification that
the Bootstrap executable has finished.

It requires evidence that the requesting component has completed
the applicable initialization and can continue from the established
boundary.

Do not stop temporary segment production prematurely.

Do not release files still required by other consumers.

Permanent PostgreSQL recording remains independent of
Bootstrap session completion.

The detailed transition belongs to:

```text
07-live-handoff.md
```

---

## 26. Financial Processing State

The transition between Historical and Live input delivery must
preserve or correctly reconstruct the relevant computational state.

Examples include:

```text
Merge
├── Pending events
├── Watermarks
└── Ordering frontier

Convert
├── Reference prices
├── Reference timestamps
└── Selected financial paths

Spectra
├── Reconstructed books
├── Historical liquidity observations
└── Analytical state

Feature generation
├── Rolling windows
├── Statistical state
└── Feature history
```

Do not assume that a completed finite Historical operation
automatically contains the state required to continue the
corresponding Live operation.

In particular, finite end-of-input processing may emit observations
that a continuous event-time processor would still retain.

The architecture must establish compatible state and output
frontiers before combining independently processed intervals.

Potential implementation directions include:

- Replaying compatible inputs into a continuous processor.
- Transferring a validated processing checkpoint.
- Reconstructing required state from retained history.
- Attaching to an existing processor at a verified output boundary.

Select the applicable mechanism based on the actual financial
operation and its implementation.

The detailed requirements belong to:

```text
06-processing-state-and-dependencies.md
```

---

## 27. Public Stream Isolation

Bootstrap sessions must not inject historical observations into
already running public Live streams.

```text
                     Existing Live stream
                             │
              ┌──────────────┼──────────────┐
              ▼              ▼              ▼
         Consumer A     Consumer B     Consumer C
             LIVE           LIVE       BOOTSTRAP
```

Consumer C's initialization must not cause Consumers A and B to
receive historical observations again.

Initialization and catch-up belong to an explicitly owned
consumer session or private processing continuation.

Reuse existing exchange connections and Source acquisition
where financially and operationally appropriate.

Do not create duplicate exchange connections merely because
another component requires historical initialization.

---

## 28. Resource Architecture

Every Bootstrap responsibility must have explicit resource
ownership.

Applicable resources include:

| Resource | Intended authority |
|---|---|
| Bootstrap child process | Live Bootstrap Manager |
| Historical Pipeline subprocesses | Supervised Bootstrap execution |
| PostgreSQL connections | Authorized export or recording reader |
| Historical input publications | Existing Historical infrastructure |
| Initial Bootstrap publication | Bootstrap session |
| Temporary segment files | Live Segment Manager |
| Segment memory buffers | Live Segment Manager |
| Consumer progress | Live Bootstrap session |
| Financial computation state | Owning processor |
| Required Source demand | Existing DemandRegistry |
| Final delivery buffer | Live handoff infrastructure |

The implementation must remain bounded in:

- Concurrent sessions.
- Child processes.
- Memory.
- Disk.
- Database connections.
- Pending messages.
- Retained publications.
- Execution duration.
- Consumer backlog.

Exact limits must be established using actual operational
requirements and measurements.

---

## 29. Failure Boundaries

Failures must remain associated with the responsible subsystem.

Examples:

```text
Historical acquisition failure
        → Bootstrap preparation failure

PostgreSQL coverage unavailable
        → Recording or reconciliation limitation

Conflicting financial observations
        → Reconciliation failure

Temporary disk capacity exhausted
        → Segment production failure

Consumer cannot converge
        → Catch-up failure

Generation changes during transition
        → Handoff revalidation or failure

Bootstrap child process exits unexpectedly
        → Supervised preparation failure
```

A Bootstrap failure must not unnecessarily terminate:

- The Live application.
- Healthy financial Sources.
- Independent processing components.
- Existing continuous consumers.
- Permanent PostgreSQL recording.

Do not propagate a session-specific resource failure into unrelated
financial execution unless required by an actual shared authority
failure.

---

## 30. Proposed Source Organization

The following structure is illustrative.

Inspect the actual Engine organization before creating files.

```text
engine/src/
├── historical/
├── live/
├── shared/
│
├── bootstrap/
│   ├── mod.rs
│   ├── job/
│   ├── pipeline/
│   ├── export/
│   ├── reconciliation/
│   ├── validation/
│   ├── processing/
│   ├── publication/
│   └── control/
│
└── bin/
    └── marketforge-bootstrap.rs
```

Live-specific coordination may reside within:

```text
engine/src/live/bootstrap/
├── mod.rs
├── manager/
├── process/
├── sessions/
├── segments/
├── catchup/
└── handoff/
```

Shared financial and storage primitives should remain within
their existing appropriate shared implementation areas.

Do not move existing functioning modules merely to reproduce
this proposed directory structure.

The architectural responsibility boundaries are more important
than the exact physical file hierarchy.

---

## 31. Cargo Feature Independence

Bootstrap should be an optional Engine capability.

Ordinary Live operation must not require every Bootstrap
dependency.

Conceptually:

```text
marketforge-live
    └── Existing Live dependencies

marketforge-bootstrap
    ├── Historical preparation dependencies
    ├── PostgreSQL export dependencies
    └── Parquet dependencies
```

Live-managed Bootstrap coordination may require an appropriate
optional integration capability.

The standalone streaming client must not automatically depend
on the entire Historical or Bootstrap Engine.

Where a client-side Parquet reader is required for initialization,
consider an optional client feature.

Inspect the actual Cargo feature architecture before establishing
the final dependency structure.

Do not introduce circular architectural dependencies between
Bootstrap preparation and continuous Live execution.

---

## 32. Observability

Bootstrap should integrate with the existing MarketForge
observability infrastructure.

Relevant observations may include:

- Active Bootstrap sessions.
- Current preparation stage.
- Bootstrap process status.
- Historical preparation duration.
- Exported recording ranges.
- Reconciliation results.
- Financial coverage.
- Committed temporary segments.
- Retained segment bytes.
- Consumer backlog.
- Catch-up rate.
- Live production rate.
- Estimated convergence.
- Component readiness.
- Handoff state.
- Failure reasons.
- Resource cleanup status.

Reuse existing metrics and management mechanisms where appropriate.

Future Ratatui views may expose Bootstrap sessions and their
associated progress.

Do not introduce a separate monitoring server solely for
Bootstrap.

---

## 33. Development Order

Bootstrap development must follow the prerequisite recording work.

The expected sequence is:

```text
Live financial infrastructure
              │
              ▼
Live execution verification
              │
              ▼
PostgreSQL recording implementation
              │
              ▼
PostgreSQL recording verification
              │
              ▼
Actual recorded financial data
              │
              ▼
Bootstrap architecture reassessment
              │
              ▼
Standalone Bootstrap preparation
              │
              ▼
Recording export and reconciliation
              │
              ▼
Temporary segmented buffering
              │
              ▼
Live session coordination
              │
              ▼
Processing-state continuation
              │
              ▼
Coordinated Live handoff
              │
              ▼
Integrated verification
```

Do not begin implementation solely because these reference
documents have been completed.

Actual prerequisite capabilities must be established.

---

## 34. Unresolved Architectural Questions

The following require investigation during future implementation:

1. Exact PostgreSQL recording representation.
2. Recording-to-Router position correspondence.
3. Historical and recorded financial compatibility.
4. Bootstrap prepared-job schema.
5. Historical Pipeline invocation interface.
6. Source versus Derived temporary segmentation.
7. Temporary segment sharing between consumers.
8. Segment retention and cleanup.
9. Child-process communication framing.
10. Bootstrap process reuse versus one process per job.
11. Session recovery after process failure.
12. Required financial checkpoints.
13. Derived output frontier representation.
14. Internal and external consumer acknowledgment contracts.
15. Catch-up convergence limits.
16. Optional Cargo feature boundaries.
17. Publication reader compatibility.
18. Required operational measurements.

These questions must not be resolved through arbitrary assumptions.

Use the actual repository, recording implementation, financial
contracts and recorded workloads.

---

## 35. Related Reference Documents

| Document | Responsibility |
|---|---|
| `02-historical-preparation.md` | Existing Historical Pipeline integration |
| `03-recording-export-and-reconciliation.md` | PostgreSQL export and financial history reconciliation |
| `04-segmented-stream-buffer.md` | Temporary disk-backed catch-up |
| `05-bootstrap-coordination.md` | Live session and process ownership |
| `06-processing-state-and-dependencies.md` | Stateful component initialization |
| `07-live-handoff.md` | Continuous delivery transition |
| `08-communication-protocol.md` | Internal and external communication |
| `09-verification.md` | Financial and operational verification |

These documents provide architectural direction.

They do not replace inspection of the actual implementation.

---

## 36. Final Architectural Principle

MarketForge Live is the sole runtime authority for managed
Bootstrap sessions.

The standalone Bootstrap executable is a supervised finite
preparation worker.

The existing Historical Pipeline supplies long-term financial
history.

PostgreSQL supplies recent recorded financial history.

Temporary segments retain newly accepted observations during
long-running initialization.

Downstream components own their computational state.

MarketForge Live coordinates initialization, catch-up, readiness
and handoff.

The complete architecture must establish a coherent transition
from historical financial observations into continuous execution
without unexplained gaps, duplicate observations or incompatible
financial state.

Preserve existing MarketForge infrastructure.

Do not create competing runtime authorities.

Do not duplicate established financial processing.

Do not compromise existing Live consumers.
