# 09 — Bootstrap Integration

## 1. Status

Status: Architectural reference — deferred implementation.

Static must reuse the completed MarketForge Bootstrap executable and
its historical preparation, reconciliation, segmented buffering and
handoff mechanisms.

Bootstrap development and verification must be completed before
Static implementation begins.

The existing Bootstrap architecture assigns continuous execution
authority and process supervision to Dynamic Live. These ownership
boundaries must be generalized to accommodate Static without
duplicating Bootstrap functionality.

Architectural references:

```text
.agents/live/bootstrap/
.agents/live/resource-management.md
.agents/research-and-development/README.md
```

Inspect the completed implementation before establishing additional
interfaces or modifying existing Bootstrap contracts.

---

## 2. Objective

Enable stateful Static building blocks to initialize from historical
financial observations before transitioning into continuous execution.

Applicable components may include:

- Rolling financial statistics.
- Spectra feature calculations.
- Microstructure estimators.
- Financial reference state.
- Custom registered processors.
- Stateful machine learning inference.
- Components requiring reconstructed historical financial state.

Bootstrap must remain optional at the execution-plan level.

Only components declaring historical initialization requirements
should introduce Bootstrap dependencies.

Native acquisition, stateless transformations and other components
without historical requirements must not instantiate unnecessary
Bootstrap infrastructure.

---

## 3. Architectural Authority

Bootstrap remains a standalone finite preparation executable.

Both Dynamic Live and Static should be capable of supervising it.

```text
Dynamic Live                         Static instance
      │                                    │
      ▼                                    ▼
Live Bootstrap Controller      Static Bootstrap Controller
      │                                    │
      └──────────────────┬─────────────────┘
                         ▼
              marketforge-bootstrap
                         │
          ┌──────────────┼───────────────┐
          ▼              ▼               ▼
      Historical     PostgreSQL      Temporary
      Pipeline       recordings      segments
```

Distinguish the following authorities:

| Authority | Responsibility |
|---|---|
| Bootstrap executable | Finite historical preparation and reconciliation |
| Hosting execution environment | Continuous execution, session ownership and supervision |
| Financial integrity components | Financial correctness and state authority |
| Stateful processing component | Computational state and initialization semantics |
| Resource Manager | Authorized computational and storage resources |
| Forge | Workspace orchestration |
| Dedicated Static Ratatui | Construction, progress inspection and lifecycle control |

Bootstrap must not become an independent continuous financial runtime.

Static must not require the Dynamic Live daemon solely to coordinate
Bootstrap.

Generalize existing Bootstrap ownership interfaces where necessary
rather than implement another historical preparation subsystem.

---

## 4. Component Initialization Contracts

Each stateful building block should declare its applicable historical
initialization requirements through its component contract.

Potential requirements include:

- Historical duration.
- Minimum observation population.
- Required financial observation types.
- Required instruments and reference streams.
- Native feed compatibility.
- Financial validation level.
- Historical continuity requirements.
- Required timestamp and ordering semantics.
- Initial financial state.
- Compatible persisted computational state.

For example:

```text
Liquidity estimator
    Requires 24 hours of compatible depth observations.

Rolling trade estimator
    Requires 10,000 accepted trade observations.

Cross-exchange processor
    Requires compatible history from three financial inputs.

Funding-sensitive model
    Requires historical funding and open interest observations.
```

Initialization requirements must reflect actual computational needs.

A requested historical duration does not independently establish
sufficient initialization if the available observation population
contains gaps or incompatible representations.

The component remains authoritative over its computational readiness.

---

## 5. Compilation of Initialization Dependencies

The execution-plan compiler must resolve historical initialization
requirements alongside ordinary component relationships.

```text
Selected stateful components
        ↓
Resolve initialization contracts
        ↓
Identify required historical observations
        ↓
Validate available preparation capabilities
        ↓
Establish initialization dependency relationships
        ↓
Compile Bootstrap requirements
```

Several components may require overlapping historical observations.

Where compatible, reuse historical preparation, temporary storage and
replay mechanisms rather than launch redundant Bootstrap processes.

For example:

```text
Compatible historical trade population
        │
        ├── 10-minute imbalance estimator
        ├── 1-hour volatility estimator
        └── 24-hour arrival intensity estimator
```

The longest required historical interval may satisfy several
components, provided their observation contracts are compatible.

Do not combine initialization requirements merely because their
instrument symbols or requested time intervals overlap.

Shared preparation must preserve differences in feed semantics,
financial validation, ordering and computational initialization.

---

## 6. Historical Observation Sources

Bootstrap should reuse the established MarketForge historical
preparation architecture.

Applicable sources may include:

- Existing Historical Pipeline publications.
- PostgreSQL financial recordings.
- Compatible Static recordings.
- Temporary segmented publications.
- Buffered continuous financial observations.
- Compatible persisted state artifacts.

The existing `data/` infrastructure and authoritative financial
catalogue must remain unchanged.

Bootstrap should construct one coherent logical observation history
without unnecessarily duplicating or physically concatenating large
datasets.

Historical source selection must validate:

- Financial representation.
- Instrument identity.
- Native feed provenance.
- Historical coverage.
- Recording continuity.
- Depth reconstruction capability.
- Timestamp semantics.
- Applicable financial generations.

WebSocket availability of a financial channel does not guarantee
availability of equivalent historical data.

This is particularly relevant to open interest, funding rates,
liquidations and future auxiliary financial observations.

Unsupported historical initialization requirements must produce
explicit compatibility or coverage failures.

Do not fabricate missing historical observations.

---

## 7. Continuous Acquisition During Preparation

Static must support acquiring continuous observations while Bootstrap
prepares historical data.

A representative initialization sequence is:

```text
Compile execution plan
        ↓
Acquire authorized resources
        ↓
Construct required components
        ↓
Establish continuous acquisition
        ↓
Begin retaining applicable observations
        ↓
Launch Bootstrap preparation
        ↓
Prepare and reconcile historical observations
        ↓
Initialize computational state
        ↓
Incrementally consume retained observations
        ↓
Establish handoff boundary
        ↓
Continuous execution
```

Continuous acquisition must not unnecessarily remain inactive while
historical preparation executes.

Otherwise, the completion of historical preparation may immediately
introduce another coverage gap.

The exact startup sequence must follow the completed Bootstrap and
financial integrity contracts.

Do not assume that native acquisition availability independently
establishes valid financial state.

---

## 8. Temporary Catch-Up Storage

Historical preparation may take longer than the available in-memory
buffering capacity permits.

Static should reuse the completed Bootstrap segmented buffering
architecture.

```text
Continuous acquisition
        │
        ▼
Compatible financial observations
        │
        ▼
Bounded temporary buffering
        │
        ▼
Committed segments
        │
        ▼
Bootstrap reconciliation and catch-up
```

Applicable requirements include:

- Bounded memory retention.
- Explicit temporary storage allocation.
- Segment identity.
- Atomic segment commitment.
- Observation ordering.
- Financial generation preservation.
- Coverage evidence.
- Concurrent preparation and acquisition.
- Safe segment reclamation.

Temporary Bootstrap storage is distinct from permanent user-selected
financial recording.

A pipeline requiring historical initialization must not automatically
enable permanent PostgreSQL recording.

Temporary storage exhaustion must produce explicit backpressure,
initialization failure or another compatible operational outcome.

Do not silently discard observations required for the final handoff.

---

## 9. Financial Recovery Versus Bootstrap

Bootstrap and financial recovery remain distinct capabilities.

| Capability | Responsibility |
|---|---|
| Trade recovery | Recover applicable missing financial observations |
| Depth recovery | Establish or restore authoritative depth state |
| Bootstrap | Prepare historical input required for computational initialization |
| State restoration | Restore compatible persisted computational state where supported |

For example, a depth-based liquidity estimator may require both:

```text
Depth integrity
    Establish authoritative financial state.

Bootstrap
    Initialize the estimator using historical financial observations.
```

Successful depth synchronization does not establish that the
estimator has accumulated sufficient historical state.

Successful historical preparation does not establish that continuous
depth synchronization remains valid.

Both authorities must preserve their own readiness and generation
contracts.

---

## 10. Historical and Continuous Component Equivalence

Where compatible, Bootstrap should initialize the same component
implementation subsequently used during continuous Static execution.

```text
Historical observations
        │
        ▼
Stateful component
        │
        ▼
Incremental catch-up
        │
        ▼
Same component state
        │
        ▼
Continuous observations
```

Do not maintain separate historical and continuous implementations
of the same financial algorithm solely for initialization.

The hosting Static instance should retain authoritative ownership
of mutable computational state.

Bootstrap prepares compatible historical observations and initialization
artifacts; it does not independently acquire authority over continuous
component execution.

Where persisted component state is supported, validate:

- Component implementation version.
- Effective configuration.
- Financial input provenance.
- Historical coverage.
- State representation compatibility.
- Associated observation position.

A compatible state artifact may reduce initialization cost.

It must not bypass required financial reconciliation or catch-up.

---

## 11. Reconciliation and Handoff

The transition from historical initialization to continuous execution
must preserve both financial and delivery integrity.

```text
Historical observations
        ↓
Reconciled historical boundary
        ↓
Retained continuous observations
        ↓
Incremental catch-up
        ↓
Explicit handoff barrier
        ↓
Continuous component execution
```

The completed Bootstrap handoff mechanisms must establish applicable:

- Historical coverage boundary.
- Recording continuity.
- Observation ordering.
- Duplicate reconciliation.
- Native and financial generation authority.
- Committed segment boundaries.
- Computational initialization progress.
- Final delivery position.
- Exclusive authority to continue execution.

A timestamp alone is not necessarily sufficient to identify the
handoff boundary.

Several observations may share an identical timestamp, and recovered
observations may arrive after newer observations.

Use the authoritative observation identities, sequence positions and
continuity evidence established by the completed infrastructure.

The transition must not introduce unintended duplication, omission
or incompatible financial state replacement.

Do not claim exactly-once handoff or uninterrupted continuity unless
the actual implementation establishes those guarantees.

---

## 12. Incremental Catch-Up

Bootstrap must support catching up with observations arriving during
historical preparation and subsequent replay.

```text
Historical preparation completes
        ↓
Replay committed historical population
        ↓
Consume retained continuous segments
        ↓
Approach current acquisition position
        ↓
Establish final handoff barrier
```

The catch-up process must remain bounded by applicable resource
allocations.

If continuous observation production persistently exceeds historical
replay and processing throughput, successful catch-up may be impossible.

The system must expose this condition explicitly.

Potential responses include:

- Additional authorized computational resources.
- Increased compatible replay throughput.
- Additional bounded temporary storage.
- Explicit initialization failure.

Do not silently skip required historical observations merely to reach
the continuous execution boundary.

Catch-up performance must be measured independently of ordinary
steady-state processing performance.

---

## 13. Initialization of Multi-Input Components

Complex financial components may require several independent
historical input populations.

For example:

```text
Trade history ─────────┐
Depth history ─────────┤
Open interest history ─┼── Stateful financial processor
Funding history ───────┤
Reference price history┘
```

The initialization contract must establish:

- Required input populations.
- Historical availability boundaries.
- Financial ordering.
- Reference freshness.
- Cross-input synchronization.
- Component-specific readiness.
- Missing input behavior.
- Discontinuity handling.

Do not assume that all historical inputs require identical time
intervals or publication frequencies.

A component may require several hours of trade observations while
only requiring the latest compatible funding state.

Historical replay must preserve applicable information availability
boundaries and prevent look-ahead bias.

In particular, later-recovered observations and finalized funding
values must not be presented as information available earlier than
their declared availability contract permits.

---

## 14. Partial Graph Initialization

Static may contain independent processing branches with different
initialization requirements.

```text
Acquisition A
    → Native publication
    → Immediately operational

Acquisition B
    → Financial integrity
    → Stateful processor
    → Bootstrap required
```

Independent branches should not necessarily wait for unrelated
Bootstrap preparation.

The compiled graph must establish which components depend on each
initialization session.

A component requiring historical initialization must not advertise
valid initialized output before its readiness contract is satisfied.

Distinguish:

- Process readiness.
- Acquisition readiness.
- Financial readiness.
- Historical preparation completion.
- Computational initialization.
- Catch-up completion.
- Continuous execution readiness.

Do not represent completion of the Bootstrap subprocess as proof
that the entire Static graph is ready.

---

## 15. Bootstrap Communication and Supervision

Reuse the completed Bootstrap communication protocol.

The existing architecture favors supervised child-process control
and structured artifact references rather than transferring large
financial datasets through control channels.

```text
Static instance
        │
        ├── Initialization request
        ├── Authorized resource grants
        ├── Committed segment references
        ├── Progress inspection
        └── Cancellation
                │
                ▼
        marketforge-bootstrap
                │
                ├── Preparation results
                ├── Artifact references
                ├── Integrity evidence
                └── Failure information
```

Generalize host identity, session ownership and generation authority
where the completed protocol depends specifically on Dynamic Live.

Bootstrap must not require the Dynamic Live StreamRouter, registry
or management API when supervised by Static.

Do not introduce a separate Bootstrap networking framework merely
to accommodate another hosting execution environment.

The financial data path and Bootstrap control path must remain
distinct.

---

## 16. Resource Ownership

Bootstrap workloads must execute within authorized resource
allocations.

Applicable resources include:

- Historical Pipeline workers.
- CPU and memory.
- PostgreSQL export capacity.
- Disk throughput.
- Temporary segment storage.
- Continuous acquisition buffers.
- Historical replay.
- Computational catch-up.

Bootstrap may temporarily increase resource requirements while
ordinary acquisition remains active.

The Resource Manager must consider aggregate resource ownership
across Static, Dynamic Live, Historical and other supporting
processes.

Resource grants must remain associated with the owning Static
instance and execution generation.

Avoid double-accounting shared allocations between parent instances
and Bootstrap descendants.

Bootstrap completion must release temporary resources according
to actual ownership and retention requirements.

Resource coordination must not unnecessarily participate in the
ordinary continuous financial hot path.

---

## 17. Cancellation, Failure and Restart

Bootstrap failure must remain distinguishable from ordinary native
acquisition and financial integrity failures.

Potential failure categories include:

- Insufficient historical coverage.
- Incompatible historical representation.
- Failed historical preparation.
- Recording discontinuity.
- Temporary storage exhaustion.
- Failed computational initialization.
- Inability to catch up.
- Acquisition interruption during preparation.
- Invalid handoff boundary.
- Supporting process failure.

The affected component's failure policy determines whether to:

- Retry preparation.
- Reconcile additional historical observations.
- Restart initialization.
- Suspend the affected processing branch.
- Terminate the instance.

Cancellation must revoke the applicable initialization authority
and terminate owned supporting work.

Obsolete Bootstrap results must not initialize a replacement
execution generation.

Unexpected process termination requires conservative reconciliation
of temporary segments, resource grants, committed artifacts and
unfinished initialization sessions.

Do not automatically delete historical artifacts still required by
another execution or recovery operation.

---

## 18. Dedicated Static Ratatui Integration

The dedicated Static TUI must expose Bootstrap requirements during
pipeline construction and initialization progress during execution.

Conceptual inspection:

```text
BOOTSTRAP INSPECTION

Component:       liquidity_estimator
Required history: 24 hours
Session:         Active

Historical preparation:
    Completed

Financial coverage:
    Established according to selected contract

Replay progress:
    18 / 24 hours

Continuous backlog:
    Measured records and retained bytes

Catch-up throughput:
    Measured observations per second

Resource allocation:
    Authorized and actual consumption

Handoff:
    Pending

Component readiness:
    Initializing
```

The displayed information must reflect actual preparation and
execution evidence.

Expose applicable:

- Component initialization requirements.
- Historical source selection.
- Coverage and reconciliation results.
- Preparation progress.
- Replay progress.
- Continuous backlog.
- Catch-up throughput.
- Resource ownership.
- Initialization failures.
- Handoff status.
- Final computational readiness.

The central Python Forge TUI should launch the dedicated Static
Ratatui.

Neither interface should own Bootstrap's financial coordination
or participate in continuous financial processing.

---

## 19. Performance Considerations

Bootstrap optimization must remain distinct from steady-state
Static optimization.

Measure applicable:

- Historical preparation duration.
- PostgreSQL export throughput.
- Historical reconciliation duration.
- Replay throughput.
- Computational initialization duration.
- Continuous observation accumulation.
- Temporary storage consumption.
- Catch-up duration.
- Final handoff interruption.
- Total time to computational readiness.

Investigate compatible reuse of historical publications, preparation
sessions and replay populations.

Avoid unnecessary physical dataset concatenation, repeated
historical decoding and duplicate component initialization.

Do not retain inactive Bootstrap workers, temporary queues or
historical preparation infrastructure after successful handoff
unless explicitly required by the selected execution contract.

A completed Bootstrap session must not impose unnecessary
steady-state execution overhead.

---

## 20. Verification and Acceptance

Representative verification must establish:

- Bootstrap operation without a running Dynamic Live daemon.
- Reuse of the existing Bootstrap executable.
- Compatibility with existing historical publications and recordings.
- Initialization of built-in stateful components.
- Initialization of compatible registered custom components.
- Multi-input historical initialization.
- Compatible shared historical preparation.
- Continuous acquisition during preparation.
- Bounded temporary segment storage.
- Incremental catch-up.
- Correct historical and continuous reconciliation.
- Explicit rejection of insufficient historical coverage.
- Preservation of financial and delivery generation authority.
- Absence of unintended observation duplication or omission.
- Explicit final handoff.
- Partial graph readiness.
- Cancellation and supporting process cleanup.
- Initialization failure isolation.
- Resource reconciliation following process failure.
- Effective progress inspection through the dedicated Ratatui.
- Elimination of unnecessary Bootstrap infrastructure after handoff.
- Preservation of existing Dynamic Live Bootstrap behavior.

Compare initialized component state against equivalent deterministic
historical replay wherever practical.

Actual financial recordings and continuous market-data verification
remain necessary before claiming production-ready Bootstrap
integration.

---

## 21. Implementation Direction

When this milestone begins:

1. Inspect the completed Bootstrap implementation and documentation.
2. Identify dependencies specific to Dynamic Live ownership.
3. Generalize hosting execution-environment contracts where necessary.
4. Integrate component initialization requirements into Static plans.
5. Establish compatible historical source resolution.
6. Reuse historical preparation and reconciliation mechanisms.
7. Integrate temporary continuous observation buffering.
8. Establish initialization session and process ownership.
9. Integrate historical replay and computational initialization.
10. Preserve financial ordering and information availability.
11. Integrate incremental catch-up and explicit handoff.
12. Establish partial graph readiness and failure propagation.
13. Integrate resource grants and supporting process cleanup.
14. Expose Bootstrap progress through Static inspection interfaces.
15. Verify financial and computational equivalence.
16. Measure preparation, replay and catch-up performance.

Do not duplicate Bootstrap, Historical Pipeline, financial recording
or financial integrity implementations.

Do not introduce Dynamic StreamRouter inside Static.

---

## 22. Deferred Decisions

Establish the following using the completed Bootstrap architecture:

- Generalized Bootstrap host interfaces.
- Initialization requirement representation.
- Shared preparation and session ownership.
- Temporary segment integration.
- Historical replay communication.
- Compatible computational state restoration.
- Multi-input initialization semantics.
- Catch-up coordination.
- Final handoff authority.
- Initialization retry policies.
- Temporary artifact retention.
- Bootstrap resource accounting.
- Progress inspection contracts.
- Dedicated Ratatui integration.

The existing Bootstrap documentation must be reviewed before
implementation, particularly its assumptions concerning exclusive
Dynamic Live ownership.

---

## 23. Final Architectural Principle

Bootstrap is a reusable initialization capability rather than a
mandatory execution environment.

```text
Bootstrap
    Prepares compatible historical observations.

Static
    Owns computational initialization and continuous execution.

Reusable components
    Maintain financial and computational state.

Resource Manager
    Coordinates initialization resources.

Dedicated Static Ratatui
    Exposes initialization requirements and progress.
```

Historical preparation must remain finite.

Continuous execution must remain independently owned.

The selected component implementations must remain consistent
across initialization and continuous execution wherever compatible.

Financial continuity and delivery continuity must remain distinct
and explicitly established.

Unused Bootstrap capabilities must remain uninstantiated.

Completed initialization must not introduce unnecessary permanent
execution overhead.

Reuse one Bootstrap architecture across both Dynamic Live and Static.
