# 11 — Control API and Forge Integration

## 1. Status

Status: Architectural reference — deferred implementation.

This milestone establishes the operational interfaces through which
users construct, launch, inspect and terminate Static execution
environments.

Static must provide a dedicated Rust TUI implemented using Ratatui,
as established in milestone 05.1.

The existing Python Forge TUI remains the central workspace interface
and launcher for specialized subsystem interfaces.

Architectural references:

```text
.agents/live/static/02 — Pipeline Configuration and Compilation.md
.agents/live/static/05 — Static Processing Graph.md
.agents/live/static/05.1 — Dedicated Static TUI.md
.agents/live/static/07 — Instance Lifecycle and Process Isolation.md
.agents/live/static/08 — Resource and Exchange Quota Management.md
.agents/live/static/10 — Performance and Observability.md
.agents/research-and-development/README.md
```

Inspect the completed Live management infrastructure, Forge orchestration
architecture and existing Ratatui implementation before introducing
additional interfaces.

Do not duplicate existing management protocols, configuration
mechanisms or reusable interface components.

---

## 2. Objective

Static should provide an intuitive interactive environment for constructing
sophisticated financial execution pipelines from reusable building blocks.

The underlying TOML configuration may become extremely extensive.

Users should not need to understand the complete configuration schema,
financial dependency representation or physical execution architecture
before constructing a valid pipeline.

The dedicated interface should facilitate:

- Building block discovery.
- Interactive pipeline construction.
- Component configuration.
- Financial compatibility validation.
- Resource allocation.
- Execution-plan compilation.
- Independent instance management.
- Performance inspection.
- Operational diagnostics.

Advanced users must retain complete access to declarative configuration,
CLI automation and direct executable invocation.

The TUI simplifies construction without restricting configuration
flexibility.

---

## 3. Architectural Separation

```text
Central Python Forge TUI
        │
        ▼
Dedicated Static Ratatui
        │
        ├── Component catalogue
        ├── Recipe management
        ├── Execution-plan compiler
        ├── Forge orchestration
        └── Instance control interfaces
                    │
                    ▼
            Static instances
                    │
                    ▼
          Financial execution
```

| Authority | Responsibility |
|---|---|
| Python Forge | Workspace orchestration, process launch and shared tooling |
| Central Python TUI | Workspace navigation and specialized interface launch |
| Static Ratatui | Interactive construction, configuration and inspection |
| Component catalogue | Authoritative registered component inventory |
| Rust compiler | Configuration and compatibility validation |
| Static executable | Component construction and financial execution |
| Resource Manager | Shared resource authorization and coordination |
| Bootstrap | Historical preparation |
| Control API | Operational inspection and permitted lifecycle operations |

Neither TUI should participate in continuous financial processing.

Static instances must remain independently executable.

---

## 4. Executable Organization

Proposed executable organization:

```text
marketforge-live
    Dynamic financial execution

marketforge-static
    Specialized immutable execution

marketforge-static-tui
    Interactive Static construction and management

marketforge-bootstrap
    Historical preparation
```

The exact binary organization must follow the completed engine
architecture.

The dedicated Static TUI must not instantiate a financial execution
environment internally merely to inspect or manage it.

Where appropriate, it may directly reuse Rust configuration,
component descriptor and execution-plan compilation libraries.

Actual financial workloads should execute in independently owned
Static processes.

---

## 5. Central Workspace Integration

The existing Python Forge TUI should provide centralized access to
the available MarketForge environments.

```text
MARKETFORGE WORKSPACE

Historical
Dynamic Live
Static
Research and Development
Resources
Runs
```

Selecting Static launches the dedicated Ratatui interface.

The launch mechanism must preserve:

- Workspace identity.
- Project root.
- Configuration context.
- Applicable environment variables.
- Terminal ownership.
- User interface consistency.

Where the dedicated interface executes in the same terminal,
the parent interface must suspend and restore its terminal state
correctly.

Returning from Static should restore the central workspace without
requiring the user to relaunch Forge.

The dedicated interface must also remain directly launchable.

Illustrative commands:

```bash
mf tui
mf static tui
```

Closing either interface must not terminate independently executing
financial workloads.

---

## 6. Shared TUI Infrastructure

Reuse applicable components and conventions from existing MarketForge
Ratatui interfaces.

Potential reusable infrastructure includes:

- Terminal initialization and restoration.
- Event handling.
- Keyboard navigation.
- Themes and styling.
- Tables.
- Search and filtering.
- Configuration forms.
- Input validation presentation.
- Modal dialogs.
- Scrollable inspection panels.
- Notifications.
- Log viewers.
- API clients.
- Asynchronous request handling.
- Error presentation.

Maintain consistent interaction conventions across specialized TUIs
without forcing every subsystem into the same application layout.

Do not duplicate generic terminal infrastructure merely because
Static requires a specialized constructor.

The exact shared widget and application architecture remains deferred.

---

## 7. Static TUI Workspace Organization

The dedicated interface should distinguish pipeline construction
from operational instance management.

Conceptual navigation:

```text
STATIC

├── Overview
├── Constructor
├── Components
├── Recipes
├── Instances
├── Performance
├── Diagnostics
└── Execution History
```

Supporting views may include:

- Native acquisition configuration.
- Financial compatibility inspection.
- Logical processing graph.
- Physical execution graph.
- Resource allocation.
- Bootstrap progress.
- Recording and publication inspection.
- Registered component metadata.

Do not create independent top-level screens for every internal
implementation detail.

Organize the interface according to actual user workflows.

The final layout must remain usable with large component populations
and ordinary terminal dimensions.

---

## 8. Component Library

The constructor should expose an authoritative inventory of available
financial building blocks.

Conceptual component categories:

```text
ACQUISITION

    WebSocket acquisition
    Historical replay

FINANCIAL INTERPRETATION

    Trade normalization
    Depth normalization
    Auxiliary observation normalization

FINANCIAL INTEGRITY

    Trade integrity
    Depth integrity
    Compatible financial state access

TRANSFORMATION

    Merge
    Convert
    Filtering
    Aggregation

PROCESSING

    Spectra components
    Registered custom components
    Registered inference components

OUTPUT

    External publication
    Recording
    Registered custom outputs
```

The displayed component population must reflect actual executable
capabilities.

Custom components must be discovered through the authoritative
component catalogue maintained by the Research and Development
environment.

The TUI must distinguish:

- Available built-in component.
- Registered custom component.
- Compatible executable implementation.
- Missing build artifact.
- Incompatible implementation version.
- Unsupported execution environment.
- Deferred capability.
- Missing authorization.

Database registration alone does not establish that a component can
execute inside a particular Static binary.

Initial Static implementation must remain possible using built-in
components before the complete Research and Development framework
is available.

---

## 9. Interactive Pipeline Constructor

The constructor is the principal Static interaction environment.

Users should be able to assemble financial pipelines through
selectable, configurable and connectable building blocks.

```text
Select acquisition sources
        ↓
Select financial components
        ↓
Configure component instances
        ↓
Connect compatible inputs and outputs
        ↓
Configure execution and communication
        ↓
Configure resources
        ↓
Validate construction
        ↓
Inspect compiled execution plan
        ↓
Save recipe
        ↓
Launch instance
```

Required construction operations include:

- Add, remove and duplicate components.
- Select component implementations and versions.
- Configure individual component instances.
- Connect and disconnect component ports.
- Establish fixed fan-in and fan-out.
- Construct independent processing branches.
- Select compatible shared financial state.
- Configure native feed variants.
- Configure execution contexts.
- Configure publication and recording.
- Configure initialization requirements.
- Configure performance instrumentation.
- Inspect and correct validation failures.

The objective is to make sophisticated financial construction feel
like assembling Lego blocks rather than manually writing an extensive
configuration document.

---

## 10. Constructor Layout

A conceptual interface:

```text
STATIC PIPELINE CONSTRUCTOR

Component Library       Pipeline                         Configuration
──────────────────      ────────────────────────────     ──────────────────
Acquisition             Binance trades ─────┐            Selected:
Normalization                               │            liquidity_estimator
Integrity               Binance depth ──────┤
Merge                                        ▼            Version: 1.2.0
Convert                              Financial integrity  Window: 60s
Spectra                                      │            Bootstrap: 24h
Custom Components                            ▼
Models                               Liquidity estimator  Inputs:
Publication                                  │            Trades: Connected
Recording                                    ▼            Depth: Connected
                                        ML inference
                                             │            Output:
                                             ▼            Features
                                         Publisher

[Add] [Connect] [Configure] [Validate] [Inspect Plan] [Save] [Launch]
```

This layout is illustrative.

Do not require graphical node manipulation to be the only available
construction mechanism.

A structured component inventory and relationship editor may be more
practical for large graphs or constrained terminal dimensions.

The interface should investigate:

- Hierarchical component views.
- Searchable component inventories.
- Graph traversal.
- Collapsible processing branches.
- Input and output connection tables.
- Focused component inspection.
- Keyboard-oriented construction.
- Reusable subgraphs and templates.

Graph visualization should improve understanding rather than become
an unnecessarily complicated terminal graphics project.

---

## 11. Logical and Physical Execution Views

The dedicated TUI must distinguish the user's financial construction
from its compiled physical execution topology.

### Logical view

```text
Acquisition
    ↓
Normalization
    ↓
Integrity
    ↓
Feature processor
    ↓
Publisher
```

### Physical view

```text
Acquisition context
        │
        ▼
Bounded communication
        │
        ▼
Processing context
├── Normalization
├── Integrity
└── Feature processor
        │
        ▼
Publication context
```

The logical view explains financial relationships.

The physical view explains:

- Execution contexts.
- Thread and worker assignments.
- Direct invocation relationships.
- Communication boundaries.
- Queue capacities.
- Shared financial state.
- Resource allocation.
- Output isolation.
- Potential performance implications.

Do not present logical components as though each necessarily owns
a separate thread, queue or task.

The physical representation must originate from the actual compiled
execution plan.

---

## 12. Configuration Editing and Authority

TOML remains the authoritative persistent representation of the
requested execution topology.

```text
Manual configuration ──┐
                        │
Forge CLI ──────────────┼── TOML recipe
                        │
Static Ratatui ─────────┘
                                │
                                ▼
                     Rust execution-plan compiler
```

The dedicated TUI must not introduce an incompatible configuration
representation.

Temporary interface state may contain unsaved construction changes,
selection state and visualization preferences.

The saved recipe remains authoritative for execution.

Configuration editing should support:

- Component-specific forms.
- Documented defaults.
- Parameter units.
- Supported values.
- Configuration dependencies.
- Inherited settings.
- Advanced configuration.
- Direct TOML inspection and editing.
- Explicit validation feedback.

Where a field cannot be represented adequately through a form,
preserve access to the underlying declarative configuration.

Avoid destroying unsupported but valid configuration fields during
TUI round-trip editing.

Recipe saving must preserve valid configuration and avoid partial
writes.

Concurrent recipe modifications must be detected rather than silently
overwritten.

---

## 13. Authoritative Validation

The TUI may use component metadata to provide immediate construction
assistance.

However, authoritative compatibility validation must remain within
the Rust execution-plan compiler.

For example:

```text
Component:
    custom_liquidity_estimator

Required input:
    Authoritative reconstructed depth state

Configured input:
    Native incremental depth observations

Validation result:
    Incompatible

Suggested building blocks:
    Depth normalization
    Depth integrity
```

The TUI should identify affected components, fields and relationships.

It may suggest compatible corrections but must not silently introduce
financial transformations.

Automatically resolved internal supporting services must remain
inspectable.

Distinguish:

- Configuration errors.
- Financial compatibility errors.
- Executable compatibility errors.
- Resource admission requirements.
- Operational warnings.
- Unsupported capabilities.
- Informational compiler results.

Successful recipe validation must not be presented as successful
resource admission or financial readiness.

---

## 14. Recipe and Instance Management

Recipes and running instances must remain distinct entities.

```text
Recipe
    Reusable financial construction

Compiled plan
    Resolved implementation and execution relationships

Instance
    Independent execution of a particular compiled plan

Execution generation
    One operational lifetime of that instance
```

The TUI should support:

- Creating and editing recipes.
- Duplicating recipes.
- Inspecting resolved component versions.
- Validating and compiling recipes.
- Launching multiple instances from one recipe.
- Discovering independently launched instances.
- Comparing running configurations against saved recipes.
- Inspecting previous execution generations.

Editing or deleting a recipe must not implicitly mutate or terminate
a running instance.

Structural changes require explicit validation and replacement of
the corresponding execution.

---

## 15. Static Control API

Static should expose an optional control interface for runtime
inspection and permitted lifecycle operations.

Reuse the completed MarketForge management protocol and client
infrastructure wherever compatible.

Potential control capabilities:

| Domain | Operations |
|---|---|
| Identity | Instance, execution generation, executable identity |
| Configuration | Effective configuration and configuration provenance |
| Execution plan | Logical and physical topology |
| Components | Instantiated capabilities and component state |
| Acquisition | Connections, subscriptions and native feed information |
| Financial state | Readiness, integrity and recovery state |
| Resources | Authorized allocations and actual consumption |
| Performance | Enabled measurements and bounded snapshots |
| Bootstrap | Initialization requirements, progress and handoff status |
| Output | Publication and recording state |
| Lifecycle | Graceful shutdown and supported operational controls |

The control interface must not expose arbitrary runtime graph mutation.

Its actual operations should reflect the capabilities of the selected
execution environment.

When the interface is disabled, full remote inspection may be
unavailable.

Independent execution must remain supported.

---

## 16. Control API Boundaries

The control plane must remain separate from financial publication.

```text
Static execution
        │
        ├── Financial data plane
        │       Native and financial observations
        │       Derived results
        │       Recording
        │
        └── Control plane
                Inspection
                Configuration metadata
                Performance snapshots
                Lifecycle requests
```

The control API must not become an alternative general-purpose
financial streaming protocol.

Avoid:

- Per-observation management requests.
- Synchronous TUI dependencies.
- Financial data processing through Python orchestration.
- Unbounded diagnostic responses.
- Management-driven global locks.
- Repeated graph reconstruction during inspection.

Control interface construction must remain optional.

Disabling it should eliminate unnecessary server tasks, request
handling and associated resource consumption.

Measure the overhead of enabling the interface.

---

## 17. Instance Control and Security

Every control operation must address the intended instance and
execution generation.

Applicable identity and authorization requirements include:

- Static instance identity.
- Execution generation.
- Control endpoint ownership.
- Executable identity.
- Supported protocol version.
- Caller authorization.
- Permitted operation.

Stale management requests must not accidentally affect replacement
processes.

Reuse existing MarketForge authorization and endpoint protection
mechanisms.

Prefer local control interfaces where remote management is unnecessary.

Do not expose an unauthenticated remote management endpoint by
default.

Protected credentials must not appear in:

- Effective configuration.
- Compiled plan inspection.
- API responses.
- TUI inspection views.
- Operational diagnostics.

Custom component metadata must remain distinguishable from trusted
executable implementations.

Inspecting registered metadata must not automatically execute
arbitrary custom code.

---

## 18. Running Instance Manager

The dedicated TUI should provide an inventory of independently
executing Static instances.

Conceptual interface:

```text
STATIC INSTANCES

Instance                Lifecycle       Readiness      CPU
──────────────────────────────────────────────────────────
btc-native              Running         Ready           4%
btc-liquidity           Running         Ready          18%
cross-exchange          Bootstrapping   Partial        36%
funding-monitor         Running         Ready           1%
experimental-model      Failed          Unavailable      -

[Launch] [Inspect] [Logs] [Stop] [Restart]
```

Displayed values are illustrative.

The instance manager must distinguish:

- Configured instances.
- Running processes.
- Reachable control interfaces.
- Financially ready instances.
- Partially initialized instances.
- Failed instances.
- Stale instance metadata.
- Previous execution generations.

Process liveness, API responsiveness and financial readiness must
not be conflated.

Lifecycle operations must delegate to the authoritative process
ownership and supervision mechanisms established in milestone 07.

The TUI must not independently implement a competing process
supervisor.

---

## 19. Operational Inspection

Running instance inspection should expose information at several
levels.

| Inspection scope | Information |
|---|---|
| Instance | Lifecycle, identity, executable and configuration |
| Acquisition | Native feeds, connections, subscriptions and generations |
| Component | State, dependencies, readiness and effective settings |
| Communication | Queue capacity, occupancy and backpressure |
| Resources | Requested, authorized, applied and consumed resources |
| Bootstrap | Historical preparation, replay, catch-up and handoff |
| Publication | Output availability, consumer population and delivery state |
| Recording | Ownership, pending writes, durable position and continuity |
| Performance | Throughput, component latency and correlated execution paths |

Inspection must reflect actual instantiated capabilities.

An excluded component should be displayed as not instantiated.

An unavailable measurement should remain unavailable rather than
being displayed as zero.

Where a control endpoint is disabled or unreachable, expose the
actual inspection limitation.

Do not infer operational health from stale metrics.

---

## 20. Performance and Bottleneck Interface

Performance inspection must provide both aggregate and component-level
visibility.

Conceptual interface:

```text
PERFORMANCE INSPECTION

Component              p50       p99       p99.9     Input/s
─────────────────────────────────────────────────────────────
Native classification   2 µs      8 µs      15 µs     42,000
Normalization           4 µs     12 µs      25 µs     42,000
Financial integrity     6 µs     20 µs      43 µs     42,000
Custom features        12 µs     35 µs      80 µs     42,000
Inference              24 µs     60 µs     140 µs      1,000

Potential bottleneck:
    Recorder queue accumulating retained observations.
```

All values are illustrative.

The interface should distinguish:

- Active computation.
- Scheduling delay.
- Queue residence.
- Input synchronization.
- Financial recovery.
- Output backpressure.
- Resource contention.

Bottleneck suggestions must remain grounded in available measurements
rather than presented as certain diagnoses.

Opening the performance interface must not automatically enable
expensive instrumentation.

Metrics should be obtained through bounded snapshots at independently
configurable refresh frequencies.

Detailed measurement requirements are established in milestone 10.

---

## 21. TUI Responsiveness

The dedicated Ratatui must remain responsive during:

- Recipe compilation.
- Component catalogue queries.
- Instance discovery.
- Resource admission.
- Instance startup.
- Bootstrap preparation.
- Performance snapshot retrieval.
- Log retrieval.
- Instance shutdown.

Potentially expensive operations must not indefinitely block
terminal event handling.

The application should support applicable cancellation, timeouts,
progress indication and explicit failure reporting.

Cancellation of a TUI request must not implicitly terminate an
independent execution unless that is the requested lifecycle
operation.

Avoid rendering the entire graph, complete log history or unbounded
metrics populations on every terminal refresh.

Use bounded data retrieval, incremental updates and appropriate
refresh scheduling.

---

## 22. Resource Configuration and Management

The constructor should expose meaningful resource controls established
by the completed Resource Manager and Static resource contracts.

Potential controls include:

- Runtime worker population.
- Dedicated processing contexts.
- CPU affinity.
- Memory budgets.
- Queue capacities.
- Physical connection topology.
- Socket settings.
- Exchange quota requirements.
- Recording resources.
- Bootstrap allocations.
- Accelerator requirements where supported.

Distinguish requested configuration from actual resource authorization.

The interface must not present a configured resource limit as enforced
without supporting execution evidence.

Permitted runtime resource adjustments must remain distinct from
structural execution-plan changes.

Resource Management remains authoritative over shared allocations.

The TUI facilitates configuration and inspection.

---

## 23. Forge CLI Integration

Forge should expose non-interactive access to the same construction
and lifecycle capabilities.

Illustrative command organization:

```bash
mf static new
mf static validate
mf static compile
mf static inspect
mf static run
mf static list
mf static status
mf static stop
mf static restart
mf static logs
mf static tui
```

Exact commands must follow the completed Forge conventions.

The CLI and dedicated Ratatui should consume the same authoritative
configuration, compilation and lifecycle mechanisms.

Do not implement independent financial compatibility rules in Python.

Where the Rust TUI requires workspace orchestration operations,
reuse the existing Forge interfaces through an explicitly supported
integration boundary.

The precise boundary may involve structured commands, reusable
Rust interfaces or existing management services.

Do not introduce a mandatory local orchestration server without
a demonstrated requirement.

---

## 24. Workspace Integration

Static must integrate with the future dedicated workspace while
preserving the established `data/` infrastructure.

Conceptual organization:

```text
marketforge/
├── data/
│   └── Existing data infrastructure
│
├── workspace/
│   ├── pipelines/
│   │   ├── historical/
│   │   ├── live/
│   │   └── static/
│   ├── research/
│   ├── development/
│   ├── components/
│   ├── models/
│   └── runtime/
│       └── static/
│
├── engine/
└── forge/
```

The exact directory organization remains subject to future workspace
architecture decisions.

Static integration must not require relocating established financial
datasets or configuration infrastructure.

Reuse existing catalogue and execution-record conventions.

Runtime artifacts must remain distinguishable from durable financial
recordings, registered components and research artifacts.

---

## 25. Research and Development Integration

The dedicated Static constructor must consume registered building
blocks from the Research and Development environment.

```text
Research and Development
        ↓
Component implementation
        ↓
Verification and benchmarking
        ↓
Build and registration
        ↓
Persistent component catalogue
        ↓
Static component library
        ↓
Interactive construction
```

Static must not become an independent custom component development
environment.

The constructor may display:

- Component descriptions.
- Available versions.
- Configuration requirements.
- Financial input and output contracts.
- Build availability.
- Executable compatibility.
- Verification evidence.
- Benchmark references.
- Initialization requirements.

Where a selected component requires building or registration,
the interface should expose that requirement and provide access to
the appropriate development tooling.

Do not silently compile or execute arbitrary registered source code
during component discovery.

The same registered implementations may eventually become available
to Historical pipelines through compatible execution contracts.

---

## 26. Automation and Reproducibility

Every meaningful interactive construction must remain reproducible
outside the TUI.

Users should be able to preserve:

- Declarative recipe.
- Resolved component implementation versions.
- Executable identity.
- Effective configuration.
- Compiled plan identity.
- Resource configuration.
- Referenced model artifacts.
- Native acquisition contracts.
- Execution results.

The same recipe should remain usable through Forge CLI or direct
Static executable invocation.

Visual layout preferences must not become financial execution
dependencies.

The TUI must not contain hidden configuration values that cannot
be represented through the authoritative recipe and applicable
deployment configuration.

---

## 27. Verification and Acceptance

Verification must establish:

### Construction

- Built-in component discovery.
- Compatible registered component discovery.
- Component configuration and duplication.
- Fixed graph construction.
- Fan-in and fan-out configuration.
- Accurate financial compatibility diagnostics.
- Logical and physical plan inspection.
- Lossless supported TOML round-trip editing.
- Reproducible CLI and TUI construction.

### Lifecycle

- Independent instance launch.
- Multiple-instance discovery.
- Correct instance and execution-generation identification.
- Graceful shutdown.
- Explicit instance replacement.
- Stale metadata handling.
- Control interface failure handling.
- Independent execution after either TUI closes.

### Operational inspection

- Accurate acquisition and financial readiness.
- Resource ownership inspection.
- Bootstrap progress inspection.
- Publication and recording inspection.
- Bounded performance snapshot retrieval.
- Explicit disabled and unavailable measurements.

### Interface behavior

- Terminal initialization and restoration.
- Central workspace launch and return.
- Direct Ratatui launch.
- Keyboard navigation.
- Responsiveness during expensive operations.
- Appropriate cancellation and error reporting.
- Usability at representative terminal dimensions.

Use component-level tests, API contract tests, deterministic integration
tests and controlled PTY verification where applicable.

Exercise the actual executable and orchestration paths rather than
only isolated interface helpers.

Verify that enabling or attaching the TUI does not introduce
unnecessary financial processing overhead.

Preserve existing Dynamic Live and Historical behavior.

---

## 28. Implementation Direction

When this milestone begins:

1. Inspect existing Forge orchestration and Ratatui infrastructure.
2. Establish independently reusable management contracts.
3. Establish Static control interface and client integration.
4. Integrate authoritative component catalogue discovery.
5. Establish recipe construction and editing interfaces.
6. Integrate the Rust execution-plan compiler.
7. Implement the dedicated Static Ratatui constructor.
8. Establish logical and physical graph inspection.
9. Integrate instance launch, discovery and lifecycle operations.
10. Integrate resource configuration and inspection.
11. Integrate Bootstrap progress inspection.
12. Integrate performance and bottleneck inspection.
13. Integrate publication and recording inspection.
14. Establish central Python TUI launch and return behavior.
15. Establish CLI integration.
16. Verify reproducibility and terminal behavior.
17. Measure control and inspection overhead.
18. Document supported and deferred operational capabilities.

Do not duplicate financial execution, compatibility validation,
component registration or process ownership infrastructure.

---

## 29. Deferred Decisions

Establish the following using the completed MarketForge architecture
and actual interactive requirements:

- Exact Static control protocol.
- Control transport and endpoint organization.
- Shared Ratatui widget architecture.
- Constructor interaction model.
- Graph visualization strategy.
- Component configuration form generation.
- Recipe round-trip editing mechanism.
- Python Forge and Rust TUI integration boundary.
- Workspace launch mechanism.
- Instance discovery presentation.
- Resource management interaction.
- Metrics snapshot representation.
- Benchmark result inspection.
- Component catalogue synchronization.
- Terminal navigation and keybindings.
- PTY verification architecture.

Do not finalize interface details before inspecting the completed
execution-plan compiler and component contracts.

---

## 30. Final Architectural Principle

MarketForge Static should combine sophisticated financial construction
with an intuitive dedicated interface.

```text
Research and Development
    Creates reusable building blocks.

Component catalogue
    Makes those building blocks discoverable.

Dedicated Static Ratatui
    Makes financial construction intuitive.

TOML
    Makes construction reproducible.

Execution-plan compiler
    Makes construction valid.

Forge
    Coordinates workspace and execution operations.

Static executable
    Executes the specialized financial environment.
```

Maintain one coherent MarketForge workspace.

Provide independently launchable specialized interfaces.

Keep financial execution independent of orchestration and presentation.

Expose complexity through meaningful controls rather than requiring
users to manage every internal implementation detail manually.

The dedicated Ratatui constructor is an essential part of Static,
not a secondary management interface.

A sophisticated pipeline should remain straightforward to construct,
validate, launch and inspect.

The complexity belongs in the reusable infrastructure and compiler.

The control belongs to the user.
