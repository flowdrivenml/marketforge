# 15 — Live Application

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the central MarketForge Live
application and its runtime orchestration architecture.

It examines:

- Application ownership.
- Executable startup.
- Infrastructure construction.
- Configuration preflight.
- Persistent definition restoration.
- Runtime reconciliation.
- Demand-based activation.
- Source execution management.
- Derived execution management.
- Lifecycle operation ownership.
- Runtime generation authority.
- Administrative command execution.
- Dynamic graph transitions.
- Failure isolation.
- Explicit retry.
- Runtime status.
- Metrics integration.
- Coordinated shutdown.
- Current implementation limitations.
- Future integration requirements.

The findings are based on source inspection.

No fresh compilation, test execution, database connection
or production application execution was performed.

---

## 2. Architectural Purpose

The Live application is the central composition and
runtime orchestration authority of MarketForge Live.

Previous implementation reviews examined individual
subsystems.

The application connects those subsystems into one
continuously executing financial environment.

Conceptually:

```text
Live Application
│
├── Configuration
├── Exchange infrastructure
├── Financial recovery
├── Stream graph
├── Demand registry
├── Runtime registry
├── Source supervision
├── StreamRouter
├── Processing service
├── External streaming
├── Metrics
└── Runtime lifecycle
```

The application does not independently implement
another version of the underlying financial algorithms.

It coordinates the existing authorities.

For example:

```text
Financial normalization:
    Normalizer

Trade admission:
    Trade integrity controller

Order-book authority:
    Depth integrity controller

Financial publication:
    StreamRouter

Derived computation:
    ProcessingService

Runtime coordination:
    LiveApplication
```

This separation is already established and should
be preserved.

---

## 3. Source Organization

The principal implementation resides within:

```text
engine/src/live/application/
├── mod.rs
├── commands.rs
├── infrastructure.rs
├── managed.rs
└── runtime.rs
```

The executable entrypoint resides within:

```text
engine/src/bin/marketforge-live.rs
```

Related runtime components include:

```text
engine/src/live/stream/registry/

engine/src/live/stream/source/

engine/src/live/stream/processing/

engine/src/live/stream/router/

engine/src/live/recovery/

engine/src/live/streaming/

engine/src/live/management/

engine/src/live/metrics/
```

Application-level integration verification resides within:

```text
engine/tests/live/application/main.rs
```

The application is not a separate implementation of
these components.

It is their central runtime composition owner.

---

## 4. Application Ownership Hierarchy

The current implementation contains three principal
application-facing types.

```text
LiveApplication

LiveApplicationHandle

ManagedLiveApplication
```

Their responsibilities are distinct.

| Component | Responsibility |
|---|---|
| LiveApplication | Own running financial application and cleanup |
| LiveApplicationHandle | Access commands, status and shared runtime interfaces |
| ManagedLiveApplication | Compose financial runtime, management service and HTTP server |

The executable selects the applicable application
composition according to its Cargo features.

Conceptually:

```text
marketforge-live
        │
        ├── LiveApplication
        │
        └── ManagedLiveApplication
                ├── LiveApplication
                ├── ManagementService
                └── ManagementHttpServer
```

The managed composition does not replace the
underlying financial runtime.

---

## 5. LiveApplication

The principal runtime owner is:

```rust
pub struct LiveApplication {
    handle: LiveApplicationHandle,
    stop: Arc<Notify>,
    task: Option<JoinHandle<ShutdownReport>>,
    deadline: Duration,
    report: Option<ShutdownReport>,
}
```

Its responsibilities include:

- Constructing runtime infrastructure.
- Establishing the application command interface.
- Starting the central orchestration task.
- Exposing a shared application handle.
- Requesting coordinated shutdown.
- Waiting for cleanup completion.
- Retaining completed shutdown outcomes.

The application owner retains the central runtime
task.

The caller does not need to independently maintain
the lifetime of every constructed subsystem.

---

## 6. LiveApplicationOptions

The application construction boundary is:

```rust
pub struct LiveApplicationOptions {
    pub config: GeneralConfig,
    pub definitions: Vec<PersistedStreamDefinition>,
    pub dependencies: Vec<StreamDependency>,
    pub exchanges: Arc<ExchangeConfigStore>,
    pub formats: Arc<FormatConfigStore>,
    pub limiters: ExchangeLimiters,
    pub websocket: WebSocketManagerRuntime,
}
```

This is an important architectural boundary.

The application receives:

- Already loaded general configuration.
- Already resolved persistent definitions.
- Already resolved dependency rows.
- Validated exchange configuration.
- Validated financial formats.
- Compiled exchange limiter infrastructure.
- Compiled WebSocket runtime configuration.

The application library does not independently
determine where every configuration file resides.

It also does not independently connect to PostgreSQL
to discover the initial financial graph.

Those responsibilities belong to the executable or
another application embedding the library.

---

## 7. Library Versus Executable Responsibilities

The existing architecture separates environment
preparation from runtime execution.

```text
Executable
│
├── Resolve workspace
├── Load configuration files
├── Initialize logging
├── Connect to PostgreSQL
├── Restore financial definitions
├── Compile infrastructure configuration
├── Install signal handlers
└── Construct application
         │
         ▼
LiveApplication
│
├── Validate supplied options
├── Construct runtime owners
├── Establish interfaces
├── Reconcile financial execution
└── Coordinate shutdown
```

This allows deterministic application tests to supply
resolved definitions and controlled exchange endpoints
without requiring a complete production deployment.

It also provides an existing foundation for future
application embedding.

The financial application is not intrinsically tied
to the standalone command-line executable.

---

## 8. Cargo Feature Boundaries

The daemon executable is declared as:

```toml
[[bin]]
name = "marketforge-live"
path = "src/bin/marketforge-live.rs"
required-features = ["live"]
```

Management integration is separately feature-gated.

The relevant feature relationship is:

```text
live
    Financial runtime

management-api
    Live runtime + management HTTP infrastructure

stream-client
    Independent financial streaming client
```

Building the executable with `live` provides the
headless financial application.

Enabling `management-api` additionally provides
the authenticated management interface.

The management API is not necessarily present in
every build of the Live executable.

This distinction is important for future Forge
build and orchestration commands.

---

## 9. Platform Boundary

The standalone application entrypoint is gated for
Unix platforms.

The non-Unix entrypoint reports that MarketForge Live
requires Unix for its configured streaming service.

This is consistent with the current Unix domain
socket financial publication architecture.

Linux and macOS are the intended deployment
environments.

However, individual platform-specific capabilities,
particularly process metrics, may differ.

---

## 10. Executable Arguments

The current daemon exposes:

| Argument | Responsibility |
|---|---|
| --config-dir | Override Live configuration directory |
| --general | Override general configuration file |
| --config | Alias for --general |
| --validate-only | Offline static configuration validation |
| --empty-definitions | Explicit empty-graph diagnostic startup |
| --profiles | Select applicable exchange profiles |
| --egress-id | Identify applicable exchange quota scope |
| --rest-weight | Supply verified weighted REST quotas |

The default egress identity is:

```text
local-egress
```

The weighted quota argument accepts:

```text
PROFILE=CAPACITY/WINDOW_SECONDS
```

For example:

```text
--rest-weight binance_spot=<verified-capacity>/<window>
```

Actual exchange quota values must originate from
verified operator configuration.

The application does not automatically invent them.

---

## 11. Workspace Resolution

The executable first resolves its working environment.

Conceptually:

```text
Current working directory
          ↓
Workspace resolver
          ↓
MarketForge project root
          ↓
Default Live configuration paths
```

The default configuration directory is:

```text
data/.config/live/
```

The default general configuration file is:

```text
data/.config/live/general.toml
```

The executable supports explicit overrides.

A configured publication socket path beginning with
the managed `data` path is resolved relative to the
workspace root.

For example:

```text
Configured:

data/.live/marketforge-data.sock

Resolved:

<workspace>/data/.live/marketforge-data.sock
```

The actual Unix socket binding remains the responsibility
of the existing streaming server.

The executable does not independently create a second
financial socket implementation.

---

## 12. Logging Initialization

The daemon initializes structured logging using
`tracing_subscriber`.

The configured logging level is obtained from:

```toml
[logging]
level = "info"
```

The current logging output is structured JSON
written to standard error.

Applicable observations include:

```text
configuration_validated

application_serving

management_serving

stream_lifecycle

shutdown_incomplete

shutdown
```

This provides a useful foundation for external
process supervision and machine-readable diagnostics.

However, the current application does not establish
a complete managed log-storage policy.

It does not independently provide:

- Persistent log-file allocation.
- Log rotation.
- Log retention.
- Historical log querying.
- A dedicated logging management service.

Those responsibilities may belong to future deployment
and orchestration integration.

---

## 13. Configuration Loading

The executable loads the existing configuration
infrastructure.

The principal sequence is:

```text
General configuration
          ↓
Exchange configuration store
          ↓
Financial format store
          ↓
Format validation
          ↓
Application-specific compatibility checks
```

The application does not maintain another independent
configuration schema.

It reuses the established configuration models reviewed
in document 01.

The loaded exchange and financial format stores are
shared with the appropriate runtime components.

They are not reloaded for every Source activation.

---

## 14. Offline Static Validation

The executable supports:

```text
--validate-only
```

This mode performs applicable:

- General configuration loading.
- Exchange profile loading.
- Financial format loading.
- Financial format validation.
- Selected profile resolution.
- Exchange limiter compilation.
- WebSocket runtime compilation.

It returns before normal application construction.

It does not:

- Connect to PostgreSQL.
- Restore the persistent stream graph.
- Bind the financial streaming socket.
- Bind the management interface.
- Start market acquisition.
- Establish actual Source readiness.
- Execute financial recovery.

The executable explicitly reports:

```text
static configuration valid; persisted graph not inspected
```

Therefore:

```text
Static configuration valid
          ≠
Application graph valid
          ≠
Application operational
          ≠
Financial streams ready
```

These are distinct verification stages.

---

## 15. PostgreSQL Startup Dependency

Normal daemon startup requires PostgreSQL connectivity.

The applicable database configuration is obtained
through the existing shared PostgreSQL configuration
resolver.

The executable explicitly identifies:

```text
MARKETFORGE_DATABASE_URL
```

as required for normal definition restoration.

This requirement exists independently of automatic
financial recording.

The current architecture uses PostgreSQL for persistent
financial stream definitions and dependencies.

Consequently:

```text
recording.enabled = false
```

does not eliminate the database requirement during
ordinary daemon startup.

The database is not merely an optional financial
recording destination.

---

## 16. Persistent Definition Restoration

The executable restores the graph through:

```rust
StreamDefinitionRepository::snapshot_bounded(...)
```

The applicable definition limit originates from:

```toml
[runtime.application]
max_definitions = 256
```

The repository establishes a coherent persisted
definition and dependency snapshot.

The application receives the resulting resolved
definition population.

Conceptually:

```text
PostgreSQL
├── Persistent stream definitions
└── Persistent dependency relationships
          │
          ▼
Coherent definition snapshot
          │
          ▼
LiveApplicationOptions
          │
          ▼
Validated StreamGraph
```

Persistent definitions do not contain the previous
process's live execution authority.

The runtime registry is constructed anew.

Previous socket connections, temporary demand owners,
processing workers and publication authority objects
are not restored from this definition snapshot.

---

## 17. Database Startup Deadlines

The daemon applies the configured:

```toml
[runtime]
shutdown_timeout_seconds = 15
```

as a timeout for both:

- Database connection establishment.
- Persistent definition restoration.

These are separate bounded operations.

The setting does not establish one combined
end-to-end startup deadline for every initialization
stage.

Database errors exposed by the executable are
deliberately redacted.

This prevents ordinary diagnostic messages from
automatically exposing sensitive connection details.

### Configuration consideration

A shutdown timeout is currently reused as a startup
database timeout.

This is an existing implementation choice.

Whether startup and shutdown need independently
configurable deadlines should be determined from
operational requirements.

---

## 18. Empty-Definition Diagnostic Mode

The executable supports:

```text
--empty-definitions
```

This mode deliberately bypasses persistent definition
restoration.

It supplies:

```rust
definitions = vec![]

dependencies = vec![]
```

The application can consequently initialize its
services without a normal database-restored workload.

This is useful for:

- Socket binding verification.
- Management listener verification.
- Application startup diagnostics.
- Signal handling verification.
- Shutdown verification.
- Metrics infrastructure verification.

When management is enabled, this mode uses an
`UnavailableDefinitionStore` rather than pretending
that durable database-backed definition changes
are available.

This mode is not:

- An alternate production persistence system.
- An in-memory replacement for PostgreSQL.
- A normal deployment configuration with automatic
  financial stream restoration.

---

## 19. Exchange Profile Selection

The executable selects applicable exchange profiles
before compiling the shared acquisition infrastructure.

However, the selection behavior depends on the
enabled Cargo features.

### Headless build without management-api

The executable derives the required profile population
from enabled restored Source definitions.

For example:

```text
Enabled Sources:

Binance BTCUSDT spot trades

Binance ETHUSDT spot depth

Bybit BTCUSDT linear trades
```

The selected profiles are:

```text
binance_spot

bybit_linear
```

When no enabled Source profiles exist, explicit
`--profiles` selection can be used.

Otherwise, the complete loaded store is retained.

### Build with management-api

The executable retains every loaded exchange profile
unless `--profiles` explicitly restricts them.

This allows later management-created Source definitions
to refer to an already compiled exchange profile.

### Architectural significance

The managed application supports dynamic financial
definition changes.

Precompiling a broader exchange profile population
can therefore be useful.

However, it also broadens startup configuration and
quota requirements.

---

## 20. Confirmed Configuration Documentation Inconsistency

The executable argument documentation describes
`--profiles` principally as a static validation
selection mechanism.

However, the managed production startup path also
uses this argument to restrict its exchange store.

The actual behavior is therefore broader than the
argument description suggests.

Additionally, a managed daemon without explicit
profile selection may compile all fifteen configured
profiles.

This can require operator-supplied weighted REST
quotas for profiles that are not currently used by
an enabled Source.

### Recommended remaining work

Document the actual feature-dependent profile
selection contract.

Establish explicit behavior for:

- Initial restored Sources.
- Future management-created Sources.
- Available compiled profiles.
- Required exchange quota declarations.
- Attempted creation using unavailable profiles.

Do not automatically assume that a profile exists
in the running acquisition infrastructure merely
because its TOML file exists on disk.

---

## 21. Application Infrastructure Compilation

The principal compilation helpers reside within:

```text
engine/src/live/application/infrastructure.rs
```

They expose:

```rust
compile_limiters(...)

compile_websocket(...)
```

These helpers transform validated exchange configuration
into applicable executable infrastructure configuration.

They do not establish actual exchange connectivity.

Conceptually:

```text
Exchange configuration
          ↓
Shared limiter compilation
          ↓
WebSocket policy compilation
          ↓
Resolved runtime infrastructure
```

The existing explicit endpoint override mechanism
provides an embedding and testing boundary.

Controlled tests can redirect applicable WebSocket
profiles to a local test server.

The ordinary daemon passes an empty override map.

---

## 22. Shared Exchange Limiter Ownership

The application requires REST and WebSocket execution
to use the same underlying applicable limiter manager.

Application validation explicitly checks:

```rust
shares_state_with(...)
```

This prevents independently constructed REST and
WebSocket quota authorities from being accidentally
combined into one runtime.

The limiter manager is compiled with a pending
request capacity of:

```text
1024
```

The previously identified limitations involving
production quota grouping, usage-header bindings
and external quota ownership remain applicable.

The application-level shared ownership check does
not independently resolve those financial and
exchange-specific limitations.

---

## 23. Application Preflight

The central validation interface is:

```rust
LiveApplication::validate(...)
```

The implementation checks applicable:

1. General configuration validity.
2. Shared REST and WebSocket limiter ownership.
3. Stream identity length.
4. Recording availability.
5. Metrics and Prometheus compatibility.
6. Maximum persistent definition population.
7. Stream graph restoration.
8. Required processing configuration.
9. Combined Router subscription capacity.
10. Derived operation compatibility.
11. Processing association capacity.
12. Enabled Source preparation.
13. Native subscription resolution.

This is a stronger validation boundary than
offline static configuration validation.

The application calls this validation before
constructing the normal runtime services.

However, this preflight does not independently
establish that every subsequent runtime operation
will succeed.

---

## 24. Recording Availability Preflight

The application explicitly rejects:

```toml
[recording]
enabled = true
```

The rejection identifies missing:

```text
Faithful Router-to-recorder adapter

Durable recording identity allocator
```

The executable performs a corresponding rejection
before normal database and application initialization.

This is consistent with the findings of document 13.

The correct interpretation is:

```text
Recording configuration:
    Implemented.

Recording worker:
    Implemented.

Automatic Live recording integration:
    Missing.

Enabling automatic recording:
    Explicitly rejected.
```

Removing the preflight rejection alone would not
complete recording.

The missing recording ownership and financial
representation contracts must first be implemented.

---

## 25. Processing Preflight

The initial persistent graph may contain:

```text
Source definitions

Derived definitions
```

When any Derived definition exists, the initial
application preflight requires:

```toml
[runtime.processing]
```

The processing preflight verifies applicable:

- Derived operation compatibility.
- Input fan-in.
- Original Source fan-in.
- Conversion path resolution.
- Conversion planning limits.
- Financial ordering configuration.
- Processing association capacity.

The number of declared Derived definitions must
fit within the configured processing ready-queue
capacity.

This check includes the declared Derived population,
not merely processors that happen to be active
at startup.

The current preflight is intentionally conservative
with respect to the declared processing graph.

---

## 26. Source-Only Processing Construction

The general configuration permits the processing
section to be absent.

However, the application still constructs an
internal processing owner for a Source-only graph.

Conceptually:

```rust
if runtime_config.processing.is_none() {
    runtime_config.processing = Some(Default::default());
}
```

The default processing configuration contains one
worker.

This provides a uniform runtime and shutdown
ownership model.

Therefore:

```text
No explicitly configured processing section
```

does not necessarily mean:

```text
No processing infrastructure or CPU worker exists.
```

This distinction matters for resource measurement.

The application already owns the processing service,
even when the initial financial workload contains
only Source definitions.

---

## 27. Source Preparation Preflight

For each enabled Source definition, the application
constructs a prepared Source.

Conceptually:

```text
Persistent Source definition
          ↓
SourceRuntimeBuilder
          ↓
Financial context
          ↓
Normalizer
          ↓
Integrity policy
          ↓
Recovery compatibility
          ↓
Native subscription validation
```

The preflight does not attach these prepared Sources
to actual exchange WebSocket connections.

It checks applicable local construction and
subscription compatibility.

The existing limitations identified in earlier
reviews remain relevant.

For example:

- Unsupported automatic trade recovery policies.
- Native market route resolution.
- Native quantity interpretation.
- Required WebSocket headers.
- Financial normalization precision.

Application preflight must not be interpreted as
independent proof that those existing subsystem
limitations have been resolved.

---

## 28. Router Capacity Preflight

The application derives an aggregate logical
subscription requirement.

The external subscription capacity is calculated
as:

```text
maximum connections
        ×
maximum subscriptions per connection
```

The internal subscription requirement is calculated
from all declared Derived operation input specifications.

This includes applicable reference inputs.

The application requires:

```text
external capacity + internal requirements <= 16384
```

The actual constructed Router configuration uses:

```rust
RouterConfig {
    max_subscriptions: 16384,
    max_producers: config.runtime.application.max_definitions,
    ..Default::default()
}
```

The calculated requirement is a compatibility
preflight.

It is not an instruction to configure the Router
to exactly that calculated value.

The Router receives its fixed upper subscription
ceiling and the configured producer capacity.

---

## 29. Confirmed Issue: Initial Activation Graph Validation

The existing StreamGraph restoration validates
structural graph correctness.

This includes applicable:

- Definition identity.
- Dependency membership.
- Dependency ordering.
- Operation compatibility.
- Cycle rejection.

However, structural graph validity is distinct from
the ability to resolve an active demand closure.

Consider:

```text
Source A:
    Disabled

Source B:
    Enabled

Merge C:
    Enabled
    AlwaysOn
    Depends on A and B
```

This graph may be structurally valid.

Its required activation closure is not valid because
an enabled AlwaysOn stream requires a disabled
dependency.

The management candidate-validation path explicitly
checks:

```rust
new.required_streams(&HashSet::new())
```

The inspected initial `LiveApplication::validate`
path does not perform the equivalent required-set
validation.

During ordinary reconciliation:

```rust
let Ok(plan) = plan else {
    continue;
};
```

A failed lifecycle plan is skipped.

### Consequence

An incompatible restored activation graph can pass
the inspected initial structural and processing
preflight, while subsequent lifecycle planning fails.

The application can advertise its serving interface
without successfully establishing the intended
financial workload.

This is a source-derived failure scenario.

It was not reproduced through executable testing
during this review.

### Recommended correction

Validate the initial AlwaysOn dependency closure
during application preflight.

Also expose unexpected reconciliation-plan failures
through explicit diagnostics.

Do not silently continue an indefinitely invalid
activation graph.

---

## 30. Complete Application Construction

After successful preflight, the application constructs
its runtime infrastructure.

The principal construction sequence is:

```text
Validate application options
          ↓
Construct REST client
          ↓
Restore StreamGraph
          ↓
Construct StreamRuntimeRegistry
          ↓
Construct DemandRegistry
          ↓
Construct StreamRouter
          ↓
Construct WebSocketManager
          ↓
Construct SourceRuntimeBuilder
          ↓
Construct SourceRuntimeSupervisor
          ↓
Construct ProcessingService
          ↓
Bind UnixStreamingServer
          ↓
Construct RecoveryCoordinator
          ↓
Start recovery execution task
          ↓
Construct metrics collector
          ↓
Optionally bind Prometheus
          ↓
Construct command and status channels
          ↓
Start central application task
```

The application owns these services as one
coordinated runtime.

This is already a substantial composition
implementation.

It is not merely a placeholder executable.

---

## 31. REST Construction

The production application constructs the REST
infrastructure using:

```rust
ExchangeRestBootstrap::build(...)
```

Current fixed construction values include:

| Resource | Value |
|---|---:|
| Concurrent HTTP requests | 8 |
| Maximum response body | 4 MiB |
| Fallback cooldown | 100 ms |

The application currently supplies empty usage-header
binding populations to the REST feedback policies.

The shared REST client is subsequently retained
by the recovery execution infrastructure.

The previously identified REST integration issues
remain applicable.

The application should reuse the existing REST
infrastructure when correcting those issues.

It does not require another independent HTTP
client architecture.

---

## 32. Recovery Service Construction

The application constructs:

```rust
RecoveryCoordinator
```

and retains its corresponding:

```rust
RecoveryHandle
```

Current fixed limits include:

```rust
RecoveryCoordinatorConfig {
    command_capacity: 128,
    scheduler: RecoverySchedulerLimits {
        max_requests: 128,
        max_jobs: 64,
        max_concurrent_jobs: 8,
    },
}
```

The coordinator runs in an owned asynchronous
task.

It invokes:

```rust
RecoveryRestExecutor
```

using the existing REST service.

Conceptually:

```text
Source executor
      │
      ▼
RecoveryHandle
      │
      ▼
RecoveryCoordinator
      │
      ▼
RecoveryRestExecutor
      │
      ▼
Shared REST infrastructure
```

The application establishes execution ownership.

It does not independently decide whether a recovery
response establishes financial continuity.

That responsibility remains with the corresponding
Source.

---

## 33. Processing Service Construction

Processing service initialization is performed
through:

```rust
tokio::task::spawn_blocking(...)
```

This is an important runtime decision.

Constructing the dedicated processing pool may
require operating-system thread initialization.

Partial construction rollback may also need to
join already created worker threads.

The application avoids placing this work directly
on an asynchronous executor thread.

Conceptually:

```text
Tokio application
        │
        ▼
Blocking construction task
        │
        ▼
Dedicated ProcessingService
        │
        ▼
CPU processing workers
```

The resulting ProcessingService remains owned by
the application runtime.

The application communicates with it through its
existing handle.

It does not execute Merge or Convert calculations
directly in the central orchestration loop.

---

## 34. External Interface Construction

The application binds the existing Unix streaming
server using:

```rust
UnixStreamingServer::bind(
    router.clone(),
    config.publication.clone(),
)
```

This establishes an external financial interface
against the already constructed Router.

Prometheus is optionally constructed using the
application's metrics collector.

The management HTTP interface is constructed
separately by ManagedLiveApplication.

Conceptually:

```text
LiveApplication
│
├── Unix financial streaming
└── Optional Prometheus metrics

ManagedLiveApplication
│
├── LiveApplication
└── Authenticated management HTTP
```

The application does not create an independent
financial Router for each external interface.

---

## 35. Startup Rollback

The existing implementation contains explicit
rollback paths for certain initialization failures.

### Unix socket binding failure

If the financial streaming server cannot bind,
the application attempts to shut down:

```text
ProcessingService

StreamRouter
```

It then returns the startup error.

### Prometheus binding failure

If Prometheus initialization fails after other
services have been created, the application
attempts cleanup of:

```text
Unix streaming server

ProcessingService

Recovery service

Recovery execution task

WebSocketManager

StreamRouter
```

This prevents ordinary interface binding failures
from simply leaving the constructed application
running.

### Current limitation

These rollback paths often discard individual
cleanup results.

The returned error principally describes the
initial construction failure.

It does not necessarily retain a complete
structured rollback report.

The distinction between failed startup and
verified complete rollback should remain explicit.

---

## 36. Application Serving Versus Financial Readiness

The initial runtime status includes:

```rust
serving: true
```

after the applicable application interfaces have
been constructed.

Initial Source status information can still be empty.

The runtime reconciliation task has only just been
established.

Conceptually:

```text
Application services available
              ≠
Every financial Source ready
              ≠
Every Derived stream ready
```

A consumer can connect before an OnDemand Source
has established exchange connectivity.

An AlwaysOn Source may also still be starting,
recovering or awaiting its first acceptable
financial observation.

The daemon explicitly reports that financial
readiness is tracked separately.

This is an important existing operational contract.

---

## 37. LiveApplicationHandle

The application exposes:

```rust
application.handle()
```

The handle is cloneable.

Its principal public interfaces include:

```rust
status()

latest_metrics()

demand(...)

retry_stream(...)

stream_action(...)

request_shutdown()
```

The handle also exposes internal coordination
interfaces used by the management subsystem.

These include candidate validation and graph
replacement.

Conceptually:

```text
Application owner
       │
       ├── Runtime task ownership
       │
       └── Cloneable handle
               ├── Commands
               ├── Status
               └── Metrics
```

Cloning the handle does not create another
financial application.

It shares access to the existing runtime.

---

## 38. Application Command Architecture

The internal application command model is:

```rust
enum Command {
    Graph { ... },

    Shutdown(...),

    Demand { ... },

    Retry { ... },
}
```

Commands enter a bounded asynchronous channel.

The central application task processes applicable
commands and returns results through one-shot
response channels.

Conceptually:

```text
External caller
       │
       ▼
LiveApplicationHandle
       │
       ▼
Bounded command channel
       │
       ▼
Central application task
       │
       ▼
Applicable runtime operation
       │
       ▼
Command result
```

The caller does not directly mutate the running
financial graph.

The application remains the central coordination
authority.

---

## 39. Command Admission Capacity

The application obtains its command-channel
capacity from:

```toml
[runtime.application]
command_capacity = 64
```

The handle generally uses:

```rust
try_send(...)
```

rather than unbounded asynchronous admission.

A full or closed command channel produces an
explicit application error.

This prevents an unbounded population of pending
application commands.

However, command-channel capacity is distinct from:

- Active lifecycle operation capacity.
- Management operation capacity.
- Financial publication capacity.
- Recovery scheduling capacity.
- Processing mailbox capacity.

Each constrains a different runtime boundary.

---

## 40. Accepted Command Ownership

The application separates the lifetime of a caller
from the lifetime of accepted runtime work.

Consider:

```text
Caller submits a restart command.

Application accepts the command.

Caller cancels its waiting future.
```

The accepted lifecycle operation remains owned
by the application.

It is not automatically abandoned merely because
the response receiver disappeared.

The corresponding response channel can fail to
deliver its result without cancelling the underlying
accepted work.

This behavior is already covered by an application
integration test:

```text
cancelled_retry_caller_does_not_abandon_accepted_lifecycle_work
```

This is important for future management, CLI and
TUI integration.

An operator disconnect must not leave the application
halfway through an otherwise owned financial
lifecycle transition.

---

## 41. Manual Demand Interface

The public application demand interface accepts
bounded Manual demand ownership.

Conceptually:

```rust
handle.demand(
    stream_id,
    DemandOwner::Manual {
        session_id,
    },
    true,
)
.await
```

The final Boolean identifies acquisition or release.

The interface validates applicable:

- Stream identity length.
- Manual owner type.
- Nonempty session identity.
- Maximum session identity length.

The current public application interface does not
accept arbitrary external construction of every
DemandOwner family.

For example, Unix streaming demand is established
through the streaming Router subscription path.

Processing demand is established by processing
ownership.

The application Manual demand command delegates
to the existing Router and DemandRegistry boundary.

---

## 42. Demand Acceptance Versus Activation

A successful demand command means that the requested
demand ownership change was accepted.

It does not mean that the financial stream is
already ready.

For example:

```text
Manual demand acquired
          ↓
Application command acknowledged
          ↓
Next reconciliation pass
          ↓
Source activation
          ↓
Exchange subscription
          ↓
Financial initialization
          ↓
Source ready
```

The command interface and runtime readiness
interface therefore serve different purposes.

This distinction is explicitly documented in the
application handle implementation.

Management operations may provide additional
waiting and observation behavior.

The underlying demand command does not block
until financial acquisition becomes operational.

---

## 43. Central Application Runtime Loop

The core application execution function is:

```rust
run(...)
```

Relevant implementation:

```text
engine/src/live/application/runtime.rs
```

The runtime loop coordinates:

```text
Shutdown notification

Application commands

Lifecycle operation completions

Metrics sampling

Periodic reconciliation
```

It uses an asynchronous selection loop.

The central application task does not independently
perform every financial operation.

Instead, it schedules and coordinates the relevant
existing subsystem owners.

Conceptually:

```text
Central orchestration loop
          │
          ├── Source startup tasks
          ├── Source retirement tasks
          ├── Derived startup tasks
          ├── Derived retirement tasks
          ├── Graph transition tasks
          └── Retry tasks
```

This provides a foundation for concurrent
lifecycle management.

---

## 44. Periodic Reconciliation

The application periodically reconciles the desired
financial workload against actual runtime ownership.

The default configuration is:

```toml
[runtime.application]
reconcile_interval_ms = 25
```

The application uses a Tokio interval with missed
tick behavior:

```text
Skip
```

If the runtime is temporarily delayed, it does not
attempt to execute every missed reconciliation
tick in a burst.

The principal reconciliation flow is:

```text
Observe Source task state
          ↓
Reap completed Source owners
          ↓
Apply Source readiness deadlines
          ↓
Read runtime registry
          ↓
Update runtime status
          ↓
Resolve required stream population
          ↓
Construct lifecycle plan
          ↓
Execute required retirement or startup
```

Reconciliation is repeated throughout the
application lifetime.

---

## 45. Reconciliation Is Not Financial Recovery

Application reconciliation determines which
runtime instances must exist.

It does not determine whether an individual
trade gap has been recovered.

For example:

```text
Application reconciliation:

    BTC trades should be running.

Financial recovery:

    Trades 1001–1050 must be reconciled.
```

These are different problems.

The application owns runtime coordination.

The Source integrity and recovery subsystems
own financial continuity.

Do not add financial sequence reconciliation
algorithms directly to the application loop.

The existing separation should be preserved.

---

## 46. Lifecycle Plan Construction

The application obtains a plan through:

```rust
registry.plan(&graph, &demand)
```

The resulting plan contains:

```rust
pub struct ReconcilePlan {
    pub stop: Vec<String>,
    pub start: Vec<String>,
    pub target: BTreeSet<String>,
}
```

The planner derives the required stream closure
from:

- Enabled AlwaysOn definitions.
- Independent runtime demand.
- Required dependencies.

It compares the target with currently occupied
runtime identities.

Conceptually:

```text
Required target
        -
Occupied runtime population
        =
Streams requiring startup

Occupied runtime population
        -
Required target
        =
Streams requiring retirement
```

The LifecyclePlanner is a planning component.

The application is the execution owner.

---

## 47. Lifecycle States

The existing runtime registry supports:

```rust
pub enum StreamLifecycleState {
    Stopped,
    Starting,
    Running,
    Recovering,
    Degraded,
    Stopping,
    Failed,
}
```

These describe the applicable runtime ownership
and health state.

For example:

```text
Starting:
    Runtime initialization is in progress.

Running:
    Applicable runtime readiness established.

Recovering:
    Existing runtime requires financial recovery.

Degraded:
    Existing runtime has an applicable limitation.

Failed:
    Runtime failure established.

Stopping:
    Retirement and cleanup are in progress.

Stopped:
    No active lifecycle ownership is required.
```

The exact transition semantics are established by
the runtime registry and corresponding subsystem
owners.

The application observes these states rather than
maintaining an independent duplicate lifecycle model.

---

## 48. Failed Runtime Ownership

The registry deliberately treats:

```text
Failed
```

as an occupied runtime state.

Only:

```text
Stopped
```

is classified as not occupying runtime.

This prevents ordinary reconciliation from
automatically retrying every failed stream on
every reconciliation interval.

Without that restriction:

```text
Source fails
      ↓
Next reconciliation
      ↓
Source starts again
      ↓
Source fails again
      ↓
Repeated indefinitely
```

could become an uncontrolled retry loop.

The existing architecture instead requires an
applicable explicit retirement or retry transition.

If the failed stream is no longer required,
ordinary retirement can release its occupied
runtime state.

---

## 49. Lifecycle Operation Ownership

The application maintains a collection of owned
asynchronous lifecycle operations.

The central structure is:

```rust
JoinSet<(String, Result<(), String>)>
```

It additionally maintains:

```text
busy

starting

retry_scopes

deferred_graph

deferred_retry

graph_change
```

These structures coordinate in-progress runtime
transitions.

For example, a Source should not receive another
ordinary startup operation while its previous
startup remains in progress.

The `busy` set provides applicable exclusion
between overlapping lifecycle operations.

The `starting` set allows startup completions to
be treated differently from ordinary retirement
completions.

---

## 50. Lifecycle Operation Capacity

The relevant configuration includes:

```toml
[runtime.application]
max_definitions = 256
max_lifecycle_operations = 260
source_start_concurrency = 4
```

Ordinary Derived and Source startup admission
checks the lifecycle operation population.

Explicit retry admission also checks the
configured operation capacity.

The general configuration requires sufficient
capacity relative to the declared definition
population and Source startup concurrency.

However, the inspected graph-transition and
ordinary retirement branches do not all use
one identical explicit capacity-admission check.

Their work is additionally constrained by the
definition population and busy-state ownership.

### Recommended verification

Establish the complete maximum retained lifecycle
operation population under concurrent:

- Graph changes.
- Source startup.
- Derived startup.
- Explicit retry.
- Ordinary retirement.

Do not assume that a configuration field is
enforced identically by every scheduling branch
without verifying the actual admission paths.

---

## 51. Retirement Priority

During ordinary reconciliation, the application
prioritizes required retirement work.

When the plan contains a stop operation, it
processes the first applicable stop candidate.

The planner orders retirement:

```text
Dependents before dependencies
```

For example:

```text
Source
   ↓
Merge
   ↓
Convert
```

When all three must retire:

```text
Stop Convert
     ↓
Stop Merge
     ↓
Stop Source
```

The application does not intentionally begin
ordinary startup work in the same reconciliation
branch while that stop plan remains pending.

This provides conservative lifecycle sequencing.

It can also delay otherwise independent startup
work during a slow retirement.

That operational characteristic should be
evaluated under representative graph workloads.

---

## 52. Cold Derived Graph Preparation

One of the most important characteristics of
the application runtime is its cold-start ordering.

The generic lifecycle planner returns startup
order from dependencies to dependents.

However, the application deliberately prepares
Derived consumers before activating cold Sources.

Conceptually:

```text
Required graph:

Source A ─────┐
              ├── Merge ─── Convert
Source B ─────┘
```

The application first prepares the required
Derived processing associations.

It iterates the applicable Derived startup
population in reverse plan order.

Only after the relevant Derived consumers have
been prepared, or reached explicit failure, does
it begin cold Source activation.

### Why this matters

A Source may begin producing financial data
immediately after initialization.

If its downstream processor has not yet attached,
the processor can miss the initial publication
population.

Preparing Derived consumers before cold Source
acquisition establishes the appropriate internal
delivery boundary.

This is a deliberate distinction between:

```text
Prepare consumer ownership
```

and:

```text
Establish financially ready producer execution
```

---

## 53. Derived Preparation Barrier

The application checks whether the required
Derived population has an applicable processing
association or an explicit Failed state.

Conceptually:

```text
Required Derived streams
          ↓
Check processing associations
          ↓
All prepared or explicitly failed?
          │
          ├── No
          │     Defer cold Source startup
          │
          └── Yes
                Permit Source startup
```

This prevents an unprepared cold dependency chain
from immediately starting upstream acquisition.

A failed Derived stream is not treated as
successfully initialized.

The barrier nevertheless permits progress rather
than indefinitely withholding all cold Sources
behind a failed association.

### Current operational consideration

The inspected preparation barrier considers
the required Derived target population collectively.

A slow Derived preparation can therefore delay
cold Source startup elsewhere in the target set.

Whether independent dependency components require
more isolated preparation barriers should be
determined through operational testing.

No actual production scheduling bottleneck was
demonstrated during this review.

---

## 54. Derived Activation

The application starts Derived streams through:

```rust
ProcessingServiceHandle::start_derived(...)
```

The processing service resolves the actual
operation from the current graph.

The applicable preparation includes:

- Processing input definitions.
- Operation configuration.
- Conversion paths.
- Input mailboxes.
- Output mailboxes.
- Processing worker registration.
- Internal Router subscriptions.
- Publication authority.
- Input readiness requirements.

The application does not construct separate Merge
or Convert execution loops.

It delegates to the existing processing
infrastructure reviewed in documents 10 and 11.

---

## 55. Source Activation

The application starts Sources through the existing
SourceRuntimeBuilder and SourceRuntimeSupervisor.

The principal execution flow is:

```text
Required Source identified
          ↓
Prepare Source definition
          ↓
Attach to shared WebSocketManager
          ↓
Associate recovery handle
          ↓
Construct Source executor
          ↓
SourceRuntimeSupervisor::start_routed
          ↓
Allocate runtime generation
          ↓
Attach authorized Router producer
          ↓
Begin Source execution
```

The Source executor owns its applicable logical
exchange attachment.

The physical WebSocket connection remains owned by
the shared WebSocket infrastructure.

The application does not create an independent
exchange client for every Source.

---

## 56. Source Startup Concurrency

The application bounds concurrent Source lifecycle
work using:

```toml
[runtime.application]
source_start_concurrency = 4
```

The inspected startup branch counts busy Source
identities when applying this limit.

This means that applicable Source retirement and
other busy Source transitions can also contribute
to the observed concurrency restriction.

The setting is not a permanent maximum number
of running Sources.

For example:

```text
Source startup concurrency:
    4

Potential active Source population:
    More than 4
```

The purpose is to limit concurrent activation
work rather than the complete financial stream
population.

Exchange connection sharing and applicable exchange
quota policies remain independently enforced.

---

## 57. Source Runtime Supervisor

The principal Source lifecycle owner is:

```rust
SourceRuntimeSupervisor
```

The application constructs it using the shared
runtime registry.

The supervisor maintains:

- Active Source task ownership.
- Runtime generation associations.
- Shutdown request channels.
- Source readiness observations.
- Owned cleanup tasks.

The application periodically invokes applicable:

```rust
reap_finished(...)

expire_starting(...)

readiness_statuses(...)
```

The supervisor is the authority for Source task
execution and retirement.

The application coordinates when these operations
must occur.

---

## 58. Source Readiness Deadline

The application supplies:

```toml
[runtime.application]
source_readiness_timeout_ms = 30000
```

The supervisor applies this deadline to Sourcestion have their own
applicable boundaries.

---

## 59. Source Readiness Versus Connectivity

The application preserves the distinction between:

```text
Physical exchange connection established

Native exchange subscription acknowledged

Financial observations received

Required integrity established

Source ready
```

For trades, readiness requires an applicable
accepted financial publication.

For depth, readiness requires the applicable
authoritative book synchronization conditions.

A quiet exchange subscription can therefore
remain awaiting financial data even after its
transport is connected.

The existing readiness deadline can subsequently
classify that Source as failed.

A successful WebSocket handshake is insufficient
to establish financial readiness.

---

## 60. Runtime Generation Authority

The Source and processing supervisors obtain
publication authority from the shared runtime
registry.

Conceptually:

```text
Persistent stream identity
          ↓
Begin runtime startup
          ↓
Allocate runtime generation
          ↓
Establish publication authority
          ↓
Attach Router producer
```

Retirement invalidates the preceding applicable
generation.

Obsolete lifecycle completions must not modify
replacement execution state.

For example:

```text
Source starts with generation 1.

Source retirement advances its lifecycle authority.

Replacement Source starts with newer generation.

Late generation-1 completion arrives.
```

The late completion must not establish readiness
or publication authority for the replacement.

The application relies on the existing generation
fencing infrastructure.

It does not maintain another independent generation
counter for the same financial stream.

---

## 61. Late Internal Depth Consumers

The application integrates the existing internal
current-book handoff mechanism.

This is important when a new Derived consumer
attaches to an already synchronized depth Source.

Conceptually:

```text
Existing depth Source
    Already synchronized
          │
          ▼
New Derived consumer attaches
          │
          ▼
CurrentBookHandoff requested
          │
          ▼
Authoritative retained book baseline
          │
          ▼
Subsequent applicable depth updates
```

The application does not independently reconstruct
this book.

It coordinates the existing Source, Router and
processing authorities.

The corresponding integration test is:

```text
cold_and_late_depth_consumers_get_current_authoritative_baselines
```

This internal capability remains distinct from
external full-book initialization.

As established in document 14, the current
external protocol still omits full snapshots.

---

## 62. Explicit Retry Interface

The application exposes:

```rust
retry_stream(...)
```

An explicit retry requires:

- An existing stream definition.
- A currently required financial workload.
- Applicable lifecycle admission capacity.
- No incompatible overlapping lifecycle operation.

Retry does not merely restart a single operating
system task.

It identifies the relevant dependent scope.

Conceptually:

```text
Source A
   ↓
Merge B
   ↓
Convert C
```

Retrying Source A can require retirement of:

```text
Convert C

Merge B

Source A
```

The application subsequently reconciles the
required graph and establishes replacement
runtime ownership.

---

## 63. Retry Dependency Scope

The application traverses reverse dependencies
starting from the requested stream.

It constructs the affected population.

For example:

```text
Source A ─── Merge B ─── Convert C
    │
    └─────── Merge D

Source X ─── Merge Y
```

Retrying Source A can affect:

```text
Source A

Merge B

Convert C

Merge D
```

The independent Source X and Merge Y are not
part of that graph dependency scope.

The applicable retirement order is dependent-first.

The application does not indiscriminately restart
the complete financial server for every stream
failure.

### Qualification

Logical graph isolation does not necessarily
establish physical exchange isolation.

If Source A shares an underlying WebSocket slot
with an otherwise unrelated Source, the previously
identified connection recycling behavior can still
introduce a physical acquisition interruption.

The application-level retry scope and physical
WebSocket failure boundary remain distinct.

---

## 64. Retry Acceptance Versus Completion

The public retry command acknowledges admission
of the requested lifecycle operation.

The affected retirement operation can still
be executing.

Conceptually:

```text
Retry requested
      ↓
Retry operation admitted
      ↓
Command response
      ↓
Dependent retirement
      ↓
Replacement runtime startup
      ↓
Financial readiness
```

The application handle does not wait for the
complete replacement graph to become ready before
returning the initial retry acknowledgment.

The management service adds its own operation
tracking and readiness observation where applicable.

This distinction should remain explicit in
future CLI and TUI commands.

---

## 65. Deferred Lifecycle Commands

The runtime contains separate bounded deferred
ownership for:

```text
One deferred graph command

One deferred retry command
```

When an applicable lifecycle operation is busy,
a conflicting request may be deferred.

For example:

```text
Source A is starting.

Retry Source A is requested.

Application retains one deferred retry.

Existing startup operation settles.

Deferred retry becomes eligible.
```

Additional conflicting requests may be rejected
when the corresponding deferred slot is already
occupied.

The implementation does not retain an unbounded
queue of deferred lifecycle transitions.

However, deferred command completion remains
dependent on the relevant in-progress runtime
operations settling.

The basic application handle does not independently
impose an end-to-end response timeout on every
accepted deferred command.

---

## 66. StreamAction Compatibility Interface

The application exposes:

```rust
pub enum StreamAction {
    Enable,
    Disable,
    Restart,
    Reconnect,
    Resync,
}
```

However, the current public `stream_action`
implementation supports only:

```text
Restart
```

It delegates that action to:

```rust
retry_stream(...)
```

Other variants return an explicit unsupported
operation error.

This is an important distinction between declared
API representations and implemented actions.

| Action | Application stream_action support |
|---|---|
| Enable | Not supported by this method |
| Disable | Not supported by this method |
| Restart | Implemented |
| Reconnect | Not supported by this method |
| Resync | Not supported by this method |

Enable and disable functionality exists separately
through the management desired-state and graph
transition architecture.

A targeted reconnect or targeted financial resync
must not be assumed available merely because the
enumeration contains the corresponding variant.

---

## 67. Dynamic Graph Replacement

The application supports management-driven runtime
graph replacement.

The internal interface is:

```rust
replace_graph(
    expected_revision,
    graph,
    affected,
)
```

The corresponding command contains:

- Candidate replacement graph.
- Expected current graph revision.
- Affected lifecycle scope.
- Response ownership.

This is important because older development
documentation describes the graph as immutable
for the complete application lifetime.

The current implementation supports coordinated
replacement of the graph snapshot.

The graph object itself remains read-only.

The application and Router can install a validated
replacement graph.

---

## 68. Candidate Graph Validation

The application handle exposes internal management
candidate validation.

Applicable validation includes:

- Definition capacity.
- Router subscription capacity.
- Processing compatibility.
- Processing association capacity.
- Enabled Source preparation.
- Native subscription resolution.

The management planning infrastructure additionally
validates applicable activation dependencies.

It constructs the proposed persistent graph before
attempting to apply the operation.

The actual application graph command also performs
applicable revision and runtime compatibility
checks before retiring affected owners.

These are layered validation boundaries.

A reviewed management plan is not permission
to bypass the runtime's current graph authority.

---

## 69. Dynamic Graph Transition Flow

The principal management-driven graph change
follows:

```text
Administrative request
          ↓
Construct candidate graph
          ↓
Validate candidate
          ↓
Review affected dependency scope
          ↓
Reserve graph transition
          ↓
Persist definition change
          ↓
Submit application graph command
          ↓
Retire affected runtime owners
          ↓
Install replacement runtime graph
          ↓
Advance graph revision
          ↓
Release transition reservation
          ↓
Reconcile new required workload
```

The application owns the runtime transition.

The management service owns the reviewed
administrative operation and applicable
persistence interaction.

The Router provides the graph installation
boundary.

The complete management protocol will be examined
in document 16.

---

## 70. Graph Transition Reservation

The Router provides an existing graph transition
reservation mechanism.

Applicable checks include:

- Expected graph revision.
- Applicable expected demand revision.
- Conflicting affected scopes.

The reservation marks the applicable stream
identities as blocked for relevant new admission.

For example:

```text
Source definition is being replaced.

Affected streams are reserved.

New incompatible subscription admission is rejected.

Existing affected runtime owners retire.

Replacement graph is installed.
```

This prevents ordinary lifecycle reconciliation
and new demand admission from blindly racing
an administrative graph transition.

The application also checks whether a transition
is pending before ordinary startup.

The management layer must continue using this
existing coordination boundary.

---

## 71. Atomic Runtime Graph Installation

The Router installs the replacement runtime
graph through:

```rust
install_graph(...)
```

The operation validates the expected graph revision.

It also checks whether current demand can be
resolved against the proposed graph.

The runtime registry updates its applicable
definition population.

The Router replaces its shared graph snapshot
and advances its graph revision.

Conceptually:

```text
Existing graph revision N

Validate replacement

Update runtime registry

Install replacement graph

Graph revision N + 1
```

The installation is coordinated within the
existing runtime synchronization boundary.

It does not require asynchronous database I/O
while holding the Router state lock.

### Important distinction

Atomic runtime graph installation does not establish
one distributed transaction covering PostgreSQL,
runtime retirement and subsequent financial readiness.

Those remain separate completion boundaries.

---

## 72. Persistent State Versus Runtime State

The management implementation saves a definition
change before requesting the corresponding runtime
graph installation.

Consequently, the following outcome is possible:

```text
PostgreSQL definition change:
    Committed

Runtime graph replacement:
    Failed
```

The management path explicitly represents the
applicable failure as:

```text
saved_runtime_failed
```

This is not equivalent to a completely rejected
definition change.

The persistent state may already have changed.

### Architectural significance

Future administration must preserve distinctions
between:

- Requested definition state.
- Persisted definition state.
- Installed runtime graph.
- Actual runtime lifecycle.
- Financial readiness.

Do not report a generic successful or failed
operation without preserving the relevant
persistent-versus-runtime outcome.

---

## 73. Confirmed Issue: Graph Operation Identity Collision

The application currently distinguishes graph
transition completions using a special string:

```rust
String::from("__graph")
```

Ordinary lifecycle operations also return their
stream identity through the same String field.

The completion handler treats:

```rust
id == "__graph"
```

as a graph transition completion.

However, the inspected StreamGraph identity
validation does not reserve this particular
stream name.

Consequently, an ordinary stream can use an
identity that collides with the internal
graph-operation marker.

For example:

```text
Persistent stream ID:
    __graph

Ordinary Source startup completes.

Lifecycle completion returns:
    __graph
```

The completion handler can incorrectly enter
its graph transition branch.

This can interfere with normal busy-state cleanup
and lifecycle completion handling.

The collision is established through the source
representation and identity validation.

It was not reproduced through executable testing
during this review.

### Recommended correction

Use typed lifecycle operation identities.

For example:

```rust
enum LifecycleOperationKind {
    Stream {
        stream_id: String,
    },

    GraphTransition,

    Retry {
        root_stream_id: String,
    },
}
```

The exact final representation remains a design
choice.

The important requirement is that internal operation
classification must not collide with a valid
persistent financial stream identity.

---

## 74. Runtime Failure Handling

The application observes lifecycle operation
completion results.

For ordinary failures, it can increment its
lifecycle failure counter.

A failed startup that was not admitted by the
underlying subsystem can also be represented in
the runtime registry.

For example:

```text
Source preparation fails
          ↓
Source does not establish normal execution
          ↓
Runtime generation marked Failed
          ↓
Failure reason retained
```

This prevents the failed Source from simply
remaining apparently Stopped and being restarted
on every reconciliation interval.

The runtime registry retains the applicable
failure state.

Explicit retry or changed demand can subsequently
establish the next lifecycle transition.

---

## 75. Lifecycle Task Failure

The application distinguishes an ordinary
operation returning an error from an owned
lifecycle task itself failing.

For example:

```text
Lifecycle task returns Err:
    Ordinary operation failure.

Lifecycle task panics:
    Join failure.
```

The inspected application loop treats a lifecycle
operation JoinError as fatal.

It records the failure reason and exits ordinary
reconciliation.

The application subsequently enters its coordinated
shutdown path.

This is a conservative behavior.

A failed owner task may leave lifecycle state
uncertain.

The application does not automatically assume that
its financial graph remains safe to continue
executing after every possible orchestration panic.

---

## 76. Failure Isolation

The runtime architecture supports several distinct
failure boundaries.

```text
Financial observation failure

Source acquisition failure

Source runtime failure

Derived processing failure

Router consumer failure

Unix connection failure

Application orchestration failure
```

An ordinary financial Source failure does not
necessarily terminate the complete application.

Dependent processing operations may become
unavailable or fail.

Independent financial workloads can continue,
subject to their actual shared infrastructure
dependencies.

The existing integration suite contains:

```text
originating_failure_and_retry_do_not_restart_independent_source
```

This establishes an important intended
application-level failure isolation contract.

Actual physical exchange slot sharing must still
be considered separately.

---

## 77. Runtime Status

The application exposes:

```rust
pub struct LiveStatus {
    pub shutdown_report: Option<ShutdownReport>,
    pub sources: Vec<SourceReadinessStatus>,
    pub prometheus_address: Option<SocketAddr>,
    pub serving: bool,
    pub shutting_down: bool,
    pub streams: Vec<StreamRuntimeStatus>,
    pub reconciliation_total: u64,
    pub lifecycle_failures: u64,
}
```

Status is communicated through a Tokio watch
channel.

The handle can read the latest status without
submitting an application command.

Conceptually:

```text
Application task
      │
      ▼
Latest runtime status
      │
      ├── Management service
      ├── Runtime observers
      └── Application handle
```

The status representation provides an operational
view of the latest observed runtime state.

It is not a historical event log.

---

## 78. Runtime Status Freshness

The application updates runtime status during
periodic reconciliation.

Source readiness observations are collected
when the applicable supervisor lock can be
acquired.

The runtime registry is observed during
reconciliation.

Consequently, the exposed status is a periodically
updated representation.

It is not necessarily an instantaneous atomic
snapshot across every runtime subsystem.

For example:

```text
Source state changes.

Runtime registry changes.

Next reconciliation observes that state.

Application status becomes updated.
```

Management and monitoring consumers should preserve
the distinction between current subsystem authority
and the latest collected observation.

---

## 79. Metrics Integration

The application owns the existing metrics
collection infrastructure.

Applicable observations originate from:

```text
Source metrics

Derived metrics

Router metrics

Streaming publication metrics

Runtime metrics

REST limiter metrics

WebSocket manager observations

Process resource observations

Recording availability
```

The application periodically collects these
observations into a completed metrics snapshot.

The corresponding interval is configured through:

```toml
[metrics]
snapshot_interval_ms = 1000
```

The application exposes:

```rust
latest_metrics()
```

The management and Prometheus interfaces can
consume the collected observations.

They do not need to independently reconstruct
the entire runtime metrics population from
financial publications.

---

## 80. Metrics Sampling Resource Considerations

Metrics collection currently occurs within a
branch of the central application loop.

The sampling path includes applicable:

- Process resource observations.
- WebSocket manager status.
- Router status.
- Limiter status.
- Processing association status.
- Source metrics references.
- Derived metrics references.

The WebSocket manager observation is bounded
by a 50-millisecond timeout.

If that observation cannot be collected,
the relevant metric can remain unavailable.

### Operational consideration

The reconciliation interval defaults to
25 milliseconds.

A metrics collection operation can therefore
occupy the orchestration loop for longer than
one nominal reconciliation interval.

This does not independently establish a
production performance defect.

However, metrics sampling overhead should be
measured under representative stream and
consumer populations.

The existing processing architecture already
separates financial CPU execution from this
orchestration task.

Do not move every metrics operation to additional
threads without evidence of an actual bottleneck.

---

## 81. Recording Metrics Availability

The application constructs recording metrics
infrastructure even though automatic financial
recording remains unavailable.

The absence of committed financial recording
must be represented appropriately.

For example:

```text
Recording unavailable
```

must remain distinguishable from:

```text
Recording enabled and healthy

Committed records:
    0
```

The existing application should continue preserving
that distinction when the recording subsystem
is eventually integrated.

The application currently does not construct a
normal production Router-to-recorder adapter.

---

## 82. ManagedLiveApplication

The managed application is defined as:

```rust
pub struct ManagedLiveApplication {
    http: ManagementHttpServer,
    management: ManagementService,
    runtime: LiveApplication,
}
```

Relevant implementation:

```text
engine/src/live/application/managed.rs
```

Its purpose is to establish one composition owner
for:

- Financial application.
- Management operation service.
- Authenticated management HTTP listener.

The management service receives the existing
application handle.

It does not create another independent financial
runtime.

---

## 83. Managed Application Startup

The managed startup sequence is:

```text
Resolve management listener address
          ↓
Resolve management limits
          ↓
Start LiveApplication
          ↓
Construct ManagementService
          ↓
Bind ManagementHttpServer
          ↓
Return ManagedLiveApplication
```

The management service receives an applicable
definition store.

In ordinary daemon operation, this is backed by
the existing PostgreSQL definition repository.

In explicit empty-definition diagnostic mode,
the unavailable store is used.

The managed owner can also receive the applicable
general configuration file path.

This enables the existing supported persistent
configuration-editing functionality.

---

## 84. Managed Startup Rollback

If management service initialization fails,
the managed application requests shutdown of
the already constructed Live runtime.

The returned initialization error includes
whether the observed runtime cleanup report
was complete.

If HTTP listener binding fails, the application
attempts to shut down both:

```text
LiveApplication

ManagementService
```

The HTTP binding failure is subsequently returned.

However, the inspected HTTP-binding rollback
path discards individual cleanup results.

### Recommended remaining work

Establish consistent startup rollback reporting
across:

- Core runtime construction.
- Unix socket binding.
- Prometheus binding.
- Management service initialization.
- Management HTTP binding.

A startup error should not obscure whether
already constructed service ownership has
been fully released.

---

## 85. Daemon Signal Handling

The standalone daemon installs handlers for:

```text
SIGINT

SIGTERM
```

These handlers are installed before the executable
advertises application readiness.

This prevents the ordinary race in which an
external supervisor observes the serving
notification and immediately requests shutdown
before signal handling has been established.

The executable waits for either:

- SIGINT.
- SIGTERM.
- An application status indicating shutdown.

A management-originated shutdown can therefore
participate in the same runtime shutdown
architecture.

The executable does not need to terminate the
process abruptly to perform ordinary shutdown.

---

## 86. Application Shutdown Entry Points

The application supports several shutdown
entry points.

### Explicit owner shutdown

```rust
application.shutdown().await
```

### Application handle command

```rust
handle.request_shutdown().await
```

### Dropping the application owner

```rust
drop(application)
```

The application owner uses a stop notification
to request coordinated cleanup.

The handle command enters the existing bounded
application command channel.

Dropping the application owner requests cleanup
without blocking the destructor.

These entry points converge on the existing
central runtime shutdown path.

---

## 87. Shutdown Request Versus Shutdown Completion

A successful:

```rust
handle.request_shutdown().await
```

means that the application has accepted the
shutdown request.

It does not independently establish that all
subsystems have completed cleanup.

The actual completed shutdown report is
obtained through:

```rust
application.shutdown().await
```

or observed through the retained application
status after completion.

Conceptually:

```text
Shutdown requested
        ↓
Stop normal admission
        ↓
Coordinate owned cleanup
        ↓
Join applicable services
        ↓
Publish final shutdown report
```

The distinction is particularly important for
management HTTP responses and future CLI
shutdown commands.

---

## 88. Application Shutdown Sequence

The central runtime performs the applicable
shutdown sequence.

```text
Stop ordinary reconciliation
          ↓
Close application command admission
          ↓
Reject unaccepted queued work
          ↓
Mark application as shutting down
          ↓
Close Unix streaming server
          ↓
Request ProcessingService shutdown
          ↓
Join retained lifecycle operations
          ↓
Wait for processing cleanup
          ↓
Stop Source runtime supervisors
          ↓
Shut down StreamRouter
          ↓
Shut down WebSocketManager
          ↓
Shut down recovery coordinator
          ↓
Join recovery task
          ↓
Clear remaining demand ownership
          ↓
Collect final metrics
          ↓
Dispose retained processing reports
          ↓
Shut down Prometheus
          ↓
Publish ShutdownReport
```

This is a coordinated application-level cleanup
architecture.

It is not equivalent to merely dropping all
handles and hoping that every background task
terminates successfully.

---

## 89. Shutdown Admission Boundary

Once ordinary runtime execution ends, the
application closes its command receiver.

Remaining queued commands are drained.

Applicable Demand, Retry and Graph commands
that have not been accepted receive an explicit
shutdown-related rejection.

Additional queued shutdown requests can receive
their acknowledgment.

The application then marks:

```rust
shutting_down = true

serving = false
```

No new ordinary application reconciliation
is performed after entering this cleanup phase.

Accepted lifecycle work remains an owned
cleanup responsibility.

---

## 90. Streaming Shutdown

The application first shuts down its owned
Unix streaming server.

This terminates applicable external financial
sessions and releases their Router subscription
ownership.

Conceptually:

```text
Stop accepting new financial connections
          ↓
Request existing session termination
          ↓
Join or abort bounded transport tasks
          ↓
Release applicable demand ownership
          ↓
Remove owned socket endpoint
```

The streaming server has its own configured
shutdown deadline.

The application has an additional outer
shutdown wait deadline.

These two deadlines constrain different ownership
boundaries.

A blocked socket writer can therefore cause
the application shutdown wait to expire before
the underlying transport cleanup has completed.

---

## 91. Processing Shutdown

The application requests processing shutdown
before completing Source retirement.

The processing subsystem must release its
applicable internal consumers and producer
authority.

The application waits for owned lifecycle
operations and then continues polling the
processing service shutdown outcome.

If processing cleanup remains incomplete, it
waits and retries according to the applicable
reconciliation interval.

This is particularly important for dedicated
CPU workers.

An executing CPU computation may not be
immediately cancellable.

The application does not claim that every
CPU thread has been terminated merely because
a shutdown deadline expired.

---

## 92. Non-Cooperative CPU Work

A processing worker can be executing an
operation that has not returned control.

For example:

```text
Application requests shutdown.

Worker is executing a long computation.

Worker has not reached its next cancellation
or scheduling boundary.
```

The application cannot safely assume that
this thread has stopped.

The existing processing and application ownership
contracts preserve the unfinished work.

This distinguishes:

```text
Shutdown requested

Shutdown deadline exceeded

Worker actually exited
```

The future global Resource Manager must respect
this limitation.

Resource-budget revocation does not independently
provide safe forced cancellation of arbitrary
Rust computations.

---

## 93. Source Retirement During Shutdown

After processing shutdown, the application
requests the SourceRuntimeSupervisor to stop
all applicable Source executors.

The supervisor continues attempting to stop
remaining Sources even when one cleanup
operation fails.

Source retirement includes applicable:

- Runtime generation invalidation.
- Executor shutdown requests.
- Logical WebSocket attachment release.
- Owned Source task joining.
- Runtime registry completion.

The WebSocketManager is subsequently shut down
as the physical exchange connection authority.

This maintains the existing distinction between
logical Source ownership and physical transport
ownership.

---

## 94. Financial Shutdown Is Not Finite Processing

Ordinary Live shutdown is not treated as the
successful completion of a finite historical
dataset.

The application may contain retained financial
work at shutdown.

For example:

- Unprocessed input publications.
- Unpublished processor outputs.
- Retained event-time work.
- Pending processing batches.

The runtime explicitly disposes applicable
retained processing reports.

It does not invent a finite end-of-input
condition merely to flush every financial
algorithm successfully.

This distinction matters for future Bootstrap,
recording and financial state continuity.

A continuous financial stream being stopped
does not automatically establish that every
accepted observation has been durably consumed.

---

## 95. ShutdownReport

The application exposes:

```rust
pub struct ShutdownReport {
    pub complete: bool,
    pub cleanup_continues: bool,
    pub errors: Vec<String>,
    pub discarded_publications: Option<u64>,
}
```

The fields distinguish applicable:

### complete

Whether the reported cleanup completed without
recorded errors.

### cleanup_continues

Whether the application still owns unfinished
cleanup according to the reported shutdown
boundary.

### errors

Applicable bounded cleanup diagnostics.

### discarded_publications

The number reported from the final retained
processing-work disposal path.

This is not a complete financial event-loss
counter.

It does not establish:

- Total exchange data missed.
- Total consumer deliveries lost.
- Total financial records discarded by every
  earlier retirement.
- Total committed database records.

---

## 96. Shutdown Deadline Behavior

The application owner uses:

```toml
[runtime]
shutdown_timeout_seconds = 15
```

as its applicable shutdown wait deadline.

If the runtime task does not finish during
that wait, the application returns:

```text
complete = false

cleanup_continues = true

discarded_publications = unavailable
```

The central runtime task remains owned by the
application.

The timeout does not abort that task.

The application increments its incomplete
shutdown observation counter.

A subsequent call to:

```rust
shutdown().await
```

can wait again for the same cleanup owner.

This is an important existing correctness
property.

---

## 97. Shutdown Idempotence

When the application obtains a completed
runtime shutdown report, it retains that
report.

Subsequent calls to the application owner's
shutdown method return the retained result.

Conceptually:

```text
First shutdown request
          ↓
Cleanup completes
          ↓
Report retained

Second shutdown request
          ↓
Return retained report
```

The application does not need to reconstruct
its entire shutdown outcome on every repeated
request.

An incomplete wait timeout is treated
differently.

The application retains the underlying runtime
task and permits a subsequent wait.

---

## 98. Application Owner Drop

The `LiveApplication` Drop implementation
requests shutdown through its existing
notification mechanism.

It does not synchronously join all owned
runtime services from the destructor.

The central runtime task can continue its
coordinated cleanup while the asynchronous
runtime remains available.

This is covered by:

```text
dropping_application_requests_owned_cleanup_and_rejects_unsupported_actions
```

However, dropping the application while
simultaneously terminating its complete Tokio
runtime is not equivalent to awaiting successful
application cleanup.

Ordinary managed deployment should use the
explicit shutdown interface.

---

## 99. Managed Application Shutdown

The managed owner first requests shutdown of
the underlying LiveApplication.

If runtime cleanup remains unfinished, the
managed application returns that incomplete
report without immediately closing its
management services.

Conceptually:

```text
Runtime cleanup continues
          │
          ├── Financial serving stopped
          │
          └── Management observations remain available
```

This allows operators to inspect applicable
unfinished cleanup.

Once the underlying runtime shutdown settles,
the managed owner proceeds with:

```text
Management HTTP shutdown

Management service shutdown
```

The management interface remains an observation
and administration owner during applicable
unfinished financial cleanup.

It does not independently override the
underlying runtime's financial authority.

---

## 100. Confirmed Operational Limitation: Daemon Shutdown Duration

The standalone executable repeatedly calls the
application shutdown interface while:

```rust
!report.complete && report.cleanup_continues
```

Between attempts, it waits 100 milliseconds.

Consequently, the configured application shutdown
timeout is not a hard upper bound on the complete
daemon process shutdown duration.

For example:

```text
Configured shutdown timeout:
    15 seconds

First wait:
    Incomplete

Second wait:
    Incomplete

Third wait:
    Incomplete
```

The executable can continue waiting while the
underlying cleanup owner remains unfinished.

This is consistent with preserving cleanup
ownership.

However, it means an indefinitely non-returning
CPU operation can prevent ordinary daemon
termination from completing indefinitely.

The executable's eventual one-second Tokio
runtime shutdown timeout does not resolve
this preceding application wait loop.

### Recommended remaining work

Establish an explicit deployment shutdown and
escalation contract.

Distinguish:

- Graceful shutdown.
- Continued owned cleanup.
- Operator-authorized forced process termination.
- Incomplete financial recording or processing.
- Restart recovery requirements.

Do not report forced process termination as
successful financial cleanup.

---

## 101. Confirmed Issue: Shutdown Error Propagation

Several shutdown operations preserve their
applicable errors in the final application report.

However, the inspected shutdown implementation
also contains:

```rust
let _ = recovery.shutdown().await;

let _ = recovery_task.await;
```

The recovery shutdown result and recovery task
join result are discarded.

The first processing shutdown result is also
discarded before subsequent cleanup attempts.

During shutdown, retained lifecycle operation
completions are drained without incorporating
their individual results into the final report.

### Consequence

The final application report does not necessarily
contain every service-level failure observed
during shutdown.

In particular, the meaning of:

```text
complete = true
```

is limited by which cleanup failures are actually
propagated into the report's error population.

### Recommended correction

Preserve structured cleanup outcomes for every
owned service.

Distinguish:

```text
Cleanup completed successfully

Cleanup completed with errors

Cleanup remains unfinished

Cleanup outcome unavailable
```

Do not silently convert an unknown cleanup
outcome into verified successful cleanup.

---

## 102. Pending Graph Changes During Shutdown

The runtime can retain an accepted graph
transition while affected owners are retiring.

During ordinary operation, its lifecycle completion
handler installs the replacement graph and
returns the corresponding result.

During shutdown, the application drains the
retained lifecycle operation collection.

However, the inspected shutdown drain does not
run the ordinary graph-completion handling
logic.

Consequently, a graph transition that is still
pending when shutdown begins may finish retirement
work without installing its candidate runtime
graph.

This is especially relevant because the
management operation may already have committed
the corresponding PostgreSQL definition change.

### Required verification

Exercise shutdown during each applicable
administrative transition stage:

```text
Plan reviewed

Persistence operation executing

Persistence committed

Graph command admitted

Affected runtimes retiring

Runtime graph installed

Replacement runtime starting
```

The final operation outcome must establish
which boundaries were completed.

This does not necessarily require installing
a new runtime graph during shutdown.

It does require truthful persistent-state and
runtime-state reporting.

---

## 103. Reconciliation Error Observability

The inspected reconciliation path contains:

```rust
let Ok(plan) = plan else {
    continue;
};
```

The Source supervisor observation path also
discards the result of its periodic reaping
operation.

These branches do not independently surface
every failure through an explicit application
diagnostic.

### Consequence

A lifecycle planning or observation error may
result in skipped runtime coordination work
without an equivalent visible error explaining
the blocked application behavior.

### Recommended remaining work

Establish explicit observation for unexpected:

- Lifecycle planning failures.
- Runtime graph inconsistencies.
- Source supervisor synchronization failures.
- Failed lifecycle preparation observations.

The appropriate behavior may be:

- Reject the invalid operation.
- Mark an affected workload failed.
- Record a bounded runtime incident.
- Or initiate controlled application shutdown.

The exact disposition should depend on the
actual failure contract.

Do not treat every recoverable observation
failure as a fatal application error.

---

## 104. Graph Transition Failure Metrics

Ordinary lifecycle operation failures can
increment:

```text
lifecycle_failures
```

However, the graph transition completion
branch handles its result separately and
continues before the ordinary lifecycle failure
counter update.

Therefore, this counter should not be interpreted
as a complete count of every failed application
or management lifecycle transition.

The management operation representation may
retain its corresponding graph failure outcome.

### Recommended remaining work

Establish a consistent classification of:

```text
Source startup failure

Source retirement failure

Derived lifecycle failure

Retry failure

Graph transition failure

Application orchestration failure
```

The appropriate metrics can remain separated.

The important requirement is that the aggregate
meaning of each counter remains explicit.

---

## 105. Application Task Supervision

The `LiveApplication` owner retains the central
runtime JoinHandle.

Its explicit shutdown method can detect an
application task join failure and report that
cleanup outcome as unknown.

However, the standalone daemon's ordinary waiting
loop monitors signals and the latest status's
`shutting_down` flag.

It does not independently select on completion
of the central runtime JoinHandle during its
ordinary serving wait.

### Conditional consequence

If the central application task terminates
unexpectedly before publishing a shutdown
status, the daemon can retain an obsolete
status observation until another applicable
shutdown trigger occurs.

No actual production daemon hang was demonstrated
during this inspection.

### Recommended verification

Exercise unexpected central task termination
and verify:

- Daemon failure detection.
- Service cleanup ownership.
- Final status availability.
- Process exit status.
- Management reporting.

The daemon should not continue advertising
normal application availability after losing
its central orchestration authority.

---

## 106. Current Resource Ownership

The Live application already coordinates
multiple bounded resource owners.

Representative current limits include:

| Resource | Current configuration or construction |
|---|---:|
| Application command capacity | 64 default |
| Persistent definitions | 256 default |
| Lifecycle operations | 260 default |
| Source startup concurrency | 4 default |
| Source readiness deadline | 30000 ms default |
| Reconciliation interval | 25 ms default |
| Router producer capacity | max_definitions |
| Router subscription capacity | 16384 |
| Shared limiter pending requests | 1024 |
| Concurrent REST requests | 8 |
| REST response limit | 4 MiB |
| Recovery command capacity | 128 |
| Recovery request capacity | 128 |
| Recovery job capacity | 64 |
| Concurrent recovery jobs | 8 |
| Dedicated processing workers | Configurable |
| External streaming connections | Configurable |
| External streaming queue bytes | Configurable |

These limits constrain individual runtime
responsibilities.

They do not independently establish one
authoritative complete-server resource budget.

---

## 107. Application Versus Global Resource Manager

The existing application is already the central
composition and lifecycle owner.

However, it is not yet a complete global
Resource Manager.

For example:

```text
Live application
│
├── Dedicated CPU processing workers
├── Tokio execution threads
├── WebSocket sessions
├── REST recovery
├── Router queues
└── Streaming consumers
```

Each subsystem maintains its applicable
local resource controls.

Future workloads may additionally include:

```text
PostgreSQL recording

Historical Pipeline execution

Bootstrap preparation

Spectra computation

Feature engineering

Model inference
```

The current application does not establish
authoritative shared allocation across all
these workloads.

A future Resource Manager should participate
in the Live application composition.

It should reuse the existing subsystem limits
and ownership handles.

It should not require recreating the entire
application runtime.

---

## 108. Future Resource Manager Integration

The future central resource authority may need
to coordinate applicable:

- CPU worker allocations.
- Memory budgets.
- Processing resource reservations.
- Historical workload admission.
- Bootstrap resource grants.
- Recording workload priorities.
- Disk capacity.
- Concurrent expensive operations.
- Resource observations.
- Graceful budget reduction.

The existing application already exposes
useful integration boundaries.

Conceptually:

```text
LiveApplication
│
├── ProcessingService
│       Existing worker resize interface
│
├── Source supervision
│       Existing activation limits
│
├── Recovery service
│       Existing concurrency limits
│
├── StreamRouter
│       Existing publication capacities
│
├── Streaming service
│       Existing delivery limits
│
└── Future Resource Manager
        Cross-workload resource coordination
```

The future Resource Manager should own
allocation policy.

Existing subsystem owners should remain
responsible for enforcing their applicable
execution limits.

---

## 109. Relationship With Future Financial Recording

Automatic financial recording is one of the
principal missing application integrations.

The future application must establish appropriate
ownership of:

```text
Recording policy

Recording demand

Durable recording identity

Router-to-recorder delivery

Recording worker lifecycle

Coverage reporting

Retention

Shutdown and final commit
```

The existing application construction sequence
will need to incorporate the recorder as a
normal owned runtime component.

Conceptually:

```text
LiveApplication
        │
        ├── Source execution
        ├── StreamRouter
        ├── ProcessingService
        ├── External streaming
        └── Financial recording owner
```

This must reuse the existing recorder,
PostgreSQL infrastructure and Router authority.

Do not introduce another independent financial
acquisition pipeline for recording.

The durable financial publication contract
described in document 13 remains a prerequisite.

---

## 110. Recording Shutdown Integration Requirement

Once automatic recording is implemented,
application shutdown will require an additional
financial persistence contract.

For example:

```text
Stop relevant recording admission
          ↓
Establish final authorized recording boundary
          ↓
Flush applicable accepted recording work
          ↓
Observe database commit confirmation
          ↓
Publish recording coverage and shutdown outcome
```

The exact order relative to Source retirement
and Router shutdown must be designed according
to the recording custody contract.

A recorder cannot reliably flush a complete
financial interval if required publications
have already been silently discarded upstream.

Likewise, completed database transactions must
remain distinguishable from queued or attempted
recording writes.

The existing application shutdown report will
eventually need sufficient recording-specific
completion evidence.

---

## 111. Relationship With Future Bootstrap

Bootstrap is not currently integrated into
the Live application.

The planned responsibility separation remains:

```text
Historical Pipeline
    Historical financial preparation

Bootstrap
    Historical preparation coordination,
    export and reconciliation

Live
    Runtime ownership,
    recording,
    resource management,
    temporary financial segmentation,
    catch-up and continuous handoff
```

Live should remain the authority for deciding:

- Whether Bootstrap can be started.
- What financial workload it requires.
- Which resources are available.
- Whether the resulting initialization is sufficient.
- How continuous financial ownership is transferred.
- Whether incomplete initialization is acceptable.

Bootstrap should remain an independently executable
component operating under the granted workload
and resource contract.

The application must not delegate its entire
runtime coordination authority to Bootstrap.

---

## 112. Future Managed Workload Ownership

The existing application already demonstrates a
pattern for owned asynchronous operations.

Future Bootstrap integration can build on the
same architectural principles.

Conceptually:

```text
Live receives initialization requirement
          ↓
Validate workload
          ↓
Reserve applicable resources
          ↓
Start owned Bootstrap process
          ↓
Observe structured progress
          ↓
Validate completion manifest
          ↓
Coordinate applicable live handoff
          ↓
Release workload resources
```

The actual Bootstrap process-management protocol
does not currently exist in this application.

This is a future integration direction.

The existing application command, lifecycle and
management infrastructure should be reviewed for
reuse before introducing unrelated orchestration
mechanisms.

---

## 113. Forge Integration Status

The inspected Live application can execute as a
standalone Rust daemon.

It does not require Python for ordinary:

- Exchange acquisition.
- Financial normalization.
- Financial integrity.
- Derived processing.
- External streaming.
- Management HTTP.
- Coordinated shutdown.

Dedicated Forge Live orchestration remains an
outstanding integration area.

Future CLI operations may include:

```text
mf engine build live

mf engine build live-tui

mf live validate

mf live start

mf live stop

mf live status

mf live logs

mf live tui
```

These commands represent the intended future
orchestration interface.

They are not established as implemented by this
application review.

Forge should operate the existing Rust
application.

It should not become another independent
financial runtime.

---

## 114. Future Forge Lifecycle Responsibilities

The future Forge integration may be responsible
for applicable:

```text
Executable discovery

Build feature selection

Workspace resolution

Configuration preparation

Process startup

Daemon identity

Status inspection

Graceful shutdown requests

Log access

Management TUI launch
```

For example:

```text
Forge
    Start and supervise the daemon process.

Live
    Own financial runtime execution.

Management API
    Own supported administrative operations.

Management TUI
    Present and invoke administrative operations.
```

This responsibility separation preserves Rust
ownership of ordinary financial execution.

A Python process should not need to remain
actively involved in every financial event.

---

## 115. Existing Application Verification

The principal application integration target is:

```text
live_application
```

Declared in:

```text
engine/Cargo.toml
```

Its required features are:

```text
live

stream-client
```

The corresponding test implementation resides
within:

```text
engine/tests/live/application/main.rs
```

These tests exercise application composition
rather than only individual financial
components.

The presence of these tests provides substantial
verification infrastructure.

It does not establish that the tests currently
pass at the inspected revision.

---

## 116. Complete Financial Application Integration Test

One of the principal existing tests is:

```text
application_drives_sources_merge_convert_metrics_and_shutdown
```

This exercises the applicable complete local
runtime path.

Conceptually:

```text
Controlled local exchange
          ↓
WebSocket acquisition
          ↓
Source execution
          ↓
StreamRouter
          ↓
Merge
          ↓
Convert
          ↓
External streaming
          ↓
Rust consumer
```

The test also observes applicable metrics and
application shutdown.

This provides valuable integration coverage
because it exercises cooperating runtime
components.

It does not merely instantiate individual
financial data structures.

The exchange is controlled local test
infrastructure rather than a public production
exchange.

---

## 117. Existing Lifecycle Verification

Representative tests include:

```text
always_on_manual_demand_retry_and_generation_metrics_are_isolated

originating_failure_and_retry_do_not_restart_independent_source

quiet_readiness_deadline_is_a_failure_and_shutdown_commands_are_owned

cold_and_late_depth_consumers_get_current_authoritative_baselines

cancelled_retry_caller_does_not_abandon_accepted_lifecycle_work
```

These establish important intended contracts
for:

- Persistent AlwaysOn activation.
- Manual demand ownership.
- Explicit runtime retry.
- Runtime generation changes.
- Failure isolation.
- Readiness deadlines.
- Internal depth initialization.
- Accepted operation ownership.

The existing tests should be preserved when
improving application lifecycle behavior.

---

## 118. Existing Startup Verification

Representative tests include:

```text
unsupported_recording_and_binding_failure_are_preflighted

executable_validation_is_offline_and_rejects_invalid_configuration
```

These exercise applicable:

- Unsupported recording rejection.
- Invalid configuration rejection.
- Static validation without database connectivity.
- Preservation of an existing socket-path file.
- Application startup failure behavior.

The existing offline executable validation test
depends on the repository's Live configuration
directory.

As established in the configuration review,
the absence of a tracked deterministic general
configuration fixture remains relevant to
fresh-checkout reproducibility.

---

## 119. Existing Shutdown Verification

Representative tests include:

```text
shutdown_timeout_retains_cleanup_ownership_until_socket_can_progress

executable_signal_shutdown_owns_actual_services_without_database

dropping_application_requests_owned_cleanup_and_rejects_unsupported_actions
```

These exercise important shutdown boundaries.

For example:

```text
External socket becomes blocked.

Application shutdown wait expires.

Cleanup remains owned.

Socket becomes able to progress.

Subsequent shutdown wait observes completion.
```

The application does not automatically abandon
the cleanup task after the initial timeout.

The executable signal test also verifies
shutdown through a separately launched daemon
using an explicit empty-definition diagnostic
configuration.

These are useful foundations for future managed
daemon orchestration.

---

## 120. Existing Metrics Verification

The application tests also include:

```text
metrics_disabled_and_quiet_source_shutdown_are_explicit

recorder_counts_confirmed_commit_and_failed_attempt_at_writer_boundary

exporter_bounds_http_and_reads_only_completed_snapshots

one_native_batch_counts_ten_source_events_and_thirty_delivery_admissions
```

These verify applicable observation boundaries.

For example:

```text
Native message count

Accepted financial event count

Router delivery count

Recording commit count
```

are not interchangeable.

The recorder test exercises the recorder writer
boundary independently.

It does not establish completed automatic
recording integration inside LiveApplication.

The complete metrics architecture will be
examined in document 18.

---

## 121. Performance Verification

The application integration target contains:

```text
application_sampling_measurement
```

This is an explicitly opt-in measurement.

It can support investigation of application
sampling overhead.

However, the existing measurement does not
establish a universal production performance
guarantee.

Representative future application measurements
should include:

- Large restored stream graphs.
- Concurrent OnDemand activation.
- Multiple Derived dependency chains.
- Frequent subscription changes.
- Large financial publications.
- Concurrent Source recovery.
- Processing worker saturation.
- Management operation concurrency.
- Metrics sampling overhead.
- Coordinated shutdown under load.

No such measurements were performed during
this review.

---

## 122. Existing Documentation Inconsistencies

The repository contains application lifecycle
documentation within:

```text
docs/content/development/live/
├── architecture.md
├── lifecycle.md
└── processing.md
```

Some passages describe earlier implementation
stages.

For example, the lifecycle documentation
describes the graph as immutable for the
complete application owner lifetime.

The current implementation supports
management-driven replacement of validated
graph snapshots.

The documentation also requires qualification
when describing daemon shutdown timing and
available resource controls.

The actual implementation should remain the
source of truth.

Documentation should distinguish:

```text
Immutable graph representation

Replaceable application graph revision
```

These are compatible concepts.

Do not describe the current application as
incapable of runtime graph changes merely
because the graph structure itself is read-only.

---

## 123. Current Implementation Status

The following classifications describe inspected
source implementation rather than newly executed
verification results.

| Capability | Current status |
|---|---|
| Standalone Rust daemon | Implemented |
| Workspace resolution | Implemented |
| General configuration loading | Implemented |
| Exchange and format loading | Implemented |
| Structured logging | Implemented |
| Offline static validation | Implemented |
| PostgreSQL definition restoration | Implemented |
| Empty-definition diagnostic mode | Implemented |
| Feature-dependent profile selection | Implemented; documentation requires correction |
| Shared limiter compilation | Implemented |
| WebSocket runtime compilation | Implemented |
| Application preflight | Substantial |
| Initial required activation-graph validation | Incomplete |
| Shared StreamGraph ownership | Implemented |
| Runtime registry construction | Implemented |
| Demand registry construction | Implemented |
| Router construction | Implemented |
| Source supervisor construction | Implemented |
| Processing service construction | Implemented |
| Recovery service construction | Implemented |
| Unix streaming integration | Implemented |
| Prometheus integration | Implemented |
| Managed application composition | Implemented |
| Bounded application commands | Implemented |
| Manual demand commands | Implemented |
| Periodic lifecycle reconciliation | Implemented |
| Derived cold-start preparation | Implemented |
| Bounded Source startup concurrency | Implemented |
| Source readiness deadlines | Implemented |
| Runtime generation authority | Implemented |
| Explicit retry | Implemented |
| Dependent-first retirement | Implemented |
| Accepted lifecycle task ownership | Implemented |
| Dynamic graph replacement | Implemented |
| Graph transition reservations | Implemented |
| Lifecycle operation identity separation | Requires correction |
| Runtime status observation | Implemented |
| Application metrics collection | Implemented |
| Signal handling | Implemented |
| Coordinated shutdown | Substantial |
| Continued cleanup after timeout | Implemented |
| Completed shutdown report retention | Implemented |
| Complete shutdown error propagation | Incomplete |
| Hard daemon shutdown duration bound | Not established |
| Central task failure supervision | Requires verification |
| Automatic financial recording | Not integrated |
| Global Resource Manager | Not implemented |
| Bootstrap integration | Not implemented |
| Managed Forge Live orchestration | Not implemented |

---

## 124. Principal Remaining Application Issues

The existing application is substantially implemented.

The principal remaining findings concern integration
correctness and operational completeness.

### Confirmed source-level inconsistencies

1. Initial application preflight does not establish
   the same required activation-graph validation
   used by management candidate planning.

2. Graph transition operation identity can collide
   with a valid persistent stream identity.

3. Feature-dependent profile selection is not
   accurately described by existing argument
   documentation.

4. Certain shutdown and rollback errors are
   discarded rather than propagated.

5. Some reconciliation errors are skipped without
   an equivalent application diagnostic.

6. Graph transition failures do not follow the
   ordinary lifecycle failure-counter path.

### Runtime behaviors requiring verification

1. Shutdown during accepted graph transitions.

2. Unexpected termination of the central runtime task.

3. Complete lifecycle operation capacity enforcement.

4. Independent workload scheduling during slow
   Derived preparation.

5. Runtime status freshness during prolonged
   subsystem operations.

6. Complete cleanup ownership after startup failure.

### Missing architectural capabilities

1. Automatic financial recording integration.

2. Global resource allocation.

3. Managed Bootstrap execution.

4. Complete Forge daemon orchestration.

These categories should remain separate.

Not every operational limitation requires a broad
application redesign.

---

## 125. Recommended Remaining Work

The existing application architecture should be
preserved.

The proposed completion priorities are:

### Priority 1 — Initial graph compatibility

Establish explicit validation of the restored
required activation graph.

Reject incompatible AlwaysOn dependency closures
before the application advertises normal serving.

Expose meaningful reconciliation-plan diagnostics.

### Priority 2 — Typed lifecycle operation ownership

Replace the string-based graph operation marker
with an unambiguous operation representation.

Preserve the existing busy-state, generation
fencing and owned completion architecture.

### Priority 3 — Lifecycle and shutdown correctness

Improve propagation of service cleanup results.

Verify accepted graph operations during shutdown.

Establish central application task failure
supervision.

Preserve unfinished cleanup ownership.

### Priority 4 — Deployment shutdown policy

Define the operational distinction between graceful
shutdown, continuing cleanup and forced process
termination.

Do not claim complete cleanup after an unresolved
shutdown failure.

### Priority 5 — Automatic financial recording

Integrate the completed recorder into the existing
application ownership hierarchy.

Establish durable recording identities, financial
coverage, recording retention and commit-aware
shutdown.

### Priority 6 — Global Resource Manager

Introduce the central resource coordination authority
using the existing runtime handles and subsystem
limits.

Do not replace the existing processing worker pool,
exchange limiter or Router capacity mechanisms.

### Priority 7 — Forge integration

Establish reproducible build and operational
commands around the existing Rust daemon.

Preserve Rust ownership of ordinary financial
execution.

### Priority 8 — Bootstrap integration

Introduce the planned managed Bootstrap workload
after its recording, resource and financial
continuity prerequisites are satisfied.

---

## 126. Architectural Decisions To Preserve

The following decisions are already established
by the application implementation.

### Central runtime ownership

One application coordinates the financial execution
environment.

### Separate financial authorities

The application does not independently implement
normalization, integrity or processing algorithms.

### Dependency-aware lifecycle

Financial runtime activation and retirement follow
the required dependency population.

### Generation-specific publication authority

Replacement runtimes receive new applicable execution
authority.

### Consumer-before-cold-Source preparation

Derived consumers are prepared before cold upstream
acquisition begins.

### Explicit failed state

Failed runtimes do not enter uncontrolled automatic
restart loops.

### Owned administrative execution

Accepted lifecycle work survives cancellation of
the requesting caller.

### Replaceable validated graph snapshots

Management-driven graph transitions preserve
runtime validation and affected-owner retirement.

### Separate financial and management interfaces

External financial delivery and administrative
control remain distinct.

### Coordinated cleanup ownership

A shutdown timeout does not independently abandon
unfinished financial runtime cleanup.

These are valuable architectural properties.

They should not be removed while introducing
future application capabilities.

---

## 127. Inspection Limitations

This review was conducted against the specified
GitHub repository revision.

The following were not performed:

- Fresh Rust compilation.
- Application integration test execution.
- Actual daemon startup.
- Public exchange acquisition.
- PostgreSQL definition restoration.
- Managed application execution.
- Runtime graph mutation testing.
- Shutdown race reproduction.
- Production memory measurement.
- Production CPU measurement.
- Long-running lifecycle stress testing.

The identified source-level inconsistencies are
grounded in the inspected implementation paths.

Their complete operational consequences require
targeted executable verification.

The recommended priority ordering is a proposed
development sequence, not an already approved
implementation plan.

---

## 128. Architectural Conclusion

MarketForge already contains a substantial central
Live application.

The existing runtime establishes:

```text
Configuration
      ↓
Persistent financial definitions
      ↓
Validated runtime graph
      ↓
Demand-based lifecycle reconciliation
      ↓
Source and Derived execution
      ↓
Authorized financial publication
      ↓
External consumer delivery
      ↓
Runtime observation and administration
```

The application already provides the principal
ownership architecture required by a continuously
running financial server.

Its current implementation includes:

- Shared acquisition infrastructure.
- Financial recovery coordination.
- Dependency-aware runtime management.
- Dedicated processing execution.
- Runtime generation authority.
- External financial streaming.
- Dynamic management-driven graph changes.
- Metrics collection.
- Coordinated shutdown.

The main remaining work is not to recreate
the application.

It is to correct demonstrated lifecycle and
cleanup inconsistencies, complete financial
recording, establish global resource coordination
and provide reliable deployment orchestration.

The future application hierarchy should remain:

```text
LiveApplication
│
├── Financial acquisition
├── Financial integrity
├── Financial recovery
├── Stream execution
├── Financial processing
├── External streaming
├── Financial recording
├── Global resource management
├── Managed Bootstrap workloads
├── Metrics
└── Administrative control
```

The latter recording, global resource management
and Bootstrap integrations remain incomplete or
unimplemented at the inspected revision.

Preserve the existing runtime owners.

Correct demonstrated orchestration defects.

Complete genuinely missing application integration.

Verify actual financial and operational behavior.

Do not introduce a second independent application
orchestration architecture merely to support
future analytical workloads.
that have not yet established readiness.

Applicable states include:

```text
Starting

Recovering

Degraded
```

when the Source has never become ready and
retains the corresponding current generation.

When the deadline expires, the supervisor:

1. Marks the applicable runtime generation Failed.
2. Revokes its publication authority through the
   registry transition.
3. Requests ordinary Source executor shutdown.

This is not merely a cosmetic status timeout.

The applicable runtime authority is changed.

### Important qualification

This deadline does not establish a universal
maximum duration for every Source activation
stage.

It is applied to an installed supervised Source
task.

Source preparation and attachment work occurring
before supervisor registra
