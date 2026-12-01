# 08 — Stream Registry and Dependencies

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing Live stream registry,
dependency graph, demand ownership and runtime lifecycle
architecture.

It examines:

- Persistent stream definitions.
- Source and Derived stream identities.
- Dependency validation.
- Directed acyclic graphs.
- Activation policies.
- Demand ownership.
- Dependency propagation.
- Runtime generations.
- Publication authority.
- Lifecycle reconciliation.
- Dynamic graph replacement.
- Failure and retry behavior.
- Existing verification.
- Remaining implementation limitations.

No fresh compilation or test execution was performed.

---

## 2. Purpose

The stream registry provides a unified execution model for
financial streams.

A financial stream can represent either:

```text
Source
    Native exchange financial acquisition

Derived
    Financial processing of existing streams
```

For example:

```text
Binance BTCUSDT trades ────┐
                          ├── Merge
Bybit BTCUSDT trades ──────┘
                               │
                               ▼
                            Convert
```

The registry establishes:

- Which streams exist.
- Which streams depend on other streams.
- Which streams are currently required.
- Which execution generations are authoritative.
- Which streams must be activated.
- Which streams must be retired.

It does not independently execute financial computations.

---

## 3. Source Organization

The principal registry implementation resides within:

```text
engine/src/live/stream/registry/
├── graph.rs
├── demand.rs
├── reconcile.rs
├── runtime.rs
└── mod.rs
```

Persistent definition and request contracts reside within:

```text
engine/src/live/management/protocol/definitions/
├── model.rs
├── derived.rs
├── identity.rs
├── persisted.rs
├── validation.rs
└── mod.rs
```

Supporting interfaces reside within:

```text
engine/src/live/stream/request/
engine/src/live/stream/persistence/
```

Runtime consumers include:

```text
engine/src/live/application/
engine/src/live/stream/source/
engine/src/live/stream/processing/
engine/src/live/stream/router/
engine/src/live/management/service/
engine/src/live/streaming/
```

The registry is reused across the entire Live application.

---

## 4. Four Principal Registry Responsibilities

The existing implementation separates four major concepts.

```text
StreamGraph
    Persistent financial definitions and dependencies

DemandRegistry
    Current ephemeral consumer requirements

StreamRuntimeRegistry
    Current runtime lifecycle and execution authority

LifecyclePlanner
    Required activation and retirement operations
```

These are separate components.

### StreamGraph

Describes what can execute.

### DemandRegistry

Describes what is currently required.

### StreamRuntimeRegistry

Describes what is executing, starting, recovering,
stopping or failed.

### LifecyclePlanner

Determines how the current runtime population should
transition toward the required population.

This separation prevents persistent financial definitions
from becoming unnecessarily coupled to temporary runtime
conditions.

---

## 5. Persistent Stream Definitions

The principal persistent representation is:

```rust
pub struct PersistedStreamDefinition {
    pub stream_id: String,
    pub recording_stream_key: Option<i64>,
    pub definition: StreamDefinition,
    pub desired: DesiredStreamState,
    pub revision: i64,
}
```

This representation combines:

- Persistent stream identity.
- Optional registered recording identity.
- Financial definition.
- Desired activation state.
- Persistent definition revision.

The persistent definition does not contain the current
running financial processor or exchange connection.

Those are transient runtime owners.

---

## 6. Source And Derived Definitions

The current definition model is:

```rust
pub enum StreamDefinition {
    Source(CreateSourceStreamRequest),
    Derived(CreateDerivedStreamRequest),
}
```

### Source

A Source obtains native financial observations.

Its definition contains applicable:

```text
Exchange

Instrument identity

Native symbol

Market category

Instrument classification

Financial quantity denomination

Contract specifications

Financial channel
```

### Derived

A Derived stream processes existing financial streams.

Its definition contains applicable:

```text
Operation

Input streams

Reference streams

Ordering configuration

Conversion configuration
```

Both Source and Derived streams participate in the
same persistent graph and runtime lifecycle.

---

## 7. Stream Identity

Each stream has an authoritative logical identifier.

For example:

```text
binance-btcusdt-trades

bybit-btcusdt-trades

btc-usdt-merged-trades

btc-usd-converted-trades
```

These identifiers are illustrative.

The actual Source registration and management
implementation remains responsible for constructing
the authoritative identity.

The graph validates applicable:

- Nonempty stream identity.
- Maximum identity size.
- Absence of control characters.
- Absence of surrounding whitespace.
- Positive persistent revision.
- Unique definition identity.

The maximum graph-level stream identity size is:

```text
4096 bytes
```

For Derived definitions, the declared request name must
agree with the persistent stream identity.

---

## 8. Source Recording Identity

The persistent model contains:

```rust
recording_stream_key: Option<i64>
```

The graph requires Source definitions to contain a
registered recording-stream key.

Derived definitions must not contain that Source
recording identity.

The Source builder subsequently requires the registered
key to be positive.

This establishes an important existing distinction:

```text
Persistent logical stream ID

Registered PostgreSQL Source key

Runtime execution generation
```

These identities serve different responsibilities.

The presence of a registered Source key does not establish
that automatic financial recording is operational.

---

## 9. Derived Stream Request

The current Derived request representation contains:

```rust
pub struct CreateDerivedStreamRequest {
    pub name: String,
    pub operation: DerivedOperation,
    pub inputs: Vec<String>,
    pub reference_inputs: Vec<String>,
    pub conversion: Option<ConversionSettings>,
    pub ordering: Option<MergeOrdering>,
    pub max_lateness_ns: Option<u64>,
    pub target_quote_asset: Option<String>,
}
```

The currently supported operations are:

```text
Merge

Convert
```

The model is not yet a generic arbitrary financial
processor-definition interface.

Future operations may require additional typed
definition contracts.

However, they can potentially reuse the existing
dependency and lifecycle infrastructure.

---

## 10. Input Roles

The current Derived architecture already distinguishes
different dependency roles.

```rust
pub enum InputRole {
    Data,
    Reference,
}
```

### Data input

Provides the principal financial observations processed
by the operation.

### Reference input

Provides supporting financial information.

For example:

```text
ETHBTC trades
      │
      ▼
Convert ETHBTC to USDT
      ▲
      │
BTCUSDT reference trades
```

The ETHBTC stream is a data input.

The BTCUSDT stream provides the conversion reference.

Both are runtime dependencies.

However, reference observations are not automatically
members of the converted financial output population.

---

## 11. Ordered Input Specifications

The existing request model exposes:

```rust
ProcessingInputSpec
```

with:

```rust
pub struct ProcessingInputSpec {
    pub stream_id: String,
    pub position: usize,
    pub role: InputRole,
}
```

The `input_specs()` method constructs the complete
ordered input population.

It places:

```text
Data inputs first.

Reference inputs second.
```

Each receives its corresponding position.

Input ordering is significant.

For example, Merge can use declared input positions
as part of its deterministic ordering contract.

The graph must preserve that declared order rather than
arbitrarily sorting the input identifiers.

---

## 12. Persistent Dependency Rows

The graph restores dependency edges from:

```rust
pub struct StreamDependency {
    pub derived_stream_id: String,
    pub input_stream_id: String,
    pub input_position: i32,
}
```

For example:

```text
Derived:
    btc-merged-trades

Dependency 0:
    binance-btc-trades

Dependency 1:
    bybit-btc-trades
```

The persisted dependency rows must agree with the
corresponding Derived request.

The graph validates both:

```text
Declared dependencies

Persisted ordered dependency rows
```

An inconsistent persistence representation is rejected
rather than silently choosing one representation as
authoritative.

The detailed PostgreSQL storage contract will be
examined in Document 12.

---

## 13. StreamGraph

The immutable dependency graph is:

```rust
StreamGraph
```

Relevant implementation:

```text
stream/registry/graph.rs
```

Its internal representation contains:

```rust
definitions:
    BTreeMap<String, PersistedStreamDefinition>

dependencies:
    BTreeMap<String, Vec<String>>

dependents:
    BTreeMap<String, BTreeSet<String>>
```

The graph stores both forward and reverse dependency
relationships.

### Forward dependencies

Identify the streams required by an operation.

### Reverse dependencies

Identify the operations depending on a particular
stream.

For example:

```text
Merge A requires Source X.

Source X is required by Merge A.
```

These relationships support both activation and
retirement planning.

---

## 14. Graph Edge Direction

The existing graph represents edges from a Derived
stream toward its required inputs.

Conceptually:

```text
Convert
   │
   ├── Merge
   │     ├── Source A
   │     └── Source B
   │
   └── Reference Source C
```

The arrow direction describes dependency requirements.

Financial publication flows in the opposite direction:

```text
Source A ────┐
             ├── Merge ─── Convert
Source B ────┘                ▲
                              │
                      Reference Source C
```

Do not confuse graph dependency direction with the
direction of financial event delivery.

---

## 15. Graph Restoration

The graph is constructed using:

```rust
StreamGraph::restore(definitions, dependencies)
```

The restoration process performs applicable:

```text
Validate definitions
        ↓
Validate persistent identities
        ↓
Reject duplicate streams
        ↓
Validate dependency endpoints
        ↓
Validate dependency positions
        ↓
Validate Source/Derived relationships
        ↓
Compare persisted edges with declared inputs
        ↓
Construct reverse dependency inventory
        ↓
Validate acyclic graph
        ↓
Return immutable graph
```

Graph restoration does not start any financial
execution instances.

This separation allows the complete declared financial
workload to be validated before establishing runtime
ownership.

---

## 16. Dependency Validation

The current graph rejects applicable:

- References to unknown streams.
- Dependencies owned by Source definitions.
- Self-dependencies.
- Negative dependency positions.
- Duplicate dependency positions.
- Missing required dependency rows.
- Nonconsecutive dependency positions.
- Dependency order disagreement.
- Inconsistent Derived identity.

For example:

```text
Declared:

Merge inputs:
    [Source A, Source B]

Persisted edges:
    position 0 = Source B
    position 1 = Source A
```

The graph rejects the disagreement.

The implementation does not silently reinterpret the
declared processing input order.

---

## 17. Directed Acyclic Graph

The current architecture requires a directed acyclic
graph, commonly abbreviated DAG.

A valid example:

```text
Source A ───┐
            ├── Merge ─── Convert
Source B ───┘
```

An invalid example:

```text
Merge A
   ↓
Merge B
   ↓
Merge A
```

The graph validates acyclicity using a depth-first
traversal with separate visiting and completed
populations.

Encountering an already visiting node establishes
a dependency cycle.

The graph is rejected.

This is essential for:

- Dependency resolution.
- Activation ordering.
- Retirement ordering.
- Processing ownership.
- Resource planning.

The current architecture does not support cyclic
financial processing graphs.

---

## 18. Structural Versus Financial Compatibility

A structurally valid graph is not necessarily a
financially executable graph.

For example:

```text
Source A
   ↓
Convert A
   ↓
Convert B
```

This graph may be structurally acyclic.

However, the actual conversion implementation may
reject an already-valued financial input.

Similarly:

```text
Merge
├── Source A
└── Unknown financial representation
```

requires more than structural edge validation.

The existing application therefore performs additional
processing preflight.

Conceptually:

```text
Definition validation
          ↓
Graph validation
          ↓
Operation-specific financial preflight
          ↓
Runtime resource validation
          ↓
Execution
```

The StreamGraph should not independently implement
every financial operation's compatibility rules.

Those belong to the applicable operation contracts.

---

## 19. Current Operation Validation

The existing Merge definition validation requires:

- At least two data inputs.
- A declared ordering policy.
- No reference-only inputs.
- No target quote currency.
- No Convert configuration.

Arrival-order Merge rejects an explicit lateness
parameter.

Event-time Merge requires positive lateness.

The existing Convert definition validation requires:

- Exactly one principal data input.
- A target quote asset.
- No Merge ordering declaration.
- No Merge-specific lateness parameter.

Conversion-specific settings provide their own
lateness and reference-state constraints.

Both operations reject duplicate input identifiers.

This prevents directly binding the same stream twice
within one request.

---

## 20. Definition And Runtime Lateness Mismatch

The existing Merge request accepts:

```rust
max_lateness_ns: Option<u64>
```

The structural validator requires a positive value
for event-time Merge.

However, the processing runtime converts the selected
lateness into:

```rust
i64
```

An otherwise structurally valid value exceeding the
signed timestamp representation is rejected later
during processing preflight.

### Consequence

The request model permits values outside the actual
runtime-supported representation.

This is a confirmed validation-layer inconsistency.

### Recommended correction

Align the Derived request validation with the actual
financial timestamp and processing range.

Reject unsupported values at the appropriate
definition-validation boundary.

The existing processing preflight remains a useful
defensive validation layer.

---

## 21. Original Financial Source Resolution

The graph exposes:

```rust
data_sources(stream)
```

This resolves the original Source population supplying
the requested stream's principal financial data.

For example:

```text
Convert A
   ↓
Merge B
   ├── Source X
   └── Source Y
```

The original data Source population is:

```text
Source X

Source Y
```

The implementation uses a set of original Source
identifiers.

It traverses principal data inputs while excluding
reference-only conversion dependencies.

### Architectural use

This is useful for applicable:

- Original financial provenance.
- Processing fan-in limits.
- Depth initialization requirements.
- Internal baseline requests.
- Financial integrity observation scope.

Reference dependencies remain part of the complete
activation graph even when excluded from the principal
financial data Source population.

---

## 22. Confirmed Limitation: Overlapping Data Paths

The graph can contain different dependency paths that
reach the same original Source.

For example:

```text
Source A ───────────┐
                    │
                    ▼
                  Merge B
                    ▲
                    │
Source A ─── Merge C┘
```

Assume Merge C also consumes another valid Source.

The graph can remain structurally valid.

Its direct input identifiers are different:

```text
Source A

Merge C
```

However, both inputs can provide observations originating
from Source A.

The existing `data_sources()` method returns a set.

Consequently, it identifies Source A only once in
the original Source inventory.

This does not establish that its financial observations
reach Merge B only once.

### Current preflight behavior

The inspected processing preflight checks:

```text
Immediate dependency fan-in

Unique original Source fan-in

Operation-specific compatibility
```

It does not independently reject every overlapping
principal financial data path into Merge.

### Potential consequence

A native execution can reach the same downstream
financial operation through multiple paths.

This may cause:

- Repeated financial events.
- Conflicting order-book transitions.
- Ordering-frontier violations.
- Artificial volume inflation.
- Processing failure.

The exact behavior depends on the applicable operation.

No actual duplicate downstream financial population
was produced during this source inspection.

---

## 23. Recommended Overlap Policy

Shared dependencies are desirable.

Overlapping financial membership inside one operation
is a different concern.

### Valid sharing

```text
Source A ─── Merge B ─── Consumer 1
     │
     └────── Merge C ─── Consumer 2
```

The Source is intentionally reused by independent
financial consumers.

### Potentially invalid overlap

```text
Source A ───────────────┐
                        ├── Merge B
Source A ─── Merge C ───┘
```

The same financial population may enter one Merge
through multiple paths.

### Recommended initial policy

Reject overlapping original data Source populations
between the immediate inputs of one Merge unless the
operation explicitly supports the corresponding
financial semantics.

This should be operation-specific validation.

Do not prohibit ordinary shared dependencies throughout
the complete graph.

The recommendation does not introduce a new graph
architecture.

---

## 24. Desired Stream State

The existing persistent desired-state model is:

```rust
pub struct DesiredStreamState {
    pub enabled: bool,
    pub activation_policy: ActivationPolicy,
}
```

The default desired state is:

```rust
DesiredStreamState {
    enabled: true,
    activation_policy: ActivationPolicy::OnDemand,
}
```

Two distinct decisions are represented.

### Enabled

Whether the definition is permitted to participate
in execution.

### Activation policy

Under which demand conditions an enabled definition
should execute.

A stream can be enabled without currently running.

---

## 25. Activation Policies

The current activation policy is:

```rust
pub enum ActivationPolicy {
    OnDemand,
    AlwaysOn,
}
```

### AlwaysOn

An enabled AlwaysOn stream becomes a persistent
activation root.

It does not require an external consumer to establish
its execution requirement.

### OnDemand

An enabled OnDemand stream executes when required by
an applicable consumer or dependent stream.

Without applicable demand, it can remain stopped.

### Disabled

A disabled definition cannot become an ordinary
required execution member.

A disabled AlwaysOn definition does not become an
activation root merely because its activation policy
remains AlwaysOn.

---

## 26. AlwaysOn Source Example

Consider:

```text
BTCUSDT trade Source

Enabled:
    true

Activation:
    AlwaysOn
```

The Source remains required independently of ordinary
external subscriptions.

Conceptually:

```text
Application starts
        ↓
Restore persistent definition
        ↓
AlwaysOn establishes required execution
        ↓
Activate Source
```

A downstream consumer can attach or detach without
independently removing the Source's persistent
activation requirement.

This is useful for continuously required financial
inputs.

However, AlwaysOn does not independently establish
automatic PostgreSQL recording.

Recording remains a separate incomplete subsystem.

---

## 27. OnDemand Source Example

Consider:

```text
BTCUSDT depth Source

Enabled:
    true

Activation:
    OnDemand
```

Without a consumer:

```text
Source required:
    No

Runtime:
    Stopped
```

An external application subscribes:

```text
Consumer establishes demand
         ↓
Source becomes required
         ↓
Lifecycle planner requests activation
         ↓
Source initializes authoritative book
```

When the consumer releases its demand, the Source can
become unnecessary.

The application then coordinates its retirement.

This avoids maintaining every declared financial Source
as a permanently active exchange subscription.

---

## 28. Derived Activation

A Derived stream can itself be an activation root.

For example:

```text
Merge BTC trades

Activation:
    AlwaysOn
```

Its required input Sources may all use OnDemand.

```text
AlwaysOn Merge
      │
      ├── OnDemand Source A
      └── OnDemand Source B
```

The graph resolves the Derived operation's required
dependency closure.

Sources A and B therefore become required even though
they have no independent AlwaysOn policy.

This is a fundamental existing architectural property.

Financial processors do not need to manually start their
upstream Sources.

---

## 29. Dependency Closure

The graph exposes:

```rust
required_streams(ephemeral_demand)
```

The calculation begins with:

```text
Enabled AlwaysOn definitions

Current independent ephemeral demand
```

These form the activation roots.

The implementation recursively follows required input
dependencies.

For example:

```text
Requested:

Convert C

Graph:

Convert C
   ├── Merge B
   │     ├── Source X
   │     └── Source Y
   └── Reference Source Z
```

The resulting required population includes:

```text
Convert C

Merge B

Source X

Source Y

Reference Source Z
```

The required population is a set.

Shared dependencies are included once regardless of
the number of consumers requiring them.

---

## 30. Disabled Required Dependencies

Suppose:

```text
Merge A
├── Source X — Enabled
└── Source Y — Disabled
```

Demanding Merge A requires both Sources.

The graph rejects the required dependency closure
because Source Y is disabled.

It does not silently omit Source Y and execute Merge A
with a different financial input population.

This is an important financial correctness decision.

### Structural qualification

A definition graph can retain an inactive Derived
definition referencing a disabled Source.

The graph restoration operation validates structure.

The required-stream resolution operation validates
whether an actually demanded dependency population
is enabled.

These are distinct stages.

---

## 31. DemandRegistry

Temporary execution requirements are owned by:

```rust
DemandRegistry
```

Relevant implementation:

```text
stream/registry/demand.rs
```

Its state contains:

```rust
revision: u64

owners:
    BTreeMap<DemandOwner, String>
```

Each demand owner is associated with one target
logical stream.

The demand registry does not own:

- Exchange sockets.
- Running Source instances.
- Financial processor tasks.
- Persistent definitions.
- PostgreSQL transactions.

It records temporary runtime requirements.

The graph determines their complete dependency
consequences.

---

## 32. Demand Owner Types

The current demand owner model is:

```rust
pub enum DemandOwner {
    Processing {
        stream_id: String,
        generation: u64,
        input_position: usize,
    },

    Unix {
        connection_id: String,
        subscription_id: String,
    },

    Direct {
        consumer_id: String,
        subscription_id: String,
    },

    Manual {
        session_id: String,
    },

    Recording {
        recorder_id: String,
    },
}
```

Each variant identifies a different ownership domain.

| Owner | Purpose |
|---|---|
| Processing | Internal processor input ownership |
| Unix | External Unix streaming subscription |
| Direct | Direct in-process consumer |
| Manual | Explicit administrative demand |
| Recording | Recording-related demand identity |

The Recording variant exists.

The actual automatic recording runtime integration
remains incomplete.

---

## 33. Exact Demand Ownership

Demand is not represented merely as:

```text
Stream has three consumers.
```

Instead, the registry retains the actual consumer
ownership identities.

For example:

```text
Source X

Owners:
    Unix connection 1 / subscription 4
    Unix connection 1 / subscription 5
    Direct consumer A / subscription 1
```

Releasing one subscription must not release the
other owners.

The owner identity includes the corresponding
subscription or session identity.

This is important for multiplexed external
streaming connections.

Closing one subscription does not necessarily
remove the remaining demand on that connection.

---

## 34. Demand Acquisition

The existing registry exposes:

```rust
acquire(graph, owner, stream_id)
```

The operation performs:

```text
Validate owner capacity
         ↓
Reject duplicate owner
         ↓
Construct proposed ownership population
         ↓
Resolve required dependency closure
         ↓
Validate resulting demand
         ↓
Advance demand revision
         ↓
Commit ownership
```

The existing implementation clones its owner map to
construct the proposed state.

A failed dependency resolution does not partially
modify the authoritative ownership population.

For example:

```text
New consumer requests a Derived stream.

One required input is disabled.
```

The demand acquisition fails without intentionally
committing the incompatible owner.

---

## 35. Demand Release

The existing release interface is:

```rust
release(graph, owner, stream_id)
```

The caller must identify the corresponding owner
and its actual target stream.

The implementation rejects:

- Unknown owners.
- Owners associated with another target stream.

It constructs the proposed ownership population and
resolves its resulting required graph before
commitment.

This prevents accidentally releasing an unrelated
consumer's requirement.

For example:

```text
Consumer A requires Source X.

Consumer B requires Source X.

Release Consumer A.
```

Consumer B remains authoritative.

Source X remains required.

---

## 36. Demand Revision

The registry maintains a monotonically advancing
revision for ordinary successful demand mutations.

For example:

```text
Revision 10:
    Consumer A owns demand.

Revision 11:
    Consumer B acquires demand.

Revision 12:
    Consumer A releases demand.
```

The revision identifies changes to the temporary
ownership population.

It does not identify changes to persistent definitions.

It is also not a runtime execution generation.

The management infrastructure can use the demand
revision when validating reviewed administrative
operations.

An operation based on obsolete demand observations
can be rejected before applying a conflicting
graph transition.

---

## 37. Internal Processing Demand

The existing registry makes an important distinction
for:

```rust
DemandOwner::Processing
```

Internal processing ownership is not an independent
activation root.

The required-stream resolver explicitly excludes
Processing owners from the independent ephemeral
demand-root population.

The graph itself already resolves the upstream
dependencies of every required Derived stream.

### Why this matters

Consider:

```text
OnDemand Merge
      ↓
Internal subscription to Source X
```

An external consumer activates Merge.

Merge's internal subscription requires Source X.

Later, the external consumer disconnects.

If the internal processing subscription were an
independent permanent demand root, the graph could
retain unnecessary upstream execution after the
original consumer disappeared.

The existing design prevents this form of
self-sustaining internal demand.

---

## 38. Processing Owner Validation Boundary

The DemandRegistry itself excludes Processing owners
when resolving activation roots.

Consequently, the low-level registry does not
independently validate a Processing owner's target
through the same root-resolution path as a Unix
or Direct owner.

The normal Router subscription path separately
validates that the requested target exists and
is enabled.

The processing infrastructure constructs its
internal subscriptions from the validated graph.

### Architectural significance

Processing demand is safe only when its corresponding
processor and Router ownership boundaries are respected.

The low-level DemandRegistry should not independently
be interpreted as a complete processing-subscription
authorization mechanism.

Future internal operation families must preserve this
boundary.

A targeted defensive validation review is appropriate.

---

## 39. Shared Dependency Ownership

Consider two independently demanded Derived streams.

```text
Consumer 1
    ↓
Merge A
    ├── Source X
    └── Source Y

Consumer 2
    ↓
Merge B
    ├── Source X
    └── Source Z
```

The required population contains:

```text
Merge A

Merge B

Source X

Source Y

Source Z
```

Source X appears once.

When Consumer 1 disconnects:

```text
Merge A:
    No longer required.

Source Y:
    No longer required, assuming no other demand.

Source X:
    Still required by Merge B.

Merge B:
    Still required.

Source Z:
    Still required.
```

The graph resolves this behavior through dependency
closure rather than manually maintained transitive
reference counters.

This is already a strong architectural foundation
for shared financial workloads.

---

## 40. Demand Counts Versus Required Streams

The existing registry exposes direct owner counts.

However:

```text
Direct demand owners
```

and:

```text
Required financial streams
```

are different observations.

For example:

```text
Source X

Direct external consumers:
    0

Required by three active Derived streams:
    Yes
```

Source X can remain required despite having no direct
external consumer.

The registry's owner count does not independently
represent the number of transitive dependent operations.

It also does not include an AlwaysOn policy as an
ordinary ephemeral demand owner.

The management UI must distinguish these concepts.

---

## 41. Demand Resource Limits

The current DemandRegistry enforces a maximum
ownership population of:

```text
65536 owners
```

The Router and management interfaces impose additional
capacity limits on their corresponding consumer
populations.

The general application also limits the number of
declared stream definitions.

Current default:

```text
256 definitions
```

Current permitted application definition capacity:

```text
Up to 1024 definitions
```

These are different resource scopes.

An owner-count limit does not independently establish
a maximum retained financial workload size.

### Performance consideration

Demand acquisition and release clone the owner map
and recompute the required graph closure.

This provides straightforward transactional mutation
semantics.

However, large owner populations and rapid subscription
churn may increase mutation cost and synchronization
contention.

No actual performance bottleneck was demonstrated.

Representative workloads should determine whether
optimization is justified.

---

## 42. StreamRuntimeRegistry

The current runtime lifecycle authority is:

```rust
StreamRuntimeRegistry
```

Relevant implementation:

```text
stream/registry/runtime.rs
```

It retains applicable:

```text
Current stream runtime statuses

Current publication authorities

Deleted stream generation history

Runtime metrics

Runtime change notifications
```

The runtime registry is initialized from the validated
persistent graph.

Every restored definition initially enters:

```text
Stopped

Runtime generation 0
```

The previous daemon's running state is not blindly
restored as current execution authority.

The new application must establish its own runtime
ownership.

---

## 43. Runtime Lifecycle States

The existing lifecycle model is:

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

| State | Meaning |
|---|---|
| Stopped | No ordinary active runtime ownership |
| Starting | Runtime activation is in progress |
| Running | Required readiness has been established |
| Recovering | Financial or operational readiness requires restoration |
| Degraded | Execution remains impaired or blocked |
| Stopping | Coordinated retirement is in progress |
| Failed | Current execution encountered a terminal failure |

The states describe runtime execution.

They do not directly modify the persisted activation
policy.

A failed AlwaysOn Source remains configured as
AlwaysOn unless an authorized definition change
modifies that policy.

---

## 44. Runtime Occupancy

The current lifecycle helper is:

```rust
occupies_runtime()
```

It returns true for every lifecycle state except:

```text
Stopped
```

This includes:

```text
Failed
```

The inclusion of Failed is intentional.

Consider:

```text
Source is required by AlwaysOn.

Source fails due to invalid native configuration.
```

If Failed were automatically treated as an ordinary
unoccupied state, the reconciliation loop could
continuously restart it.

The existing planner instead retains Failed as an
occupied lifecycle condition.

An explicit retry or another authorized lifecycle
transition is required.

---

## 45. Runtime Generation

The runtime generation representation is:

```rust
RuntimeGeneration(u64)
```

It identifies one registry-owned lifecycle operation
generation.

For example:

```text
Initial state:
    Generation 0
    Stopped

Begin start:
    Generation 1
    Starting

Mark ready:
    Generation 1
    Running

Begin stop:
    Generation 2
    Stopping

Complete stop:
    Generation 2
    Stopped

Begin replacement:
    Generation 3
    Starting
```

The counter advances on applicable start and stop
operations.

This allows a retirement operation to invalidate
completion notifications belonging to the previous
execution generation.

---

## 46. Runtime Generation Is Not Financial Identity

The registry generation is distinct from:

```text
Native trade ID

Native depth sequence

Physical connection generation

Source integrity epoch

Book generation

Router publication position

Durable PostgreSQL recording epoch
```

For example, a physical WebSocket reconnect can occur
within the same Source runtime generation.

The Source integrity epoch may advance while the
registry-owned execution generation remains unchanged.

The future recording implementation must not use the
runtime registry generation as an independently durable
financial identity.

---

## 47. Runtime Startup Transition

The registry exposes:

```rust
begin_start(stream_id)
```

The operation permits applicable startup from:

```text
Stopped

Failed
```

It rejects incompatible lifecycle transitions.

A successful start:

- Advances the runtime generation.
- Establishes Starting state.
- Clears previous ordinary error state.
- Creates current publication authority.
- Revokes obsolete publication authority.
- Updates lifecycle metrics.
- Notifies the corresponding runtime observers.

Starting does not independently establish Running.

The applicable Source or Derived owner must establish
its actual readiness.

---

## 48. Runtime Readiness Transitions

The registry supports applicable:

```rust
mark_running(...)

mark_recovering(...)

mark_degraded(...)
```

Every transition carries its runtime generation.

For example:

```text
Source generation 3 becomes Ready.

Runtime registry receives:

mark_running(source, generation 3)
```

The transition is accepted only when the generation
and lifecycle state are compatible.

A delayed readiness notification from an older
generation must not mark its replacement Running.

The registry does not independently calculate
financial Source or processor readiness.

Those responsibilities remain with their respective
runtime owners.

---

## 49. Runtime Publication Authority

A particularly important existing mechanism is:

```rust
RuntimePublicationAuthority
```

This represents revocable permission to publish
financial observations for a specific stream
execution generation.

It retains applicable:

```text
Stream identity

Persisted definition snapshot

Runtime generation

Current authority state

Producer claim state

Revocation notification
```

The authority is created by the runtime registry.

It is subsequently used by the Router when attaching
the corresponding producer.

This prevents arbitrary financial producers from
claiming a stream identity without runtime
authorization.

---

## 50. Single Producer Claim

The publication authority contains an atomic claim
mechanism.

It permits one Router producer claim for a particular
runtime authority.

Conceptually:

```text
Runtime generation 5
          ↓
Publication authority
          ↓
One authorized producer binding
```

A second competing producer cannot independently
claim the same authority.

The implementation shares the claim state across
clones of the authority.

This protects against duplicate producer attachment,
including attachment attempts through different
Router instances using the same authority.

The appropriate producer replacement must participate
in the runtime lifecycle.

---

## 51. Authority Revocation

The runtime registry revokes publication authority
when applicable execution authority is terminated.

For example:

```text
Source generation 5
        ↓
Begin coordinated retirement
        ↓
Revoke generation 5 publication authority
        ↓
Prevent additional ordinary publication
```

The revocation state is synchronized with applicable
Router admission and delivery operations.

The authority also exposes a revocation notification
mechanism.

This allows downstream infrastructure to observe
that the producer is no longer authoritative.

The Router must independently enforce the revocable
authority at its relevant publication boundaries.

The detailed Router enforcement will be examined
in Document 09.

---

## 52. Runtime Stop Transition

The registry exposes:

```rust
begin_stop(stream_id)
```

The operation:

- Validates the current lifecycle.
- Advances the runtime generation.
- Establishes Stopping state.
- Revokes previous publication authority.
- Updates runtime observations.

The stopping generation identifies the authorized
retirement operation.

The runtime owner subsequently acknowledges completion
through:

```rust
mark_stopped(stream_id, generation)
```

The new stopping generation prevents an obsolete
startup or failure notification from overriding
the current retirement state.

---

## 53. Failure Handling

The runtime registry exposes:

```rust
mark_failed(stream_id, generation, reason)
```

The operation:

- Validates the corresponding generation.
- Establishes Failed state.
- Retains a diagnostic reason.
- Revokes publication authority.
- Updates applicable failure metrics.

Failure diagnostics are bounded.

The inspected implementation limits the retained
error string to 4096 bytes and records whether
truncation occurred.

An obsolete generation's failure cannot modify
a newer runtime generation.

### Important distinction

The registry records lifecycle failure.

It does not independently terminate or join the
corresponding operating-system thread or Tokio task.

The Source supervisor or ProcessingService remains
responsible for actual cleanup.

---

## 54. Runtime Change Notifications

The registry exposes a watch-based change
notification mechanism.

These notifications allow runtime consumers to
observe that registry state changed.

They are not a durable lifecycle event log.

For example:

```text
Starting
    ↓
Recovering
    ↓
Running
```

An observer may receive the latest state without
independently retaining every intermediate
transition.

This is appropriate for current status observation.

Complete operational incident history requires
its own evidence contract.

---

## 55. LifecyclePlanner

The lifecycle planner is:

```rust
LifecyclePlanner
```

Relevant implementation:

```text
stream/registry/reconcile.rs
```

It receives:

```text
Validated StreamGraph

Current DemandRegistry

Current occupied runtime population
```

It calculates:

```rust
pub struct ReconcilePlan {
    pub stop: Vec<String>,
    pub start: Vec<String>,
    pub target: BTreeSet<String>,
}
```

The planner does not directly mutate financial
execution state.

It produces a proposed transition population.

The application executes and validates the
corresponding lifecycle operations.

---

## 56. Required Versus Occupied Population

The planner conceptually calculates:

```text
Required = dependency closure of current demand

Occupied = current non-Stopped runtime population
```

Then:

```text
Start = Required minus Occupied

Stop = Occupied minus Required
```

For example:

```text
Required:
    A, B, C, D

Occupied:
    A, B, E
```

The proposed transition is:

```text
Start:
    C, D

Stop:
    E

Target:
    A, B, C, D
```

The actual ordering of start and stop operations is
established by dependency relationships.

---

## 57. Dependency-Aware Startup Ordering

The abstract lifecycle planner orders startup
dependencies before dependents.

For example:

```text
Source A
    ↓
Merge B
    ↓
Convert C
```

The abstract start order is:

```text
Source A

Merge B

Convert C
```

This establishes the dependency relationship.

However, the current application introduces an
additional practical preparation requirement.

A downstream consumer may need to be registered
before its upstream Source begins emitting the
initial financial population.

The actual application orchestration therefore
does not simply execute the abstract start list
without considering preparation boundaries.

---

## 58. Actual Cold Graph Activation

The current application attempts to prepare
required Derived processing associations before
activating cold Sources.

Conceptually:

```text
Demand established
       ↓
Resolve required graph
       ↓
Prepare downstream Derived associations
       ↓
Register their input subscriptions
       ↓
Activate cold Sources
       ↓
Receive initial financial publications
       ↓
Establish downstream readiness
```

The application iterates the Derived portion of
the start plan in reverse order for applicable
preparation.

It waits for the required preparation conditions
before scheduling Source startup.

### Architectural importance

There is a distinction between:

```text
Prepare consumer

Activate producer

Establish consumer readiness
```

Preparing a consumer before activating its upstream
Source does not mean the consumer is financially
ready before the Source.

The downstream associations are established so that
they can receive the appropriate initialization
observations.

---

## 59. Dependency-Aware Retirement

The lifecycle planner orders retirement from
dependents toward dependencies.

Consider:

```text
Source A
    ↓
Merge B
    ↓
Convert C
```

The retirement order is:

```text
Convert C

Merge B

Source A
```

This prevents retiring a required upstream financial
execution while its dependent operation still owns
ordinary processing work.

The application performs actual retirement through
the corresponding Source or Derived runtime owner.

The planner itself does not establish completed
cleanup.

---

## 60. Shared Dependency Retirement

Consider:

```text
Source A ─── Merge B ─── Consumer 1
     │
     └────── Merge C ─── Consumer 2
```

Consumer 1 releases demand.

The required graph still contains Source A because
Consumer 2 requires Merge C.

The planner can retire Merge B without retiring
Source A.

This is a significant architectural property for
future large financial processing graphs.

However, the underlying physical WebSocket manager
can still recycle a shared physical connection
when subscription membership changes.

Logical dependency preservation and uninterrupted
physical acquisition are separate guarantees.

The previously identified WebSocket subscription
reconciliation limitation remains relevant.

---

## 61. Failed Stream Reconciliation

A required Failed stream remains part of the
occupied lifecycle population.

Consequently:

```text
Required:
    Yes

Lifecycle:
    Failed

Automatic ordinary restart:
    Not requested
```

This is intentional.

The architecture avoids an uncontrolled retry loop.

The application exposes an explicit retry operation
that can retire the affected execution scope before
normal reconciliation starts replacement generations.

A complete future automatic retry policy would need
to distinguish transient and deterministic failures.

---

## 62. Explicit Retry Scope

The current application resolves the affected
downstream dependent population for a requested
stream retry.

For example:

```text
Source A fails.

Dependent Merge B consumes Source A.

Dependent Convert C consumes Merge B.
```

The affected retry scope can include:

```text
Source A

Merge B

Convert C
```

The application determines dependency-aware
retirement order.

It retires the applicable execution population.

The ordinary demand reconciliation then establishes
replacement runtime generations where still required.

This is more than simply restarting one isolated
task without considering its dependent financial
state.

---

## 63. Application Reconciliation

The application coordinates runtime lifecycle through
its existing asynchronous event loop.

Relevant implementation:

```text
engine/src/live/application/runtime.rs
```

The current default reconciliation interval is:

```text
25 milliseconds
```

The application periodically:

- Reaps finished Source tasks.
- Observes Source readiness.
- Applies initial readiness deadlines.
- Collects runtime lifecycle status.
- Resolves the required lifecycle plan.
- Schedules applicable retirement.
- Prepares Derived processing associations.
- Schedules required Source startup.

The runtime also tracks currently busy stream identities
and outstanding lifecycle operations.

This prevents ordinary overlapping operations from
being scheduled against the same affected stream.

---

## 64. Lifecycle Operation Capacity

The application establishes limits for concurrent
lifecycle operations.

Current defaults include:

```text
Maximum definitions:
    256

Maximum lifecycle operations:
    260

Concurrent Source startup operations:
    4
```

These limits constrain application-level lifecycle
coordination.

They do not independently establish complete
financial workload resource admission.

For example, four Source attachment operations may
complete while many previously attached Sources
remain in snapshot synchronization.

The future global Resource Manager must account
for the complete active workload rather than only
the number of current lifecycle operations.

---

## 65. Runtime Graph Replacement

The current architecture supports replacing the
validated graph during runtime.

This is already integrated with the management
infrastructure.

A graph replacement can result from applicable:

- Source definition creation.
- Derived definition creation.
- Derived definition modification.
- Desired-state modification.
- Definition deletion.
- Other supported administrative transitions.

The graph itself remains immutable.

The application installs a replacement graph rather
than arbitrarily mutating dependency edges inside
existing processor ownership.

---

## 66. Graph Revision

The Router maintains a graph revision.

This revision identifies the currently installed
runtime graph.

It differs from:

```text
Persistent definition revision

Demand revision

Runtime generation
```

For example:

```text
Persistent definition revision:
    Version of one financial definition.

Graph revision:
    Installed graph version.

Demand revision:
    Current temporary ownership version.

Runtime generation:
    Current lifecycle operation authority.
```

The management infrastructure uses these distinctions
when validating reviewed operations.

An administrative plan can become obsolete because
the graph or relevant demand changed after planning.

---

## 67. Graph Change Reservation

The existing Router supports reserving an affected
graph transition population.

Relevant implementation:

```text
stream/router/facade.rs
```

The reservation validates applicable:

- Expected graph revision.
- Expected demand revision where supplied.
- Conflicting existing transition reservations.

It marks the affected stream identities as blocked
for applicable new admission.

This prevents new subscriptions or conflicting
transitions from entering the reserved population
without the corresponding management coordination.

The reservation is released through its ownership
lifecycle.

A reserved transition is not itself a completed
persistent or runtime graph change.

---

## 68. Management Graph Transition

The principal management transition follows:

```text
Construct proposed definitions
              ↓
Construct proposed dependency rows
              ↓
Restore and validate proposed graph
              ↓
Validate operation compatibility
              ↓
Review affected dependent population
              ↓
Reserve applicable graph transition
              ↓
Revalidate dynamic conditions
              ↓
Persist definition mutation
              ↓
Retire affected runtime generations
              ↓
Install replacement runtime graph
              ↓
Reconcile required activation
```

The implementation separates persistence success from
runtime activation success.

This distinction is important because a database
transaction and asynchronous runtime transition cannot
be treated as one ordinary in-memory mutation.

---

## 69. Persistent Save Versus Runtime Activation

The current management execution persists the
authorized definition change before requesting the
replacement runtime graph.

Consequently, an operation can reach:

```text
Persistent definition saved.

Runtime graph installation failed.
```

The implementation contains an explicit
saved-runtime-failed error classification.

This is an important existing recognition of the
separate persistence and execution boundaries.

### Operational requirement

The management interface must communicate whether:

- The definition was saved.
- Runtime replacement was requested.
- Runtime replacement succeeded.
- Required execution became Ready.

A saved definition must not be presented as proof
of successful current execution.

Recovery from a persisted-versus-runtime graph
disagreement requires an explicit operational contract.

The complete persistence and management handling will
be examined in Documents 12 and 16.

---

## 70. Runtime Registry Graph Installation

The runtime registry validates that affected
definitions have settled before installing
incompatible replacements.

It rejects applicable definition changes while
the associated runtime lifecycle remains active.

For existing unaffected identities, the registry can
retain their runtime status.

For newly introduced identities, it constructs
the corresponding fresh stopped runtime state.

The Router coordinates replacement graph installation
with the runtime registry and current demand
validation.

This preserves one installed graph authority rather
than creating competing execution graphs.

---

## 71. Deleted Stream Generation History

The runtime registry retains generation information
for deleted stream identities.

Conceptually:

```text
Stream X generation 5

Stream X retired.

Stream X deleted.

Later, Stream X recreated.
```

The recreated identity must not accidentally reuse
an obsolete generation.

The existing deleted-generation inventory preserves
the appropriate prior generation information.

A subsequent startup advances from that retained
generation.

This protects against delayed completions belonging
to the earlier stream identity.

### Current capacity

The implementation bounds its deleted identity
population using a limit of:

```text
65536 entries
```

This is process-local generation history.

It is not persistent across application restarts.

Repeated long-running definition churn should be
tested against its bounded retention policy.

---

## 72. Cascade Management

The current management planning infrastructure
can resolve the downstream dependents affected by
a requested graph change.

For applicable changes, the presence of dependent
definitions requires explicit cascade approval.

For example:

```text
Disable Source A

Affected:
    Merge B
    Convert C
```

The operator must review the corresponding impact
rather than unintentionally changing an upstream
financial dependency.

Independent demand owners are also considered.

The current management validation can reject
applicable deletion or disabling requests while
independent demand remains.

Certain explicitly authorized cascade operations
permit termination of applicable external
subscriptions.

Internal processing ownership is handled separately.

The management review will examine the exact
action-specific behavior in detail.

---

## 73. Graph Validation Consistency

The inspected application contains several validation
boundaries.

Examples include:

```text
Initial application validation

Management candidate validation

Graph transition validation

Source preparation

Processing startup resolution
```

These boundaries intentionally perform different
levels of validation.

However, duplicated compatibility checks can also
become inconsistent.

For example, initial application and management
candidate validation explicitly validate applicable
native Source subscription resolution.

The internal graph transition validation shown in
the application primarily repeats Source preparation
and processing preflight.

The normal management path already performs the
additional candidate validation before requesting
the transition.

### Recommended investigation

Establish reusable authoritative preflight helpers
where multiple paths require the same validation
contract.

Do not remove defensive execution-time validation.

The goal is to avoid accepting a definition through
one path that another path would reject.

No unauthorized graph installation was demonstrated.

---

## 74. Lifecycle Diagnostic Limitation

The application retrieves applicable processing
reports during failure handling and retirement.

The inspected paths can call:

```rust
report.discard()
```

This raises an important operational question.

A runtime registry may correctly retain:

```text
Failed

Bounded error string
```

while a separate processing report contains more
detailed information about:

- Failed inputs.
- Retained computational state.
- Cleanup observations.
- Financial discontinuity.
- Associated execution limits.

Discarding a report may remove information useful
for later investigation.

The exact retained evidence and report ownership
must be examined during the processing runtime
review.

Do not assume that the current registry's error
string represents the complete terminal financial
diagnostic population.

---

## 75. Relationship With StreamRouter

The registry establishes which producer is authorized
to publish.

The Router establishes how that publication is
accepted and delivered.

```text
StreamRuntimeRegistry
          ↓
Publication authority
          ↓
StreamRouter producer binding
          ↓
Financial publication
          ↓
Consumer delivery
```

The Router also participates in demand ownership.

For example:

```text
External subscription
        ↓
Router consumer registration
        ↓
DemandRegistry acquisition
        ↓
Required graph resolution
        ↓
Application activation
```

These responsibilities must remain distinct.

The registry does not independently fan out
financial messages.

The Router does not independently create a competing
runtime lifecycle authority.

---

## 76. Relationship With ProcessingService

The processing service participates in the same
runtime registry as the Source supervisor.

Conceptually:

```text
Shared StreamRuntimeRegistry
          │
          ├── SourceRuntimeSupervisor
          │      └── Native financial Sources
          │
          └── ProcessingService
                 └── Derived financial processors
```

A Derived processor obtains the applicable generation
authority and subscribes to its declared inputs.

Its internal demand owner includes:

```text
Derived stream identity

Runtime generation

Input position
```

This allows processor input ownership to be
associated with the corresponding runtime generation.

The existing architecture does not require a
different lifecycle registry for each financial
operation family.

---

## 77. Relationship With Recording

The existing demand model includes:

```rust
DemandOwner::Recording
```

This establishes a useful future integration point.

For example:

```text
Financial Source:
    OnDemand

Active permanent recorder:
    Requires Source execution
```

The recording owner could establish an independent
activation requirement under the appropriate
recording policy.

However, the actual automatic recording adapter
and durable recording identity architecture remain
incomplete.

The demand enum does not establish operational
recording.

Future implementation must also consider that
one demand owner is associated with one target
stream.

A recorder requiring multiple streams needs an
appropriate stream-specific ownership representation.

Do not reuse one identical Recording owner for
multiple independent target streams without
establishing its intended identity semantics.

---

## 78. Relationship With Future Resource Management

The current registry answers:

```text
Which streams are required?
```

It does not independently answer:

```text
Can the server safely execute every required stream
at the same time?
```

For example:

```text
Requested graph:

100 financial Sources

20 Derived operations

Multiple future analytical processors
```

The dependency closure may be structurally valid
and financially compatible.

However, the complete workload may exceed available:

- CPU resources.
- Memory.
- Network capacity.
- Disk bandwidth.
- Database capacity.
- Processing worker availability.

The future Live Resource Manager must establish
applicable workload admission and resource grants.

The existing demand and lifecycle architecture
should remain authoritative for dependency
requirements and runtime identity.

Do not introduce a competing stream graph merely
to support resource allocation.

---

## 79. Relationship With Bootstrap

Future Bootstrap coordination will require
initialization of some financial processing
components before they can become continuously Ready.

The existing graph already provides:

- Original Source dependency resolution.
- Ordered processing inputs.
- Reference input dependencies.
- Required activation population.
- Runtime generation authority.
- Lifecycle coordination.
- Shared Source ownership.

However, the current graph does not establish:

- Required historical lookback intervals.
- Historical initialization plans.
- Bootstrap execution admission.
- Computational checkpoint compatibility.
- Historical-to-live catch-up progress.
- Continuous handoff boundaries.

These are future initialization requirements.

They should integrate with existing graph ownership
rather than replace it.

### Important distinction

A dependency being active does not independently
mean that a future stateful financial component
has completed its historical initialization.

The future readiness contract will need to preserve
that distinction.

---

## 80. Relationship With Spectra

A future Spectra operation could conceptually
participate in the existing dependency graph.

For example:

```text
Trade Source ──────┐
                   ├── Spectra
Depth Source ──────┘
```

Or:

```text
Multiple trade Sources
           ↓
         Merge
           ↓
         Convert
           ↓
         Spectra
           ↓
      Feature engineering
```

The current graph infrastructure can already
represent general directed dependencies.

However, the actual typed Derived operation model
currently contains only Merge and Convert.

Spectra is not currently implemented.

Its future integration may require:

- A new typed operation definition.
- Financial input compatibility validation.
- Operation-specific state requirements.
- Historical initialization requirements.
- Appropriate resource accounting.
- Processing implementation.

The existing dependency and lifecycle ownership
can potentially be reused.

Do not implement speculative Spectra placeholders
merely to complete the current registry milestone.

---

## 81. Existing Graph Verification

The graph implementation contains tests including:

```text
restores_valid_dependency_graph

always_on_derived_demands_both_sources

on_demand_source_without_consumers_remains_inactive

ephemeral_demand_activates_source

disabled_required_source_is_rejected

rejects_missing_dependency

rejects_dependency_order_disagreement

rejects_dependency_cycle

duplicate_stream_ids_are_rejected
```

These tests cover important structural and activation
contracts.

They establish an existing foundation for extending
graph verification.

They were not freshly executed during this review.

---

## 82. Existing Demand Verification

Representative existing demand tests include:

```text
acquiring_demand_activates_source

derived_demand_activates_all_inputs

releasing_one_owner_preserves_other_demand

releasing_last_owner_removes_on_demand_stream

duplicate_owner_is_rejected_without_mutation

unknown_owner_cannot_release_demand

multiple_consumer_types_are_independent

derived_dependency_survives_direct_owner_release

disabled_stream_rejects_acquisition_without_mutation

distinct_subscriptions_on_one_connection_are_independent
```

These tests cover the central requirement that
financial execution remains active while applicable
demand survives.

The existing ownership architecture should be
preserved when adding future consumer types.

---

## 83. Existing Lifecycle Planner Verification

Representative tests include:

```text
starts_dependencies_before_derived_streams

stops_derived_streams_before_sources

existing_dependencies_are_not_restarted

unchanged_demand_produces_noop

extra_source_is_stopped_without_disturbing_dependencies

rejects_unknown_running_stream
```

These verify the abstract lifecycle plan.

Actual application execution must still establish
correct ordering, preparation, cancellation and
runtime cleanup.

Planner verification does not independently prove
that every proposed transition completed.

---

## 84. Existing Runtime Registry Verification

Representative tests include:

```text
restored_streams_start_stopped

start_requires_explicit_readiness_confirmation

stopping_invalidates_old_generation

old_shutdown_cannot_stop_new_generation

stale_failure_does_not_poison_new_generation

failed_stream_does_not_restart_automatically

graph_replacement_retains_generation_tombstones_and_rejects_old_completions

obsolete_processor_failure_cannot_fail_new_stream_generation

derived_controller_fences_publication_before_retirement
```

These tests establish important generation and
lifecycle authority boundaries.

They provide a useful foundation for subsequent
processing and Router verification.

---

## 85. Existing Application Integration Verification

The application test suite includes scenarios such as:

```text
always_on_manual_demand_retry_and_generation_metrics_are_isolated

originating_failure_and_retry_do_not_restart_independent_source

cold_and_late_depth_consumers_get_current_authoritative_baselines

cancelled_retry_caller_does_not_abandon_accepted_lifecycle_work
```

Relevant implementation:

```text
engine/tests/live/application/main.rs
```

These are particularly valuable because they exercise
the interaction between:

- Persistent graph.
- Demand ownership.
- Source startup.
- Derived processing.
- Runtime generation authority.
- Retry.
- Internal depth initialization.

They should be reused when completing operational
verification.

---

## 86. Current Implementation Status

These classifications describe inspected source
implementation rather than newly executed
verification.

| Capability | Current status |
|---|---|
| Persistent Source definitions | Implemented |
| Persistent Derived definitions | Implemented |
| Ordered dependency representation | Implemented |
| Data and reference input roles | Implemented |
| Immutable graph restoration | Implemented |
| Duplicate stream rejection | Implemented |
| Dependency endpoint validation | Implemented |
| Persisted edge consistency validation | Implemented |
| Cycle detection | Implemented |
| Original data Source resolution | Implemented |
| Overlapping financial path rejection | Missing for inspected Merge preflight |
| AlwaysOn activation | Implemented |
| OnDemand activation | Implemented |
| Transitive dependency demand | Implemented |
| Shared dependency retention | Implemented |
| Disabled dependency rejection | Implemented |
| Exact demand ownership | Implemented |
| Demand revision | Implemented |
| Internal processing demand distinction | Implemented |
| Transactional demand mutation | Implemented |
| Runtime lifecycle states | Implemented |
| Runtime generation authority | Implemented |
| Revocable publication authority | Implemented |
| Single producer claim | Implemented |
| Generation-fenced readiness | Implemented |
| Generation-fenced retirement | Implemented |
| Abstract lifecycle planning | Implemented |
| Application lifecycle reconciliation | Implemented |
| Cold Derived consumer preparation | Implemented |
| Dependent-first retirement | Implemented |
| Explicit stream retry | Implemented |
| Automatic terminal failure retry | Not provided |
| Dynamic graph replacement | Implemented |
| Graph change reservations | Implemented |
| Deleted generation retention | Implemented |
| Recording demand representation | Present, runtime integration incomplete |
| Global resource admission | Missing |
| Bootstrap initialization requirements | Deferred |
| Spectra operation definitions | Future capability |

---

## 87. Recommended Remaining Work

The existing registry architecture should be
preserved.

The principal remaining work is targeted validation
and lifecycle integration.

### Priority 1 — Overlapping Financial Data Paths

Establish operation-specific rejection of
unintentionally overlapping original Source
populations.

Preserve ordinary shared dependencies between
independent financial consumers.

### Priority 2 — Definition Compatibility

Align request validation with actual processing
representation limits.

Verify unsupported operation compositions.

Use consistent production preflight contracts.

### Priority 3 — Lifecycle Diagnostics

Examine the retained terminal processing report
contract.

Ensure that important financial and cleanup
evidence remains accessible.

### Priority 4 — Demand Authorization

Verify the complete Processing demand ownership
boundary.

Preserve its exclusion from independent activation
roots.

Review future Recording demand identity requirements
when implementing recording.

### Priority 5 — Graph Transition Verification

Verify:

```text
Concurrent demand changes

Definition modification

Dependent retirement

Persistent save failure

Runtime installation failure

Deleted identity recreation

Obsolete completion handling
```

Preserve the distinction between persisted state
and actual runtime state.

### Priority 6 — Demand And Graph Performance

Measure representative:

- Graph population.
- Dependency fan-in.
- Dependency depth.
- Subscription churn.
- Demand mutation contention.
- Graph transition duration.
- Lifecycle reconciliation cost.

Optimize existing structures only when justified
by actual workloads.

### Priority 7 — Resource Manager Integration

Coordinate required graph execution with future
server-wide resource admission.

Preserve the existing graph, demand registry
and runtime authority.

### Priority 8 — Future Initialization Integration

Integrate Bootstrap and subsequent stateful
financial processors when their actual requirements
are established.

Do not implement unused future operation families
or speculative initialization interfaces.

---

## 88. Inspection Limitations

This document is based on source inspection of
the specified GitHub revision.

No fresh Rust compilation was performed.

No registry or application tests were executed.

No operational graph mutation workload was measured.

No overlapping financial data-path scenario was
executed.

No runtime persistence disagreement was reproduced.

The identified validation and graph-membership
limitations are grounded in inspected source paths.

The recommended Merge overlap policy is an
architectural proposal, not currently implemented
behavior.

The precise requirements of future recording,
Bootstrap and Spectra integration remain subject
to their corresponding development milestones.

---

## 89. Architectural Conclusion

MarketForge already contains a substantial unified
financial stream execution architecture.

Its established foundation is:

```text
Persistent stream definitions
             ↓
Validated dependency graph
             ↓
Independent consumer demand
             ↓
Required dependency closure
             ↓
Dependency-aware lifecycle planning
             ↓
Generation-specific runtime authority
             ↓
Authorized financial execution
             ↓
Coordinated retirement
```

The existing graph architecture can support
complex financial workloads without independently
starting the same upstream Source for every
consumer.

Its most important established properties are:

- Shared dependencies.
- Explicit activation ownership.
- Separate persistent and runtime state.
- Generation-specific publication authority.
- Dependency-aware lifecycle transitions.
- Explicit runtime failure handling.

The remaining work does not require replacing
the registry architecture.

Complete operation-specific financial validation.

Preserve accurate demand ownership.

Verify dynamic graph transitions.

Integrate future resource admission.

Extend the existing architecture with additional
financial operations when their actual requirements
are established.
