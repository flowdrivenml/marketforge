# 01 — Reusable Component Contracts

## 1. Status

Status: Architectural reference — deferred implementation.

This document defines the reusable component architecture required by
MarketForge Static.

Implementation must begin only after the preceding Dynamic Live,
Resource Management, Bootstrap and unified Forge TUI milestones have
been completed and verified.

The objective is to establish a framework through which existing
MarketForge components and future user-defined components can be
assembled into specialized execution pipelines.

This document establishes architectural requirements rather than final
Rust interfaces.

The actual reusable component boundaries must be identified by inspecting
the completed MarketForge implementation.

Do not prematurely refactor existing Live infrastructure to satisfy
speculative Static requirements.

---

## 2. Objective

MarketForge Static should operate as a modular financial construction
framework.

MarketForge provides reusable building blocks.

The user selects, configures and connects those building blocks according
to the requirements of a particular financial workload.

The execution-plan compiler validates those relationships and constructs
an immutable execution topology.

```text
Available components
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
Compatibility validation
        │
        ▼
Execution-plan compilation
        │
        ▼
Specialized execution environment
```

The framework must accommodate both:

- Existing MarketForge financial functionality.
- Future user-defined financial and computational functionality.

Static must not be restricted to a predetermined set of financial
processing pipelines.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| Financial algorithms | Reuse existing implementations |
| Component construction | Independent construction wherever practical |
| Component configuration | Declarative and validated |
| Component relationships | Established during initialization |
| Execution topology | Immutable during execution |
| Dynamic StreamRouter | Not instantiated |
| Communication | Selected according to compiled relationships |
| Optional functionality | Not instantiated when unnecessary |
| Custom processing | Supported through future extension interfaces |
| Financial correctness | Explicit input and output contracts |
| Performance | Minimal unnecessary runtime overhead |
| Component discovery | Available to Forge and the unified TUI |
| Configuration authority | Existing declarative configuration architecture |
| Implementation strategy | Incremental extraction and reuse |

The exact Rust trait hierarchy, configuration schemas and extension
mechanisms remain intentionally unresolved.

---

## 4. Building Block Philosophy

A building block represents a reusable capability with an identifiable
responsibility.

Examples include:

```text
Acquire native WebSocket observations.

Interpret native financial fields.

Validate trade continuity.

Maintain an authoritative order book.

Calculate order-flow imbalance.

Merge compatible financial observations.

Convert financial quantities.

Update a machine learning model's input state.

Publish a feature vector.

Record financial observations.
```

A building block may be simple or internally sophisticated.

The framework must not require every individual function, utility or
internal implementation detail to become an independently selectable
component.

A useful building block should establish a meaningful operational or
financial boundary.

Avoid exposing unnecessarily small implementation details merely to
increase the apparent modularity of the framework.

---

## 5. Component Categories

The following categories describe the intended component population.

| Category | Examples |
|---|---|
| Acquisition | WebSocket, native subscriptions, replay |
| Interpretation | Trade normalization, depth normalization |
| Integrity | Trade continuity, depth synchronization |
| Financial state | Order books, rolling financial state |
| Recovery | Trade recovery, depth snapshot recovery |
| Transformation | Merge, Convert, filtering, aggregation |
| Auxiliary market data | Open interest, funding rates, mark prices, index prices |
| Feature engineering | Spectra, microstructure calculations |
| Computational processing | Statistical calculations, custom algorithms |
| Machine learning | Feature preparation, inference |
| Initialization | Bootstrap, historical state initialization |
| Publication | Native, canonical and derived output |
| Recording | PostgreSQL, supported file-based recording |
| Operational services | Metrics, diagnostics, resource grants |

This classification is conceptual.

The final component population must reflect the completed MarketForge
implementation.

Do not introduce a separate implementation of a capability merely because
it belongs to a different conceptual category.

For example, order-book reconstruction may already belong to an existing
depth integrity component and should not be duplicated as an independent
financial algorithm.

---

## 6. Reusable Components and Composition Roots

Dynamic Live and Static should remain alternative composition roots.

```text
                    Reusable Components
                            │
              ┌─────────────┴─────────────┐
              ▼                           ▼
       Dynamic Live                    Static
       Composition                     Composition
              │                           │
       Dynamic execution          Fixed execution
```

Reusable components perform their individual responsibilities.

The composition roots determine:

- Which components are instantiated.
- Which configuration is supplied.
- Which resources are assigned.
- Which inputs are connected.
- Which outputs are connected.
- How lifecycle transitions are coordinated.
- How failures propagate.
- How execution terminates.

Reusable components should not independently require the complete
execution environment responsible for constructing them.

For example:

```text
Depth integrity
    Requires native financial observations,
    synchronization state and recovery capabilities.

Depth integrity
    Does not inherently require the Dynamic Live
    stream registry or management API.
```

The distinction between reusable functionality and execution ownership
must remain explicit.

---

## 7. Existing Infrastructure Reuse

Static must reuse the completed MarketForge infrastructure wherever its
contracts permit.

Potential reusable areas include:

| Existing area | Intended reuse |
|---|---|
| Exchange configuration | Native exchange capability definitions |
| WebSocket infrastructure | Transport, protocol and acquisition mechanisms |
| Rate limiting | Shared exchange quota semantics |
| REST infrastructure | Required snapshot and recovery operations |
| Financial normalization | Native financial interpretation |
| Trade integrity | Trade identity and continuity processing |
| Depth integrity | Financial synchronization and reconstruction |
| Recovery | Financial recovery mechanisms |
| Source execution | Applicable financial lifecycle primitives |
| StreamRouter | Individual reusable delivery primitives |
| Merge | Financial merge algorithms |
| Convert | Financial conversion algorithms |
| Processing runtime | Compatible computational execution primitives |
| Recording | Durable financial recording contracts |
| Streaming | Publication protocols and transport mechanisms |
| Metrics | Performance and operational instrumentation |
| Bootstrap | Historical preparation and initialization |

Static must not instantiate the Dynamic Live StreamRouter.

Only independently reusable delivery, financial and synchronization
primitives may be extracted or reused from that infrastructure.

The table describes intended reuse, not verified compatibility with the
future completed implementation.

---

## 8. Component Independence

Where practical, reusable components should be independently
constructible.

A component should receive its actual dependencies explicitly rather than
discovering them through global application state.

Conceptually:

```text
Component configuration
Required financial metadata
Required resources
Required services
Input relationships
        │
        ▼
Component construction
```

Avoid construction requirements such as:

```text
Complete Dynamic Live application
        │
        ▼
Access internal registry
        │
        ▼
Discover configuration
        │
        ▼
Discover publication destination
        │
        ▼
Construct one financial component
```

Independent construction does not imply that every component must operate
without external dependencies.

A recovery component legitimately requires access to recovery operations.

A recorder legitimately requires a recording destination.

A conversion processor may require reference instruments.

The requirement is that these dependencies remain explicit and are not
introduced indirectly through unrelated application infrastructure.

---

## 9. Component Dependency Classification

Component dependencies should be distinguishable according to their
responsibilities.

### Configuration dependencies

Information required to construct the component:

- Component parameters.
- Financial format definitions.
- Instrument metadata.
- Selected algorithms.
- Resource limits.

### Financial dependencies

Observations or state required to perform a financial operation:

- Trade observations.
- Depth observations.
- Reference prices.
- Funding rates.
- Open interest observations.
- Reconstructed financial state.

### Operational dependencies

Services required to maintain execution:

- Exchange quota authority.
- Recovery service.
- Recording destination.
- Runtime scheduling.
- Publication mechanism.

### Optional dependencies

Services that enhance operation but are not required by the selected
financial contract:

- Detailed instrumentation.
- Diagnostic tracing.
- Management inspection.
- Optional recording.
- Additional publication destinations.

The execution-plan compiler should establish which dependencies are
required and which may be excluded.

Do not introduce optional dependencies through unconditional component
construction.

---

## 10. Component Definitions and Instances

Distinguish a reusable component definition from an instantiated
component.

A component definition describes an available capability.

A component instance represents one configured occurrence of that
capability within a particular execution plan.

```text
Component definition:

    Trade normalization

Component instances:

    Binance BTCUSDT trade normalization
    Bybit ETHUSDT trade normalization
    OKX BTC-USDT-SWAP trade normalization
```

A single component definition may be instantiated multiple times within
the same Static execution environment.

Each instance must maintain its own applicable:

- Component identity.
- Effective configuration.
- Input relationships.
- Output relationships.
- Financial state.
- Resource ownership.
- Lifecycle state.
- Operational metrics.

Instances must not unintentionally share mutable financial state.

Explicitly shared state may be supported where the financial and
ownership contracts require it.

---

## 11. Component Identity

Component instances require stable identities within the compiled
execution plan.

Distinguish:

| Identity | Responsibility |
|---|---|
| Component type | Identifies an available reusable capability |
| Component version | Identifies its applicable implementation contract |
| Component instance ID | Identifies one occurrence within a recipe |
| Configuration identity | Identifies its effective configuration |
| Execution generation | Identifies its current execution lifetime |
| Financial generation | Identifies applicable financial state authority |
| Input identity | Identifies an established upstream relationship |
| Output identity | Identifies an established downstream relationship |

These identities must remain distinct from:

- Operating-system process identities.
- WebSocket connection identities.
- Native instrument identities.
- Persistent recording identities.

A physical reconnection must not unnecessarily create a new logical
component identity.

Financial generation transitions must follow the applicable component
contract.

---

## 12. Component Capability Descriptors

Static should provide a mechanism through which available components can
describe their capabilities.

The description should be consumable by:

- Execution-plan compilation.
- Recipe validation.
- Forge CLI.
- Unified Forge TUI.
- Documentation generation.
- Future extension tooling.

A component capability descriptor may describe:

```text
Component type
Display name
Description
Implementation version

Configuration requirements

Supported input contracts
Supported output contracts

Financial prerequisites

State requirements
Bootstrap capabilities

Resource requirements

Optional functionality

Performance instrumentation capabilities
```

These descriptors allow the framework to understand available building
blocks without executing their financial processing logic.

The descriptors should be derived from authoritative component contracts
where practical.

Avoid maintaining independent definitions in Rust, Python and
documentation that can disagree about component capabilities.

The exact descriptor representation must be established during
implementation.

---

## 13. Configuration Contracts

Each configurable component should establish a defined configuration
contract.

Applicable configuration requirements include:

- Required parameters.
- Optional parameters.
- Default values.
- Supported values.
- Units.
- Validation rules.
- Parameter dependencies.
- Resource implications.
- Financial implications.
- Compatibility restrictions.

For example, a rolling feature processor may require:

```text
Window definition
Minimum observation population
Input representation
Reset policy
Output emission policy
```

A WebSocket acquisition component may require:

```text
Exchange profile
Native market
Instrument population
Selected channels
Selected feed variants
Connection topology
Transport settings
```

These examples are illustrative.

The exact configuration must reuse the completed MarketForge
configuration architecture wherever possible.

Do not introduce a second incompatible configuration system exclusively
for Static.

---

## 14. Effective Configuration

Component configuration must distinguish requested configuration from
actual resolved configuration.

For example:

```text
Requested:

    Exchange: Binance
    Market: Spot
    Instrument: BTCUSDT
    Depth feed: Fastest supported incremental feed

Resolved:

    Native profile: binance_spot
    Native symbol: BTCUSDT
    Selected feed: Explicit supported feed identity
    Native subscription: Resolved subscription arguments
    Publication interval: Resolved native capability
```

A component must not silently accept ineffective or unsupported
configuration.

The execution-plan compiler should reject incompatible requests before
continuous execution begins.

Where defaults or inherited settings are applied, those effective values
must remain inspectable.

This is particularly important for performance-related configuration.

The TUI must display actual component behavior rather than merely
displaying the originally requested TOML values.

---

## 15. Input and Output Contracts

Every independently composable component should establish its supported
input and output contracts.

An input contract describes what the component requires.

An output contract describes what the component produces.

Conceptually:

```text
Native acquisition
    Output: Native observations

Normalizer
    Input: Native observations
    Output: Normalized observations

Integrity component
    Input: Compatible normalized observations
    Output: Integrity-accepted observations

Financial processor
    Input: Required financial observations or state
    Output: Derived observations
```

The contract must describe financial semantics, not merely the Rust type
used to transport the data.

Two representations may use the same Rust type while carrying different
financial guarantees.

For example, normalized trades and integrity-accepted trades may share
compatible financial fields but provide different continuity guarantees.

Component compatibility must account for these differences.

---

## 16. Financial Representation Contracts

The framework should distinguish applicable financial representation
levels.

| Representation | Meaning |
|---|---|
| Original native payload | Exchange-native message preserved in its original representation |
| Routed native observation | Native payload associated with an established acquisition identity |
| Normalized observation | Native financial fields interpreted |
| Integrity-accepted observation | Applicable financial validation completed |
| Reconstructed state | Required financial state established |
| Derived observation | Computational result produced from declared inputs |
| Initialization artifact | Historical or computational initialization data |
| Published observation | Observation delivered according to an output contract |

These are not necessarily successive mandatory stages.

A user-defined processor may intentionally consume original native
observations.

Another processor may require authoritative reconstructed financial
state.

The framework must preserve the distinctions between these
representations rather than treating every observation as equivalent
financial input.

---

## 17. Financial Semantic Compatibility

Component compatibility must include more than structural type
compatibility.

Applicable semantic properties include:

- Exchange identity.
- Instrument identity.
- Market classification.
- Base asset.
- Quote asset.
- Settlement asset.
- Financial units.
- Contract representation.
- Native feed semantics.
- Timestamp semantics.
- Ordering guarantees.
- Financial validation level.
- Depth coverage.
- Snapshot or incremental representation.
- Coverage and continuity evidence.

For example:

```text
A processor requires:

    Integrity-accepted depth updates
    Authoritative reconstructed state
    Explicit instrument identity
```

The following input may be incompatible:

```text
Native limited-depth snapshot messages
```

Even if both inputs contain price and quantity information, they do not
establish the same financial contract.

The execution-plan compiler must reject incompatible relationships or
require an explicit compatible transformation.

It must not silently introduce financial transformations that change
the meaning of the requested observations.

---

## 18. Native Financial Channel Extensibility

The component architecture must not assume that MarketForge financial
data consists exclusively of trades and order-book depth.

The completed Live acquisition infrastructure may also support:

- Open interest.
- Funding rates.
- Liquidations.
- Mark prices.
- Index prices.
- Ticker observations.
- Other native financial information.

Different exchanges may expose these observations through separate
channels, combined channels or market-wide publications.

Not every observation is necessarily available through a public
WebSocket feed.

Components must consume authoritative native capability definitions.

Do not invent unsupported native feeds.

Do not force all financial observations through trade or depth-specific
representations.

For example, a funding rate observation is not a trade and should not be
represented as one merely to satisfy an existing processing interface.

The architecture must accommodate future financial observation types
without requiring a fundamental redesign of the Static framework.

---

## 19. Multiple Inputs and Outputs

Components must not be restricted to one input and one output.

A financial component may require several independent financial inputs.

```text
Trades ────────────────┐
Depth ─────────────────┤
Open interest ─────────┼── Custom financial processor
Funding rates ─────────┤
Reference prices ──────┘
```

A component may also produce multiple distinct outputs.

```text
Custom processor
        │
        ├── Feature observations
        ├── Statistical diagnostics
        └── Computed financial state
```

Input and output relationships should have identifiable contracts.

A component may declare:

- Required inputs.
- Optional inputs.
- Multiple compatible inputs.
- Required output relationships.
- Optional output relationships.

The compiler must validate the complete component relationship rather
than validating each connection independently without considering the
component's overall requirements.

---

## 20. Input Synchronization Semantics

Multiple input relationships do not automatically establish synchronized
financial observations.

For example:

```text
Trade observations
    Irregular high-frequency events

Depth observations
    Native exchange publication cadence

Open interest
    Potentially slower or differently published observations

Funding rates
    Different event and effective-time semantics
```

A component consuming these observations must establish how they are
combined.

Potential processing contracts include:

- Process immediately on any input.
- Process when a designated primary input changes.
- Maintain latest known reference values.
- Require temporally aligned observations.
- Require a minimum state population.
- Reject stale reference observations.
- Apply an explicitly configured tolerance.

These are possible synchronization strategies, not predefined universal
policies.

The applicable behavior belongs to the component's financial contract.

Do not introduce implicit synchronization merely because several inputs
are connected to the same component.

---

## 21. Custom Component Support

Static should eventually provide a framework through which users can
introduce their own processing components.

Potential custom components include:

- Statistical estimators.
- Microstructure indicators.
- Feature transformations.
- Market regime classifiers.
- Machine learning inference.
- Custom financial filters.
- Event-driven calculations.
- Strategy research components.
- Alternative publication mechanisms.
- Custom native observation interpretation.

A user should be able to combine custom components with existing
MarketForge functionality.

For example:

```text
MarketForge acquisition
        │
        ▼
MarketForge normalization
        │
        ▼
MarketForge integrity
        │
        ▼
User-defined processor
        │
        ▼
MarketForge publication
```

The user should not need to recreate exchange connectivity, financial
normalization, recovery or publication infrastructure merely to
implement a custom financial calculation.

---

## 22. Registered Custom Building Blocks

Custom components should be developed, verified, built and registered
through the dedicated MarketForge Research and Development environment.

Static should consume these registered components as reusable building
blocks rather than become responsible for their development.

The complete workflow is:

```text
Research and Development
        │
        ▼
Custom component implementation
        │
        ▼
Testing and benchmarking
        │
        ▼
Component build
        │
        ▼
Persistent component registration
        │
        ▼
MarketForge component catalogue
        │
        ▼
Static pipeline constructor
        │
        ▼
Execution-plan compilation
        │
        ▼
Specialized execution
```

### Component availability

The Static pipeline constructor should expose compatible components
from the authoritative MarketForge component catalogue.

These may include:

- Built-in MarketForge components.
- Spectra components.
- User-developed components.
- Registered machine learning inference components.
- Compatible third-party components.

Registered custom components should be selectable, configurable and
connectable through the unified Forge TUI in the same general manner
as built-in components.

The origin of a component should not unnecessarily restrict how it
can participate in a compatible execution topology.

### Flexible composition

Users should be able to combine registered components with any
compatible MarketForge building blocks.

A minimal composition may consist of:

```text
Native WebSocket acquisition
        │
        ▼
Registered custom processor
```

A more sophisticated composition may consist of:

```text
Trades ────────────┐
Depth ─────────────┤
Open interest ─────┼── Financial processing
Funding rates ─────┘           │
                               ▼
                    Registered custom component
                               │
                               ▼
                    Registered inference component
                               │
                               ▼
                         Publication
```

The available execution topologies must not be restricted to
predefined MarketForge pipelines.

### Component resolution

The execution-plan compiler must resolve each selected component
against its registered implementation and applicable contracts.

Validation should establish:

- Component identity.
- Implementation version.
- Build artifact availability.
- Executable compatibility.
- Configuration compatibility.
- Input and output contracts.
- Financial semantics.
- State and initialization requirements.
- Resource requirements.
- Supported execution environments.

Database registration alone does not establish that a component
can execute within a particular Static binary.

The required implementation must be available through the supported
component integration mechanism before execution begins.

### Responsibility boundaries

Research and Development is responsible for:

- Custom component development.
- Component scaffolding.
- Independent verification.
- Performance benchmarking.
- Component building.
- Component registration.
- Implementation versioning.

The persistent component catalogue is responsible for:

- Registered component identities.
- Implementation metadata.
- Available versions.
- Artifact references.
- Capability descriptions.
- Compatibility information.
- Verification evidence.

Static is responsible for:

- Resolving registered components.
- Validating component relationships.
- Compiling the execution topology.
- Constructing selected components.
- Establishing fixed communication relationships.
- Executing the resulting pipeline.

Forge provides the unified orchestration and interactive construction
interfaces for these responsibilities.

### Financial and computational guarantees

Registration must not imply that custom financial logic has been
independently verified by MarketForge.

Custom components remain responsible for their declared computational
behavior and financial semantics.

The execution-plan compiler must enforce the applicable compatibility
contracts without claiming correctness beyond the available evidence.

### Architectural reference

The development, verification, building and registration architecture
for custom components is described separately in:

```text
.agents/research-and-development/README.md
```

Do not duplicate the Research and Development infrastructure inside
Static.

Static consumes registered building blocks.

Research and Development creates new building blocks.

The component catalogue connects these environments.

The unified Forge TUI makes those building blocks available for
interactive pipeline construction.

---

## 23. Custom Component Extension Mechanisms

The exact extension framework remains deferred.

Potential mechanisms include:

- Public Rust interfaces.
- Rust traits.
- Generic component composition.
- Component registration.
- Custom Cargo packages.
- Compile-time extension crates.
- User-built specialized executables.
- Other justified extension mechanisms.

For performance-oriented native execution, compile-time Rust integration
should be investigated before introducing dynamically loaded plugins.

Possible conceptual organization:

```text
MarketForge reusable library
        │
        ├── Existing MarketForge components
        │
        └── User-defined component implementations
                    │
                    ▼
            Specialized executable
```

An independently compiled extension may require a new executable build.

This must remain distinct from ordinary execution-plan compilation,
which selects and configures already available implementations.

Do not require recompilation merely to change ordinary runtime
configuration.

Do not introduce a scripting language, plugin ABI, JIT compiler or
runtime code-loading mechanism without a demonstrated requirement.

---

## 24. Component Discovery and Registration

The execution-plan compiler must have an authoritative mechanism for
identifying available component implementations.

The mechanism should allow the framework to determine:

- Whether a requested component exists.
- Which version is available.
- Whether its configuration is supported.
- Which input and output contracts it provides.
- Whether required dependencies are available.

Component registration should occur before execution-plan compilation.

The available component population must remain fixed for the applicable
execution instance.

Do not perform component discovery for every processed financial
observation.

Do not confuse an initialization-time component catalogue with the
Dynamic Live stream registry.

A component catalogue identifies available implementations.

A Dynamic Live stream registry manages runtime financial stream
ownership and relationships.

Static requires the former, not the latter.

---

## 25. Component State Models

Components may have different state requirements.

### Stateless components

Produce output without retaining meaningful financial state between
observations.

Examples may include:

- Simple financial transformations.
- Selected normalization operations.
- Filtering.
- Field extraction.

### Stateful components

Maintain computational or financial state across observations.

Examples may include:

- Order-book reconstruction.
- Rolling statistics.
- Trade identity reconciliation.
- Feature generation.
- Regime estimation.
- Stateful inference.

### Externally dependent components

Require additional services or reference observations.

Examples may include:

- Financial recovery.
- Reference-based conversion.
- Recording.
- Bootstrap initialization.

These categories are not necessarily mutually exclusive.

The framework must allow components to declare their actual state and
dependency requirements.

---

## 26. State Ownership

Every mutable financial state must have an explicit owner.

For example:

```text
Depth integrity component
        │
        ▼
Authoritative order-book state
        │
        ├── Feature processor A
        └── Feature processor B
```

The ownership contract must establish:

- Which component may mutate state.
- Which components may observe state.
- Which state representation is exposed.
- When observations remain valid.
- How generation changes invalidate previous state.
- Whether concurrent access is permitted.

Avoid duplicating expensive financial state merely to satisfy component
communication requirements.

However, independently owned state may be necessary when components use
different financial interpretations or synchronization policies.

State sharing must preserve the applicable financial correctness and
concurrency guarantees.

---

## 27. State Initialization and Bootstrap

Stateful components may require historical initialization.

A component should be able to declare applicable initialization
requirements.

Examples include:

- Required historical duration.
- Minimum observation population.
- Required financial observation types.
- Required authoritative depth state.
- Required reference observations.
- Required previous computational state.

The Bootstrap coordinator must be able to interpret the relevant
initialization contract.

```text
Component initialization requirements
        │
        ▼
Bootstrap preparation
        │
        ▼
Historical processing
        │
        ▼
Catch-up
        │
        ▼
Established component readiness
```

Not every component requires Bootstrap.

Some components may initialize directly from the native acquisition
stream.

Others may require only an authoritative exchange snapshot.

A component requiring no historical initialization must not
automatically instantiate Bootstrap infrastructure.

The complete Bootstrap integration contract belongs to milestone 09.

---

## 28. State Reset and Recovery

A component must establish how it reacts to applicable financial or
operational discontinuities.

Potential events include:

- Physical reconnection.
- Acquisition generation replacement.
- Missing observations.
- Financial invalidation.
- Failed recovery.
- Reference stream interruption.
- Bootstrap failure.
- Processing failure.

Possible component responses include:

- Preserve state where continuity remains established.
- Temporarily suspend output.
- Reset affected state.
- Request recovery.
- Reinitialize from historical observations.
- Report degraded readiness.
- Terminate execution.

The appropriate response depends on the component's declared financial
contract.

Do not assume that every reconnection requires resetting every
downstream computational component.

Conversely, do not preserve state across a discontinuity when the
component requires verified financial continuity.

---

## 29. Component Lifecycle

Reusable components should expose the lifecycle operations required by
their actual responsibilities.

A conceptual lifecycle may include:

```text
Definition available
        │
        ▼
Configuration validated
        │
        ▼
Constructed
        │
        ▼
Initialized
        │
        ▼
Ready
        │
        ▼
Executing
        │
        ▼
Stopping
        │
        ▼
Stopped
```

Additional states may include:

- Waiting for input.
- Waiting for financial synchronization.
- Recovering.
- Bootstrapping.
- Degraded.
- Failed.

Not every component requires every lifecycle state.

A simple stateless transformation should not be forced to implement a
complex asynchronous lifecycle solely to satisfy a universal component
interface.

The framework should accommodate components with different lifecycle
requirements while preserving explicit execution ownership.

---

## 30. Component Execution Contracts

Different components may require different execution mechanisms.

### Direct synchronous execution

Suitable for operations that can execute immediately within the current
processing context.

```text
Input
    ↓
Direct component invocation
    ↓
Output
```

### Asynchronous execution

Suitable for operations involving asynchronous transport or external
services.

```text
Component
    ↓
Asynchronous operation
    ↓
Completion
```

### Dedicated processing execution

Suitable for workloads requiring independent computational scheduling.

```text
Producer
    ↓
Bounded communication
    ↓
Dedicated processing component
```

### External process execution

Applicable to independently executing capabilities such as Bootstrap.

The framework must not require every component to execute through an
asynchronous task, channel or dedicated worker.

The execution mechanism should reflect the component's actual
requirements.

---

## 31. Rust Interface Design

The implementation should favor explicit and efficient Rust interfaces.

Potential mechanisms include:

- Concrete component types.
- Traits describing particular capabilities.
- Generic composition.
- Borrowed input representations.
- Owned output representations.
- Associated input and output types.
- Initialization-time factories.
- Specialized execution implementations.

Do not automatically introduce a universal component trait containing
every possible operation.

For example, a stateless normalizer does not inherently require:

- Bootstrap coordination.
- Dynamic subscription management.
- Recording.
- External process supervision.
- Asynchronous execution.

Interfaces should follow actual responsibilities.

Where static dispatch provides a measurable advantage without excessive
complexity, it should be preferred for suitable execution paths.

Dynamic dispatch may remain appropriate at construction boundaries or
where genuinely required by the extension architecture.

The final interface strategy must be established through inspection and
benchmarking.

---

## 32. Direct Component Communication

The execution-plan compiler must establish component communication
relationships before execution.

For a simple linear pipeline:

```text
Acquisition
    ↓
Normalizer
    ↓
Integrity
    ↓
Custom processor
```

Direct invocation may be sufficient.

For a more sophisticated pipeline:

```text
Acquisition A ──┐
                ├── Processing component
Acquisition B ──┘           │
                            ├── Recorder
                            └── Publisher
```

The execution plan may require bounded channels, fixed fan-in and fixed
fan-out relationships.

Communication must not require the Dynamic Live StreamRouter.

Do not introduce a general-purpose runtime message bus merely to make
components appear modular.

The framework should support modular construction without requiring
general-purpose dynamic communication.

---

## 33. Data Ownership and Allocation

Component boundaries must establish appropriate data ownership.

Potential representations include:

- Borrowed observations.
- Owned observations.
- Shared immutable observations.
- Reusable buffers.
- Fixed-size metadata.
- Bounded observation batches.

Where possible, avoid:

- Repeated JSON parsing.
- Repeated JSON serialization.
- Unnecessary payload copying.
- Unnecessary financial state copying.
- Repeated allocation of temporary collections.
- Unnecessary reference-counting operations.
- Unnecessary format conversion.

A reusable component framework must not become an abstraction layer
that introduces more overhead than the Dynamic Live infrastructure it
is intended to specialize.

However, ownership optimization must preserve memory safety and the
applicable component contracts.

Do not introduce unsafe memory access merely to reduce allocation or
dispatch overhead without a demonstrated and carefully verified
requirement.

---

## 34. Optional Component Elimination

Unused components must not be instantiated.

For example:

```text
Selected pipeline:

    Native acquisition
        ↓
    Custom processor
        ↓
    Native output
```

This pipeline must not construct:

- Financial normalizers.
- Integrity controllers.
- Financial recovery executors.
- Canonical publication state.
- Dynamic dependency management.
- StreamRouter.
- PostgreSQL recording.
- Bootstrap coordination.
```

unless the selected component contracts genuinely require those
capabilities.

Similarly, disabled instrumentation should avoid constructing
unnecessary metrics state and sampling tasks.

The compiler should distinguish:

```text
Component available

Component selected

Component required by dependency

Component instantiated

Component excluded
```

Availability must not imply execution overhead.

---

## 35. Resource Contracts

Components should establish their applicable resource requirements.

Potential resource requirements include:

- Processing workers.
- Async runtime capacity.
- Dedicated threads.
- Memory.
- Retained state.
- Queue capacity.
- Network connections.
- Exchange quota allocations.
- Disk bandwidth.
- Temporary storage.
- External service capacity.

The framework should distinguish:

- Minimum required resources.
- Configured resource limits.
- Authorized resource grants.
- Actual consumption.

A component should not independently claim unrestricted resources
merely because it has been instantiated within a Static process.

The completed Resource Manager and exchange quota infrastructure must
remain authoritative wherever applicable.

Detailed resource coordination belongs to milestone 08.

---

## 36. Instrumentation Contracts

Reusable components should expose meaningful performance observation
boundaries where appropriate.

Potential measurements include:

- Input population.
- Output population.
- Processing duration.
- Queue residence time.
- Allocation behavior.
- Retained state size.
- Backpressure.
- Throughput.
- Error population.
- Recovery duration.

Optional instrumentation must remain separable from required
financial processing.

A component should not require detailed latency histograms merely to
perform its financial operation.

Where instrumentation is disabled, avoid unnecessary:

- Clock observations.
- Histogram updates.
- Diagnostic allocations.
- Metric aggregation.
- Logging operations.
- Background sampling.

Required financial timestamps and continuity evidence remain separate
from optional performance measurements.

The component's effective instrumentation configuration should remain
inspectable by the execution environment.

---

## 37. Backpressure Contracts

A component must establish its behavior when the downstream consumer
cannot accept additional observations.

Potential outcomes include:

- Bounded waiting.
- Explicit delivery failure.
- Output suspension.
- Consumer failure.
- Financial invalidation.
- Recovery.
- Instance termination.

The behavior must remain compatible with the selected financial
contract.

For example, an integrity-dependent processing pipeline must not
silently discard required observations while continuing to advertise
authoritative financial state.

A custom diagnostic output may use a different explicit delivery
policy if it does not compromise required financial execution.

The execution-plan compiler must validate applicable communication and
backpressure compatibility.

---

## 38. Error and Failure Contracts

Components should expose meaningful failure information.

Distinguish applicable failure categories:

- Configuration failure.
- Unsupported capability.
- Initialization failure.
- Invalid input.
- Financial discontinuity.
- Recoverable operational failure.
- Terminal operational failure.
- Resource exhaustion.
- Publication failure.
- Custom computational failure.

The execution environment must understand whether a failure:

- Affects only the component.
- Invalidates its downstream output.
- Requires upstream recovery.
- Requires component reinitialization.
- Requires complete instance termination.

Static should establish these relationships during execution-plan
compilation.

Do not require dynamic dependency discovery solely to determine which
components depend on a failed component.

---

## 39. TUI Component Discovery

The unified Forge TUI should expose available building blocks through
their authoritative capability descriptions.

Conceptually:

```text
COMPONENT LIBRARY

Acquisition
    WebSocket acquisition
    Historical replay

Financial interpretation
    Trade normalization
    Depth normalization

Financial integrity
    Trade integrity
    Depth integrity

Financial transformation
    Merge
    Convert

Market information
    Open interest
    Funding rates
    Mark prices

Processing
    Spectra
    Statistical components
    User-defined components

Output
    External streaming
    Recording
```

The actual component population must reflect the implementations
available to the selected Static executable.

The TUI must not advertise unavailable or unsupported components as
selectable capabilities.

Where a capability exists but requires additional dependencies,
configuration or authorization, those requirements should be displayed.

---

## 40. Interactive Component Construction

The TUI should make sophisticated pipeline construction intuitive.

A representative workflow is:

```text
Select component
        │
        ▼
Inspect supported configuration
        │
        ▼
Configure component instance
        │
        ▼
Inspect compatible input and output contracts
        │
        ▼
Connect compatible components
        │
        ▼
Validate complete execution topology
```

Users should not need to manually understand every relationship in the
underlying TOML representation.

The TUI should facilitate:

- Component selection.
- Component duplication.
- Parameter configuration.
- Compatible connection selection.
- Required dependency discovery.
- Resource configuration.
- Validation feedback.
- Execution-plan inspection.

The TUI must not independently determine financial compatibility.

Authoritative compatibility validation belongs to the Rust
execution-plan compiler.

The TUI presents and facilitates those contracts.

---

## 41. TOML and Component Metadata

The declarative execution recipe remains the authoritative persistent
representation of component selection and configuration.

Component descriptors assist the TUI in constructing that recipe.

```text
Rust component descriptors
        │
        ▼
Forge interactive constructor
        │
        ▼
TOML execution recipe
        │
        ▼
Rust execution-plan compiler
```

Do not create a separate TUI-only execution configuration.

A recipe constructed through the TUI must remain:

- Manually editable.
- CLI-compatible.
- Version-controlled.
- Portable where dependencies permit.
- Independently executable.
- Reproducible.

The exact recipe schema belongs to milestone 02.

---

## 42. Component Inspection

Each constructed component should provide an inspectable description of
its effective execution contract.

Potential inspection information includes:

```text
Component identity

Implementation type

Effective configuration

Input relationships

Output relationships

Financial representation

Financial validation requirements

Resource allocation

Lifecycle state

Bootstrap requirements

Instrumentation configuration

Operational failures
```

Inspection must distinguish:

- Component definition.
- Configured component instance.
- Actually instantiated component.
- Operationally ready component.
- Component currently processing observations.

A component appearing in the execution recipe does not independently
establish successful construction or readiness.

Inspection should not introduce unnecessary processing into the
financial hot path.

---

## 43. Component Contract Versioning

Reusable component contracts may evolve.

The framework must establish how recipe compatibility is evaluated
when component implementations change.

Applicable concerns include:

- Configuration schema changes.
- Input contract changes.
- Output contract changes.
- Financial semantic changes.
- State representation changes.
- Initialization requirements.
- Custom component compatibility.
- Recorded output compatibility.

Do not silently reinterpret an existing financial recipe when a
component's semantics have changed incompatibly.

The implementation should preserve sufficient version and provenance
information to establish which component implementation produced a
particular result.

The exact versioning and migration mechanisms remain deferred.

---

## 44. Refactoring Existing Live Components

When Static development begins, inspect the completed Live
implementation component by component.

Classify each relevant implementation according to its reuse status.

| Classification | Required action |
|---|---|
| Directly reusable | Reuse without modification |
| Reusable with construction adapter | Add minimal Static construction integration |
| Coupled to Dynamic Live lifecycle | Separate reusable behavior from lifecycle ownership |
| Coupled to StreamRouter | Extract required delivery primitives or direct interfaces |
| Coupled to registry | Replace implicit dependencies with explicit construction inputs |
| Duplicated functionality | Consolidate where justified |
| Not applicable to Static | Do not instantiate |

Do not assume every Live module requires modification.

The objective is to establish reusable boundaries with the smallest
necessary architectural changes.

Preserve existing Dynamic Live behavior.

---

## 45. Refactoring Methodology

Where an existing component requires adaptation, follow an incremental
process.

```text
Inspect existing implementation
        │
        ▼
Identify actual component responsibility
        │
        ▼
Identify Dynamic Live-specific dependencies
        │
        ▼
Establish existing behavioral tests
        │
        ▼
Extract reusable functionality if necessary
        │
        ▼
Adapt Dynamic Live construction
        │
        ▼
Establish independent construction
        │
        ▼
Verify behavioral equivalence
        │
        ▼
Integrate with Static
```

Do not simultaneously redesign unrelated financial algorithms and
extract their component interfaces.

Keep financial correctness changes separate from construction and
ownership changes wherever practical.

This makes regressions easier to identify.

---

## 46. Static-Specific Components

Some capabilities may legitimately belong exclusively to Static.

Examples include:

- Static recipe compilation.
- Fixed execution-plan construction.
- Specialized component assembly.
- Fixed communication topology construction.
- Static instance lifecycle.
- Static-specific initialization coordination.
- Static control interface integration.

These are execution-environment responsibilities.

They may reside within the Static implementation.

The presence of Static-specific construction logic does not justify
duplicating the reusable financial components being constructed.

---

## 47. Performance Requirements

Component modularity must not unnecessarily compromise performance.

Investigate applicable costs arising from:

- Component dispatch.
- Trait object dispatch.
- Input contract adaptation.
- Allocation.
- Copying.
- Serialization.
- Queue handoffs.
- Synchronization.
- Task scheduling.
- State access.
- Instrumentation.

The framework must avoid imposing the cost of a generalized component
container on every financial observation where a specialized execution
path is available.

Construction-time complexity is acceptable when it simplifies
continuous execution.

For example:

```text
Initialization:

    Resolve implementation.
    Validate contract.
    Establish relationships.
    Construct specialized execution path.

Continuous execution:

    Process observations.
```

Actual performance advantages must be established using representative
release-mode workloads.

---

## 48. Verification Requirements

Each reusable component must have applicable verification covering its
independent behavior.

Verification should include:

- Independent construction.
- Configuration validation.
- Required dependency validation.
- Input contract validation.
- Output contract correctness.
- State ownership.
- State initialization.
- State reset behavior.
- Financial correctness.
- Failure handling.
- Backpressure.
- Resource ownership.
- Optional functionality elimination.

Components extracted from existing Live infrastructure must also
preserve their established Dynamic Live behavior.

Existing native fixtures and financial verification infrastructure
should be reused wherever applicable.

Do not establish an independent financial test population merely
because the component is now consumed by Static.

---

## 49. Composition Verification

Independent component correctness does not establish complete pipeline
correctness.

The framework must additionally verify representative component
relationships.

Examples include:

```text
Native acquisition → Custom native consumer

Native acquisition → Normalization → Publisher

Normalization → Integrity → Custom processor

Multiple acquisitions → Merge → Convert

Trades + Depth + Open interest → Custom processor

Stateful processor → Bootstrap initialization → Live execution
```

The verification must establish that:

- Compatible relationships can be constructed.
- Incompatible relationships are rejected.
- Required dependencies are present.
- Optional components remain excluded.
- Financial semantics are preserved.
- Failure propagation follows the compiled relationships.
- Execution does not require the Dynamic Live StreamRouter.

The precise composition verification matrix belongs to the final
acceptance milestone.

---

## 50. Custom Component Verification

The framework should eventually provide development facilities that
help users verify custom components.

Potential facilities include:

- Deterministic native message replay.
- Normalized observation replay.
- Synthetic financial inputs.
- Historical financial inputs.
- Component-level benchmarks.
- Configuration validation.
- Input and output contract tests.
- Lifecycle verification.
- Resource limit verification.

A custom component should be testable independently before being
introduced into a complete Static execution environment.

The framework should facilitate verification without claiming that all
user-defined financial algorithms are automatically correct.

The exact custom component development experience remains a separate
architectural discussion.

---

## 51. Implementation Tasks

When this milestone begins:

1. Inspect the completed Live implementation.
2. Identify existing reusable component boundaries.
3. Identify components coupled to Dynamic Live ownership.
4. Inventory existing financial input and output representations.
5. Establish component compatibility requirements.
6. Establish independent component construction contracts.
7. Establish component configuration and capability descriptions.
8. Establish component state and lifecycle contracts.
9. Establish optional dependency handling.
10. Establish resource requirement contracts.
11. Establish applicable instrumentation boundaries.
12. Establish component discovery and registration requirements.
13. Establish the initial custom extension architecture.
14. Extract reusable functionality where demonstrated necessary.
15. Verify Dynamic Live behavioral equivalence.
16. Establish independent component verification.
17. Document supported and deferred building blocks.
18. Prepare the required contracts for execution-plan compilation.

Do not implement the complete Static execution-plan compiler within
this milestone.

That responsibility belongs to milestone 02.

---

## 52. Acceptance Criteria

This milestone is complete when:

- Existing reusable components have been inventoried.
- Reusable functionality is distinguished from execution ownership.
- Required components can be constructed independently.
- Component dependencies are explicit.
- Component input and output contracts are established.
- Financial semantic compatibility can be evaluated.
- Multiple input and output relationships can be represented.
- Native financial channels are not restricted to trades and depth.
- Stateful component requirements can be described.
- Optional capabilities can remain uninstantiated.
- Component resource requirements can be represented.
- Component capability descriptions are available to configuration
  and orchestration infrastructure.
- Static-specific construction does not duplicate financial algorithms.
- The initial custom component integration direction is established.
- Dynamic Live behavior remains intact.
- Representative reusable components have independent verification.
- The required foundations for execution-plan compilation are present.

The final acceptance criteria must be adapted to the actual completed
MarketForge infrastructure.

---

## 53. Deferred Decisions

The following details remain intentionally unresolved:

- Exact Rust component interfaces.
- Trait hierarchy.
- Component factory representation.
- Component catalogue implementation.
- Component descriptor schema.
- Input and output contract representation.
- Generic composition strategy.
- Static and dynamic dispatch boundaries.
- Custom extension crate organization.
- Custom executable construction.
- Component configuration schema.
- State ownership representation.
- Component lifecycle interfaces.
- Resource contract representation.
- Optional instrumentation implementation.
- TUI component discovery protocol.
- Component versioning and migration mechanisms.

These decisions must be established using the completed MarketForge
implementation and measured execution requirements.

Do not introduce speculative abstractions merely to satisfy the
conceptual building block architecture.

---

## 54. Final Architectural Principle

MarketForge should provide reusable financial and infrastructure
building blocks.

Dynamic Live assembles and manages those building blocks dynamically.

Static assembles those building blocks into immutable execution
topologies.

Users should be able to extend the available component population with
their own computational functionality.

```text
MarketForge components
        +
User-defined components
        +
Declarative configuration
        +
Explicit financial contracts
        +
Execution-plan compilation
        =
Specialized Static execution environment
```

The framework must preserve a deliberate separation between modular
construction and continuous execution.

Construction may be sophisticated.

Configuration may be extensive.

The TUI should make assembly intuitive.

The execution-plan compiler should resolve the resulting complexity.

The executable should contain only the execution relationships and
component instances required by the selected workload.

Reuse financial functionality.

Make dependencies explicit.

Avoid unnecessary runtime infrastructure.

Do not instantiate unused capabilities.

Preserve financial semantics.

Keep the framework extensible.

Measure the actual cost of abstraction.

Static must remain a financial construction framework rather than
becoming another monolithic execution engine.
