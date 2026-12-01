# 05 — Bootstrap Coordination

## 1. Status

Status: Architectural reference — deferred implementation.

This document describes the Live-owned coordination mechanism
responsible for managing Bootstrap execution and the transition
from historical initialization into continuous Live processing.

Implementation must begin after the prerequisite PostgreSQL
recording infrastructure has been implemented, verified and
exercised using actual financial market data.

The existing Live runtime, resource management, recording and
publication authorities must remain authoritative.

---

## 2. Objective

MarketForge Live must provide a centralized coordination mechanism
for initializing stateful financial processing components.

The coordination mechanism must manage:

- Bootstrap requests.
- Resource admission.
- Session creation.
- Required stream dependencies.
- Recording retention protection.
- Temporary segment production.
- Bootstrap process supervision.
- Preparation progress.
- Preparation result acceptance.
- Consumer initialization.
- Incremental catch-up.
- Continuous handoff.
- Cancellation.
- Resource cleanup.

The standalone Bootstrap executable performs finite preparation
work.

MarketForge Live owns the complete initialization lifecycle.

Downstream components must communicate with Live rather than
independently controlling Bootstrap execution.

---

## 3. Central Bootstrap Authority

Introduce a Bootstrap Manager within the existing MarketForge Live
application.

Conceptually:

```text
MarketForge Live
├── Application runtime
├── Resource Manager
├── StreamGraph
├── DemandRegistry
├── StreamRuntimeRegistry
├── StreamRouter
├── ProcessingService
├── PostgreSQL recorder
│
└── Bootstrap Manager
    ├── Request admission
    ├── Session management
    ├── Process supervision
    ├── Segment coordination
    ├── Preparation acceptance
    ├── Consumer progress
    ├── Catch-up coordination
    ├── Handoff coordination
    └── Cleanup
```

The Bootstrap Manager must reuse existing Live authorities.

It must not establish an independent replacement for:

- Stream lifecycle management.
- Dependency resolution.
- Resource allocation.
- Financial publication authority.
- Financial integrity processing.
- PostgreSQL recording.
- Processing execution.

The Bootstrap Manager coordinates these existing capabilities
for the specific purpose of initialization.

---

## 4. Responsibility Separation

### 4.1 MarketForge Live

Live owns:

- Initialization request admission.
- Resource allocation.
- Stream dependency resolution.
- Runtime generation authority.
- Required stream demand.
- Bootstrap process supervision.
- Temporary segmentation.
- Consumer initialization state.
- Catch-up.
- Final handoff.
- Session termination.

### 4.2 Standalone Bootstrap Executable

The Bootstrap executable owns finite preparation work:

- Constructing the required Pipeline recipe.
- Invoking the existing Forge Pipeline.
- Exporting PostgreSQL recordings.
- Reconciling Historical and recorded financial history.
- Incorporating compatible committed segment references.
- Organizing initialization artifacts.
- Reporting financial coverage and integrity.
- Returning structured preparation results.

Bootstrap must not independently allocate server resources.

It must not manage continuous Live execution.

### 4.3 Forge Pipeline

The Pipeline owns:

- Historical orchestration.
- Configuration resolution.
- Acquisition.
- Normalization.
- Financial processing.
- Operation-specific execution settings.
- Verified publication production.
- Applicable registration and reuse.

Bootstrap communicates with Historical processing exclusively
through the Pipeline.

### 4.4 Downstream Components

Each downstream component owns its computational state.

It reports its applicable initialization progress and readiness
to Live.

It does not independently:

- Start Bootstrap processes.
- Manage temporary segments.
- Modify Bootstrap resource allocations.
- Establish authoritative handoff boundaries.
- Delete shared initialization artifacts.

---

## 5. Bootstrap Request

A Bootstrap request describes the initialization requirements
of a component.

Conceptual request fields include:

- Requesting component identity.
- Required input streams.
- Requested historical interval.
- Required financial output.
- Applicable processing requirements.
- Initialization context.
- Financial integrity policy.
- Applicable session limits.

For example:

```json
{
  "component_id": "btc-analysis-001",
  "inputs": [
    "btc_combined_converted"
  ],
  "history": {
    "lookback_hours": 168
  },
  "integrity_policy": {
    "mode": "report_only"
  }
}
```

This representation is illustrative.

The final request schema belongs to the communication contract
described in:

```text
08-communication-protocol.md
```

A requesting component should describe what it requires.

It should not need to understand Historical Pipeline internals,
PostgreSQL export details or temporary segment management.

---

## 6. Request Admission

Receiving a Bootstrap request does not immediately authorize
execution.

Live must first establish whether the requested initialization
is structurally and operationally supported.

Inspect applicable:

- Component identity.
- Requested stream definitions.
- Required dependency closure.
- Supported financial operation composition.
- Available initialization capabilities.
- Recording availability.
- Bootstrap executable availability.
- Pipeline availability.
- Resource requirements.
- Session capacity.

Distinguish:

```text
Request accepted for coordination
```

from:

```text
Bootstrap execution admitted
```

A valid request may remain waiting for resources.

An unsupported or invalid request must receive an actionable
structured result.

Do not silently discard requests.

Do not promise successful financial initialization before the
required history has been prepared and inspected.

---

## 7. Resource Authority

Resource management belongs to MarketForge Live.

It is not a Bootstrap-specific authority.

The Bootstrap Manager requests resources through the shared
Live resource-management mechanism.

Conceptually:

```text
Bootstrap Manager
        │
        ▼
Request workload budget
        │
        ▼
Live Resource Manager
        │
        ├── Grant
        ├── Grant reduced budget
        ├── Wait
        └── Reject unsupported allocation
```

The detailed resource-management architecture belongs to a
separate Live development specification.

Do not implement a second resource manager inside Bootstrap.

### 7.1 Resource Admission Before Execution

Before spawning the Bootstrap executable, Live must establish
an applicable resource allocation.

Relevant resources may include:

- CPU capacity.
- Memory.
- Disk capacity.
- Temporary storage.
- Disk I/O.
- PostgreSQL connections.
- Worker capacity.
- Concurrent preparation processes.

An allocation must account for existing Live workloads and
other active Bootstrap sessions.

Do not allocate the entire available server capacity independently
to every Bootstrap request.

### 7.2 Pipeline Resource Overrides

Live must have the authority to constrain the Historical workload
executed on behalf of a Bootstrap session.

Conceptually:

```text
Live grants resource budget
             ↓
Bootstrap receives execution constraints
             ↓
Bootstrap invokes Forge Pipeline
             ↓
Forge resolves operation-specific resources
             ↓
Historical processing executes within granted constraints
```

Bootstrap should treat these constraints as an execution envelope.

It must not independently interpret every operation-specific
Forge resource setting.

Forge remains responsible for resolving its own execution
configuration within the granted budget.

### 7.3 Configuration Isolation

Resource overrides should apply to the specific execution
or Bootstrap session.

Do not permanently rewrite the user's ordinary Pipeline
configuration merely to constrain a temporary workload.

Preserve the distinction between:

```text
Persistent operator configuration
```

and:

```text
Session-specific execution constraints
```

The effective allocation and resolved Pipeline configuration
should remain identifiable in execution evidence.

If the Pipeline cannot safely honor an allocation, report
the limitation to Live.

Do not silently exceed the granted budget.

### 7.4 Operating-System Enforcement

Where supported, Live may apply process-level resource controls
to the Bootstrap executable and its descendants.

The complete preparation process tree must remain subject to
the applicable shared allocation.

Do not grant the entire workload memory or CPU budget separately
to every descendant process.

Platform-specific enforcement belongs to the Live resource
management architecture.

Do not assume equivalent enforcement capabilities across all
supported operating systems.

### 7.5 Resource Changes During Execution

Live may change a workload's resource allocation where the
underlying execution contracts support it.

Potential mechanisms include:

- Adjusting external process resource limits.
- Applying revised limits at supported Pipeline boundaries.
- Reducing future processing concurrency.
- Deferring additional preparation work.
- Cancelling a workload that cannot continue safely.

Do not assume that every Historical operation can dynamically
resize its worker pool.

Do not interrupt arbitrary financial state mutation merely
to change resource allocation.

Dynamic resource adjustment may be introduced incrementally.

The initial implementation requires correct resource admission,
reservation, enforcement where available and release.

---

## 8. Waiting for Resources

A valid Bootstrap request may not be immediately executable.

For example:

```text
Server resources:
    CPU capacity currently occupied
    Insufficient available memory
    Temporary disk budget exhausted
```

The corresponding session may enter:

```text
WAITING_FOR_RESOURCES
```

Live should report:

- Requested allocation.
- Available allocation.
- Reason execution is waiting.
- Applicable waiting deadline.
- Whether a smaller viable allocation is available.

Waiting must remain bounded.

Do not start accumulating unlimited temporary segments for
a workload that cannot yet begin preparation.

### 8.1 Historical Request Boundary

A request waiting for resources may have an explicitly requested
historical interval.

Do not silently move that interval forward when execution
eventually begins.

Preserve the original request semantics.

Where its history cannot remain available during the waiting
period, establish one of the following explicitly:

- Retention protection.
- A permitted refreshed initialization request.
- An updated coverage limitation.
- A terminal resource or availability failure.

The waiting policy must not introduce an undocumented
financial history gap.

---

## 9. Bootstrap Session

Every managed initialization belongs to an explicit session.

A session is the unit of runtime coordination.

It may contain:

```text
BootstrapSession
├── Session identity
├── Request identity
├── Requesting component
├── Required stream definitions
├── Dependency information
├── Pinned definition revisions
├── Resource allocations
├── Recording protection
├── Segment captures
├── Bootstrap process identity
├── Preparation result
├── Consumer progress
├── Handoff state
└── Failure and cleanup state
```

This structure is conceptual.

Do not prematurely establish the final Rust representation.

### 9.1 Session Identity

Session identity must remain distinct from:

- Persistent stream identity.
- Runtime generation.
- Recording stream identity.
- Recording position.
- Bootstrap process identity.
- Historical publication identity.
- Consumer subscription identity.

A Bootstrap session may reference many of these objects.

Do not overload one identifier to represent them all.

### 9.2 Session Ownership

Live owns the session.

The session must remain observable independently of the
standalone Bootstrap executable.

A process terminating does not automatically terminate its
associated initialization session.

### 9.3 Session Scope

A session may initialize one component or an explicitly
coordinated collection of dependent components.

The initial implementation should use the simplest supported
session model.

Do not introduce a universal distributed workflow system
solely to support future processing components.

---

## 10. Session Lifecycle

A conceptual session lifecycle is:

```text
REQUESTED
    │
    ▼
VALIDATING
    │
    ▼
WAITING_FOR_RESOURCES
    │
    ▼
PREPARING_RUNTIME
    │
    ▼
PREPARING_HISTORY
    │
    ▼
PREPARATION_AVAILABLE
    │
    ▼
INITIALIZING
    │
    ▼
CATCHING_UP
    │
    ▼
HANDOFF_PENDING
    │
    ▼
LIVE
```

Applicable terminal outcomes include:

```text
FAILED
CANCELLED
```

Cleanup may continue after a terminal outcome has been
established.

These state names are illustrative.

Reuse existing lifecycle conventions where appropriate.

### 10.1 Independent State Dimensions

Do not force every observation into one session status.

The following may change independently:

```text
Preparation process status
Financial integrity status
Resource allocation status
Consumer initialization status
Catch-up status
Handoff status
Cleanup status
```

For example:

```text
Preparation:
    Completed

Financial coverage:
    Incomplete

Consumer:
    Initializing

Handoff:
    Pending

Cleanup:
    Not started
```

A completed preparation does not imply complete financial
coverage or consumer readiness.

---

## 11. Dependency and Definition Ownership

Live resolves the required financial dependencies using its
existing graph and runtime infrastructure.

For example:

```text
Requested component
        │
        ▼
Convert
        │
        ├── Reference Source
        │
        ▼
Merge
        │
        ├── Trade Source A
        ├── Trade Source B
        └── Depth Source C
```

The Bootstrap Manager must reuse the existing StreamGraph
where applicable.

Do not construct a competing authoritative dependency graph
inside the Bootstrap executable.

### 11.1 Pinned Definitions

The session must retain the relevant definition identities
and revisions required to establish its financial workload.

A long-running preparation may overlap with:

- Stream configuration changes.
- Derived definition edits.
- Source replacement.
- Instrument specification changes.
- Processor configuration changes.

Live must determine whether an existing preparation remains
compatible with the current runtime.

Do not silently accept a result prepared for an obsolete
financial configuration.

### 11.2 Runtime Generations

Runtime generation changes must remain explicit.

A generation change does not necessarily invalidate all
Historical preparation.

However, the affected recording, segment and handoff boundaries
must be revalidated.

Do not treat a new runtime generation as continuous merely
because its persistent stream identity is unchanged.

---

## 12. Preparing the Live Runtime

After resource admission, Live prepares the resources required
by the initialization session.

Conceptually:

```text
Resource allocation granted
             ↓
Resolve and pin required definitions
             ↓
Acquire applicable stream demand
             ↓
Establish recording retention protection
             ↓
Establish segment capture boundaries
             ↓
Prepare authorized workspace
             ↓
Spawn Bootstrap executable
```

The exact ordering must preserve the required financial
continuity.

In particular, segmentation or durable recording protection
must cover observations arriving during Historical preparation.

Do not create an unprotected interval between:

```text
Initial recorded history
```

and:

```text
Temporary Live segment capture
```

### 12.1 Existing Stream Reuse

A Bootstrap request should reuse already running Sources
where appropriate.

Do not restart a healthy Source solely because another component
requires initialization.

Do not establish unnecessary duplicate exchange connections.

### 12.2 Demand Ownership

Bootstrap demand must use the existing Live demand authority.

The session must retain its required dependencies for as long
as they are needed.

Releasing Bootstrap demand must not retire a stream still
required by an independent consumer or activation policy.

---

## 13. Bootstrap Process Supervision

MarketForge Live starts and supervises the standalone executable:

```text
marketforge-bootstrap
```

The process receives the applicable:

- Session identity.
- Prepared initialization request.
- Authorized workspace.
- Financial requirements.
- Granted resource constraints.
- Recording access information.
- Initial coordination metadata.

Live must retain ownership of the actual process handle.

Do not start Bootstrap as an unmanaged background process.

### 13.1 Process Communication

A suitable initial communication mechanism may use dedicated
child-process IPC.

Conceptually:

```text
MarketForge Live
       │
       ├── Commands ────────► Bootstrap
       │
       ◄── Structured events
       │
       ◄── Diagnostic logs
```

Structured control communication must remain distinguishable
from ordinary diagnostic output.

The detailed protocol belongs to:

```text
08-communication-protocol.md
```

### 13.2 Nonblocking Supervision

Live must remain operational while Bootstrap executes.

Do not synchronously wait for the complete Historical preparation
inside the central Live runtime loop.

Process supervision, progress reception and cancellation must
not unnecessarily block:

- Financial acquisition.
- Router publication.
- PostgreSQL recording.
- Processing workers.
- Management operations.
- Independent Bootstrap sessions.

### 13.3 Descendant Processes

Bootstrap may invoke Forge, which may invoke additional
Historical executables.

```text
Live
└── Bootstrap
    └── Forge Pipeline
        ├── Normalization
        ├── Merge
        └── Convert
```

The complete preparation process tree must remain supervised.

Live must be able to terminate the owned workload if Bootstrap
fails to complete an orderly cancellation.

Do not leave uncontrolled Historical subprocesses running after
the corresponding preparation has been cancelled.

Process termination must remain restricted to the actual owned
workload.

---

## 14. Preparation and Segment Coordination

Historical preparation and temporary segmentation execute
concurrently.

```text
MarketForge Live
        │
        ├── Bootstrap preparation
        │       ├── Historical Pipeline
        │       ├── PostgreSQL export
        │       └── Reconciliation
        │
        └── Segment Manager
                ├── Segment 001
                ├── Segment 002
                └── Segment 003
```

Live informs Bootstrap when applicable segments become
committed.

Bootstrap receives references to existing files.

It does not own their production or retention.

### 14.1 Segment Notifications

Conceptual coordination:

```text
Segment Manager
        ↓
Commit segment
        ↓
Update authoritative inventory
        ↓
Notify Bootstrap
        ↓
Bootstrap records applicable artifact reference
```

Notifications must remain bounded and recoverable from the
authoritative inventory.

Do not require every segment notification to remain queued
indefinitely while Bootstrap performs expensive computation.

### 14.2 Concurrent Progress

Historical preparation must not wait for Live to stop
producing financial observations.

Live must not wait for Bootstrap to finish before committing
new required segments.

These workloads progress independently under their applicable
resource allocations.

### 14.3 Compatibility

Bootstrap may incorporate committed segments directly when
their financial representation and boundaries are compatible.

Otherwise, use the appropriate Pipeline processing or Live
processing continuation.

Do not treat native and Derived financial publications as
interchangeable.

The complete segment contract belongs to:

```text
04-segmented-stream-buffer.md
```

---

## 15. Finite Preparation Boundary

The standalone Bootstrap executable must perform finite work.

This remains true even when Live continuously produces new
observations.

Conceptually:

```text
Historical preparation
[──────────────────────────────]

Segment production
[───────────────────────────────────────────────►]

Selected preparation boundary
                               │
                               ▼
                      Finite artifact inventory
```

At an appropriate point, Live and Bootstrap must establish
the exact financial input boundary represented by the
preparation result.

For example:

```text
Included in preparation:

Historical publication A
PostgreSQL recording range B
Live segment 001
Live segment 002
Live segment 003

Retained for subsequent catch-up:

Live segment 004
Live segment 005
Subsequent publications
```

The selection must account for authoritative positions,
financial representation and processing dependencies.

Do not continually extend the complete Historical Pipeline
workload merely because additional segments have arrived.

The remaining backlog belongs to Live-managed catch-up.

### 15.1 Preparation Boundary Versus Handoff Boundary

These are different coordination boundaries.

```text
Preparation boundary
    Last input or output represented by the prepared result.

Handoff boundary
    Exact transition between applied initialization history
    and subsequent continuous delivery.
```

The preparation boundary is normally established earlier.

The handoff boundary is established after consumer
initialization and applicable catch-up.

Do not confuse successful preparation with successful handoff.

---

## 16. Preparation Result

Bootstrap returns a structured preparation result to Live.

The result must identify what actually happened.

Conceptually:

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
    "policy": "report_only"
  },
  "artifacts": {
    "manifest": "/absolute/path/to/manifest.json",
    "coverage_report": "/absolute/path/to/coverage.json",
    "reconciliation_report": "/absolute/path/to/reconciliation.json"
  },
  "preparation_boundary": {
    "streams": [
      {
        "stream_id": "btc_trades",
        "last_incorporated_segment": 42
      }
    ]
  },
  "handoff": {
    "status": "pending"
  }
}
```

The exact schema remains deferred.

Actual results must reference real committed artifacts.

Large inventories should reside in referenced manifests
rather than being embedded entirely within IPC messages.

### 16.1 Execution Outcome

Distinguish applicable outcomes:

- Completed.
- Completed with limitations.
- Stopped by policy.
- Failed.
- Cancelled.

The exact execution classification should follow the implemented
reporting contract.

A preparation may complete successfully while identifying
incomplete financial coverage.

### 16.2 Financial Integrity Outcome

Financial coverage and integrity must remain independent
from the process execution result.

Preserve applicable:

- Verified coverage.
- Unverified coverage.
- Missing history.
- Conflicting observations.
- Reconstruction limitations.
- Unresolved financial discontinuities.

### 16.3 Unsuccessful Results

Where controlled execution permits, Bootstrap must return
a structured diagnostic result even when preparation stops.

Preserve references to usable committed artifacts.

Do not advertise incomplete temporary files as valid
initialization publications.

If the process terminates unexpectedly without returning a
result, Live must establish the corresponding abnormal
execution outcome.

---

## 17. Preparation Result Acceptance

Live is the final authority for managed preparation acceptance.

Bootstrap prepares and reports.

Live determines whether the result satisfies the applicable
session requirements.

Before accepting a result, verify:

- Correct session identity.
- Correct preparation request identity.
- Compatible financial definitions.
- Applicable definition revisions.
- Authorized artifact locations.
- Actual committed publication availability.
- Applicable preparation boundaries.
- Financial integrity outcome.
- Required artifact ownership.
- Compatibility with subsequent catch-up.

Reuse existing publication verification evidence.

Do not repeat the entire financial processing workload merely
to accept its result.

However, do not accept arbitrary reported file paths without
establishing their identity and authorization.

### 17.1 Configurable Integrity Policy

The preparation policy may permit producing usable financial
history despite detected coverage limitations.

For example:

```text
report_only
stop_on_gap
stop_on_conflict
strict
```

These policies are described in:

```text
03-recording-export-and-reconciliation.md
```

Live applies the appropriate initialization acceptance policy.

The requesting component may have additional financial
requirements.

Do not impose one universal completeness threshold on every
financial component.

A permissive preparation policy must not authorize corrupted
financial data or unsupported state reconstruction.

### 17.2 Possible Decisions

After receiving a preparation result, Live may:

- Accept the prepared history.
- Accept explicitly documented coverage limitations.
- Request targeted additional preparation.
- Request a compatible replacement publication.
- Cancel initialization.
- Report that the requested component cannot initialize safely.

Do not automatically rerun the complete Historical Pipeline
for every detected limitation.

---

## 18. Bootstrap Process Completion

The standalone Bootstrap executable and its associated
initialization session have different lifetimes.

```text
Bootstrap process
[ Historical preparation ][ Result ]
                                   │
                                   └── Terminates

Bootstrap session
[ Preparation ][ Initialization ][ Catch-up ][ Handoff ]
                                                       │
                                                       └── Completes
```

Live may release the preparation process after:

- The applicable result has been received.
- Required committed artifact ownership has been established.
- The process has terminated and been reaped.
- Owned preparation subprocesses have completed or been cleaned up.

Do not retain an otherwise idle Bootstrap executable merely
because the consumer is still initializing.

### 18.1 Resource Release

Resources allocated specifically to Historical preparation
should be released when that workload finishes.

Other resources may remain required:

```text
Preparation CPU allocation
    May be released.

Preparation memory allocation
    May be released.

Temporary segment storage
    Remains protected.

Recording retention protection
    Remains protected where required.

Consumer catch-up resources
    Remain allocated.
```

Do not release the entire session allocation automatically
when the child process terminates.

Different resource reservations have different lifetimes.

---

## 19. Consumer Initialization

After preparation acceptance, Live makes the applicable
initialization artifacts available to the requesting component.

Conceptually:

```text
Live Bootstrap Manager
           │
           ▼
Initialization publication references
           │
           ▼
Requesting component
           │
           ▼
Historical consumption
           │
           ▼
Computational initialization
```

The component may obtain financial history through:

- Existing Parquet publication readers.
- Compatible committed segment readers.
- Internal runtime interfaces.
- Supported external consumption interfaces.

Do not unnecessarily transfer large Parquet financial payloads
through the Bootstrap control channel.

### 19.1 Applied State

The component must report progress according to its actual
initialization contract.

Distinguish:

```text
Publication reference received
File opened
Financial observations read
Financial observations applied
Computational state initialized
```

Reading the complete publication does not necessarily establish
that the component is ready.

The component remains authoritative for its own computational
state.

### 19.2 Public Stream Isolation

Initialization history belongs to the requesting session.

Do not inject Historical observations into public Live streams
already consumed by independent components.

Existing consumers must not receive duplicate Historical
observations because another consumer requested initialization.

---

## 20. Incremental Catch-Up

After consuming the initial preparation result, the requesting
component may remain behind continuous Live execution.

Conceptually:

```text
Initial preparation
[──────────────────────────────]

Committed catch-up segments
                               [─────────────────────]

Current Live
                                                     [───►]
```

Live coordinates subsequent consumption using:

- Committed recording ranges where required.
- Temporary committed segments.
- Compatible incremental financial processing.
- A bounded final Live buffer.

Do not repeatedly invoke the complete Bootstrap preparation
process for each catch-up interval.

### 20.1 Progress Positions

Live must track the applicable positions for each required
input.

Conceptually:

```text
Available through:  500000
Delivered through:  470000
Applied through:    450000
```

These positions are illustrative.

Use the actual financial publication and recording position
domains.

Do not compare unrelated position domains directly.

For multiple inputs, retain independent progress observations.

### 20.2 Processing-State Continuity

Catch-up must preserve the computational state established
during initialization.

Do not restart a stateful processor for every Parquet segment.

A physical file boundary is not automatically a computational
reset boundary.

The continuation requirements belong to:

```text
06-processing-state-and-dependencies.md
```

---

## 21. Catch-Up Convergence

Continuous Live production may outpace a consumer's effective
initialization or catch-up capacity.

The Bootstrap Manager must observe whether the session is
approaching real-time execution.

Conceptually:

```text
Backlog growth = Incoming workload - Applied workload
```

Catch-up normally requires the effective applied workload
rate to exceed the incoming workload rate over a sufficient
period.

### 21.1 Required Observations

Potential convergence observations include:

- Remaining financial events.
- Remaining bytes.
- Distance behind the current publication frontier.
- Incoming publication rate.
- Consumer application rate.
- Net backlog reduction.
- Retained segment storage.
- Estimated catch-up duration.

Use measurements appropriate to the actual publication
population.

Do not compare raw depth-level counts directly with logical
financial event counts.

Do not fabricate an estimated completion time when the
available observations cannot support one.

### 21.2 Non-Converging Sessions

A session may remain behind indefinitely.

Possible causes include:

- Insufficient consumer processing capacity.
- Expensive financial calculations.
- Insufficient resource allocation.
- Slow disk reads.
- Slow database export.
- High incoming market activity.
- A blocked dependency.
- Required financial ordering frontiers not advancing.

The Bootstrap Manager must report the applicable condition.

Conceptually:

```text
CATCHING_UP
CONVERGING
NOT_CONVERGING
RESOURCE_CONSTRAINED
```

These are possible observations rather than mandatory new
lifecycle states.

### 21.3 Resource Coordination

Where additional resources may permit convergence, Live may
request a revised allocation from its Resource Manager.

Do not allow Bootstrap to independently increase worker counts
or memory allocations.

Additional resources must remain within the applicable
server-wide constraints.

Increasing worker count is not guaranteed to improve a
stateful or sequential workload.

### 21.4 Bounded Failure

If a session cannot converge within its applicable resource
or execution limits, Live must terminate or otherwise resolve
the initialization explicitly.

Do not discard required financial observations merely to
declare that catch-up has completed.

Do not indefinitely retain unbounded temporary history.

---

## 22. Multiple Downstream Components

MarketForge may eventually contain numerous stateful financial
processing components.

Conceptually:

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

The coordination architecture must remain extensible to such
components.

However, the initial Bootstrap implementation must target
only the processing capabilities available at implementation
time.

Do not implement future financial operations or speculative
component interfaces prematurely.

### 22.1 Independent Readiness

Different components may become ready at different times.

For example:

```text
Merge        LIVE
Convert      LIVE
Spectra      CATCHING_UP
Features     INITIALIZING
ML           WAITING_FOR_INPUT
```

This is an illustrative future execution graph.

Live must not conclude that the complete requested component
graph is initialized merely because one upstream component
has reached continuous operation.

### 22.2 Initialization Dependencies

A component may require initialization output from another
component rather than the original raw financial history.

Reuse compatible upstream initialization results.

Do not require every downstream component to independently
repeat the complete Historical Pipeline.

The exact stateful dependency requirements belong to:

```text
06-processing-state-and-dependencies.md
```

---

## 23. Internal and External Components

Bootstrap coordination must support components executing
within Live and components executing outside it.

### Internal components

```text
MarketForge Live
├── Bootstrap Manager
├── Existing processing runtime
├── Internal component A
└── Internal component B
```

Use existing Rust runtime interfaces and bounded communication
mechanisms.

Do not introduce unnecessary socket communication between
components sharing the same process.

### External components

```text
MarketForge Live
        │
        └── Supported IPC
                │
                ├── External component A
                └── External component B
```

External components request initialization, observe progress
and acknowledge consumption through Live.

They must not independently communicate with the supervised
Bootstrap executable.

Both integration models must preserve equivalent ownership,
financial continuity and readiness requirements.

---

## 24. Final Handoff Coordination

Once the remaining backlog becomes sufficiently manageable,
Live may initiate
