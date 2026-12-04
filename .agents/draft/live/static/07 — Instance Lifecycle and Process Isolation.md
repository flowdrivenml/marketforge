# 07 — Instance Lifecycle and Process Isolation

## 1. Status

Status: Architectural reference — deferred implementation.

This document defines the instance lifecycle, process ownership,
execution isolation and supervision architecture for MarketForge
Static.

Implementation must begin only after the preceding Dynamic Live,
Resource Management, Bootstrap and Forge integration milestones
have been completed and verified.

The following Static milestones establish the prerequisites for
this document:

- 00 — Architecture and Design Principles.
- 01 — Reusable Component Contracts.
- 02 — Pipeline Configuration and Compilation.
- 03 — Native Acquisition.
- 04 — Financial Processing Pipeline.
- 05 — Static Processing Graph.
- 05.1 — Dedicated Static TUI.
- 06 — Publication and Recording.

Static must operate as an independently executable Rust environment.

Multiple Static instances must be capable of operating simultaneously
without requiring the Dynamic Live daemon.

The existing Python Forge orchestration infrastructure and dedicated
Static Ratatui interface should provide convenient instance management
without becoming mandatory participants in continuous financial
execution.

The actual implementation must follow the completed MarketForge
architecture available when Static development begins.

All process interfaces, configuration examples and lifecycle
representations in this document are illustrative.

---

## 2. Objective

MarketForge Static should allow users to construct, launch and
operate independent financial execution environments.

Each Static instance should represent one compiled execution plan
with explicitly established:

- Component population.
- Financial processing topology.
- Native acquisition population.
- Communication relationships.
- Resource ownership.
- Output destinations.
- Initialization requirements.
- Operational lifecycle.
- Failure propagation relationships.
- Performance configuration.

Users should be able to launch several different constructions
simultaneously.

For example:

```text
Static instance A
    Native Binance market-data acquisition

Static instance B
    Multi-exchange liquidity feature generation

Static instance C
    Open interest and funding analysis

Static instance D
    Custom machine learning inference

Static instance E
    Financial recording
```

Each instance must remain independently identifiable, inspectable
and terminable.

The lifecycle architecture must not reintroduce the dynamic
financial management infrastructure that Static is intended to
avoid.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| Executable | Standalone Rust binary |
| Proposed binary name | `marketforge-static` |
| Execution ownership | Independent operating-system process |
| Multiple instances | Supported |
| Execution topology | Immutable during execution |
| Component construction | Initialization-time |
| Dynamic StreamRouter | Not instantiated |
| Dynamic Live dependency | Not required |
| Process supervision | Explicitly assigned |
| Central workspace | Python Forge TUI |
| Specialized interface | Dedicated Static Ratatui |
| Interface dependency | Financial execution remains independent |
| Instance discovery | Authoritative runtime inventory |
| Resource ownership | Explicit or centrally granted |
| Exchange quota ownership | Shared or explicitly partitioned |
| Bootstrap execution | Existing supervised standalone executable |
| Configuration changes | New plan and explicit instance replacement |
| Restart behavior | Explicit operational policy |
| Failure isolation | Process and compiled component boundaries |
| Shutdown | Controlled and observable |
| Operational inspection | Optional control interface and persisted execution evidence |

These decisions establish the intended architectural direction.

Exact implementation interfaces must follow the completed
MarketForge infrastructure.

---

## 4. Static as a Standalone Executable

Static should be implemented as an independently executable
Rust binary.

Proposed executable:

```text
marketforge-static
```

The executable should be capable of:

- Loading an execution recipe.
- Resolving workspace configuration.
- Resolving registered component implementations.
- Compiling an execution plan.
- Validating resource requirements.
- Acquiring authorized resource ownership.
- Constructing selected components.
- Establishing fixed communication relationships.
- Initializing financial state.
- Coordinating Bootstrap where required.
- Performing continuous execution.
- Handling operational failures.
- Performing controlled shutdown.

Static must not require a running Dynamic Live daemon.

It must not require a running Forge TUI or dedicated Static TUI.

Where the selected pipeline requires additional services, those
dependencies must remain explicit.

For example:

```text
Native acquisition pipeline
    Does not require PostgreSQL recording.

Stateless processor
    Does not require Bootstrap.

In-process computational pipeline
    Does not require an external streaming server.

Unmanaged standalone instance
    Does not require a central process supervisor,
    provided its resource and quota ownership is valid.
```

The executable is an alternative composition root for the
existing MarketForge components.

---

## 5. Multiple Independent Instances

The same Static executable must support multiple simultaneous
invocations.

For example:

```text
Operating-system host
│
├── marketforge-live
│
├── marketforge-static
│   Instance: btc-native
│
├── marketforge-static
│   Instance: liquidity-research
│
├── marketforge-static
│   Instance: cross-exchange-features
│
├── marketforge-static
│   Instance: btc-inference
│
└── marketforge-static
    Instance: funding-monitor
```

Each process owns its own constructed execution environment.

Instances may use:

- Different execution recipes.
- Different registered components.
- Different component versions.
- Different native feed selections.
- Different financial processing arrangements.
- Different resource allocations.
- Different output destinations.
- Different instrumentation settings.

Several instances may also execute the same recipe.

Executing the same recipe must not automatically imply shared
financial state, shared output ownership or shared process
identity.

---

## 6. Instance Versus Component Isolation

Distinguish process isolation from component isolation.

### Process isolation

Separate Static instances operate in separate operating-system
processes.

```text
Static instance A
    Process A

Static instance B
    Process B
```

A process-level failure in instance A should not directly
terminate instance B.

### Component isolation

Several components may execute within the same Static process.

```text
Static instance A
│
├── Acquisition component
├── Financial integrity component
├── Custom processor
└── Recorder
```

These components may have independent tasks, workers and failure
relationships.

However, they still share the same process-level failure
boundary.

Logical component separation does not independently establish
operating-system isolation.

A custom component causing a fatal process failure may terminate
the complete instance.

Users requiring stronger isolation should be able to deploy
separate Static instances where compatible.

---

## 7. Relationship With Dynamic Live

Dynamic Live and Static represent different execution ownership
models.

```text
Dynamic Live

    One continuously managed execution environment
    Dynamically managed financial relationships
    Runtime stream registration
    Dynamic dependency management
    General-purpose StreamRouter
```

```text
Static

    Independently launched execution environments
    Fixed financial relationships
    Initialization-time component construction
    Compiled communication topology
    No Dynamic StreamRouter
```

Static must remain capable of executing independently.

However, both environments may use common infrastructure:

- PostgreSQL.
- Financial catalogues.
- Registered component metadata.
- Historical datasets.
- Exchange configuration.
- Exchange quotas.
- Resource Management.
- Bootstrap.
- Shared financial implementations.

Shared infrastructure must not imply that Dynamic Live owns the
financial execution lifecycle of every Static instance.

---

## 8. Process Supervision

Static should support both independently operated and supervised
execution.

### Independently operated instance

```text
Operator
    │
    ▼
marketforge-static
```

The operator launches and terminates the process using its
supported executable interface and operating-system facilities.

### Supervised instance

```text
Forge orchestration
        │
        ▼
Process supervision
        │
        ▼
marketforge-static
```

A supervised instance may receive:

- Explicit resource grants.
- Process lifecycle coordination.
- Restart policies.
- Log destinations.
- Execution metadata.
- Operational monitoring.
- Cleanup coordination.

The actual supervision mechanism must reuse the completed
MarketForge process orchestration infrastructure.

Do not introduce a mandatory Static supervisor service merely
because managed execution is supported.

---

## 9. Central Workspace and Dedicated TUI

The central Python Forge TUI remains the workspace entry point.

Static must provide its own dedicated Ratatui interface.

```text
Central Python Forge TUI
        │
        ▼
Dedicated Static Ratatui
        │
        ├── Construct recipe
        ├── Validate execution plan
        ├── Launch instance
        ├── Inspect running instance
        └── Request instance termination
```

The dedicated interface is required.

However, the interface must remain separate from the actual
financial execution process.

```text
Dedicated Static Ratatui
        │
        │ Control and inspection
        │
        ▼
marketforge-static
        │
        ▼
Continuous financial processing
```

Closing the dedicated TUI must not automatically terminate
independently executing Static instances.

Closing the central Python workspace must not terminate them
either.

A TUI crash must not directly interrupt financial execution.

A terminal launch mechanism must not unintentionally bind
the lifetime of a persistent Static workload to the lifetime
of its interactive interface.

---

## 10. Instance Identity

Static must maintain explicit instance identity.

Distinguish:

| Identity | Responsibility |
|---|---|
| Recipe ID | Identifies a reusable execution recipe |
| Recipe version | Identifies its applicable configuration revision |
| Static instance ID | Identifies a logical execution instance |
| Execution generation | Identifies one execution lifetime |
| Operating-system PID | Identifies a process within the operating system |
| Executable identity | Identifies the selected executable build |
| Compiled plan identity | Identifies the resolved execution construction |
| Configuration identity | Identifies effective configuration |
| Component instance ID | Identifies a configured building block |
| Acquisition identity | Identifies a native acquisition relationship |
| Recording identity | Identifies durable recorded financial observations |

These identities are not interchangeable.

An operating-system PID must not serve as the sole authoritative
identity of a Static instance.

Operating systems may reuse process identifiers after termination.

Instance discovery and lifecycle operations must account for
process identity reuse.

---

## 11. Recipe and Instance Separation

A recipe describes a requested execution construction.

An instance represents an execution of that construction.

For example:

```text
Recipe:

    btc-liquidity-features

Instances:

    btc-liquidity-production
    btc-liquidity-benchmark
    btc-liquidity-experiment
```

These instances may share the same logical recipe while using
different permitted deployment settings.

Examples include:

- CPU allocation.
- Instrumentation detail.
- Output destination.
- Recording identity.
- Instance-specific resource limits.

The compiler must validate the effective configuration of each
instance independently.

Do not silently treat an existing recipe as a running process.

Likewise, deleting a recipe must not implicitly terminate a
running instance unless an explicit lifecycle operation requests
that behavior.

---

## 12. Execution Generations

Restarting a Static instance must establish a new execution
generation.

For example:

```text
Static instance:
    btc-liquidity

Execution generation 1:
    Started
    Executed
    Terminated

Execution generation 2:
    Started
    Reinitialized
    Executed
```

The logical instance identity may remain stable.

However, the execution generation must distinguish the new
financial and operational lifetime.

A previous generation's:

- Control requests.
- Resource reservations.
- Output sessions.
- Bootstrap completions.
- Financial state.
- Pending recovery operations.
- Recording authority.

must not silently become authoritative for the replacement
generation.

Any supported continuity across instance restarts must be
explicitly established.

---

## 13. Executable Identity

Static instances must identify the executable implementation
used to construct their processing environment.

This is particularly important when registered custom components
are introduced through the Research and Development environment.

Applicable executable metadata may include:

- Engine version.
- Build identity.
- Source revision.
- Build artifact digest.
- Available component implementations.
- Registered custom component versions.
- Relevant build features.
- Supported execution-plan versions.

For example:

```text
Executable A

    Built-in MarketForge components

Executable B

    Built-in MarketForge components
    Registered custom liquidity estimator
    Registered custom inference component
```

Both may provide compatible Static execution environments.

However, their available component populations may differ.

Forge must launch an executable that actually supports the
resolved execution plan.

Database registration of a custom component does not independently
establish executable compatibility.

---

## 14. Workspace Organization

Static should integrate with the future dedicated MarketForge
workspace while preserving the existing `data/` infrastructure.

A conceptual organization is:

```text
marketforge/
│
├── data/
│   └── Existing MarketForge data infrastructure
│
├── workspace/
│   │
│   ├── pipelines/
│   │   └── static/
│   │
│   ├── research/
│   ├── development/
│   ├── models/
│   ├── components/
│   │
│   └── runtime/
│       └── static/
│           ├── Instance metadata
│           ├── Control endpoints
│           ├── Execution records
│           └── Logs
│
├── engine/
├── forge/
└── .agents/
```

This organization is illustrative.

The exact runtime artifact locations must follow the completed
Forge workspace conventions.

Do not relocate the existing `data/` infrastructure.

Do not create a second independent financial catalogue merely
to manage Static instances.

---

## 15. Instance Registration

Static should establish an authoritative mechanism for identifying
configured and running instances.

Persistent instance metadata may include:

- Static instance identity.
- Associated recipe.
- Compiled plan identity.
- Executable identity.
- Execution generation.
- Process identity.
- Launch time.
- Lifecycle state.
- Control endpoint.
- Resource ownership.
- Log references.
- Execution result.
- Termination information.

The actual registration mechanism must reuse the completed
MarketForge persistence and orchestration architecture.

Distinguish:

```text
Configured instance

Registered instance

Running process

Reachable control endpoint

Financially operational instance
```

These are separate conditions.

A database record or runtime metadata file does not independently
prove that the corresponding process remains alive.

Instance registration must not become a dependency consulted
for every financial observation.

---

## 16. Instance Discovery

Forge and the dedicated Static TUI should be capable of discovering
existing Static instances.

Discovery may involve applicable:

- Persistent instance metadata.
- Runtime metadata.
- Operating-system process evidence.
- Control endpoint availability.
- Executable identity.
- Execution generation.
- Supervisory ownership.

The implementation must distinguish:

- Active instances.
- Starting instances.
- Stopping instances.
- Unreachable instances.
- Previously terminated instances.
- Stale instance records.
- Instances launched outside Forge.

Where an independently launched instance does not expose a
control endpoint, full operational inspection may be unavailable.

The interface must report that limitation explicitly.

Do not represent every discoverable operating-system process
as an authenticated or controllable MarketForge instance.

---

## 17. Instance Lifecycle Model

Static should establish an explicit instance lifecycle.

A conceptual lifecycle is:

```text
Created
   │
   ▼
Validating
   │
   ▼
Compiled
   │
   ▼
Awaiting resource admission
   │
   ▼
Constructing
   │
   ▼
Initializing
   │
   ├── Bootstrap required
   │       │
   │       ▼
   │   Bootstrapping
   │       │
   └───────┘
   │
   ▼
Running
   │
   ├── Degraded
   │       │
   │       └── Running
   │
   ├── Failed
   │
   └── Stopping
           │
           ▼
        Stopped
```

This representation is illustrative.

The actual lifecycle should distinguish instance-wide operational
state from component-specific financial state.

Several components may simultaneously be:

- Ready.
- Recovering.
- Waiting for input.
- Bootstrapping.
- Degraded.
- Failed.

Avoid forcing every component condition into one ambiguous
instance-wide lifecycle value.

---

## 18. Startup Versus Readiness

A running process does not independently establish a ready
financial execution environment.

Distinguish:

| Condition | Meaning |
|---|---|
| Process started | Operating-system process exists |
| Plan compiled | Requested construction has been resolved |
| Resources admitted | Required allocations have been authorized |
| Components constructed | Required building blocks exist |
| Acquisition connected | Physical connection established |
| Subscription confirmed | Native acquisition authority established |
| Financial state ready | Required financial guarantees established |
| Bootstrap complete | Required historical initialization completed |
| Processing ready | Required computational inputs available |
| Output ready | Required publication or recording available |

The instance must expose applicable readiness conditions.

For example:

```text
Instance:
    Running

Binance trade acquisition:
    Ready

Bybit depth acquisition:
    Connected

Depth integrity:
    Synchronizing

Custom feature processor:
    Waiting for required depth state

Recorder:
    Ready
```

Reporting the instance as running must not imply that every
financial component is ready.

---

## 19. Partial Instance Readiness

A Static instance may contain independent processing branches.

For example:

```text
Branch A

    Trades → Normalization → Publication

Branch B

    Depth → Integrity → Spectra
```

Branch A may become ready while Branch B is still establishing
authoritative financial state.

The lifecycle architecture should support appropriate partial
readiness.

Independent branches must not necessarily wait for unrelated
initialization work.

However, components requiring several financial inputs must
not begin claiming valid output before their declared readiness
requirements are satisfied.

The execution-plan compiler must establish applicable readiness
dependencies.

Do not dynamically rediscover dependencies during every lifecycle
transition.

---

## 20. Instance Launch

Forge should support launching Static instances from declarative
recipes.

Illustrative commands:

```bash
mf static validate
mf static compile
mf static run
mf static list
mf static inspect
mf static stop
```

The exact commands must follow the completed Forge architecture.

The executable should also remain independently launchable.

For example:

```bash
marketforge-static --recipe workspace/pipelines/static/btc.toml
```

A managed launch should establish:

- Requested instance identity.
- Selected recipe.
- Selected executable.
- Effective launch configuration.
- Required resource ownership.
- Process supervision policy.
- Log destinations.
- Control interface configuration.
- Execution generation.

Forge must not become part of the continuous financial
processing path.

---

## 21. Startup Sequence

A representative startup sequence is:

```text
Load requested recipe
        │
        ▼
Resolve registered components
        │
        ▼
Validate executable compatibility
        │
        ▼
Compile execution plan
        │
        ▼
Acquire required resource ownership
        │
        ▼
Reserve required output destinations
        │
        ▼
Construct operational dependencies
        │
        ▼
Construct financial components
        │
        ▼
Establish fixed communication relationships
        │
        ▼
Initialize acquisition
        │
        ▼
Establish required financial state
        │
        ▼
Perform Bootstrap where required
        │
        ▼
Establish computational readiness
        │
        ▼
Continuous execution
```

The exact ordering must reflect the selected component contracts.

For example, continuous acquisition may need to begin before
Bootstrap completes so that newly arriving observations can be
retained for catch-up.

The startup coordinator must preserve those dependencies.

Do not impose one universal startup sequence when valid
component-specific initialization requirements differ.

---

## 22. Startup Resource Admission

A successfully compiled plan does not independently establish
that the requested resources are currently available.

Before execution, Static may require:

- CPU allocation.
- Memory allocation.
- Worker capacity.
- Network connection capacity.
- Exchange quota ownership.
- Database connection capacity.
- Recording ownership.
- Output endpoint ownership.
- Temporary Bootstrap storage.
- External artifact access.

Resource acquisition must occur through the applicable
authorized ownership mechanisms.

The lifecycle coordinator must track successfully acquired
resources.

If subsequent startup fails, those resources must be released.

Detailed resource coordination belongs to milestone 08.

Do not assume unrestricted resource ownership merely because
an instance can be launched directly.

---

## 23. Startup Failure and Rollback

Static startup may fail after some resources and components
have already been established.

For example:

```text
Resource allocation acquired

Output endpoint reserved

Financial components constructed

WebSocket acquisition fails

Instance startup fails
```

The lifecycle coordinator must perform applicable rollback.

Potential cleanup responsibilities include:

- Stop partially started acquisition.
- Revoke active connection generations.
- Terminate reconnect activity.
- Cancel pending recovery.
- Stop partially constructed components.
- Release output endpoints.
- Release recording ownership.
- Terminate Bootstrap preparation.
- Release resource grants.
- Finalize execution failure metadata.

Cleanup must follow actual resource ownership.

Do not leave a partially constructed execution environment
running without an explicit valid lifecycle state.

The original startup failure and any subsequent cleanup
failures should remain distinguishable.

---

## 24. Immutable Execution Lifetime

After the execution plan has been constructed, the financial
topology remains structurally immutable.

The running instance must not support arbitrary mutation of:

- Acquisition instruments.
- Native subscription populations.
- Native feed variants.
- Component implementations.
- Component dependencies.
- Financial interpretation.
- Processing relationships.
- Output contracts.
- Internal communication topology.

Changing these properties requires a new execution plan.

```text
Existing instance
        │
        ▼
Request configuration change
        │
        ▼
Construct updated recipe
        │
        ▼
Validate and compile replacement plan
        │
        ▼
Explicit lifecycle replacement
```

Static must not reintroduce the Dynamic Live stream registry
or StreamRouter to support interactive runtime topology changes.

---

## 25. Permitted Runtime Operations

Graph immutability does not prohibit necessary operational
state transitions.

A running Static instance may still support applicable:

- Physical reconnection.
- Fixed subscription restoration.
- Financial recovery.
- Financial state invalidation.
- Replacement financial generations.
- Processing state progression.
- External client connection and disconnection.
- Recording recovery.
- Bootstrap coordination.
- Authorized operational resource adjustments.
- Status inspection.
- Graceful shutdown.

These operations do not necessarily modify the compiled
execution topology.

The implementation must distinguish operational state changes
from structural configuration changes.

Do not introduce arbitrary graph mutation through resource
management or control API operations.

---

## 26. Instance Replacement

Changing an execution recipe or component implementation should
require explicit instance replacement.

For example:

```text
Current execution

    Liquidity estimator version 1.2

Requested execution

    Liquidity estimator version 1.3
```

The replacement process must establish:

- Compatible executable availability.
- Valid replacement execution plan.
- Applicable resource ownership.
- Output endpoint compatibility.
- Recording ownership.
- Initialization requirements.
- Required termination of obsolete execution authority.

The simplest replacement policy is:

```text
Validate replacement
        │
        ▼
Stop existing execution
        │
        ▼
Release incompatible resources
        │
        ▼
Launch replacement execution
```

This does not independently guarantee uninterrupted financial
coverage.

More sophisticated overlapping replacement or handoff
mechanisms may be investigated later.

Do not implement automatic zero-downtime replacement before
its financial, resource and ownership requirements are
established.

---

## 27. Restart Policies

Static may support configurable restart policies through its
supervision architecture.

Potential policies include:

- Never restart automatically.
- Restart following selected operational failures.
- Restart following unexpected process termination.
- Restart subject to bounded attempts.
- Restart subject to an operational backoff policy.

These policies must remain explicit.

Do not automatically restart an instance following an
intentional operator shutdown.

Configuration incompatibility and missing component
implementations should not cause indefinite restart loops.

Restart behavior must account for:

- Existing process termination.
- Resource cleanup.
- Exchange connection limits.
- Shared cooldown restrictions.
- Recording ownership.
- Output endpoint ownership.
- Bootstrap requirements.

A replacement process must not assume that the previous
process released every resource successfully.

Automatic restart must not silently create overlapping
instances with conflicting ownership.

---

## 28. Financial Continuity Across Restarts

A restarted process does not automatically preserve its
previous financial state.

For example:

```text
Before restart

    Authoritative reconstructed order book
    Initialized rolling feature state

After restart

    New execution generation
    Required financial initialization
    Potential Bootstrap preparation
```

Continuity may need to be established through:

- Native acquisition restoration.
- Financial recovery.
- Recording reconciliation.
- Bootstrap.
- Compatible persisted computational state.

The actual mechanism depends on the selected components.

Do not advertise uninterrupted financial continuity solely
because an instance retained its logical identity.

Any discontinuity introduced by process replacement must
remain observable.

---

## 29. Component State Persistence

Some stateful components may eventually support persistent
computational state.

Potential examples include:

- Rolling feature state.
- Statistical state.
- Model state.
- Financial reference state.
- Custom computational checkpoints.

However, persistent state restoration must establish
compatibility with:

- Component implementation version.
- Component configuration.
- Financial input contracts.
- Financial generations.
- Historical coverage.
- Native observation provenance.
- Recording position.
- Initialization requirements.

The existence of a saved state artifact does not prove that
it is compatible with the current financial environment.

Do not introduce a universal component checkpoint format
without a demonstrated requirement.

Where compatible state persistence is supported, it must
remain distinguishable from ordinary Bootstrap preparation.

---

## 30. Bootstrap Process Ownership

Static must reuse the existing standalone Bootstrap executable.

A representative ownership model is:

```text
Static instance
        │
        ▼
Bootstrap coordination
        │
        ▼
marketforge-bootstrap
        │
        ├── Historical preparation
        ├── Recording reconciliation
        └── Initialization artifacts
```

The Static instance remains responsible for continuous
execution and financial handoff.

Bootstrap remains responsible for finite historical preparation.

The hosting instance must own applicable:

- Bootstrap session identity.
- Bootstrap process supervision.
- Resource authorization.
- Temporary catch-up storage.
- Preparation cancellation.
- Initialization result validation.
- Final continuous execution handoff.

Do not duplicate the Bootstrap executable.

Any existing Bootstrap coordination behavior tied specifically
to Dynamic Live must be reviewed and generalized where
necessary.

Detailed Bootstrap integration belongs to milestone 09.

---

## 31. Child Process Ownership

A Static instance may launch supporting processes.

For example:

- Bootstrap.
- Historical preparation workloads.
- Other explicitly supported external processing components.

The lifecycle coordinator must establish which processes it
owns.

Applicable responsibilities include:

- Process launch.
- Child process identity.
- Resource grant propagation.
- Cancellation.
- Exit result inspection.
- Diagnostic collection.
- Controlled termination.
- Cleanup of owned descendant processes.

Do not terminate unrelated processes merely because their
executable names match an owned component.

Process ownership must be established through reliable
identity and supervision mechanisms.

The exact process-group or operating-system supervision
mechanism remains deferred.

---

## 32. Output Endpoint Ownership

Several Static instances may expose independent output
and management endpoints.

For example:

```text
Instance A
    Financial publication endpoint A
    Control endpoint A

Instance B
    Financial publication endpoint B
    Control endpoint B
```

The lifecycle coordinator must prevent incompatible endpoint
ownership.

Potential conflicts include:

- Unix socket path collisions.
- TCP port collisions.
- Existing output files.
- Existing active control endpoints.
- Recording identity conflicts.

Endpoint ownership must be established before the applicable
component begins ordinary execution.

Do not remove an existing Unix socket merely because a new
instance requests the same path.

The implementation must first establish whether that endpoint
belongs to an active or obsolete execution owner.

---

## 33. Recording Ownership Across Instances

Multiple instances may record to the same PostgreSQL
infrastructure.

However, they must not independently claim incompatible
ownership of the same logical recording.

The instance lifecycle must coordinate applicable:

- Recording writer ownership.
- Recording generation.
- Recording sequence authority.
- Pending durable writes.
- Recording continuation.
- Ownership release.
- Recovery after process failure.

A process terminating unexpectedly may leave recording
commit outcomes uncertain.

A replacement process must not blindly resume writing under
the assumption that all previous pending writes failed.

Reuse the completed MarketForge recording recovery and
ownership mechanisms.

Detailed recording contracts belong to milestone 06.

---

## 34. Exchange Quota Ownership Across Processes

Independent Static processes may consume shared exchange
quotas.

For example:

```text
Public network egress
        │
        ├── Dynamic Live
        ├── Static instance A
        └── Static instance B
```

Their process isolation does not independently establish
separate exchange quota ownership.

The lifecycle architecture must ensure that required quota
ownership is established before public acquisition begins.

Applicable ownership may concern:

- Active physical connections.
- Connection attempts.
- Subscription operations.
- Outbound protocol messages.
- REST recovery.
- Exchange cooldowns.
- Temporary restrictions.

A process restart must not reset an exchange-wide cooldown
that remains applicable to the shared ownership domain.

Quota cleanup after process termination must preserve
authoritative admission and restriction semantics.

Detailed exchange quota management belongs to milestone 08.

---

## 35. Resource Isolation

Separate operating-system processes provide separate address
spaces.

However, they still compete for shared host resources.

Potential shared resources include:

- CPU time.
- CPU caches.
- Memory bandwidth.
- Physical memory.
- Network bandwidth.
- Disk bandwidth.
- PostgreSQL capacity.
- Exchange quotas.

Static should integrate with the completed Resource Manager
to establish meaningful workload isolation.

Potential controls include:

- CPU affinity.
- Worker limits.
- Application-level memory accounting.
- Operating-system resource limits.
- Network connection grants.
- Database connection grants.
- Recording resource grants.

Do not describe configured application-level limits as
operating-system enforcement unless the actual implementation
establishes that enforcement.

Detailed resource isolation belongs to milestone 08.

---

## 36. Custom Component Trust Boundary

Registered custom components may execute inside a Static
process.

For example:

```text
marketforge-static
│
├── Built-in financial components
├── Registered custom processor
└── Registered inference component
```

Native custom code may have access to the permissions and
resources of that operating-system process.

Component registration does not establish sandboxing.

The framework must distinguish:

- Registered component.
- Compatible component.
- Authorized component.
- Independently verified component.
- Isolated component.

These conditions are not interchangeable.

Where stronger custom component isolation is required,
investigate explicitly supported process boundaries or other
appropriate isolation mechanisms.

Such isolation must remain optional where trusted native
in-process execution is required for performance.

The exact custom component execution and trust architecture
belongs to Research and Development.

---

## 37. Failure Classification

Instance lifecycle must preserve meaningful failure categories.

Potential categories include:

| Failure category | Example |
|---|---|
| Configuration | Invalid execution recipe |
| Compatibility | Missing registered implementation |
| Admission | Required resources unavailable |
| Construction | Component initialization failure |
| Acquisition | Native connection failure |
| Financial integrity | Authoritative state invalidated |
| Recovery | Required financial recovery unsuccessful |
| Bootstrap | Historical initialization failed |
| Computation | Custom processing failure |
| Publication | Required consumer unavailable |
| Recording | Durable write failure |
| Resource | Memory or queue exhaustion |
| Process | Unexpected executable termination |

Not every failure requires complete instance termination.

The execution environment must preserve the actual failure
scope and financial consequences.

Avoid collapsing all operational conditions into a generic
instance failure.

---

## 38. Failure Propagation

The compiled execution graph establishes failure dependencies.

For example:

```text
Trade acquisition
        │
        ▼
Trade integrity ─────────┐
                         ├── Combined feature processor
Depth integrity ─────────┘

Independent trade processor
        ▲
        │
Trade integrity
```

If depth integrity becomes invalid:

- The combined feature processor may become unready.
- The independent trade processor may continue.
- Trade acquisition may remain operational.

The lifecycle coordinator must follow the compiled component
relationships.

It must not introduce dynamic graph discovery merely to
propagate a failure.

A process-wide terminal failure remains distinct from a
recoverable component or branch failure.

---

## 39. Failure Isolation Between Instances

Failure in one Static instance must not automatically terminate
unrelated instances.

For example:

```text
Instance A
    Custom processor fails fatally.

Instance B
    Continues independent acquisition.

Instance C
    Continues recording.
```

However, shared infrastructure failures may legitimately affect
several instances.

Examples include:

- PostgreSQL unavailability.
- Network interruption.
- Exchange-wide restriction.
- Host memory exhaustion.
- Operating-system termination.
- Shared Resource Manager failure.

The inspection infrastructure should distinguish an isolated
instance failure from a common infrastructure failure.

Process isolation must not be presented as complete
infrastructure independence.

---

## 40. Process Liveness

Instance management must distinguish actual process liveness
from application responsiveness.

For example:

```text
Process exists

Control endpoint responds

Financial acquisition active

Processing throughput progressing
```

These are separate observations.

A process may exist while:

- Its control interface is unavailable.
- A computational worker is blocked.
- Acquisition is disconnected.
- Required financial state is invalid.
- Output is stalled.

Where supervision is enabled, liveness verification should
consume the appropriate available evidence.

Do not treat a quiet market-data feed as proof that an
instance has failed.

Likewise, do not treat a responsive control endpoint as
proof that every financial component is healthy.

---

## 41. Operational Health

The lifecycle architecture should expose applicable operational
health information.

Potential information includes:

- Process liveness.
- Execution generation.
- Acquisition connectivity.
- Subscription readiness.
- Financial readiness.
- Component readiness.
- Bootstrap status.
- Resource pressure.
- Queue pressure.
- Recording availability.
- Publication availability.
- Required output failures.
- Last observed financial activity.

Operational health must remain distinguishable from optional
detailed performance instrumentation.

Disabling performance histograms must not disable required
failure handling or financial lifecycle authority.

The exact health representation should reuse completed
MarketForge operational state models.

---

## 42. Instance Control Interface

A Static instance may expose an optional control interface.

Potential operations include:

```text
Identify instance.

Inspect execution plan.

Inspect effective configuration.

Inspect component population.

Inspect acquisition state.

Inspect financial readiness.

Inspect resource ownership.

Retrieve performance snapshots.

Inspect Bootstrap progress.

Request graceful shutdown.
```

The interface must not provide arbitrary mutation of the
compiled financial graph.

The dedicated Ratatui TUI should consume this interface
for managed runtime inspection.

Where the control interface is disabled, the instance must
remain executable.

The operator may use supported process-level controls instead.

Detailed control interface implementation belongs to
milestone 11.

---

## 43. Control Authority and Instance Identity

Control operations must address the intended instance and
execution generation.

For example:

```text
Requested target:

    Instance: btc-liquidity
    Execution generation: 4
```

A stale control request must not accidentally terminate a
replacement execution generation.

The implementation must validate applicable:

- Instance identity.
- Execution generation.
- Control endpoint ownership.
- Process identity.
- Authorization.
- Requested operation.

A PID obtained from stale metadata is insufficient evidence
for terminating an operating-system process.

Reuse the completed MarketForge control authorization and
process identification mechanisms wherever compatible.

---

## 44. Graceful Shutdown

Static must support controlled graceful shutdown.

A representative shutdown sequence is:

```text
Receive shutdown request
        │
        ▼
Stop applicable new work admission
        │
        ▼
Stop or cancel acquisition
        │
        ▼
Resolve retained financial observations
        │
        ▼
Stop financial processing
        │
        ▼
Finalize required output operations
        │
        ▼
Complete applicable durable recording
        │
        ▼
Terminate owned supporting processes
        │
        ▼
Release execution resources
        │
        ▼
Persist final execution outcome
        │
        ▼
Terminate process
```

The actual ordering must follow component lifecycle and
financial ownership contracts.

For example, generation invalidation may make some retained
observations inappropriate for ordinary financial publication.

Do not assume that every queue must always be drained
regardless of financial validity.

---

## 45. Shutdown Policies

Users should be able to configure meaningful shutdown policies
supported by the completed infrastructure.

Potential controls include:

- Overall shutdown deadline.
- Acquisition shutdown deadline.
- Processing completion deadline.
- Publication completion deadline.
- Recording completion deadline.
- Bootstrap cancellation deadline.
- Supporting process termination deadline.

The implementation must distinguish:

- Graceful completion.
- Explicit observation rejection.
- Incomplete financial output.
- Incomplete durable recording.
- Forced process termination.

A shutdown deadline expiring must produce an explicit outcome.

Do not report successful complete shutdown merely because
the process no longer exists.

---

## 46. Shutdown Idempotency

Repeated shutdown requests must not create incompatible lifecycle
transitions.

For example:

```text
Shutdown requested

Instance enters Stopping

Another shutdown request arrives

Existing shutdown continues
```

The lifecycle coordinator should preserve one authoritative
shutdown operation.

Repeated requests must not:

- Restart shutdown from an incompatible state.
- Reacquire released resources.
- Restore obsolete acquisition authority.
- Duplicate final recording operations.
- Start new Bootstrap preparation.
- Produce conflicting termination outcomes.

Shutdown completion must remain distinguishable from a
shutdown request being accepted.

---

## 47. Forced Termination

Graceful shutdown may fail because of:

- Blocked custom processing.
- Unresponsive external services.
- Unexpected runtime deadlock.
- Excessive shutdown duration.
- Operating-system interruption.

The supervision architecture should support explicit forced
termination where appropriate.

Forced termination must remain distinguishable from graceful
shutdown.

Potential consequences include:

- Uncommitted recording populations.
- Incomplete publication.
- Lost in-memory computational state.
- Interrupted Bootstrap preparation.
- Incomplete cleanup metadata.
- Resource ownership requiring reconciliation.

Do not advertise full financial or recording completion
following forced termination without supporting evidence.

The operator should receive an explicit explanation of the
resulting execution outcome.

---

## 48. Operating-System Signal Handling

Static should reuse the completed MarketForge operating-system
signal handling conventions.

Applicable responsibilities include:

- Convert supported termination signals into lifecycle requests.
- Coordinate cancellation.
- Avoid duplicate shutdown ownership.
- Preserve controlled cleanup where possible.
- Report interrupted execution.

The exact supported signal behavior must follow the target
operating systems and existing MarketForge architecture.

Uncatchable termination or host failure cannot guarantee
application-level cleanup.

The recovery architecture must account for abrupt termination
without assuming graceful resource release.

---

## 49. Unexpected Process Termination

A Static process may terminate without completing its ordinary
shutdown sequence.

Potential causes include:

- Fatal custom component failure.
- Operating-system resource enforcement.
- Host shutdown.
- Process crash.
- Forced termination.
- Hardware or system failure.

The supervision and discovery infrastructure must establish
appropriate reconciliation behavior.

Potential reconciliation responsibilities include:

- Identify obsolete instance metadata.
- Identify abandoned endpoint ownership.
- Reconcile recording ownership.
- Reconcile resource reservations.
- Reconcile exchange connection ownership.
- Identify unfinished Bootstrap sessions.
- Preserve execution failure evidence.

Do not assume that all resources can be safely reclaimed
immediately after a process disappears.

Some shared external ownership mechanisms may require their
own confirmation or expiry semantics.

---

## 50. Stale Runtime Artifacts

Unexpected termination may leave runtime artifacts.

Potential artifacts include:

- Instance metadata files.
- Unix sockets.
- Temporary initialization directories.
- Process identification records.
- Unfinished execution records.
- Diagnostic logs.
- Temporary financial buffers.

The cleanup mechanism must distinguish:

- Active artifacts.
- Obsolete artifacts.
- Durable financial artifacts.
- Artifacts required for recovery.
- Artifacts still referenced by another process.

Do not delete runtime artifacts indiscriminately during
instance startup.

In particular, do not delete financial recordings, historical
publications or initialization artifacts merely because their
producing process has terminated.

Cleanup must respect actual ownership and retention contracts.

---

## 51. Execution Records

Static should preserve an execution record for each applicable
execution generation.

Potential information includes:

- Instance identity.
- Recipe identity.
- Compiled plan identity.
- Executable identity.
- Registered component versions.
- Effective configuration.
- Start time.
- Termination time.
- Resource grants.
- Initialization outcome.
- Bootstrap outcome.
- Financial readiness history.
- Operational failures.
- Shutdown outcome.
- Recording completion evidence.
- Performance summary where enabled.

Execution records should support reproducibility and operational
inspection.

However, they must not require continuous detailed event logging
when the user has disabled that functionality.

The record representation should follow completed MarketForge
run and catalogue conventions.

---

## 52. Operational Logging

Static should reuse the completed MarketForge logging
infrastructure.

Users should be able to configure meaningful logging behavior.

Potential controls include:

- Logging level.
- Log destination.
- Structured logging.
- Diagnostic categories.
- Log retention.
- Native message tracing.
- Operational failure reporting.

Avoid unconditional formatting and serialization of financial
messages on the hot path.

Do not enable expensive native message tracing merely because
the TUI is attached.

Logging must remain distinct from:

- Financial recording.
- Performance instrumentation.
- Required financial lifecycle evidence.
- Execution-plan inspection.

Protected credentials and sensitive configuration must not
appear in diagnostic output.

---

## 53. Instance-Level Instrumentation

Static should expose optional instance-level performance
measurements.

Potential measurements include:

- CPU utilization.
- Memory consumption.
- Worker population.
- Thread population.
- Acquisition throughput.
- Processing throughput.
- Publication throughput.
- Recording throughput.
- Queue occupancy.
- Component processing latency.
- Scheduling delay.
- Backpressure.
- Financial recovery duration.
- Bootstrap duration.
- Startup duration.
- Shutdown duration.

Instrumentation should follow the selected performance
configuration.

Some coarse process measurements may be collected externally
without requiring detailed financial hot-path instrumentation.

For example:

```text
Operating-system process inspection
    CPU and memory consumption

Internal performance instrumentation
    Component latency and queue residence
```

These measurement mechanisms have different overhead and
accuracy characteristics.

Do not claim zero overhead for externally sampled process
measurements without evidence.

Comprehensive instrumentation belongs to milestone 10.

---

## 54. Effective Instance Inspection

The instance should expose an inspectable representation of
its actual execution environment.

For example:

```text
STATIC INSTANCE INSPECTION

Instance:
    btc-liquidity-research

Execution generation:
    3

Executable:
    Registered compatible Static build

Recipe:
    btc-liquidity

Lifecycle:
    Running

Financial readiness:
    Partial

Acquisition:
    3 physical connections

Processing:
    8 logical components
    2 execution contexts

Dynamic StreamRouter:
    Not instantiated

Bootstrap:
    Completed

Recording:
    Enabled

Control interface:
    Enabled

Detailed instrumentation:
    Disabled
```

Inspection must distinguish:

- Requested configuration.
- Compiled configuration.
- Actually instantiated capabilities.
- Current operational state.
- Financial readiness.
- Authorized resources.
- Actual consumption.

Disabled measurements must not appear as zero-valued
performance results.

---

## 55. Dedicated Static Ratatui Instance Manager

The dedicated Static TUI must provide an instance management
environment.

Architectural reference:

```text
05.1 — Dedicated Static TUI.md
```

A conceptual instance inventory:

```text
STATIC INSTANCES

Name                  State          Readiness     CPU
────────────────────────────────────────────────────────
btc-native            Running        Ready         4%
btc-liquidity         Running        Ready        18%
cross-exchange        Bootstrapping  Partial      36%
funding-monitor       Running        Ready         1%
experimental-model    Failed         Unavailable    -

[Launch] [Inspect] [Logs] [Stop] [Restart]
```

The displayed values are illustrative.

The interface should support:

- Launching validated recipes.
- Discovering existing instances.
- Inspecting effective execution plans.
- Viewing component and branch readiness.
- Inspecting native acquisition state.
- Inspecting resource ownership.
- Inspecting performance measurements.
- Viewing Bootstrap progress.
- Viewing operational logs.
- Requesting controlled shutdown.
- Requesting explicit instance replacement.
- Inspecting previous execution results.

The TUI must not become the owner of continuous financial
execution merely because it initiated the launch.

---

## 56. Constructor and Running Instance Separation

The dedicated Static interface should distinguish between
editing a construction and operating a running instance.

For example:

```text
Constructor

    Edit components
    Change financial relationships
    Change selected native feeds
    Modify processing configuration
    Save recipe
    Validate construction
```

```text
Running instance

    Inspect compiled topology
    Inspect current state
    Inspect resource ownership
    Inspect performance
    Request controlled termination
```

Editing a recipe must not modify an already running execution.

The interface should clearly indicate when a saved recipe
differs from the configuration used by a running instance.

Applying structural changes requires compiling and launching
a replacement execution.

Do not present ordinary recipe editing as live graph mutation.

---

## 57. Central Forge Integration

The Python Forge orchestration layer should remain responsible
for workspace-level coordination.

Potential responsibilities include:

- Binary discovery.
- Recipe management.
- Instance launch orchestration.
- Runtime artifact organization.
- Process supervision integration.
- Execution history.
- Resource Management integration.
- Opening the dedicated Static Ratatui interface.

The dedicated Ratatui interface should provide specialized
construction and inspection.

The Static executable should own continuous financial
execution.

```text
Python Forge
    Orchestrates the workspace.

Static Ratatui
    Constructs and inspects specialized pipelines.

Static executable
    Owns financial execution.

Resource Manager
    Coordinates applicable shared resources.
```

Do not duplicate financial execution logic within Python
or the Ratatui application.

---

## 58. Lifecycle Performance Requirements

Instance management must not introduce unnecessary processing
into continuous financial execution.

The lifecycle coordinator should primarily operate at:

- Startup.
- Initialization.
- Operational state transitions.
- Failure handling.
- Resource changes.
- Shutdown.

Avoid requiring every financial observation to pass through
a central instance supervisor.

Avoid:

- Per-observation process registry queries.
- Per-observation database registration lookups.
- Per-observation control API calls.
- Repeated instance identity resolution.
- Repeated execution-plan inspection.
- Unnecessary global lifecycle locks.

The steady-state financial path should primarily consist
of the components and communication relationships selected
by the compiled execution plan.

Lifecycle supervision should remain available without becoming
an unnecessary financial hot-path dependency.

---

## 59. Verification of Independent Execution

Verification must establish that Static can execute without:

- Dynamic Live daemon.
- Dynamic Live StreamRouter.
- Dynamic stream registry.
- Central Python Forge TUI.
- Dedicated Static Ratatui.
- Unselected recording infrastructure.
- Unselected Bootstrap infrastructure.
- Unselected management services.

Representative execution should include a minimal native
pipeline and a compatible complete financial pipeline.

Tests must exercise the actual standalone executable.

Do not establish independence solely by testing individual
component constructors.

---

## 60. Multiple-Instance Verification

Representative scenarios include:

- Two instances executing different recipes.
- Two instances executing the same recipe.
- Several independent acquisition populations.
- Different registered component versions.
- Different resource allocations.
- Independent publication endpoints.
- Independent recording identities.
- One instance terminating while another remains active.
- One instance crashing while another remains active.
- Dynamic Live and Static operating simultaneously.
- Instances launched through Forge.
- Instances launched independently.

Public exchange verification must respect authorized shared
quota ownership.

Deterministic loopback verification may establish process
isolation before public multi-instance execution is enabled.

---

## 61. Startup and Shutdown Verification

Representative startup scenarios include:

- Successful standalone startup.
- Successful supervised startup.
- Missing recipe.
- Invalid execution plan.
- Missing component implementation.
- Resource admission failure.
- Output endpoint conflict.
- Recording ownership conflict.
- Acquisition startup failure.
- Bootstrap initialization failure.
- Cancellation during initialization.

Representative shutdown scenarios include:

- Graceful shutdown.
- Repeated shutdown requests.
- Shutdown during acquisition.
- Shutdown during financial recovery.
- Shutdown during Bootstrap.
- Shutdown during pending recording.
- Shutdown during output backpressure.
- Shutdown deadline exhaustion.
- Forced termination.

Verification must establish actual resource cleanup and
accurate final execution outcomes.

---

## 62. Process Ownership Verification

Representative ownership scenarios include:

- Stale instance metadata.
- Operating-system PID reuse.
- Obsolete control endpoints.
- Stale shutdown requests.
- Replacement execution generations.
- Unexpected process termination.
- Owned Bootstrap child process cancellation.
- Supporting process cleanup.
- Conflicting endpoint ownership.
- Conflicting recording ownership.
- Interrupted resource admission.

The implementation must not terminate unrelated operating-system
processes while attempting cleanup.

Resource release must follow authoritative ownership rather
than executable names or stale process identifiers.

---

## 63. TUI Independence Verification

The following scenarios must be verified:

- Launch an instance through the dedicated Ratatui TUI.
- Close the dedicated TUI.
- Verify that the independent execution continues.
- Reopen the dedicated TUI.
- Discover and inspect the existing instance.
- Close the central Python Forge TUI.
- Verify that the financial execution remains operational.
- Request controlled instance shutdown after reconnecting.

Also verify that:

- A TUI failure does not directly terminate Static.
- An instance failure does not directly terminate the TUI.
- Running instance inspection does not mutate its graph.
- Editing a recipe does not change an existing instance.
- Disabled control interfaces produce explicit inspection
  limitations.

The TUI must remain an orchestration and observation
environment.

---

## 64. Restart and Recovery Verification

Representative scenarios include:

- Intentional instance restart.
- Unexpected process failure.
- Supported automatic restart.
- Restart attempt exhaustion.
- Replacement executable selection.
- Replacement component version.
- Shared quota cooldown preservation.
- Recording ownership reconciliation.
- Financial state reinitialization.
- Bootstrap requirements after restart.
- Obsolete execution authority rejection.

The verification must establish that replacement execution
does not silently inherit incompatible financial or
operational state.

Do not claim uninterrupted financial execution unless the
actual continuity mechanisms establish it.

---

## 65. Lifecycle Performance Verification

Lifecycle management should be measured independently of
continuous financial processing.

Potential measurements include:

- Recipe compilation duration.
- Component construction duration.
- Resource admission duration.
- Acquisition initialization duration.
- Time to financial readiness.
- Bootstrap duration.
- Time to complete computational readiness.
- Graceful shutdown duration.
- Resource release duration.
- Control interface overhead.
- External process supervision overhead.

Measure steady-state financial performance with applicable:

- Control interface enabled.
- Control interface disabled.
- TUI attached.
- TUI disconnected.
- Detailed instrumentation enabled.
- Detailed instrumentation disabled.

The purpose is to verify that optional management and
inspection capabilities do not introduce unnecessary
continuous financial overhead.

---

## 66. Implementation Tasks

When this milestone begins:

1. Inspect the completed Forge process orchestration architecture.
2. Inspect existing Live executable lifecycle mechanisms.
3. Identify reusable process supervision components.
4. Establish the standalone Static executable lifecycle.
5. Establish recipe and instance identity separation.
6. Establish execution generation identity.
7. Establish executable identity and compatibility.
8. Establish instance registration requirements.
9. Establish instance discovery.
10. Establish process liveness verification.
11. Establish startup and readiness state models.
12. Establish partial graph readiness.
13. Integrate execution-plan compilation into instance launch.
14. Integrate resource admission requirements.
15. Establish output endpoint ownership.
16. Establish recording ownership integration.
17. Establish startup rollback.
18. Establish independent instance execution.
19. Establish managed instance supervision.
20. Establish immutable execution lifetime enforcement.
21. Establish permitted operational state transitions.
22. Establish explicit instance replacement.
23. Establish supported restart policies.
24. Preserve financial generation authority across restarts.
25. Integrate applicable Bootstrap process ownership.
26. Establish owned supporting process supervision.
27. Establish component and instance failure propagation.
28. Establish failure isolation between instances.
29. Establish graceful shutdown.
30. Establish shutdown idempotency.
31. Establish bounded shutdown policies.
32. Establish explicit forced termination behavior.
33. Integrate operating-system signal handling.
34. Establish unexpected termination reconciliation.
35. Establish stale runtime artifact handling.
36. Establish execution records.
37. Integrate configurable operational logging.
38. Establish effective instance inspection.
39. Integrate optional instance-level instrumentation.
40. Prepare lifecycle interfaces for the dedicated Ratatui TUI.
41. Integrate central Forge launch and discovery requirements.
42. Establish independent executable verification.
43. Establish multiple-instance verification.
44. Establish process ownership verification.
45. Establish startup and shutdown verification.
46. Establish TUI independence verification.
47. Establish restart and recovery verification.
48. Measure lifecycle and optional management overhead.
49. Document supported and deferred operational capabilities.

Do not implement the complete Resource Manager integration
within this milestone.

Resource and exchange quota coordination belong to milestone 08.

Bootstrap integration belongs to milestone 09.

Comprehensive performance instrumentation belongs to milestone 10.

Detailed control interfaces and dedicated Ratatui integration
belong to milestone 11.

---

## 67. Acceptance Criteria

This milestone is complete when:

- Static operates as an independently executable Rust binary.
- Multiple Static instances can execute simultaneously.
- Static does not require the Dynamic Live daemon.
- Dynamic Live StreamRouter is not instantiated.
- Dynamic stream registration is not required.
- Instance identities remain distinguishable from recipes
  and operating-system process identities.
- Execution generations remain explicit.
- Executable and component implementation compatibility is
  established before execution.
- Static instances can be discovered.
- Stale instance records do not imply active execution.
- Standalone and supervised execution are supported.
- Resource admission occurs before applicable execution.
- Output endpoint ownership is explicit.
- Recording ownership remains authoritative.
- Failed startup releases acquired resources.
- Financial topology remains structurally immutable.
- Instance replacement requires an explicit lifecycle transition.
- Restart policies preserve applicable resource and financial
  ownership.
- Process restarts do not imply uninterrupted financial continuity.
- Independent acquisition and processing branches remain isolated
  where their contracts permit.
- Process failure boundaries remain explicit.
- Registered custom components do not receive unsupported
  isolation guarantees.
- Required supporting processes have explicit ownership.
- Graceful shutdown is supported.
- Repeated shutdown requests remain safe.
- Forced termination remains distinguishable from graceful shutdown.
- Recording completion is not falsely reported.
- Unexpected termination can be reconciled.
- Stale runtime artifacts are handled conservatively.
- Previous execution outcomes remain inspectable.
- Optional logging and instrumentation remain configurable.
- Closing either TUI does not terminate independent instances.
- The dedicated Static Ratatui can discover and manage supported
  running instances.
- Lifecycle management does not introduce unnecessary continuous
  financial processing overhead.
- Existing Dynamic Live behavior remains intact.

The final acceptance criteria must be adapted to the completed
MarketForge implementation.

---

## 68. Deferred Decisions

The following decisions remain intentionally unresolved:

- Exact Static executable command-line interface.
- Exact process supervision mechanism.
- Managed versus independently launched process ownership.
- Foreground and detached execution mechanisms.
- Instance registration database representation.
- Runtime metadata representation.
- Instance discovery mechanism.
- Operating-system process identity verification.
- Execution generation representation.
- Control endpoint ownership.
- Runtime artifact directory organization.
- Process-group supervision.
- Supporting process cleanup.
- Restart policy implementation.
- Replacement execution mechanisms.
- Optional overlapping instance replacement.
- Persistent component state restoration.
- Recording ownership recovery.
- Resource grant reconciliation.
- Unexpected termination recovery.
- Shutdown coordination implementation.
- Operating-system signal handling details.
- Logging implementation.
- Instance health representation.
- Execution record representation.
- Dedicated Ratatui instance management layout.
- Custom component process isolation.

These decisions must be established using the completed
MarketForge architecture and representative operational evidence.

Do not introduce speculative process management infrastructure
solely to satisfy this architectural reference.

---

## 69. Final Architectural Principle

A Static instance represents an independently owned execution
of a previously compiled financial construction.

```text
Registered building blocks
        │
        ▼
Dedicated Static Ratatui constructor
        │
        ▼
Declarative execution recipe
        │
        ▼
Compiled execution plan
        │
        ▼
Independent Static process
        │
        ▼
Specialized financial execution
```

Multiple instances may execute independently.

Each instance must own its applicable financial state,
execution resources and lifecycle.

The central Forge workspace should make these environments
accessible.

The dedicated Ratatui interface should make construction
and instance management intuitive.

Neither interface should become a mandatory participant
in continuous financial execution.

The Static executable remains responsible for the actual
financial pipeline.

The Resource Manager coordinates shared resource ownership.

Bootstrap provides historical initialization where required.

The execution topology remains immutable.

Operational state remains capable of evolving.

Required financial and delivery guarantees remain explicit.

Failures must remain observable.

Shutdown must remain controlled.

Unused infrastructure must remain uninstantiated.

Process supervision must not recreate dynamic financial
management inside Static.

Users should be able to launch one minimal acquisition
instance or several sophisticated financial processing
environments without requiring the complete Dynamic Live
application inside each process.

Static should provide independent execution, explicit ownership,
predictable lifecycle behavior and minimal unnecessary runtime
overhead.
