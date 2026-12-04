# MarketForge Bootstrap — Architecture and Development References

## 1. Status

Status: Deferred development.

Bootstrap is a planned MarketForge subsystem.

Implementation must not begin until the prerequisite Live financial
recording infrastructure has been implemented, verified and exercised
using actual financial market data.

The documents in this directory preserve architectural discussions,
established design decisions, intended responsibilities and unresolved
implementation questions.

They are development references, not immediate implementation assignments.

---

## 2. Objective

MarketForge Bootstrap provides historical initialization for stateful
financial processing components before they transition into continuous
Live execution.

It must support initialization using financial observations originating
from:

- Historical Pipeline publications.
- Recent PostgreSQL recordings.
- Temporary Live stream segments.
- Continuous Live publications.

The objective is to establish one coherent logical financial history
across these storage and execution boundaries.

Bootstrap is not specific to order books.

It must eventually support:

- Trade history.
- Depth history.
- Merged financial streams.
- Converted financial streams.
- Financial indicators.
- Spectra calculations.
- Feature generation.
- Machine learning pipelines.
- Trading strategies.
- Future stateful financial processing components.

---

## 3. Development Prerequisites

Before implementing Bootstrap, establish the correctness of:

- Live financial acquisition.
- Trade normalization.
- Depth normalization.
- Financial integrity processing.
- Financial recovery.
- Source lifecycle management.
- Stream routing.
- Merge processing.
- Convert processing.
- PostgreSQL recording.
- Durable recording identity.
- Recording continuity evidence.
- Recording retention.
- Reconstruction of recorded depth state.
- PostgreSQL recording verification.

Actual recorded financial data must be available.

Synthetic fixtures alone are insufficient to establish the complete
Bootstrap architecture.

Inspect the actual implemented PostgreSQL schema, recording contract,
publication semantics and runtime ownership before beginning development.

Do not design against assumptions concerning the future recorder.

---

## 4. Architectural Overview

```text
                      Downstream components
                              │
                              ▼
                       MarketForge Live
                              │
                     Bootstrap Manager
                              │
                     Spawn / Control / Stop
                              │
                              ▼
                    marketforge-bootstrap
                              │
           ┌──────────────────┴──────────────────┐
           ▼                                     ▼
   Historical Pipeline                  PostgreSQL recordings
           │                                     │
           ▼                                     ▼
   Historical publications                Recent financial history
           │                                     │
           └──────────────────┬──────────────────┘
                              ▼
                     Financial reconciliation
                              │
                     Integrity verification
                              │
                     Bootstrap publication
                              │
                              ▼
                     MarketForge Live
                              │
                Temporary stream segments
                              │
                     Coordinated handoff
                              │
                              ▼
                     Continuous consumption
```

MarketForge Live remains the central runtime authority.

The Bootstrap binary is a supervised preparation worker.

Downstream components do not independently coordinate Bootstrap.

---

## 5. Runtime Authority

MarketForge Live owns:

- Bootstrap session creation.
- Bootstrap process supervision.
- Bootstrap process termination.
- Required stream demand.
- Session resource ownership.
- Temporary stream segmentation.
- Component initialization status.
- Consumer progress.
- Catch-up coordination.
- Final handoff.
- Cancellation.
- Failure handling.
- Temporary resource cleanup.

No downstream component may independently establish a competing
Bootstrap authority.

Internal and external components request initialization through
MarketForge Live.

---

## 6. Standalone Bootstrap Binary

Introduce a dedicated executable:

```text
marketforge-bootstrap
```

The executable belongs to a dedicated Bootstrap implementation area
within the Rust Engine.

Its intended responsibilities are:

- Invoke the existing Historical Pipeline when required.
- Resolve prepared historical inputs.
- Export PostgreSQL recordings.
- Validate publication integrity.
- Reconcile Historical and recorded financial observations.
- Establish financial coverage.
- Reuse existing financial processing where applicable.
- Produce committed Bootstrap publications.
- Report progress and execution outcomes to Live.

The binary must remain independently executable and testable.

During managed Live operation, its process lifecycle belongs to Live.

The binary must not establish its own independent runtime registry,
stream manager or continuous execution authority.

Do not introduce additional standalone executables unless a demonstrated
architectural requirement justifies them.

---

## 7. Existing Pipeline Reuse

Bootstrap must reuse the existing Historical Pipeline.

Do not implement another:

- Historical acquisition system.
- Exchange normalization system.
- Financial catalogue.
- Merge engine.
- Conversion engine.
- Dataset registry.
- Historical publication reader.

The exact integration mechanism must be established during
implementation.

The existing Forge orchestration may be invoked through a controlled
subprocess interface.

Ordinary Live execution must remain independent of Python.

Bootstrap-specific historical preparation may require Forge and its
associated dependencies.

---

## 8. Financial Data Sources

Bootstrap combines three complementary financial data authorities.

### Historical Pipeline

Provides available long-term financial history through existing
verified Historical publications.

### PostgreSQL Recording

Provides recent financial history that may not yet be available
through historical archives.

### Continuous Live

Provides newly accepted financial observations while Bootstrap
preparation and consumer initialization are progressing.

These authorities may overlap.

Their boundaries must be reconciled explicitly.

Timestamp proximity alone does not establish financial continuity.

---

## 9. Initial Preparation

The initial preparation process conceptually performs:

1. Resolve the requested financial stream and its dependencies.
2. Pin the applicable stream definitions and revisions.
3. Acquire required Live demand.
4. Protect required recorded history from retention.
5. Establish temporary catch-up ownership.
6. Invoke the existing Historical Pipeline.
7. Export the required PostgreSQL recordings.
8. Reconcile overlapping financial observations.
9. Establish applicable coverage and integrity.
10. Apply required compatible financial processing.
11. Commit the initial Bootstrap publication.
12. Notify MarketForge Live.

The actual implementation must distinguish market observations from
initialization context, reconstruction-only observations and financial
control events.

Do not process independently transformed intervals and concatenate
them unless their financial equivalence has been established.

---

## 10. Long-Running Bootstrap Preparation

Historical preparation may require minutes or hours.

Continuous Live execution must remain operational throughout this
period.

Do not assume that Bootstrap preparation completes before additional
financial observations arrive.

The architecture must support:

- Accumulating new financial observations.
- Bounded memory consumption.
- Temporary disk-backed catch-up.
- Progressive consumer initialization.
- Explicit convergence monitoring.
- Resource exhaustion.
- Cancellation.
- Failure without successful handoff.

A Bootstrap session may never catch up if its effective consumption
rate is insufficient.

The system must report this condition explicitly.

It must not silently skip required financial observations to declare
successful initialization.

---

## 11. Temporary Segmented Stream Buffer

Live may temporarily retain accepted stream publications in a bounded
memory buffer.

When an applicable threshold is reached, the buffer is materialized
into an immutable Parquet segment.

Possible flush conditions include:

- Retained byte threshold.
- Retained event threshold.
- Elapsed time.
- Explicit coordination barrier.
- Controlled shutdown.

Each segment must preserve sufficient information to establish:

- Stream identity.
- Runtime generation.
- Applicable recording or publication position.
- First and last represented positions.
- Financial event boundaries.
- Event count.
- Schema identity.
- Applicable integrity evidence.
- Physical file integrity.

Only completely committed segments may be consumed.

Physical filenames are organizational identifiers.

They are not the authoritative financial ordering mechanism.

The ordered segment inventory and position metadata establish the
logical sequence.

Do not repeatedly serialize the complete internal memory state of a
processing component.

Segment newly accepted observations.

Computational checkpoints are a separate responsibility.

---

## 12. Financial Validation and Delivery Validation

Distinguish two different validation responsibilities.

### Financial validation

Establishes that observations satisfy the applicable financial
normalization, integrity, recovery and processing contracts.

Reuse existing MarketForge financial authorities.

### Delivery validation

Establishes that accepted observations have been retained, transferred
and consumed without unexplained omissions, duplication, corruption
or incompatible generation changes.

Temporary segments containing previously accepted Live observations
should not undergo unnecessary repeated financial normalization
and integrity processing.

However, they must preserve the original financial evidence.

The segment and handoff infrastructure must still verify:

- Position continuity.
- Segment completeness.
- File integrity.
- Financial identity compatibility.
- Generation compatibility.
- Correct subscription boundaries.
- Consumer acknowledgments.

Previously accepted financial data is not automatically proof of
complete exchange coverage.

Preserve all applicable Source integrity limitations.

---

## 13. Incremental Catch-Up

Do not repeatedly execute the complete Historical Pipeline during
catch-up.

The initial preparation produces the required finite historical
publication.

Subsequent observations should be obtained through:

- Committed PostgreSQL recording ranges.
- Temporary committed stream segments.
- A bounded final Live buffer.

Select the appropriate mechanism according to the actual recording
and processing contracts.

Conceptually:

```text
Initial Bootstrap publication
             ↓
Recorded catch-up interval
             ↓
Committed temporary segments
             ↓
Bounded final Live buffer
             ↓
Continuous Live
```

The complete sequence forms one logical financial history.

Physical Parquet concatenation is not necessarily required.

---

## 14. Processing State Continuity

Bootstrap must preserve or correctly reconstruct the financial state
required by downstream components.

Examples include:

- Native order-book state.
- Merge ordering state.
- Pending Merge observations.
- Event-time watermarks.
- Conversion reference state.
- Rolling financial windows.
- Spectra state.
- Feature generation state.
- Model-specific initialization requirements.
- Strategy initialization state.

Do not assume that processing independent batches and concatenating
their outputs is equivalent to continuous execution.

Do not assume that a finite Historical operation can transition
directly into continuous processing without preserving its relevant
state.

The relationship between Historical processing, Live processing and
stateful continuation must be established explicitly.

---

## 15. Downstream Components

The future MarketForge runtime may contain a processing graph such as:

```text
Source
   ↓
Merge
   ↓
Convert
   ↓
Spectra
   ↓
Feature generation
   ↓
Machine learning
   ↓
Trading strategy
```

Different components may require different historical initialization
intervals and computational state.

Different components may also catch up at different speeds.

MarketForge Live must coordinate these dependencies and their
initialization readiness.

A component becoming ready does not automatically establish that
all downstream components are ready.

Support both:

- Internal components executing within MarketForge Live.
- External components communicating through supported IPC.

Both must follow equivalent initialization and continuity contracts.

---

## 16. Communication Architecture

Establish three distinct communication responsibilities.

### Live to Bootstrap

Supervised child-process control.

Required conceptual operations:

- Prepare.
- Progress.
- Status.
- Publication ready.
- Cancel.
- Failure.
- Shutdown.

### Downstream component to Live

Initialization and session coordination.

Required conceptual operations:

- Request bootstrap.
- Observe progress.
- Receive publication references.
- Report consumed positions.
- Report component readiness.
- Acknowledge handoff.
- Cancel initialization.

### Financial data delivery

Reuse appropriate existing financial delivery mechanisms:

- Parquet publications.
- Committed temporary segments.
- Internal Router subscriptions.
- Existing Unix streaming infrastructure.

Control messages must remain distinct from large financial payloads.

Exact IPC schemas and transport details remain deferred implementation
decisions.

---

## 17. Bootstrap Session Lifecycle

A Bootstrap session conceptually progresses through:

```text
REQUESTED
    ↓
PLANNING
    ↓
PREPARING
    ↓
PUBLICATION_READY
    ↓
INITIALIZING
    ↓
CATCHING_UP
    ↓
HANDOFF_PENDING
    ↓
LIVE
```

Applicable terminal states include:

```text
FAILED
CANCELLED
```

The standalone Bootstrap process and the Bootstrap session have
different lifetimes.

The process may terminate once its preparation work is complete.

MarketForge Live retains ownership of the session, temporary data
and subsequent handoff.

---

## 18. Final Live Handoff

The final transition requires an explicit coordination barrier.

Conceptually:

```text
Live establishes handoff boundary
                 ↓
Live seals final required segment
                 ↓
Live retains subsequent observations
                 ↓
Consumer applies final recorded observations
                 ↓
Consumer acknowledges exact consumed positions
                 ↓
Live verifies continuity
                 ↓
Buffered observations are delivered
                 ↓
Continuous Live consumption
```

A consumer must acknowledge actual consumption and application of
the required initialization data.

Merely receiving a publication reference or reading a file does not
establish component readiness.

For multiple inputs, the handoff boundary must describe every required
input position and generation.

For Derived streams, the boundary must additionally account for the
actual financial output frontier and relevant processing state.

Do not terminate temporary segment production before the handoff
has been established successfully.

Do not delete segments still required by another consumer.

Permanent PostgreSQL recording continues independently.

---

## 19. Isolation

Bootstrap must not interfere with existing Live consumers.

Do not inject historical observations into an already running public
Live stream.

Historical initialization belongs to a private session or an
explicitly owned processing continuation.

Existing algorithms must not receive duplicate historical observations
because another algorithm requested initialization.

Reuse existing exchange acquisition and financial Source ownership.

Do not create unnecessary duplicate exchange connections.

---

## 20. Resource Ownership

Bootstrap resources must remain bounded.

Account for:

- Child processes.
- Historical Pipeline subprocesses.
- PostgreSQL connections.
- Temporary files.
- Committed segment files.
- Retained observations.
- Memory buffers.
- Disk consumption.
- Session duration.
- Consumer progress.
- Required recording retention.
- Processing resources.

Cancellation and failure must release owned resources.

Required history must remain protected while valid consumers depend
on it.

A stalled or abandoned Bootstrap session must not retain unlimited
resources.

---

## 21. Reference Documents

```text
README.md
01-architecture.md
02-historical-preparation.md
03-recording-export-and-reconciliation.md
04-segmented-stream-buffer.md
05-bootstrap-coordination.md
06-processing-state-and-dependencies.md
07-live-handoff.md
08-communication-protocol.md
09-verification.md
```

Each document provides focused architectural guidance for its
corresponding subsystem.

The current implementation and verified financial contracts remain
authoritative over outdated planning details.

---

## 22. Unresolved Design Questions

The following decisions require investigation after PostgreSQL
recording development:

- Exact recorded financial schema.
- Durable recording position allocation.
- Router-to-recording position correspondence.
- Historical and recorded Source reconciliation.
- Source and Derived segmentation policies.
- Segment physical representation.
- Segment size and flushing thresholds.
- Shared segments between concurrent sessions.
- Financial processing-state continuation.
- Derived output frontier coordination.
- IPC message framing and schemas.
- Bootstrap process reuse.
- Crash recovery.
- Session persistence.
- Resource and convergence limits.
- Consumer acknowledgment granularity.
- Temporary publication retention.

Do not silently resolve these questions through arbitrary implementation
assumptions.

Establish the relevant requirements using the actual implementation,
recorded financial data and operational measurements.

---

## 23. Instructions for Future Implementation

Before implementing Bootstrap:

1. Inspect the current repository.
2. Read all Bootstrap reference documents.
3. Inspect the implemented PostgreSQL recording contract.
4. Inspect actual recorded financial datasets.
5. Identify existing reusable infrastructure.
6. Identify architectural changes since these notes were written.
7. Resolve the remaining design questions.
8. Produce a concrete implementation plan.
9. Establish acceptance criteria.
10. Implement and verify incrementally.

Preserve functioning MarketForge components.

Do not create redundant financial processing infrastructure.

Do not treat these architectural notes as proof that any particular
capability has already been implemented.

---

## 24. Final Architectural Principle

MarketForge Live owns runtime coordination.

The standalone Bootstrap binary prepares verified finite financial
history.

PostgreSQL provides recent recorded financial history.

Temporary segments bridge long-running initialization into continuous
execution.

Downstream components own their computational state.

Existing financial integrity authorities establish financial correctness.

Bootstrap coordination establishes continuity of initialization and
delivery.

The complete architecture must allow stateful financial components
to transition from historical initialization into continuous Live
execution without unexplained missing or duplicated observations.
