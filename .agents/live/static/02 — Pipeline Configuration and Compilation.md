# 02 — Pipeline Configuration and Compilation

## 1. Status

Status: Architectural reference — deferred implementation.

This document defines the declarative configuration and execution-plan
compilation architecture for MarketForge Static.

Implementation must begin only after the preceding Dynamic Live,
Resource Management, Bootstrap and unified Forge TUI milestones have
been completed and verified.

The reusable component contracts established in milestone 01 must
provide the foundation for this milestone.

Static should support the construction of specialized financial
execution pipelines from existing MarketForge components and
registered custom components.

This document establishes architectural requirements rather than final
configuration schemas, database schemas or Rust interfaces.

All configuration examples are illustrative.

The actual implementation must follow the completed MarketForge
architecture available when Static development begins.

---

## 2. Objective

The Static pipeline compiler transforms a declarative financial
execution recipe into a validated, immutable execution environment.

The user selects the required building blocks, configures them and
establishes their relationships.

The compiler resolves the resulting construction complexity before
continuous execution begins.

```text
Available building blocks
        │
        ▼
User-selected components
        │
        ▼
Component configuration
        │
        ▼
Input and output relationships
        │
        ▼
Declarative execution recipe
        │
        ▼
Execution-plan compiler
        │
        ▼
Validated immutable execution plan
        │
        ▼
Component construction
        │
        ▼
Specialized execution
```

The objective is to support sophisticated and extensible financial
execution without requiring general-purpose dynamic runtime
management.

Static must not instantiate the Dynamic Live StreamRouter.

All producer-consumer relationships must be resolved during
execution-plan compilation.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| Configuration authority | Declarative TOML recipes |
| Primary interactive interface | Unified Forge TUI |
| Component availability | Authoritative MarketForge component catalogue |
| Custom component development | Research and Development environment |
| Component resolution | Initialization-time |
| Financial compatibility | Explicit component contracts |
| Execution topology | Immutable after initialization |
| Dependency resolution | Execution-plan compilation |
| Communication topology | Established before continuous execution |
| Dynamic StreamRouter | Not instantiated |
| Optional functionality | Excluded when unnecessary |
| Execution ownership | Independent Static process |
| Resource ownership | Explicit or centrally granted |
| Component versioning | Explicitly resolved |
| Compilation output | Inspectable execution plan |
| Runtime topology changes | Require instance replacement |
| Performance specialization | Evidence-driven |
| Configuration reproducibility | Required |

The exact implementation mechanisms must be established through
inspection of the completed MarketForge infrastructure.

---

## 4. Static as a Financial Constructor

Static should function as a modular financial construction framework.

The available components represent building blocks.

Users determine:

- Which observations are acquired.
- Which financial transformations are performed.
- Which integrity guarantees are required.
- Which computational components are instantiated.
- Which historical initialization is required.
- Which outputs are produced.
- How components communicate.
- Which resources are allocated.
- Which performance capabilities are enabled.

A simple construction may contain two components:

```text
Native acquisition
        │
        ▼
Registered custom processor
```

A sophisticated construction may contain several independent acquisition
and computational relationships:

```text
Binance trades ────────┐
Binance depth ─────────┤
Bybit open interest ───┼── Financial processing
OKX funding rates ─────┘           │
                                   ▼
                            Feature generation
                                   │
                           Machine learning inference
                                   │
                         ┌─────────┴─────────┐
                         ▼                   ▼
                    Publication           Recording
```

The compiler must not restrict users to predefined linear pipelines.

The actual supported constructions must follow the available component
contracts and execution capabilities.

---

## 5. Configuration Architecture

Static should reuse the existing MarketForge configuration architecture
wherever possible.

Distinguish the following configuration responsibilities.

| Configuration area | Responsibility |
|---|---|
| General Live configuration | Shared operational defaults |
| Exchange configuration | Native exchange capabilities and restrictions |
| Financial format configuration | Native financial interpretation |
| Instrument catalogue | Authoritative instrument identity and metadata |
| Component catalogue | Available component implementations and contracts |
| Static recipe | Selected component population and relationships |
| Component configuration | Parameters specific to an individual component |
| Resource configuration | Execution resource requirements and limits |
| Deployment configuration | Instance-specific operational requirements |
| Secrets configuration | References to protected credentials where applicable |

Static must not introduce independent exchange, instrument or financial
format catalogues.

The Static recipe should reference the authoritative configuration
already maintained by MarketForge.

For example, selecting a Binance native depth feed must not require
redefining Binance subscription templates inside the Static recipe.

---

## 6. Workspace Organization

Static recipes should eventually reside within the dedicated
MarketForge workspace.

Conceptual organization:

```text
marketforge/
│
├── data/
│   └── Existing MarketForge data infrastructure
│
├── workspace/
│   │
│   ├── pipelines/
│   │   ├── historical/
│   │   ├── live/
│   │   └── static/
│   │
│   ├── research/
│   ├── development/
│   ├── models/
│   └── components/
│
├── engine/
├── forge/
└── .agents/
```

The existing `data/` directory must remain in its established location.

Do not relocate existing data infrastructure merely to introduce
Static workspace organization.

The exact workspace and recipe locations must follow the completed
Forge implementation.

Existing recipe locations must not be changed without an explicit
migration and compatibility plan.

The related Research and Development architecture is described in:

```text
.agents/research-and-development/README.md
```

---

## 7. Declarative Execution Recipes

A Static execution recipe describes the requested financial execution
environment.

The recipe should establish applicable:

- Recipe identity.
- Recipe schema version.
- Component population.
- Component implementation versions.
- Component configuration.
- Native acquisition requirements.
- Input and output relationships.
- Financial validation requirements.
- Historical initialization requirements.
- Execution settings.
- Resource requirements.
- Publication destinations.
- Recording requirements.
- Instrumentation settings.
- Operational failure policies.

The recipe is a declaration of the requested construction.

It is not the constructed execution environment itself.

For example:

```text
Recipe:

    Acquire BTCUSDT trades.

    Normalize observations.

    Establish required trade integrity.

    Execute a registered imbalance estimator.

    Publish the resulting observations.
```

The compiler determines how the selected components can be assembled
according to their actual contracts.

---

## 8. Recipe Authority

The TOML recipe remains the authoritative persistent representation
of the requested pipeline.

The unified Forge TUI must not maintain a separate execution
configuration model.

```text
Manual TOML editing ───┐
                       │
Forge CLI ─────────────┼── Authoritative TOML recipe
                       │
Forge TUI ─────────────┘
                                │
                                ▼
                     Rust execution-plan compiler
```

All supported construction interfaces must produce compatible
declarative recipes.

A pipeline constructed through the TUI must remain:

- Manually editable.
- CLI-compatible.
- Version-controlled.
- Portable where dependencies permit.
- Reproducible.
- Independently executable.

The recipe must remain usable without requiring the TUI.

---

## 9. Interactive Construction Philosophy

Manually configuring sophisticated Static pipelines through TOML
may become extremely cumbersome.

A pipeline may contain:

- Numerous acquisition components.
- Multiple exchanges.
- Multiple financial channels.
- Several registered custom components.
- Complex financial dependencies.
- Historical initialization requirements.
- Fine-grained execution settings.
- Multiple output destinations.
- Individual resource allocations.

The unified Forge TUI should make this construction process intuitive.

Users should be able to assemble financial pipelines by selecting
building blocks and connecting their compatible inputs and outputs.

The intended experience is comparable to constructing a system from
Lego blocks.

```text
Select component
        │
        ▼
Configure component
        │
        ▼
Connect compatible ports
        │
        ▼
Repeat for additional components
        │
        ▼
Configure execution resources
        │
        ▼
Validate complete construction
        │
        ▼
Inspect compiled execution plan
        │
        ▼
Launch
```

The underlying configuration may remain sophisticated.

The interface should prevent that complexity from becoming an
unnecessary operational burden.

---

## 10. Component Catalogue Integration

The execution-plan compiler must resolve selected components against
the authoritative MarketForge component catalogue.

The catalogue may contain:

- Built-in MarketForge components.
- Spectra components.
- User-developed components.
- Research-derived components.
- Registered inference components.
- Compatible third-party components.

Custom components are developed, verified, built and registered
through the dedicated Research and Development environment.

Static consumes their registered identities and implementations.

```text
Research and Development
        │
        ▼
Persistent component registration
        │
        ▼
MarketForge component catalogue
        │
        ├── Historical pipeline constructor
        │
        └── Static pipeline constructor
```

The catalogue should provide sufficient information to establish:

- Component availability.
- Implementation identity.
- Implementation version.
- Configuration contract.
- Input contracts.
- Output contracts.
- Execution compatibility.
- Artifact availability.
- State requirements.
- Resource requirements.
- Verification evidence.

Do not create a second independent Static component catalogue.

---

## 11. Component Availability Versus Executable Availability

A registered component is not necessarily executable inside every
Static binary.

Distinguish:

```text
Component registered in database

Component implementation available

Required build artifact available

Component included in compatible executable

Component constructible with selected configuration
```

These are separate conditions.

For example, a user may register a new Rust component after building
an existing Static executable.

The component catalogue may know about the new implementation.

However, the existing executable may not contain the code necessary
to construct it.

The compiler must establish executable compatibility before accepting
the execution plan.

Where a new executable build is required, the system should provide
an explicit result indicating that requirement.

Do not silently substitute another component implementation.

Do not assume that database registration dynamically introduces Rust
code into an existing process.

The exact build and linking architecture belongs to the Research
and Development environment.

---

## 12. Component Identity Resolution

Each configured component must resolve to an authoritative component
implementation.

Distinguish:

| Identity | Responsibility |
|---|---|
| Component type | Reusable capability |
| Component version | Specific implementation and contract |
| Component instance ID | Configured occurrence within a recipe |
| Source revision | Associated implementation source |
| Artifact identity | Compatible compiled implementation |
| Configuration identity | Effective component configuration |
| Execution generation | Actual component execution lifetime |

A component may appear multiple times within one recipe.

For example:

```text
Component type:

    Trade normalization

Configured instances:

    normalize_binance_btc
    normalize_bybit_eth
    normalize_okx_btc
```

Each instance must have its own explicit configuration and applicable
state ownership.

The compiler must reject duplicate or ambiguous component instance
identities.

Component identities must not depend on accidental insertion order
within the TOML document.

---

## 13. Component Configuration

Each component instance should contain or reference its required
configuration.

Conceptually:

```text
Component identity

Component implementation

Implementation version

Component-specific parameters

Required input relationships

Required output relationships
```

An illustrative recipe fragment:

```toml
[[components]]
id = "normalize_btc"
kind = "marketforge.trade_normalization"
version = "1"

[components.config]
exchange = "binance"
market = "spot"
symbol = "BTCUSDT"
```

The exact fields and component identifiers are not established by
this example.

The implementation must reuse existing configuration contracts
wherever practical.

Component-specific configuration should remain distinguishable from
global execution settings.

For example, a feature window belongs to the feature component.

Async runtime worker configuration belongs to execution resource
configuration.

---

## 14. Configuration References

Recipes should support references to existing MarketForge
configuration and registered artifacts.

Potential references include:

- Exchange profiles.
- Financial format profiles.
- Instrument metadata.
- Registered components.
- Registered model artifacts.
- Historical dataset publications.
- Existing recording identities.
- Resource profiles.
- Output configurations.
- Bootstrap configurations.

References should be resolved during execution-plan compilation.

The compiled plan must establish the actual selected configuration
and implementation identities.

For example:

```text
Recipe reference:

    Registered model: btc-regime-classifier
    Version: 2

Resolved:

    Model artifact identity
    Model configuration
    Required feature contract
    Artifact digest
    Compatible inference implementation
```

A reference must not remain an ambiguous runtime lookup when its
identity can be established during initialization.

---

## 15. Configuration Precedence

Static must establish deterministic configuration precedence.

Potential configuration layers include:

```text
MarketForge defaults

Shared Live configuration

Component defaults

Optional reusable configuration profiles

Recipe configuration

Explicit instance launch overrides

Authorized deployment constraints
```

The exact precedence order must follow the completed MarketForge
configuration architecture.

The compiler must distinguish:

- Ordinary overridable defaults.
- User-selected configuration.
- Native exchange restrictions.
- Required financial semantics.
- Authorized resource limits.

Exchange restrictions and mandatory financial contracts must not
be treated as ordinary overridable defaults.

For example:

```text
Exchange connection limit: 100

Requested connection allocation: 200
```

must not be accepted merely because the recipe has higher ordinary
configuration precedence.

Where applicable, the compiler may reject an incompatible request
or require an explicitly resolved valid allocation.

Do not silently ignore unsupported or ineffective overrides.

---

## 16. Effective Configuration

The compiler should produce an authoritative effective configuration.

Distinguish:

```text
Requested configuration

Inherited configuration

Resolved configuration

Authorized configuration

Actually applied configuration
```

These representations are related but not identical.

For example:

```text
Requested:

    TCP receive buffer: 8 MiB

Resolved:

    Requested socket configuration: 8 MiB

Actually applied:

    Effective operating-system receive buffer
    determined after socket construction
```

Some effective values can be established during compilation.

Others can only be verified during component construction or runtime.

The execution-plan inspection interface must preserve this
distinction.

The TUI must not describe a requested setting as successfully
applied without evidence from the appropriate execution boundary.

---

## 17. Native Acquisition Configuration

Native acquisition components should reference the authoritative
Live exchange capability definitions.

Applicable configuration includes:

- Exchange.
- Native market.
- Instrument population.
- Native product classification.
- Settlement.
- Financial channel.
- Feed variant.
- Native protocol.
- Native endpoint.
- Connection topology.
- Transport configuration.

Static must support all compatible financial observation types
provided by the completed Live implementation.

Potential channels include:

- Trades.
- Order-book depth.
- Open interest.
- Funding rates.
- Liquidations.
- Mark prices.
- Index prices.
- Ticker observations.
- Other supported native financial observations.

Only genuinely supported exchange capabilities may be selected.

Do not assume that every financial observation is available through
a public WebSocket connection.

The compiler must reject unsupported, deferred or unauthorized
native feed selections explicitly.

---

## 18. Native Feed Resolution

The selected feed must resolve into a complete native acquisition
contract.

```text
Requested acquisition
        │
        ▼
Exchange capability configuration
        │
        ▼
Native instrument resolution
        │
        ▼
Native feed selection
        │
        ▼
Subscription argument resolution
        │
        ▼
Financial format resolution
        │
        ▼
Compiled native acquisition contract
```

The resolved contract may establish:

- Native subscription arguments.
- Native route.
- Required headers.
- Native publication interval.
- Depth coverage.
- Snapshot semantics.
- Incremental semantics.
- Timestamp semantics.
- Financial quantity representation.
- Native message identity.
- Required protocol handling.
- Applicable exchange limits.

The compiler must not independently reconstruct exchange-specific
subscription logic already established by Live.

A selected native feed must not silently change because another feed
is more convenient to construct.

---

## 19. Fixed Connection Topology

Static must support configurable fixed connection arrangements.

Potential arrangements include:

- Dedicated connection per subscription.
- Dedicated connection per instrument.
- Multiple channels for one instrument.
- Multiple compatible instruments on one connection.
- Fixed groups of compatible subscriptions.
- Market-wide native feed consumption.
- Complete connection-level native delivery.

The selected connection population must be established during
execution-plan compilation.

For example:

```text
Connection A
├── BTCUSDT trades
├── BTCUSDT depth
└── BTCUSDT funding information

Connection B
├── ETHUSDT trades
└── ETHUSDT depth

Connection C
└── Compatible market-wide native feed
```

This arrangement is illustrative.

The actual topology must follow native exchange compatibility
and connection restrictions.

Static must not enforce a universal single-instrument connection
policy.

The user should be able to select connection arrangements according
to workload and performance requirements.

Once established, the subscription population remains fixed during
the applicable execution lifetime.

---

## 20. Connection Topology Validation

The compiler must validate the complete physical connection
arrangement.

Applicable compatibility requirements include:

- Exchange endpoint compatibility.
- Native market compatibility.
- Protocol compatibility.
- Required header compatibility.
- Native identity compatibility.
- Maximum subscriptions per connection.
- Applicable subscription argument limits.
- Active connection limits.
- Shared connection quotas.
- Supported delivery relationships.

For example, two subscriptions must not share a connection if
their native messages cannot be distinguished and the selected
consumers require separate observations.

Where a complete connection-level consumer intentionally accepts
the original combined message population, different delivery
requirements may apply.

The compiler must establish the actual consumer contract before
determining whether a topology is valid.

Do not silently create additional connections to correct an
incompatible topology unless the selected allocation policy
explicitly authorizes that behavior.

---

## 21. Input and Output Ports

Reusable components should expose identifiable input and output
relationships.

Conceptually:

```text
Component: Feature estimator

Inputs:

    trades
    depth
    open_interest

Outputs:

    features
    diagnostics
```

Each port should establish its applicable:

- Financial representation.
- Required observation types.
- Financial validation requirements.
- Identity restrictions.
- State requirements.
- Multiplicity.
- Ordering requirements.
- Optionality.
- Delivery semantics.

Ports represent meaningful component boundaries.

They must not require the creation of a universal runtime message
bus.

The actual Rust representation may use direct function calls,
typed inputs, bounded channels or another compatible mechanism.

The port is a construction-time contract.

It does not necessarily imply a runtime abstraction.

---

## 22. Declarative Component Connections

The recipe must describe how selected component instances are
connected.

Illustrative configuration:

```toml
[[connections]]
from = "acquire_btc.trades"
to = "normalize_btc.input"

[[connections]]
from = "normalize_btc.output"
to = "trade_integrity.input"

[[connections]]
from = "trade_integrity.accepted"
to = "imbalance_estimator.trades"

[[connections]]
from = "imbalance_estimator.features"
to = "publisher.input"
```

The actual connection schema remains deferred.

The important requirement is that producer-consumer relationships
are explicit and independently verifiable.

The compiler must reject:

- Unknown component references.
- Unknown input or output ports.
- Incompatible financial representations.
- Missing required inputs.
- Invalid input multiplicity.
- Duplicate relationships where unsupported.
- Unsupported output requirements.

Do not resolve these relationships repeatedly during continuous
financial processing.

---

## 23. Complete Recipe Example

The following example illustrates how the building block model
could be represented declaratively.

It does not define the final Static recipe schema.

```toml
version = 1

[recipe]
id = "btc-custom-orderflow"
description = "BTCUSDT order-flow feature pipeline"

[[components]]
id = "acquisition"
kind = "marketforge.websocket"

[components.config]
profile = "binance_spot"
symbol = "BTCUSDT"
channels = ["trades", "depth"]

[[components]]
id = "trade_normalizer"
kind = "marketforge.trade_normalization"

[[components]]
id = "depth_normalizer"
kind = "marketforge.depth_normalization"

[[components]]
id = "trade_integrity"
kind = "marketforge.trade_integrity"

[[components]]
id = "depth_integrity"
kind = "marketforge.depth_integrity"

[[components]]
id = "orderflow"
kind = "user.orderflow_estimator"
version = "1.2.0"

[components.config]
window_seconds = 60

[[components]]
id = "publisher"
kind = "marketforge.unix_publisher"

[components.config]
socket_path = "workspace/runtime/btc-orderflow.sock"

[[connections]]
from = "acquisition.trades"
to = "trade_normalizer.input"

[[connections]]
from = "acquisition.depth"
to = "depth_normalizer.input"

[[connections]]
from = "trade_normalizer.output"
to = "trade_integrity.input"

[[connections]]
from = "depth_normalizer.output"
to = "depth_integrity.input"

[[connections]]
from = "trade_integrity.accepted"
to = "orderflow.trades"

[[connections]]
from = "depth_integrity.accepted"
to = "orderflow.depth"

[[connections]]
from = "orderflow.features"
to = "publisher.input"

[execution]
strategy = "auto"

[performance]
instrumentation = "basic"
```

Required recovery services, resource grants, native feed resolution
and initialization contracts would be resolved according to the
actual component definitions.

This example demonstrates why the TUI should be the primary
interactive pipeline construction interface.

Even a relatively simple two-channel pipeline may require substantial
manual configuration.

---

## 24. Pipeline Graph Representation

Static must support fixed execution graphs rather than exclusively
linear pipelines.

Potential relationships include:

### Linear execution

```text
A → B → C
```

### Fan-in

```text
A ──┐
    ├── C
B ──┘
```

### Fan-out

```text
    ┌── B
A ──┤
    └── C
```

### Independent execution branches

```text
A → B → C

D → E → F
```

### Shared reference relationships

```text
Reference ─────┬── Processor A
               └── Processor B
```

The compiler must understand the applicable dependency and delivery
relationships.

A fixed execution graph does not imply that every component executes
in a single predetermined sequential order.

Actual observations may arrive asynchronously from independent
financial sources.

The graph establishes which relationships exist.

The component contracts establish how observations are processed.

---

## 25. Graph Validation

The compiler must validate the complete execution graph before
construction.

Applicable validation includes:

- Unique component instance identities.
- Valid component implementations.
- Valid component configuration.
- Valid connection references.
- Required input satisfaction.
- Supported input multiplicity.
- Financial representation compatibility.
- State dependency compatibility.
- Initialization dependency compatibility.
- Execution compatibility.
- Resource compatibility.
- Output destination validity.

The compiler should also identify unreachable or unused components.

For example:

```text
Acquisition A → Processor B → Output C

Processor D
    No input.
    No output.
    No declared independent responsibility.
```

Such a construction may indicate accidental configuration.

However, intentionally independent components must remain supported.

The applicable validation behavior should distinguish actual
incompatibility from potentially unnecessary construction.

---

## 26. Cyclic Dependencies and Feedback

The initial implementation should favor execution graphs whose
dependencies can be established unambiguously.

Arbitrary cyclic dependencies should not be accepted without explicit
execution semantics.

For example:

```text
Processor A → Processor B
     ▲             │
     └─────────────┘
```

This relationship may represent:

- An accidental dependency cycle.
- A state feedback mechanism.
- An iterative computational process.
- A delayed control relationship.

These cases have different execution requirements.

The initial compiler should reject unsupported dependency cycles.

Future explicitly supported feedback mechanisms may be introduced
where justified by actual computational requirements.

A stateful component maintaining its own internal previous state
does not inherently introduce a graph dependency cycle.

Do not attempt to support arbitrary graph cycles before establishing
their scheduling, state and termination semantics.

The precise supported feedback architecture remains deferred.

---

## 27. Financial Compatibility Validation

Structural graph validity is insufficient.

The compiler must validate the actual financial semantics of each
connection.

For example:

```text
Native depth messages
        │
        ▼
Processor requiring authoritative reconstructed order book
```

This relationship is incompatible unless the required financial
interpretation and state-establishment mechanisms are present.

Financial compatibility may depend on:

- Observation type.
- Instrument identity.
- Financial units.
- Market classification.
- Native feed semantics.
- Depth coverage.
- Timestamp representation.
- Ordering requirements.
- Financial validation level.
- Coverage requirements.
- State availability.
- Initialization requirements.

The compiler must distinguish:

```text
Structurally connectable

Financially compatible

Operationally constructible
```

All required conditions must be satisfied before the selected
execution can begin.

---

## 28. No Silent Financial Transformations

The compiler must not silently introduce transformations that alter
the requested financial semantics.

For example, a processor requiring quote-denominated volume must
not automatically receive converted values unless the applicable
conversion contract is explicitly established.

Likewise:

- Native trades must not silently become aggregated trades.
- Incremental depth must not silently become sampled snapshots.
- Funding rates must not silently receive incompatible time semantics.
- Open interest must not silently receive incompatible unit conversions.
- Unverified normalized observations must not become integrity-accepted
  observations merely because the downstream component requires them.

The compiler may identify the missing building block and provide
a correction suggestion.

The TUI may facilitate inserting that component.

The resulting financial transformation must remain explicit in
the recipe and effective execution plan.

---

## 29. Required Internal Dependencies

Some selected components legitimately require internal supporting
services.

For example:

```text
Depth integrity
    Requires applicable snapshot recovery.

Recovery
    Requires a compatible REST client.

WebSocket acquisition
    Requires protocol handling and rate limiting.
```

The user should not necessarily need to manually select every
internal implementation dependency.

Distinguish:

- User-selectable financial building blocks.
- Required internal supporting services.
- Optional operational services.
- Execution-environment construction mechanisms.

Required internal dependencies may be resolved automatically when
they are unambiguous and part of the selected component's declared
contract.

However, automatically resolved dependencies must remain inspectable.

They must not introduce unrelated financial processing.

For example, native-only acquisition must not automatically construct
financial REST recovery merely because recovery is available in
MarketForge.

---

## 30. Optional Component Elimination

The compiler should construct only the selected components and
their required dependencies.

For example:

```text
Native acquisition → Custom native processor
```

must not instantiate:

- Financial normalization.
- Trade integrity.
- Depth integrity.
- Financial recovery.
- Dynamic stream registry.
- Dynamic StreamRouter.
- Recording infrastructure.
- Bootstrap infrastructure.
- Unrequested management services.
- Unrequested detailed instrumentation.

The compiler should produce an explicit representation of:

```text
Selected components

Automatically required dependencies

Instantiated components

Excluded components

Unavailable requested components
```

The fact that a component implementation exists inside the executable
must not imply that its runtime state or background tasks are created.

---

## 31. Execution Strategy Resolution

The compiler should determine how the selected component relationships
can execute efficiently.

Potential mechanisms include:

- Direct function invocation.
- Sequential component execution.
- Dedicated acquisition tasks.
- Dedicated processing workers.
- Bounded channels.
- Fixed fan-in.
- Fixed fan-out.
- Shared immutable data.
- Explicit state synchronization.
- Independent execution branches.

For example:

```text
Acquisition
    ↓
Normalizer
    ↓
Integrity
    ↓
Custom processor
```

may permit several components to execute within the same processing
context.

A multi-exchange pipeline may instead require independent acquisition
tasks and coordinated financial processing.

The execution strategy must follow the actual component contracts,
ordering requirements and workload characteristics.

Do not introduce a channel between every component merely to
establish a modular architecture.

Conversely, do not eliminate necessary communication boundaries
merely to reduce the number of queues.

---

## 32. Direct Communication Compilation

Static must not instantiate the Dynamic Live StreamRouter.

The execution-plan compiler establishes the producer-consumer
relationships before execution.

For example:

```text
Declarative graph:

    Producer → Consumer A
    Producer → Consumer B
```

may be constructed as:

```text
Producer
├── Fixed output to Consumer A
└── Fixed output to Consumer B
```

The selected communication mechanisms may still require:

- Bounded buffering.
- Financial ordering.
- Fan-out.
- Publication acknowledgment.
- Generation authority.
- Backpressure.
- State handoff.

These mechanisms must be established directly through the compiled
execution relationships.

Do not introduce:

- Runtime consumer discovery.
- Dynamic consumer registration.
- Dynamic destination resolution.
- Arbitrary runtime graph mutation.
- General-purpose publication routing.
- Redundant routing tables.

Reusable delivery primitives originating from StreamRouter may be
used independently where beneficial.

Do not recreate StreamRouter under a different name inside Static.

---

## 33. Native Delivery Compilation

Native acquisition may require classification or demultiplexing even
when the execution topology is fixed.

The compiler must distinguish:

### Direct native delivery

```text
Native connection
        │
        ▼
Fixed acquisition identity validation
        │
        ▼
Single native consumer
```

### Fixed multi-channel delivery

```text
Native connection
        │
        ▼
Fixed channel demultiplexing
        │
        ├── Trade consumer
        ├── Depth consumer
        └── Funding consumer
```

### Complete native connection delivery

```text
Native connection
        │
        ▼
Compatible custom consumer
```

The complete native connection consumer may intentionally process
multiple instruments, channels or native record populations.

The compiler must avoid unnecessary message partitioning where the
consumer requires the original native message population.

Required protocol handling and applicable native identity validation
must remain present.

Static must not assume that compile-time destination resolution
eliminates every runtime native classification requirement.

---

## 34. Scheduling and Execution Ordering

The compiler must establish applicable scheduling relationships.

However, compiling the execution topology does not establish the
actual chronological order of future financial observations.

For example:

```text
Acquisition A ──┐
                ├── Merge
Acquisition B ──┘
```

requires the applicable Merge ordering contract during execution.

The compiler should resolve:

- Which components may execute independently.
- Which components depend on upstream output.
- Which components require coordinated input.
- Which components require exclusive state ownership.
- Which components require dedicated workers.
- Which communication boundaries require buffering.

The runtime must still perform genuinely required coordination.

Do not confuse fixed execution topology with predetermined
financial observation arrival order.

---

## 35. Resource Requirement Compilation

The compiler should determine the requested resource requirements
of the selected construction.

Potential requirements include:

- Physical connections.
- Subscription capacity.
- Async runtime workers.
- Processing workers.
- Dedicated CPU threads.
- Memory.
- Queue capacities.
- Retained financial state.
- Recording capacity.
- Disk resources.
- Temporary Bootstrap storage.
- External publication capacity.

Distinguish:

```text
Component requirements

Requested execution allocation

Authorized resource allocation

Actual runtime consumption
```

The compiler must not claim that a component's memory requirement
is precisely known when its state depends on future financial
observations.

Where exact resource requirements cannot be calculated, establish
the applicable configured limits, accounting mechanisms and
admission requirements.

The completed Resource Manager must remain authoritative for
centrally managed allocations.

Detailed resource coordination belongs to milestone 08.

---

## 36. Exchange Quota Compilation

The acquisition topology must be validated against applicable
exchange restrictions.

Potential requirements include:

- Active physical connection allowances.
- Connection attempt quotas.
- Subscription operation quotas.
- Outbound protocol message quotas.
- REST recovery quotas.
- Shared exchange ownership domains.
- Applicable cooldown restrictions.

A valid local execution plan does not independently establish
authorization to consume shared exchange capacity.

For example:

```text
Static instance A:
    Requests 20 connections.

Static instance B:
    Requests 30 connections.

Dynamic Live:
    Already owns additional connections.
```

The applicable aggregate ownership must be considered.

The compiler should establish the requested quota requirements
and applicable ownership domains.

Actual admission or resource reservation may occur during
instance initialization.

Do not treat successful plan validation as proof that shared
exchange capacity has already been reserved.

---

## 37. Bootstrap Requirement Compilation

Stateful components may require historical initialization.

The compiler must identify which selected components declare
Bootstrap requirements.

Potential requirements include:

- Required historical duration.
- Required observation population.
- Required financial observation types.
- Required authoritative state.
- Required reference data.
- Required previous computational state.

For example:

```text
Liquidity estimator
    Requires 24 hours of historical depth observations.

Rolling volatility estimator
    Requires 10,000 accepted trade observations.

Stateless transformation
    Requires no historical initialization.
```

The compiler must establish the initialization dependencies of the
complete execution graph.

Where several components require compatible historical observations,
reuse of preparation and delivery infrastructure should be
investigated.

Do not automatically launch independent Bootstrap preparations for
each component when the completed Bootstrap architecture provides
a compatible shared mechanism.

Do not combine initialization requirements in a way that changes
their financial semantics.

Detailed Bootstrap integration belongs to milestone 09.

---

## 38. Performance Configuration Compilation

Performance-related configuration should be resolved before
continuous execution.

Potential controls include:

- Native feed selection.
- Connection grouping.
- Dedicated connections.
- Socket options.
- Transport buffers.
- Queue capacities.
- Async runtime configuration.
- Processing worker configuration.
- CPU placement.
- Publication batching.
- Recording batching.
- Detailed instrumentation.
- Sampling policy.
- Diagnostic logging.
- Native message tracing.

The compiler must distinguish controls that:

- Select between available execution implementations.
- Configure component construction.
- Configure runtime operational behavior.
- Require operating-system support.
- Require resource authorization.
- Cannot be applied to the selected execution strategy.

Unsupported performance configuration must be rejected or explicitly
reported.

Do not accept configuration fields that have no actual execution
effect.

---

## 39. Optional Instrumentation Compilation

Instrumentation should be selected during initialization wherever
practical.

Potential execution choices include:

```text
Instrumentation disabled

Basic operational measurements

Detailed performance measurements

Sampled detailed measurements
```

These categories are illustrative.

The actual measurement controls should reuse the completed MarketForge
metrics architecture.

When detailed instrumentation is disabled, the compiler should
avoid constructing its unnecessary:

- Measurement collectors.
- Histograms.
- Sampling tasks.
- Diagnostic buffers.
- Background publication tasks.

Where appropriate, specialized component implementations may allow
optional measurement work to be eliminated from the continuous
execution path.

Required financial timestamps, acquisition lifecycle information
and correctness evidence must remain independent of optional
performance diagnostics.

---

## 40. Rust Compilation Versus Execution-Plan Compilation

Static must distinguish Rust compilation from execution-plan
compilation.

### Rust compilation

Rust compilation establishes executable implementations.

It may provide:

- Concrete component implementations.
- Generic component composition.
- Static dispatch.
- Monomorphized execution paths.
- Compiler inlining.
- Feature-gated dependencies.
- Registered custom component code.

### Execution-plan compilation

Execution-plan compilation establishes which available
implementations are selected and how they are connected.

It operates on declarative configuration.

It does not inherently generate or compile new Rust source code.

### Continuous execution

Continuous execution processes financial observations using the
constructed component population.

```text
Rust compilation
        │
        ▼
Available executable implementations
        │
        ▼
Execution-plan compilation
        │
        ▼
Selected immutable execution topology
        │
        ▼
Continuous financial processing
```

Changing ordinary configuration should not require recompiling
Rust source code.

Adding a new custom Rust implementation may require building a
compatible executable.

---

## 41. Specialization Boundaries

Initialization-time compilation does not automatically provide
Rust compile-time specialization for arbitrary user-defined graphs.

For example, an execution recipe containing a previously unknown
combination of registered components cannot automatically become
a newly monomorphized Rust function merely because its topology
is immutable.

The implementation may investigate:

- Precompiled specialized execution strategies.
- Generic composition for common processing relationships.
- Construction-time factories.
- Fixed callable relationships.
- Efficient bounded communication.
- Dynamic dispatch where unavoidable.
- User-built specialized executables.

The objective is to eliminate unnecessary runtime relationship
resolution.

It is not to guarantee that every supported execution topology
contains zero indirect function calls.

Avoid combinatorial growth in specialized implementations.

Do not generate an independent implementation for every possible
combination of building blocks.

Select specialization boundaries using actual profiling,
benchmarking and maintainability requirements.

---

## 42. Execution-Plan Compilation Phases

The compiler should establish clear compilation phases.

A conceptual sequence is:

```text
01. Load recipe.

02. Validate recipe structure.

03. Resolve configuration references.

04. Resolve registered component implementations.

05. Validate executable compatibility.

06. Validate individual component configuration.

07. Resolve native acquisition capabilities.

08. Resolve component input and output contracts.

09. Construct the logical execution graph.

10. Validate graph relationships.

11. Validate financial compatibility.

12. Resolve required internal dependencies.

13. Resolve initialization requirements.

14. Resolve execution strategies.

15. Resolve communication topology.

16. Establish resource and quota requirements.

17. Resolve instrumentation.

18. Produce immutable compiled execution plan.
```

The exact phase separation may differ according to the completed
implementation.

Compilation should be deterministic for equivalent resolved inputs.

Compilation errors should identify the relevant phase, component
and configuration relationship.

---

## 43. Logical Plan Versus Physical Plan

The compiler may distinguish the requested logical relationships
from their actual execution mechanisms.

### Logical plan

Describes the financial construction.

```text
Native acquisition
        ↓
Normalization
        ↓
Integrity
        ↓
Feature processor
        ↓
Publication
```

### Physical execution plan

Describes how that construction executes.

```text
Acquisition task
        │
        ▼
Bounded native input channel
        │
        ▼
Processing context
├── Normalization
├── Integrity
└── Feature processor
        │
        ▼
Fixed publication destination
```

The same logical pipeline may support several compatible physical
execution strategies.

For example:

- Sequential processing.
- Dedicated acquisition and processing contexts.
- Several independent acquisition workers.
- Dedicated publication worker.

The selected strategy must preserve the logical financial contracts.

This distinction should be introduced only where it provides
meaningful construction or inspection benefits.

Do not create a sophisticated optimizer merely to reproduce
straightforward component relationships.

---

## 44. Compiled Execution Plan

The compiled execution plan should establish all resolved information
required for component construction.

Applicable information includes:

- Recipe identity.
- Recipe schema version.
- Resolved component identities.
- Resolved implementation versions.
- Compatible executable identity.
- Effective component configuration.
- Native acquisition contracts.
- Fixed connection topology.
- Financial input and output contracts.
- Fixed component relationships.
- Execution strategies.
- Communication mechanisms.
- Resource requirements.
- Exchange quota requirements.
- Bootstrap requirements.
- Output destinations.
- Recording requirements.
- Instrumentation configuration.
- Failure propagation relationships.

The plan must remain structurally immutable during execution.

Runtime financial state must remain separate from the plan.

For example, an order book may change continuously without
changing the compiled execution plan.

---

## 45. Plan Identity and Reproducibility

Each compiled execution plan should have a reproducible identity
derived from its relevant resolved construction inputs.

Potential inputs include:

- Recipe content.
- Effective configuration.
- Selected component versions.
- Native capability configuration revisions.
- Financial format revisions.
- Instrument metadata identities.
- Referenced artifact identities.
- Executable identity.
- Execution strategy.
- Resource configuration.

The exact identity mechanism remains deferred.

Avoid deriving execution identity solely from a recipe filename.

The same recipe may resolve differently when a referenced component
implementation, model artifact or native capability definition
changes.

The framework must preserve sufficient information to explain
those differences.

Temporary runtime identifiers, process IDs and acquisition
generations must remain distinct from the stable construction
identity.

---

## 46. Component and Artifact Version Resolution

The compiler must resolve registered component versions explicitly.

For example:

```text
Requested:

    user.liquidity_estimator
    version = "1.2.0"

Resolved:

    Registered implementation identity
    Exact component version
    Compatible build artifact
    Relevant configuration contract
    Applicable executable identity
```

Where version selectors are supported, the compiler must resolve
them to an exact implementation before execution.

Running Static instances must not automatically adopt newly
registered component versions.

The resolved plan must remain bound to its selected implementation.

Referenced artifacts must be checked for compatibility and
availability before execution.

Where relevant, artifact integrity must also be verified.

Do not silently use the latest registered version during
reproduction of an earlier execution.

---

## 47. Plan Persistence

The implementation should investigate retaining an inspectable
compiled execution-plan representation.

A possible run organization is:

```text
Static execution record
├── Original recipe
├── Effective configuration
├── Resolved component references
├── Compiled execution plan
├── Executable identity
├── Resource requirements
├── Initialization requirements
└── Execution results
```

Persisting a plan representation does not necessarily imply that
an executable Rust object can be serialized and restored.

Distinguish:

- Inspectable plan metadata.
- Resolved configuration snapshot.
- Reproducibility information.
- Actual constructed execution objects.
- Mutable financial runtime state.

The final implementation may reconstruct execution objects from
validated persistent information.

Do not serialize arbitrary runtime pointers, handles or mutable
component internals merely to persist an execution plan.

Protected credentials must not be exposed in persisted plans
or inspection results.

---

## 48. Validation Without Execution

Forge should be able to validate and inspect a Static recipe
without starting continuous financial execution.

Validation should establish applicable:

- Recipe structure.
- Available component implementations.
- Configuration compatibility.
- Graph compatibility.
- Financial semantics.
- Native acquisition requirements.
- Initialization requirements.
- Resource requirements.
- Output destination requirements.

Plan inspection should not:

- Open market-data connections.
- Consume exchange connection-attempt quotas.
- Start financial recording.
- Start Bootstrap processing.
- Execute continuous financial components.
- Acquire long-lived runtime resource ownership.

Where validation depends on existing database or artifact metadata,
the compiler may inspect those authoritative resources.

Some operational conditions cannot be verified without construction
or startup.

These must be reported as requiring runtime admission or verification.

Successful compilation must not be confused with successful
execution readiness.

---

## 49. Plan Inspection

The compiler should expose an inspectable execution-plan representation.

For example:

```text
STATIC EXECUTION PLAN

Recipe:
    btc-custom-orderflow

Components:
    Acquisition
    Trade normalization
    Depth normalization
    Trade integrity
    Depth integrity
    Registered order-flow estimator
    Unix publisher

Connections:
    2 fixed physical WebSocket connections

Execution:
    Dedicated acquisition tasks
    Fixed processing context
    Direct publication

Dynamic StreamRouter:
    Not instantiated

Dynamic stream registry:
    Not instantiated

Bootstrap:
    Required

Recording:
    Disabled

Detailed instrumentation:
    Disabled

Resource admission:
    Required before launch
```

The output must distinguish:

- Requested topology.
- Resolved topology.
- Instantiated topology.
- Actual runtime operational state.

Inspection should explain why required internal dependencies
are present.

It should also explain why optional capabilities are excluded.

The inspection representation should be consumable by both Forge
CLI and the unified TUI.

---

## 50. Validation Diagnostics

Compiler diagnostics should identify the actual construction problem.

Avoid generic errors such as:

```text
Invalid pipeline configuration.
```

Prefer structured diagnostics describing:

```text
Component:
    liquidity_estimator

Input:
    depth

Expected:
    Authoritative reconstructed depth state

Received:
    Native incremental depth observations

Problem:
    Required financial interpretation and integrity
    components are missing.

Suggested correction:
    Insert compatible normalization and depth
    integrity components.
```

Applicable diagnostic categories include:

- Unknown component.
- Unsupported component version.
- Missing implementation artifact.
- Incompatible executable.
- Invalid component configuration.
- Unknown input or output port.
- Missing required input.
- Incompatible financial representation.
- Unsupported native feed.
- Ambiguous native identity.
- Incompatible connection topology.
- Unsupported dependency cycle.
- Missing initialization requirement.
- Invalid resource request.
- Output destination conflict.

The TUI should present these diagnostics close to the affected
component or relationship.nal results

Describe resolved behavior.

Examples:

- Inherited configuration.
- Required recovery service.
- Selected native feed.
- Selected execution strategy.
- Excluded optional components.

Warnings must not be used to permit financial incompatibility or
violations of required exchange restrictions.

The compiler must not automatically modify a valid recipe merely
because it identifies a potentially more efficient alternative.

---

## 52. Initialization and Resource Admission

A successfully compiled plan must undergo applicable initialization
and resource admission before continuous execution.

Conceptually:

```text
Compiled execution plan
        │
        ▼
Acquire required resource ownership
        │
        ▼
Reserve output destinations
        │
        ▼
Construct required operational services
        │
        ▼
Construct financial components
        │
        ▼
Establish fixed communication relationships
        │
        ▼
Initialize acquisition and financial state
        │
        ▼
Perform Bootstrap where required
        │
        ▼
Establish readiness
        │
        ▼
Continuous execution
```

The actual startup ordering must preserve financial and operational
dependencies.

Compilation should not create external side effects that belong to
instance initialization.

Failed initialization must release applicable resources and
terminate partially constructed execution components.

Do not leave orphaned tasks, connections, sockets or resource
reservations after failed construction.

Detailed instance lifecycle belongs to milestone 07.

---

## 53. Immutable Execution Lifetime

After successful construction, the execution topology remains fixed.

The running instance must not permit arbitrary modification of:

- Component population.
- Component implementations.
- Component dependencies.
- Native acquisition identities.
- Selected feed variants.
- Financial interpretation.
- Input and output relationships.
- Communication topology.
- Output contracts.

Changing these properties requires:

```text
Updated recipe
        │
        ▼
Validation
        │
        ▼
New compiled execution plan
        │
        ▼
Explicit instance restart or replacement
```

The replacement process must preserve applicable recording,
resource and financial lifecycle guarantees.

The exact restart and replacement policies belong to the instance
lifecycle milestone.

---

## 54. Runtime State and Operational Changes

An immutable execution plan does not eliminate required runtime
operational state.

The instance must still support applicable:

- Physical reconnection.
- Subscription restoration.
- Financial generation changes.
- Financial recovery.
- State invalidation.
- Bootstrap catch-up.
- Resource pressure handling.
- Processing state progression.
- Output failure handling.
- Graceful shutdown.

Some operational values may also change without altering the
execution topology.

For example, the completed Resource Manager may support changing
authorized CPU allocations without changing component relationships.

Such behavior must be explicitly permitted by the relevant
execution and resource contracts.

Do not reintroduce arbitrary dynamic graph management through
operational configuration controls.

---

## 55. Configuration and Plan Versioning

The Static recipe schema and execution-plan representation may
evolve.

The implementation must establish explicit version compatibility.

Applicable version domains include:

- Recipe schema.
- Component configuration contract.
- Component input and output contracts.
- Native capability configuration.
- Financial format configuration.
- Execution-plan representation.
- Registered component implementation.
- Referenced artifact formats.
- Control protocol.

Incompatible configuration must not be silently reinterpreted.

Where migration is required, it should be explicit and verifiable.

A previously valid recipe should either:

- Resolve according to compatible preserved semantics.
- Require an explicit migration.
- Produce a clear compatibility error.

Do not silently change the financial meaning of existing
configurations.

---

## 56. Unified TUI Pipeline Constructor

The unified Forge TUI should expose the Static constructor as
an interactive workspace.

A conceptual interface:

```text
STATIC PIPELINE CONSTRUCTOR

Component Library       Pipeline Components
──────────────────      ────────────────────────────
Acquisition             acquisition_btc
Normalization           trade_normalizer
Integrity               depth_normalizer
Merge                   trade_integrity
Convert                 depth_integrity
Spectra                 liquidity_estimator
Custom Components       regime_classifier
Models                  feature_publisher
Publication
Recording

Selected Component
────────────────────────────────────────────────────
liquidity_estimator

Version:       1.2.0
Origin:        User-developed
Input trades:  Connected
Input depth:   Connected
Output:        features
Window:        60 seconds
Bootstrap:     Required
Status:        Compatible

[Add] [Connect] [Configure] [Validate] [Inspect] [Launch]
```

This interface is illustrative.

The exact TUI design belongs to milestone 11.

The constructor should make sophisticated pipeline assembly
accessible without requiring users to manually write large TOML
documents.

---

## 57. TUI Component Discovery

The TUI should consume authoritative component descriptions.

It should display components according to their actual availability
and compatibility.

Possible states include:

```text
Available

Registered but not built

Requires compatible executable

Missing dependency

Unsupported in Static

Incompatible version

Requires authorization

Ready for construction
```

The TUI must not infer executable compatibility merely because a
component appears in the database.

It must not maintain an independent copy of the financial
component compatibility rules.

The Rust compiler remains the authoritative validation mechanism.

The TUI may use descriptor information to provide immediate
construction assistance.

Final validation must use the authoritative compiler.

---

## 58. TUI Construction Operations

The interactive constructor should eventually support:

- Creating a new execution recipe.
- Loading an existing recipe.
- Selecting built-in components.
- Selecting registered custom components.
- Selecting implementation versions.
- Configuring individual component instances.
- Duplicating configured components.
- Connecting compatible inputs and outputs.
- Removing components and relationships.
- Inspecting required dependencies.
- Selecting native feed variants.
- Configuring connection topology.
- Configuring execution resources.
- Configuring instrumentation.
- Validating the complete construction.
- Inspecting the compiled plan.
- Saving the authoritative TOML recipe.
- Launching a Static instance.

Where appropriate, the TUI should suggest compatible building
blocks when required relationships are missing.

For example:

```text
Selected processor requires:

    Integrity-accepted depth state

Current input provides:

    Native depth messages

Suggested building blocks:

    Depth normalization
    Depth integrity
```

The TUI should facilitate the correction rather than silently
modify the user's financial construction.

---

## 59. Forge CLI Integration

Forge should provide non-interactive access to the same construction
and validation mechanisms.

Potential commands include:

```text
mf static new

mf static validate

mf static compile

mf static inspect

mf static run
```

These commands are illustrative.

The exact command organization must follow the completed Forge
architecture.

The CLI and TUI must use compatible compiler and execution
contracts.

Forge should not independently reimplement:

- Component compatibility.
- Native feed resolution.
- Financial format interpretation.
- Resource requirement calculation.
- Execution graph compilation.

These responsibilities belong to the authoritative Rust
implementation.

Forge orchestrates them.

---

## 60. Compiler Performance

The execution-plan compiler is not part of the continuous financial
hot path.

It may perform substantial initialization-time work where that work
eliminates unnecessary continuous execution overhead.

Examples include:

- Resolving configuration references.
- Validating financial relationships.
- Preparing fixed native identity contracts.
- Resolving component factories.
- Constructing communication relationships.
- Selecting execution implementations.
- Establishing fixed dependencies.
- Preallocating required reusable buffers.

However, compilation must remain reasonably bounded.

Avoid unnecessary compilation complexity that provides no actual
execution advantage.

Compilation duration, resource consumption and initialization
duration should remain independently measurable.

Do not optimize compilation speed at the expense of required
financial compatibility validation.

---

## 61. Configuration Security and Trust

Static recipes may reference registered custom components and
external artifacts.

The compiler must distinguish:

- Registered implementation.
- Available implementation.
- Compatible implementation.
- Authorized implementation.
- Verified implementation.

These are separate conditions.

Validation must not automatically execute arbitrary custom financial
logic merely because a component has been registered.

Where component metadata is obtained from executable code, the
applicable trust and execution boundaries must be explicit.

Configuration must not expose protected credentials through:

- Recipe inspection.
- Effective configuration output.
- Persisted execution plans.
- Diagnostic logs.
- TUI inspection.
- Error messages.

The final implementation must reuse the completed MarketForge
configuration, artifact and authorization infrastructure.

Do not treat a registered native Rust component as sandboxed
merely because it implements a component interface.

---

## 62. Performance and Correctness Verification

The compiler must be verified independently of continuous execution.

Representative validation scenarios include:

### Minimal acquisition

```text
Native acquisition → Native output
```

Expected:

- No financial normalization.
- No integrity controller.
- No financial recovery.
- No Dynamic StreamRouter.

### Normalized processing

```text
Native acquisition → Normalization → Output
```

Expected:

- Compatible normalized representation.
- Explicitly unverified financial continuity.

### Integrity-validated processing

```text
Acquisition → Normalization → Integrity → Output
```

Expected:

- Required financial contracts.
- Applicable recovery dependencies.

### Registered custom component

```text
Compatible financial input → Registered custom processor
```

Expected:

- Exact component implementation resolution.
- Verified executable compatibility.
- Valid input and output relationships.

### Multi-input processing

```text
Trades ────────┐
Depth ─────────┼── Custom processor
Open interest ─┘
```

Expected:

- Required input satisfaction.
- Compatible observation semantics.
- Explicit input synchronization requirements.

### Unsupported configuration

```text
Native depth → Processor requiring authoritative book state
```

Expected:

- Explicit compatibility rejection.

The actual test matrix must follow the completed component
population.

---

## 63. Deterministic Compilation Tests

Equivalent resolved inputs should produce equivalent construction
results.

Verification should establish applicable:

- Stable component identity resolution.
- Stable implementation version resolution.
- Stable effective configuration.
- Stable graph relationships.
- Stable execution strategy selection.
- Stable resource requirement calculation.
- Stable plan identity.

Changing an implementation-relevant input should produce an
appropriately changed resolved plan.

Examples include:

- Component version changes.
- Native feed changes.
- Financial format changes.
- Connection topology changes.
- Output contract changes.
- Processing parameter changes.

Temporary process identifiers and runtime acquisition generations
must not introduce unnecessary differences into stable plan
representations.

---

## 64. Negative Verification

The compiler must explicitly reject invalid construction requests.

Representative negative cases include:

- Unknown component.
- Unknown registered implementation version.
- Missing executable implementation.
- Missing model artifact.
- Incompatible model artifact.
- Duplicate component identity.
- Missing required input.
- Unknown output port.
- Invalid configuration units.
- Incompatible financial representations.
- Unsupported native feed.
- Unsupported financial channel.
- Ambiguous native acquisition identity.
- Invalid physical connection grouping.
- Unsupported dependency cycle.
- Missing required Bootstrap contract.
- Invalid resource allocation.
- Incompatible publication destination.
- Unsupported transport configuration.

Failure reports must identify the actual incompatible component
or configuration relationship.

Do not accept an invalid construction and defer obvious
compatibility failure until continuous processing begins.

---

## 65. Implementation Tasks

When this milestone begins:

1. Inspect the completed MarketForge configuration architecture.
2. Inspect the reusable component contracts established in milestone 01.
3. Inspect the authoritative component catalogue.
4. Establish the Static recipe representation.
5. Establish recipe versioning.
6. Establish configuration reference resolution.
7. Establish deterministic configuration precedence.
8. Establish component identity and implementation resolution.
9. Establish executable compatibility validation.
10. Establish native acquisition capability resolution.
11. Establish fixed connection topology representation.
12. Establish component input and output relationships.
13. Establish the logical execution graph representation.
14. Establish graph validation.
15. Establish financial semantic compatibility validation.
16. Establish required internal dependency resolution.
17. Establish optional component elimination.
18. Establish execution strategy resolution.
19. Establish fixed communication topology representation.
20. Establish resource requirement representation.
21. Establish exchange quota requirement representation.
22. Establish Bootstrap requirement representation.
23. Establish instrumentation configuration resolution.
24. Establish immutable compiled execution-plan representation.
25. Establish execution-plan identity and reproducibility.
26. Establish plan inspection.
27. Establish structured compiler diagnostics.
28. Establish validation without financial execution.
29. Establish initialization handoff contracts.
30. Establish deterministic compilation tests.
31. Establish negative compatibility tests.
32. Document supported and deferred construction capabilities.

Do not implement every downstream financial component within
this milestone.

The compiler establishes the construction framework.

The subsequent milestones integrate the actual acquisition,
financial processing, publication and operational components.

---

## 66. Acceptance Criteria

This milestone is complete when:

- Static recipes can represent meaningful financial building blocks.
- Registered components can be resolved authoritatively.
- Component implementation versions can be resolved explicitly.
- Executable compatibility can be established.
- Component configuration can be validated.
- Native feed selections can be resolved.
- Fixed connection arrangements can be represented.
- Multiple input and output relationships can be represented.
- Linear and compatible multi-input execution graphs can be represented.
- Financial compatibility can be evaluated.
- Required internal dependencies can be resolved.
- Unused optional components can be excluded.
- Fixed communication relationships can be established.
- Dynamic StreamRouter is not required.
- Resource and quota requirements can be described.
- Bootstrap requirements can be described.
- Instrumentation settings can be resolved.
- Compiled execution plans remain structurally immutable.
- Plans can be inspected without starting financial execution.
- Compiler errors identify actual construction problems.
- Equivalent resolved inputs produce reproducible construction results.
- The resulting contracts are suitable for subsequent Static milestones.
- The construction representation can be consumed by Forge CLI and TUI.
- Existing Dynamic Live behavior remains intact.

The final acceptance criteria must be adapted to the actual completed
MarketForge implementation.

---

## 67. Deferred Decisions

The following decisions remain intentionally unresolved:

- Exact TOML recipe schema.
- Exact component identifier format.
- Component catalogue database representation.
- Component artifact resolution mechanism.
- Custom executable build architecture.
- Configuration precedence implementation.
- Logical graph representation.
- Physical execution-plan representation.
- Supported feedback relationships.
- Static dispatch boundaries.
- Generic composition strategy.
- Fixed communication implementation.
- Scheduling representation.
- Resource requirement representation.
- Exchange quota admission interfaces.
- Bootstrap requirement representation.
- Plan identity mechanism.
- Plan persistence representation.
- Configuration migration strategy.
- Compiler diagnostic representation.
- TUI component metadata protocol.
- Exact Forge CLI organization.

These decisions must be established using the completed MarketForge
architecture.

Do not introduce speculative complexity merely to satisfy the
conceptual pipeline compiler design.

---

## 68. Final Architectural Principle

MarketForge Static should separate financial construction complexity
from continuous execution complexity.

```text
Research and Development
    Creates reusable building blocks.

Component catalogue
    Registers available implementations.

Unified Forge TUI
    Makes pipeline construction intuitive.

TOML recipe
    Preserves the requested construction.

Execution-plan compiler
    Resolves configuration, compatibility and relationships.

Static executable
    Constructs and executes the immutable pipeline.

Reusable components
    Perform the actual financial and computational operations.
```

The user should be able to construct sophisticated financial
execution environments without manually managing every internal
implementation dependency.

The compiler must resolve everything that can reasonably be
established before continuous execution.

It must instantiate only the selected components and their required
dependencies.

It must eliminate unnecessary dynamic routing and relationship
resolution.

It must preserve financial compatibility, operational correctness
and explicit resource ownership.

It must allow registered custom components to participate alongside
existing MarketForge building blocks.

The construction framework should be flexible.

The resulting execution topology should be fixed.

The TUI should make construction intuitive.

The TOML recipe should make construction reproducible.

The compiler should make construction valid.

The Rust executable should make execution efficient.

---

## 51. Errors, Warnings and Informational Results

Not every compiler finding should prevent execution.

The compiler should distinguish:

### Errors

Prevent construction because the requested pipeline cannot satisfy
its required contracts.

Examples:

- Incompatible financial representations.
- Missing component implementation.
- Unsupported native feed.
- Missing required input.
- Invalid component configuration.

### Warnings

Identify potentially undesirable but otherwise permitted
construction choices.

Examples:

- Excessive queue capacity for a latency-sensitive workload.
- Potentially expensive instrumentation.
- Unused optional output.
- Unnecessary component duplication.
- Potentially high connection consumption.

### Informatio
