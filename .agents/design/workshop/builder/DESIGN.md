# Builder Design

## 1. Fundamental Model

### 1.1 Purpose

Builder transforms user-defined computational requirements into statically composed, independently executable instances.

It resolves concrete implementations, configurations, representations, dependencies, execution topology and lifecycle requirements using Registry, SDK, Conformance and Benchmarking information.

Builder operates exclusively during instance construction.

### 1.2 Construction Model

    Instance specification
            ↓
    Requirement resolution
            ↓
    Logical component composition
            ↓
    Implementation and topology resolution
            ↓
    Validated execution plan
            ↓
    Static Rust code generation
            ↓
    Compilation and verification
            ↓
    Executable artifact

These are logical responsibilities, not necessarily independently executing stages.

Implementation selection, representation selection and execution topology may require joint resolution.

### 1.3 Inputs

| Input | Responsibility |
|---|---|
| Instance specification | User-selected functionality, requirements and constraints. |
| Workspace | Configuration values, profiles and instance definitions. |
| SDK | Authoritative contracts, interfaces and compatibility requirements. |
| Registry | Available implementations, metadata and configuration schemas. |
| Conformance | Verified guarantees and applicability conditions. |
| Benchmarking | Contextual performance evidence. |
| Deployment specification | Target architecture, available resources and operational constraints. |

Distinguish mandatory requirements, explicit user selections, optimization preferences and automatically resolvable decisions.

Builder must not silently override mandatory requirements or explicit selections.

### 1.4 Outputs

| Output | Responsibility |
|---|---|
| Resolved composition | Concrete implementations and their dependencies. |
| Resolved configuration | Effective parameters and structural specializations. |
| Execution plan | Component wiring, ownership, communication and lifecycle arrangements. |
| Generated source | Concrete statically composed Rust implementation. |
| Build specification | Dependencies, features, compiler settings and target configuration. |
| Verification results | Compilation and applicable composition verification outcomes. |
| Executable artifact | Independently executable instance. |
| Provenance | Reproducible construction identity and associated evidence. |

The execution plan must be independently inspectable before compilation.

Distinguish plan-level compatibility validation from compiler-established feasibility and verified executable behavior.

### 1.5 Responsibility Boundaries

| Subsystem | Responsibility |
|---|---|
| Forge | User interaction and construction commands. |
| Workspace | Instance definitions and configuration profiles. |
| SDK | Contracts and interfaces. |
| Registry | Implementation discovery and metadata. |
| Conformance | Correctness verification. |
| Benchmarking | Performance measurement. |
| Builder | Resolution, specialization, code generation and compilation. |
| Optimizer | Optional empirical exploration of valid construction alternatives. |
| Runner | Deployment, host resource assignment and process lifecycle. |

Builder must remain usable independently of automated optimization.

### 1.6 Instance Independence

Builder supports different instance purposes, including:

- Live market-data processing.
- Strategy and execution.
- Recording.
- Analytical processing.
- Experimental component compositions.

Do not establish a universal mandatory instance architecture.

Generate only the components, dependencies and capabilities required by the selected instance.

### 1.7 Static Composition Principle

Resolve structural decisions before compilation wherever possible.

Preserve operational configuration as typed initialization or runtime parameters where compile-time specialization is unnecessary.

Static composition does not prohibit runtime state, asynchronous I/O, recovery, lifecycle transitions or protocol-dependent branching.

Exclude mandatory runtime:

- Component discovery.
- Registry access.
- Graph traversal.
- Dynamic implementation resolution.
- Universal routing.
- Generalized orchestration.

Generated instances must remain independent of Builder infrastructure during execution.

### 1.8 Architectural Principle

Builder resolves correctness constraints before selecting performance-oriented alternatives.

The user establishes requirements. Contracts establish admissibility. Conformance establishes verified guarantees. Benchmarking provides performance evidence. Builder constructs the corresponding executable.

For the implemented trade and depth families see the [typed plan](../../../../workshop/builder/plan.py)
and [compatibility checks](COMPATIBILITY.md#11-occurrences-and-edges).
Additional families require concrete contracts and a generated caller.

## 2. Instance Specification

### 2.1 Specification Model

An instance specification declaratively describes the intended functionality, required capabilities, financial semantics, implementation selections and operational constraints of an executable instance.

It expresses construction requirements rather than concrete Rust wiring.

Builder derives the complete component composition from these requirements.

### 2.2 Specification Domains

| Domain | Responsibility |
|---|---|
| Purpose | Recording, analytics, strategy, execution or experimental processing. |
| Sources | Exchanges, instruments, markets, feeds and historical datasets. |
| Consumers | Required analytical, inference, decision and execution capabilities. |
| Financial semantics | Required quantity denominations, numerical precision, ordering and coverage. |
| Integrity | Required verification and reconstruction guarantees. |
| Recovery | Required or permitted recovery mechanisms. |
| Initialization | Historical replay and computational state requirements. |
| Implementations | Explicit or automatic component selection. |
| Configuration | Component parameters and reusable profiles. |
| Execution | Topology, concurrency and communication constraints. |
| Observability | Individually enabled metrics and reporting policies. |
| Deployment | Target architecture and available resources. |
| Performance | Optimization objectives and admissible resource consumption. |

Include only domains relevant to the intended instance.

Do not impose a universal pipeline configuration.

### 2.3 Requirement Classification

Distinguish four classes of specification properties.

| Class | Semantics |
|---|---|
| Mandatory requirement | Must be satisfied by every admissible composition. |
| Explicit selection | Concrete implementation or parameter selected by the user. |
| Preference | Desirable property that influences candidate selection. |
| Automatic selection | Decision delegated to Builder within applicable constraints. |

Preferences must not override mandatory requirements.

Explicit selections remain fixed unless the user authorizes alternatives.

Automatic selection must not weaken financial guarantees.

### 2.4 Implementation Selection Modes

Support independent selection modes for each component and applicable parameter.

| Mode | Behavior |
|---|---|
| Explicit | Use the specified implementation or parameter. |
| Restricted | Select from an explicitly permitted candidate set or parameter domain. |
| Automatic | Resolve compatible alternatives using available evidence. |

Allow mixed selection modes within the same instance.

For example, the user may explicitly select DenseBook while delegating numerical width, traversal policy and compatible decoding implementation to Builder.

Do not require automated optimization to resolve ordinary instance specifications.

### 2.5 Consumer-Driven Requirements

Derive upstream requirements from selected downstream consumers.

For example:

| Consumer requirement | Derived requirement |
|---|---|
| Trade-volume calculation | Applicable trade quantity and denomination. |
| Sequence integrity | Required native identity or sequence metadata. |
| Order book imbalance | Compatible depth coverage and valid market state. |
| Cross-exchange comparison | Compatible financial units and temporal semantics. |
| Stateful indicator | Required historical coverage and initialization capability. |
| Order execution | Compatible execution connectivity and financial readiness. |

Resolve shared requirements across consumers.

Do not extract, normalize, store or propagate information without a contractual or explicitly configured purpose.

Reject incompatible consumer requirements rather than silently discarding them.

### 2.6 Configuration Resolution

Reuse Workspace profiles and implementation-owned configuration schemas.

Resolve:

- Explicitly supplied values.
- Referenced profile values.
- Authoritative implementation defaults.
- Automatically selected parameters.

Conflicting explicit values must produce actionable diagnostics unless an established precedence rule resolves them.

Distinguish structural, initialization and operational parameters.

Resolve structural parameters before compilation.

Retain operational parameters as typed component configuration where specialization is unnecessary.

Keep sensitive values outside generated source and distributable artifacts.

### 2.7 Performance Objectives

Allow users to declare performance objectives independently of correctness requirements.

Applicable objectives include:

- Processing latency.
- Tail latency.
- Sustainable throughput.
- CPU consumption.
- Memory consumption.
- Initialization duration.

Support explicit resource constraints and objective priorities.

Do not assume minimizing individual component latency minimizes complete pipeline latency.

Automatic selection uses applicable evidence where available.

When comparative evidence is insufficient, select an explicitly defined baseline or require further evaluation. Do not claim empirical optimality without measurements.

### 2.8 Specification Validation

Validate the specification before generating concrete compositions.

Detect applicable:

- Unknown capabilities or implementations.
- Invalid configuration values.
- Unsupported financial requirements.
- Contradictory explicit selections.
- Missing required configuration.
- Unsupported deployment constraints.

Produce diagnostics identifying the affected requirement and conflicting specification properties.

Do not silently substitute unsupported functionality.

### 2.9 Architectural Principle

The instance specification defines intent, constraints and delegated decisions.

Builder derives the necessary computational structure and resolves admissible implementations.

The user need not manually construct every component boundary.

Concrete configuration syntax, serialization formats and specification schemas remain TBD.


## 3. Logical Composition

### 3.1 Composition Model

Represent the intended instance as a logical graph of component capabilities, interfaces and dependencies.

The logical graph establishes what computations and interactions are required without prematurely determining:

- Concrete implementations.
- Numerical and memory representations.
- Thread allocation.
- Communication mechanisms.
- Physical connection allocation.

These decisions are resolved jointly during subsequent composition stages.

The logical graph is a construction-time representation, not a runtime execution mechanism.

### 3.2 Graph Entities

| Entity | Responsibility |
|---|---|
| Component node | Required computational or operational capability. |
| Input port | Required information or interaction contract. |
| Output port | Provided information or interaction contract. |
| Binding | Association between compatible ports. |
| Dependency | Required capability, resource or configuration relationship. |
| Constraint | Requirement restricting admissible compositions. |

Nodes may represent explicitly selected implementations or unresolved capability requirements.

Port definitions originate from authoritative SDK contracts.

Do not introduce a universal event representation.

### 3.3 Dependency Classification

Distinguish dependency classes.

| Dependency | Meaning |
|---|---|
| Data | Consumer requires observations produced by another component. |
| State | Consumer requires access to computational or financial state. |
| Control | Component requires commands, responses or lifecycle notifications. |
| Configuration | Component requires resolved parameters or metadata. |
| Resource | Component requires transport, storage or computational resources. |
| Lifecycle | Component requires another capability to reach a defined state. |

Not every dependency represents event transmission.

Do not generate communication channels merely because a dependency exists.

### 3.4 Graph Construction

Construct the graph from explicitly requested sources, consumers and functionality.

Resolve transitive dependencies by propagating requirements from consumers toward providers.

For example:

    Exchange depth feed
            ↓
    Decoding and normalization
            ↓
    Depth synchronization
            ↓
    Order book
        ├── Liquidity calculation
        ├── Spread calculation
        └── Imbalance calculation

The required integrity, numerical representation, retained depth and traversal capabilities emerge from the combined consumer requirements.

Introduce supporting capabilities only where required by explicit selections or contractual dependencies.

### 3.5 Requirement Propagation

Propagate applicable requirements across component bindings:

- Financial fields and metadata.
- Numerical precision and denomination.
- Representation compatibility.
- Temporal and ordering semantics.
- Integrity and coverage guarantees.
- State initialization requirements.
- Ownership and lifetime constraints.

Resolve requirements across all consumers of a provider.

Information required by an intermediate component need not propagate beyond its final consumer.

Distinguish unavailable information from information intentionally excluded through specialization.

### 3.6 Shared Components and State

Reuse equivalent computations and state where contractual compatibility permits.

For example, multiple analytical components may consume one reconstructed order book.

State sharing requires compatible:

- Source identity.
- Financial semantics.
- Configuration.
- Coverage.
- Update and triggering semantics.
- Ownership.
- Lifecycle and invalidation requirements.

Do not duplicate state solely because multiple consumers require it.

Do not merge independent state instances merely because their implementation types are identical.

### 3.7 Fan-In and Fan-Out

Support multiple consumers of one provider and multiple providers of one consumer.

Fan-out must not impose mandatory cloning, serialization or buffering.

Fan-in must preserve applicable:

- Source identity.
- Ordering.
- Temporal alignment.
- Triggering conditions.
- State consistency.

Introduce merge components only when the consumer requires merged observation semantics.

Do not impose global chronological ordering on independent processing paths.

### 3.8 Triggering and Feedback

Resolve interactions according to component contracts.

Support applicable:

- Event-triggered computation.
- Direct queries.
- Periodic computation.
- Request-response interactions.
- State-dependent decisions.
- Explicit feedback paths.

Do not require the complete logical graph to be acyclic.

Feedback paths must have defined causality, state transitions and execution semantics.

Reject unresolved cyclic dependencies and unintended recursive execution paths.

### 3.9 Adaptation and Composition Alternatives

Permit explicit representation adapters, normalization policies and compatibility transformations where required.

Builder may resolve alternatives that:

- Eliminate intermediate representations.
- Fuse compatible operations.
- Share classification and decoding work.
- Reuse intermediate calculations.
- Exclude unused capabilities.
- Replace equivalent computational subgraphs.

Transformations must preserve observable contractual behavior and explicit user selections.

Do not introduce implicit runtime conversion or dispatch machinery.

Preserve unresolved alternatives where subsequent implementation and topology resolution may affect the preferred composition.

### 3.10 Lifecycle Dependencies

Associate initialization, readiness, recovery and invalidation requirements with applicable graph entities.

Distinguish dependencies required during:

- Bootstrap.
- Initialization.
- Steady-state execution.
- Recovery.
- Shutdown.

Do not retain initialization-only dependencies in the steady-state composition.

### 3.11 Architectural Principle

The logical graph establishes required capabilities and interactions.

Implementation resolution determines their concrete realization.

Execution topology determines their physical arrangement.

Code generation produces the corresponding static wiring.

These representations must remain conceptually distinct while supporting joint resolution.

Concrete graph structures, traversal algorithms and transformation mechanisms remain TBD.


## 4. Compatibility Resolution

### 4.1 Compatibility Model

Builder determines whether component implementations can satisfy the requirements of a proposed composition.

Distinguish three validation layers:

| Layer | Validation objective |
|---|---|
| Conformance | Does an implementation satisfy its declared contracts? |
| Compatibility | Do provider guarantees satisfy consumer requirements? |
| Composition | Does the complete instance satisfy global constraints? |

Pairwise compatibility is necessary but insufficient for complete composition correctness.

### 4.2 Compatibility Dimensions

| Dimension | Validation |
|---|---|
| Semantic | Equivalent financial interpretation. |
| Representational | Compatible input and output types. |
| Numerical | Required precision, range, units and denomination. |
| Temporal | Timestamp interpretation, ordering and causality. |
| Integrity | Required continuity, validity and coverage guarantees. |
| Lifecycle | Compatible initialization, readiness and recovery requirements. |
| Ownership | Borrowing, lifetimes and state ownership. |
| Concurrency | Required Send, Sync and runtime affinity properties. |
| Configuration | Compatible parameter values and conditional constraints. |
| Resources | Capacity, memory and computational requirements. |
| Build | Compatible dependencies, Cargo features, platform and CPU requirements. |

Evaluate only dimensions applicable to the selected contracts.

Matching Rust types does not independently establish financial compatibility.

### 4.3 Requirement and Guarantee Matching

A component binding is admissible when the provider's established guarantees satisfy the consumer's requirements under the resolved configuration and execution conditions.

Formally:

\[
G_A(\theta_A, E) \implies R_B(\theta_B, E)
\]

Where:

- \(G_A\): guarantees provided by implementation A.
- \(R_B\): requirements imposed by implementation B.
- \(\theta_A,\theta_B\): resolved implementation configurations.
- \(E\): applicable execution environment and composition conditions.

Compatibility must account for conditional guarantees rather than treating implementations as universally compatible or incompatible.

### 4.4 Evidence Authorities

| Information | Authority |
|---|---|
| Contract requirements | SDK. |
| Declared implementation properties | Registry metadata. |
| Financial and operational guarantees | Conformance evidence. |
| Type and ownership compatibility | Rust compiler. |
| Empirical performance | Benchmarking evidence. |
| Required functionality | Instance specification. |

Registry declarations establish candidate compatibility, not verified compatibility.

Benchmark results must not substitute for correctness evidence.

Evidence must correspond to applicable implementation revisions, contract revisions, configurations and operating conditions.

### 4.5 Compatibility States

Represent requirement satisfaction explicitly.

| State | Meaning |
|---|---|
| Satisfied | Required guarantee has sufficient applicable evidence. |
| Conditional | Satisfaction depends on unresolved parameters or conditions. |
| Unsupported | Implementation cannot provide the required guarantee. |
| Unverified | Required evidence is unavailable or insufficient. |
| Not applicable | Requirement does not apply to this composition. |

Do not treat unverified guarantees as satisfied.

Conditional compatibility must be resolved before accepting a verified execution plan.

Allow unverified development candidates to undergo further verification without treating them as production-admissible implementations.

### 4.6 Conditional Compatibility

Support constraints dependent on resolved configuration and topology.

Examples:

| Implementation | Conditional guarantee |
|---|---|
| DenseBook | Allocation-free mutation within the configured price interval. |
| Fixed-point representation | Exactness within the declared quantum and numerical range. |
| Borrowed decoder | Output validity within the input buffer lifetime. |
| Bitmap deduplication | Duplicate recognition within the retained identity window. |
| Depth reconstruction | Validity under the applicable synchronization and continuity policies. |

Propagate unresolved conditions into implementation and configuration resolution.

Do not prematurely reject candidates whose compatibility can be established through valid parameter selection.

Do not generalize guarantees beyond their verified applicability domains.

### 4.7 Compatibility Graph

Derive admissible component bindings from structured requirements, implementation properties and verification evidence.

    Registered implementations
                ↓
    Requirement and guarantee matching
                ↓
    Conditional compatibility resolution
                ↓
    Admissible component bindings
                ↓
    Global composition validation

Support machine-readable compliance matrices associating implementation revisions and applicable configurations with contractual requirements.

Generate human-readable compatibility tables from authoritative records.

Do not maintain independent manually curated compatibility tables that can diverge from implementation metadata and evidence.

The compatibility graph is development-time infrastructure.

Do not materialize every possible implementation and parameter combination unnecessarily.

### 4.8 Representation Adaptation

Where direct compatibility cannot be established, consider explicitly supported adapters and transformations.

Applicable adaptations include:

- Numerical representation conversion.
- Financial denomination conversion.
- Native-to-canonical normalization.
- Borrowed-to-owned representation conversion.
- Metadata enrichment.
- Communication-boundary adaptation.

Treat adapters as independently validated components or explicitly supported composition mechanisms.

Account for their correctness requirements and performance costs.

Do not permit adapters to fabricate unavailable information, restore unsupported financial coverage or silently reduce required precision.

Prefer direct compatibility where equivalent guarantees can be preserved.

### 4.9 Compiler Validation

Use Rust compilation to establish applicable concrete interface, ownership and type constraints.

Validate:

- Associated type compatibility.
- Generic and const-generic specialization.
- Lifetime relationships.
- Send and Sync requirements.
- Feature-dependent capabilities.
- Concrete component construction.
- Combined dependency and feature compatibility.

Use targeted compilation probes where feasibility cannot be established from existing evidence.

Do not impose unconditional concurrency bounds.

Evaluate Cargo feature unification across the complete build rather than assuming independent per-instance feature selection.

Successful compilation establishes static feasibility, not financial correctness.

### 4.10 Global Composition Validation

Validate the complete composition independently of pairwise compatibility.

Account for:

- Conflicting consumer requirements.
- Shared-state ownership.
- Ordering and triggering dependencies.
- Cyclic dependencies and feedback semantics.
- Initialization and recovery coordination.
- Communication boundaries.
- Resource allocation.
- Combined build dependencies.
- Deployment compatibility.

Implementation, representation, configuration and topology constraints may interact.

Support joint resolution rather than requiring irreversible sequential selection.

### 4.11 Compatibility Diagnostics

Rejected compositions must produce actionable diagnostics identifying:

- Unsatisfied requirement.
- Affected component or binding.
- Conflicting guarantee or configuration.
- Missing or inapplicable evidence.
- Failed compiler constraint.
- Available compatible alternatives where known.

Distinguish inherent incompatibility from insufficient verification.

Do not silently weaken user requirements to obtain a compilable composition.

### 4.12 Architectural Principle

Compatibility is contextual, evidence-backed and configuration-dependent.

Builder establishes the admissible composition space before performance-oriented selection.

The compiler establishes static feasibility.

Conformance establishes applicable behavioral guarantees.

Benchmarking differentiates valid alternatives.

Concrete compatibility representations, constraint-solving algorithms and evidence-query mechanisms remain TBD.

See [Compatibility Graph](COMPATIBILITY.md).

## 5. Implementation Selection

### 5.1 Selection Model

Implementation selection resolves concrete realizations of logical component requirements.

Selection must account for interactions between:

- Component implementations.
- Numerical and financial representations.
- Configuration parameters.
- Enabled capabilities.
- Execution topology.
- Resource constraints.
- Compilation settings.

Do not independently select the fastest implementation of each component and assume the resulting composition is optimal.

### 5.2 Selection Authority

| Property | Authority |
|---|---|
| Financial semantics | SDK contracts and native protocol requirements. |
| Mandatory guarantees | Instance specification. |
| Explicit implementation selections | User. |
| Available implementations | Registry. |
| Admissibility | Compatibility resolution and Conformance. |
| Comparative performance | Benchmarking. |
| Automatic selection | Builder. |
| Extended empirical exploration | Optimizer. |

Builder must preserve explicit user selections and mandatory requirements.

### 5.3 Selection Dimensions

| Dimension | Examples |
|---|---|
| Algorithm | BTree, dense array, sorted vector. |
| Numerical representation | Decimal, fixed-point, integer ticks. |
| Structural representation | Native, compact canonical, existing canonical. |
| Specialization | Metadata types, integer widths, enabled capabilities. |
| Processing strategy | Native, separated or fused decoding. |
| Integrity | Compatible identity, continuity and verification policies. |
| Storage | Capacity, allocation and indexing policies. |
| Execution | Inline, partitioned or multithreaded processing. |
| Communication | Direct invocation, borrowing, ownership transfer, bounded queues. |
| Compilation | Compatible compiler profiles and CPU specialization. |

Specific selection dimensions originate from implementation metadata and supporting composition specifications.

Do not hardcode an exhaustive universe of component families or parameter combinations into Builder.

### 5.4 Parameter Resolution

Distinguish parameters according to their admissible resolution domains.

| Parameter class | Examples |
|---|---|
| Protocol-defined | Sequence semantics, native quantity denomination. |
| User-defined | Required depth coverage, enabled metrics. |
| Compatibility-constrained | Numerical range, storage width, ownership. |
| Performance-selectable | Traversal algorithm, buffer capacity, worker allocation. |
| Operational | Timeouts, connection addresses and initialization values. |

Only expose genuine alternatives as selectable parameters.

Protocol constraints and mandatory correctness requirements are not optimization dimensions.

Resolve structural parameters before compilation and operational parameters before their required application boundary.

### 5.5 Candidate Construction

Construct candidate compositions through:

1. Registry discovery.
2. Explicit selection enforcement.
3. Contract and capability filtering.
4. Conditional compatibility resolution.
5. Configuration and representation resolution.
6. Dependency and topology validation.
7. Applicable evidence evaluation.

Preserve unresolved alternatives where subsequent decisions affect compatibility or performance.

Avoid exhaustive Cartesian-product enumeration.

Use constraint propagation and early elimination of incompatible candidates where practical.

### 5.6 Joint Selection

Resolve interacting decisions jointly.

For example, DenseBook selection may depend on:

- Instrument tick size and admissible price range.
- Numerical representation.
- Retained depth coverage.
- Occupancy density.
- Required analytical queries.
- Auxiliary indexing requirements.
- Memory budget.

The preferred implementation may change when downstream consumers, numerical types or execution topology change.

Account for conversion, communication, synchronization and auxiliary state maintenance costs.

Do not assume individual benchmark measurements are additive or sufficient to predict complete pipeline performance.

### 5.7 Performance Evidence Resolution

Select applicable performance evidence according to:

- Implementation and contract revisions.
- Configuration and specialization.
- Workload characteristics.
- Numerical and structural representations.
- Measurement boundaries.
- Build configuration.
- Hardware and execution environment.

Distinguish directly comparable evidence from approximate performance indications.

Prefer integration and pipeline measurements where interactions materially affect performance.

Do not extrapolate performance rankings across incompatible workloads or execution environments without justification.

### 5.8 Selection with Incomplete Evidence

Support ordinary instance construction when comparative benchmark evidence is unavailable.

| Evidence condition | Selection behavior |
|---|---|
| Comparable evidence available | Select according to configured performance objectives. |
| Inconclusive performance differences | Prefer the simpler compatible composition. |
| No comparative evidence | Use an explicitly established baseline. |
| Additional evaluation required | Request or execute an authorized benchmark investigation. |
| Insufficient correctness evidence | Exclude from verified production selection. |
| No compatible implementation | Reject the specification with diagnostics. |

Missing performance evidence does not establish incompatibility.

Missing required correctness evidence does not establish admissibility.

Do not claim empirical optimality for baseline or heuristic selections.

### 5.9 Selection Objectives

Support multiple performance objectives and resource constraints.

Applicable objectives include:

- End-to-end latency.
- Tail latency.
- Sustainable throughput.
- CPU consumption.
- Memory consumption.
- Initialization duration.
- Compilation cost.

Preserve user-defined objective priorities.

Where objectives conflict, retain admissible alternatives or select according to explicitly configured priorities.

Do not introduce arbitrary universal scoring functions combining unrelated metrics.

### 5.10 Builder and Optimizer Separation

Builder must support:

- Explicit construction.
- Automatic compatible selection.
- Baseline composition.
- Evidence-backed selection.
- Construction of alternative valid candidates.

Optimizer may subsequently explore admissible implementation, configuration, topology and compilation alternatives through controlled experiments.

Builder owns candidate validity and executable construction.

Optimizer owns experimental search and comparative selection.

Do not require Optimizer or exhaustive benchmarking for ordinary instance creation.

### 5.11 Selection Provenance

Record applicable:

- Selected implementation revisions.
- Resolved parameters and specialization.
- Explicit user selections.
- Automatically resolved decisions.
- Applicable correctness and performance evidence.
- Selection rationale.
- Baseline or heuristic assumptions.
- Relevant rejected alternatives.

Selection must be reproducible given equivalent inputs, available evidence and selection policy.

### 5.12 Architectural Principle

Implementation selection is a constrained composition problem rather than an independent component-ranking problem.

Correctness determines admissibility.

Performance evidence differentiates admissible alternatives.

Builder resolves valid compositions without requiring automated optimization.

Concrete selection algorithms, constraint solvers, ranking policies and search budgets remain TBD.

See:

- [Parsing Pipeline Composition](parsing-composition.md)
- [Financial Representation Specialization](representation-specialization.md)
- [Order Book Composition](order-book-composition.md)
- [Trade and Liquidation Integrity Composition](event-integrity-composition.md)
- [Depth Integrity Composition](depth-integrity-composition.md)


## 6. Resource and Execution Topology

### 6.1 Execution Model

Distinguish logical composition from physical execution.

| Dimension | Responsibility |
|---|---|
| Logical composition | Required computational capabilities and dependencies. |
| Connection topology | Physical exchange connections and subscription allocation. |
| Execution topology | Component assignment to workers and execution contexts. |
| Communication topology | Information transfer between execution contexts. |
| Deployment topology | Assignment of execution contexts to host resources. |

Resolve connection, execution and communication topology jointly where their interactions affect compatibility or performance.

Builder establishes execution requirements. Runner applies physical host placement and scheduling policies.

### 6.2 Connection Allocation

Builder owns allocation of logical subscriptions to physical connections.

Support:

| Arrangement | Semantics |
|---|---|
| Dedicated | One native subscription per physical connection. |
| Multiplexed | Multiple compatible subscriptions per physical connection. |
| Hybrid | Dedicated and multiplexed connections within one instance. |

Resolve allocation according to:

- Exchange endpoint and subscription compatibility.
- Market and instrument requirements.
- Native message encoding.
- Authentication and session requirements.
- Exchange connection and subscription limits.
- Message frequency and burst characteristics.
- Ordering and isolation requirements.
- Classification and dispatch costs.
- Available network and computational resources.

Do not assume one connection per instrument or one connection per financial family.

Do not assume multiplexing or dedicated connections are inherently superior.

Generate connection-specific subscription, classification and dispatch logic.

Preserve logical subscription identity independently of physical connection identity.

#### 6.2.1 Resolving a fixed subscription set

**Implemented for [generated trade diagnostics](../../../../workshop/builder/README.md#choose-the-trade-connections).**
A logical subscription keeps its position in the ordered specification.
Each physical connection owns an ordered subset. Within that connection,
the request plan, decoder settings and acknowledgment state use the
same local indices. Resolve
each logical subscription exactly once. Reject ambiguous identities before
partitioning. Splitting a duplicate across two sockets would hide it from
both local [subscription plans](../../../../workshop/components/connectivity/subscription/src/lib.rs).

Validate the actual grouping with the [typed preparation path](../../../../engine/src/live/live_trades.rs).
Two individual requests may differ from one batched request in size,
correlation and deadline scope. Record the grouping, mapping from local
to logical indices, concrete bindings and wiring in the resolved plan.
Identical immutable component evidence can serve multiple occurrences
within its scope. Each socket still needs its own protocol state. Check
requirements at every occurrence and reject the entire selection if any
mandatory check fails.

The [planner](../../../../workshop/builder/plan.py) uses `Trades.groups`
for local selection, wiring and generation. `one_connection` preserves
the original role names. With two connections, the owner prefixes each
socket role and the two projections report their logical destinations explicitly.
The exporter receives only the settings for its own connection. Recheck
common build inputs across exports. Resolve trade specifications again
if their snapshots predate the allocation field.

The explicit mixed OKX spot pair binds `feed` to position zero and
`second_feed` to position one. Keep public grouped trades and business
individual trades distinct in both orders. Their prepared endpoints
differ. A requested shared option therefore has an endpoint refusal
with the digest of the preparation snapshot. It has no valid shared
plan. Only an authorized dedicated option can proceed through the
remaining constraints. Never substitute a feed to satisfy a preference.
Omitting the second feed preserves the original common-feed format.

The grouping changes generated calls and therefore belongs to composition
and build identity (§§10.2–10.6). Operational limits remain runtime inputs
when the generated structure is unchanged. Reassess their effects on the
plan and evidence even on a cache hit. The [trade diagnostic policy](dispatch-specialization.md#1-trade-diagnostics)
defines the first two-connection case. It supplies no basis for automatic
allocation, venue capacity or performance ranking.

#### 6.2.2 One isolated subscription in a set of three

**Implemented for [experimental loopback diagnostics](../../../../workshop/builder/README.md#isolate-one-of-three-symbols).**
A caller with two connections can reserve one frame allowance for a
selected symbol and let the other
two symbols share the second allowance. A single shared allowance can
be exhausted by one busy symbol. Three dedicated connections exceed
the caller's budget. This is an explicit hybrid allocation under §2.3.
The budget describes this diagnostic, independent of any venue limit.

The [planner](../../../../workshop/builder/plan.py) accepts
`allocation=Hybrid(isolated=1)` as the structured value `{"isolated":1}`.
The required zero-based logical position is a strict integer from 0 to 2.
This choice requires exactly three distinct Bitget spot `publicTrade`
symbols with the common encoding,
decoder types and native base quantities of the [dedicated pair](dispatch-specialization.md#1-trade-diagnostics).
Resolution revalidates the entire selection, including nested copies,
before serialization can coerce a Boolean to an integer. The existing
string choices, defaults and arities remain unchanged. An extra symbol
alone never selects hybrid operation.

`Trades.groups` gives owner 0 the remaining pair in specification order
and owner 1 the selected singleton. Resolution and generation use this
same mapping. For an isolated position of 1, the
groups are `((0, 2), (1,))`. The two independent index spaces matter even
when the numbers happen to agree.

| Role | Index authority | Example |
|---|---|---|
| Feed, price and quantity | Logical position | `2.price` supplies the third instrument's decoder to `0.projection`. |
| Socket, requests, acknowledgments, heartbeat, projection and any SBE classifier | Physical owner | `0.requests` binds two arguments. `1.requests` binds one. |
| Callback and indexed session failure | Owner and local position | Owner 0 local 1 maps to logical 2. Owner 1 local 0 maps to logical 1. |

Preserve the complete mapping in the plan and generated calls. A change
of isolated position changes the composition and build even with the
same ordered instruments. Retain the snapshot shape of the two existing
choices. Fresh import and evidence checks still apply to every occurrence,
including repeated uses of one candidate. A matching plan shape cannot
override a change in [source inputs](../../../../workshop/builder/inputs.py).

Discovery and direct inventory construction use `Trades.export(owner)`
for the strict [trade export](../../../../workshop/components/declarations/examples/registry/trades.rs).
It sends only the local subscriptions with the C04 feed, market, encoding,
acknowledgment timeout and frame limit.
Allocation, frame capacity requirements and proof requirements belong to
Builder. Validate each actual group through C04, including the combined
request and its limits. A successful export for each symbol in isolation
cannot establish compatibility of the pair. See [hybrid dispatch](dispatch-specialization.md#13-hybrid-trade-diagnostics).

### 6.3 Networking Runtime Selection

Resolve compatible networking implementations and runtime requirements.

Account for:

- Readiness-based or completion-based I/O.
- Runtime affinity.
- Supported socket and transport configuration.
- Connection ownership.
- Task scheduling requirements.
- Blocking behavior.
- Timer and deadline requirements.
- Runtime resource consumption.

Allow multiple connections to share compatible execution runtimes.

Do not instantiate an independent asynchronous runtime for every connection unless required.

Networking runtime selection does not independently determine computational worker allocation.

### 6.4 Computational Execution Topologies

Support independently selectable arrangements.

| Topology | Characteristics |
|---|---|
| Single-threaded inline | Acquisition and computational processing within one execution thread where compatible. |
| Dedicated I/O | Networking separated from computational processing. |
| Partitioned | Independent connections, instruments or stream groups assigned to separate workers. |
| Staged | Computational stages distributed across workers. |
| Specialized workers | Dedicated execution contexts for expensive or blocking workloads. |
| Hybrid | Compatible combinations of the above. |

Prefer direct single-threaded composition as the initial comparison baseline.

Introduce concurrency when required by functionality, resource constraints or measured performance.

Do not impose a universal processing pool.

### 6.5 Worker Assignment

Assign components to execution groups according to:

- Computational dependencies.
- State ownership.
- Runtime affinity.
- Blocking behavior.
- Expected processing demand.
- Ordering and causality.
- Communication requirements.
- Available CPU and memory resources.

Components within the same execution group should use direct statically resolved invocation wherever possible.

Independent workloads may execute concurrently.

State-dependent workloads must preserve their required execution order.

Do not parallelize individual message processing merely because multiple workers are available.

### 6.6 Communication Boundaries

Introduce communication mechanisms only where required by the selected topology.

| Interaction | Candidate mechanism |
|---|---|
| Same-thread invocation | Direct calls and borrowing. |
| Cross-thread transfer | Ownership transfer through compatible bounded mechanisms. |
| Shared immutable information | Borrowed or shared immutable representations. |
| Shared mutable state | Explicit synchronization where unavoidable. |
| State observation | Compatible read access or explicit state publication. |

Parameterize applicable:

- Communication implementation.
- Buffer capacity.
- Batch size.
- Transfer representation.
- Backpressure policy.
- Waiting and wake-up behavior.

Preserve required ordering, completeness, freshness and state validity.

Do not introduce serialization or IPC between components within the same executable unless explicitly required.

### 6.7 Ownership and Concurrency

Resolve ownership and lifetime constraints according to actual execution boundaries.

| Requirement | Applicable constraint |
|---|---|
| Thread-local processing | Neither Send nor Sync inherently required. |
| Cross-thread ownership transfer | Send. |
| Cross-thread shared references | Sync. |
| Shared mutable access | Appropriate synchronization. |
| Runtime-bound resource | Compatible runtime and thread affinity. |

Do not impose unconditional Send, Sync or static lifetime bounds.

Use compiler validation to establish concrete compatibility.

Prefer independent state ownership and direct transfer over unnecessary shared mutable state.

Introduce ownership conversions only where required.

### 6.8 Resource Allocation

Resolve applicable resource requirements for:

- Physical connections.
- Execution workers and asynchronous tasks.
- Transport buffers.
- Communication queues.
- Market-state storage.
- Integrity history.
- Recovery buffers.
- Bootstrap buffers and temporary workers.
- Instrumentation state.

Distinguish fixed, bounded and dynamically allocated resources.

Account for initialization, steady-state and exceptional operating conditions independently.

Validate aggregate resource requirements against deployment constraints.

Do not silently exceed resource limits or reduce financial guarantees to satisfy them.

### 6.9 Backpressure and Overload

Resolve overload behavior according to consumer contracts.

Possible responses include:

- Bounded buffering.
- Backpressure.
- Coalescing independent replaceable observations.
- Rejecting additional work.
- Invalidating affected financial state.
- Requesting compatible recovery.

Do not silently discard observations required for authoritative reconstruction or complete historical coverage.

Do not introduce unbounded queues to conceal insufficient processing capacity.

Distinguish transport backpressure from financial-state validity.

### 6.10 Lifecycle-Specific Topology

Allow different execution arrangements during:

- Bootstrap.
- Initialization.
- Steady-state processing.
- Recovery.
- Shutdown.

Temporary initialization concurrency must not impose persistent steady-state overhead.

Preserve ownership and runtime affinity during lifecycle transitions.

Release temporary workers, buffers and synchronization resources when no longer required.

Lifecycle composition is specified separately.

### 6.11 Deployment Boundary

Builder determines logical execution groups and resource requirements.

Runner resolves physical deployment, including applicable:

- CPU affinity.
- SMT placement.
- NUMA placement.
- Scheduling policies.
- CPU isolation.
- IRQ affinity.
- Host resource limits.

Host configuration remains independently configurable.

Builder must preserve deployment requirements in the generated execution plan and artifact metadata.

Do not embed host-specific CPU placement into generic component implementations.

### 6.12 Topology Selection and Verification

Evaluate alternative arrangements using equivalent financial semantics, workloads and correctness guarantees.

Account for:

- End-to-end latency and tail latency.
- Sustainable throughput.
- Network and computational resource consumption.
- Queueing and communication latency.
- Cache locality and coherence costs.
- Context switches and CPU migrations.
- Allocation and memory consumption.
- Burst handling and recovery behavior.

Do not assume additional workers, connections or queues improve performance.

Select the simplest compatible topology satisfying user requirements and available performance evidence.

### 6.13 Architectural Principle

Builder jointly resolves connection allocation, execution placement, ownership and communication.

Within execution groups, generate direct statically composed processing.

Between execution groups, introduce only communication required by the selected topology.

Runner owns physical host placement.

Automated topology exploration remains independent of ordinary instance construction.

Concrete resource models, worker-assignment algorithms and communication implementations remain TBD.

See:

- [Static Execution Topology](execution-topology.md)
- [Connection-Specific Dispatch Specialization](dispatch-specialization.md)
- [Financial Representation Specialization](representation-specialization.md)


## 7. Lifecycle Composition

### 7.1 Lifecycle Model

Resolve lifecycle requirements independently of ordinary computational dependencies.

Support applicable execution phases:

| Phase | Responsibility |
|---|---|
| Construction | Instantiate selected components and allocate required resources. |
| Initialization | Establish operational configuration and external connectivity. |
| Bootstrap | Initialize computational state from historical and recent observations. |
| Steady state | Execute ordinary financial processing, analytics and decisions. |
| Recovery | Restore invalidated financial or computational state. |
| Shutdown | Terminate execution and release resources safely. |

Not every component or instance requires every phase.

Generate only lifecycle machinery required by the selected composition.

### 7.2 Initialization Dependencies

Derive initialization dependencies from component contracts.

Applicable dependencies include:

- Validated configuration.
- Instrument and numerical metadata.
- Transport connectivity.
- Subscription acceptance.
- Market-state synchronization.
- Historical observation coverage.
- Computational state initialization.
- Execution connectivity readiness.

Resolve initialization order according to actual dependencies.

Initialize independent components concurrently where compatible and beneficial.

Reject unresolved lifecycle dependency cycles.

Successful construction or transport connectivity does not independently establish financial readiness.

### 7.3 Readiness Resolution

Establish readiness independently for each capability and dependent consumer.

| Capability | Readiness condition |
|---|---|
| Connectivity | Required transport and protocol session established. |
| Market data | Applicable subscription and financial observation requirements satisfied. |
| Order book | Required reconstruction and validity guarantees established. |
| Analytics | Required computational state initialized. |
| Strategy | Required inputs and analytical capabilities available. |
| Execution | Required authentication, operational and financial conditions satisfied. |

Do not impose a universal readiness barrier when independent capabilities can operate correctly.

Prevent consumers from executing operations whose prerequisites remain unsatisfied.

Distinguish initialization readiness from continuously maintained financial validity.

### 7.4 Bootstrap Composition

Derive bootstrap requirements from selected stateful components.

Resolve applicable:

- Required historical duration or observation count.
- Required financial families and instruments.
- Historical coverage and continuity guarantees.
- Numerical and representation compatibility.
- Cross-stream temporal alignment.
- Permitted approximate initialization.
- Historical, recorder and live reconciliation policies.

Bootstrap remains an initialization subsystem within the Live executable.

Recorder remains an independently compiled instance producing committed Parquet datasets.

Do not introduce a separate bootstrap service or mandatory inter-process communication infrastructure.

### 7.5 Lifecycle-Specific Execution Topology

Resolve bootstrap and steady-state execution topology independently.

Permit temporary concurrency during initialization, including:

- Parallel historical replay.
- Concurrent live acquisition.
- Temporary observation buffering.
- Independent indicator initialization.
- Parallel reconstruction of independent market states.

Preserve applicable ordering, causality and state ownership.

Validate temporary resource requirements separately from steady-state resource requirements.

Do not impose permanent thread-safety, synchronization or ownership constraints merely to accommodate initialization.

### 7.6 Bootstrap-to-Steady-State Transition

Generate distinct concrete initialization and steady-state compositions.

    Bootstrap composition
            ↓
    Coverage and reconciliation verification
            ↓
    Computational state validation
            ↓
    Ownership transition
            ↓
    Steady-state composition

Transfer applicable initialized resources:

- Live connections and subscriptions.
- Market-state implementations.
- Integrity baselines.
- Analytical and indicator state.
- Required reference observations.
- Operational configuration.

Preserve runtime and thread affinity.

Establish an explicit handover boundary preventing observation loss, duplicate admission or concurrent mutation by obsolete initialization workers.

Terminate temporary workers and release initialization-specific resources.

Enable dependent strategies only after their initialization requirements are satisfied.

### 7.7 Zero Bootstrap Overhead

The steady-state composition must not retain unnecessary:

- Historical readers.
- Replay implementations.
- Bootstrap buffers.
- Temporary workers.
- Initialization channels.
- Initialization synchronization.
- Bootstrap-specific runtime branches.

Generate distinct concrete types and execution paths where necessary.

Bootstrap-specific code may remain within the executable but must not participate in ordinary financial processing.

This requirement does not eliminate runtime validation necessary for ongoing financial integrity, readiness or recovery.

Verify equivalent steady-state behavior and performance against an otherwise identical composition initialized without bootstrap machinery.

### 7.8 Recovery Composition

Resolve recovery requirements from selected integrity policies, market-state semantics and downstream consumers.

Support independently selectable:

- Connection recovery.
- Subscription restoration.
- Historical trade recovery.
- Depth resynchronization.
- Computational state reconstruction.

Distinguish transport restoration from financial recovery.

Recovery execution may temporarily require additional resources, buffering and concurrency.

Exclude recovery mechanisms that are unsupported, disabled or unnecessary.

Do not introduce mandatory recovery-specific processing into unaffected execution paths.

### 7.9 Invalidation Propagation

Propagate invalidation according to actual component dependencies.

For example, loss of authoritative depth state may invalidate dependent liquidity calculations and strategies without invalidating independent trade processing.

Resolve:

- Affected state.
- Dependent capabilities.
- Required admission restrictions.
- Applicable reset or reconstruction policies.
- Recovery prerequisites.
- Conditions for restored readiness.

Restoring valid current market state does not necessarily restore historical indicator correctness.

Preserve acquisition generations and reject obsolete recovery results.

Do not universally restart the complete instance when localized recovery is sufficient.

### 7.10 Shutdown Composition

Generate shutdown behavior according to selected component contracts.

Support applicable:

- Termination of new work admission.
- Resolution or cancellation of outstanding operations.
- Required recording commitment.
- Explicit execution-state handling.
- Worker termination.
- Connection closure.
- Resource release.

Preserve required dependency ordering during shutdown.

Do not impose persistence, queue draining or graceful termination machinery on components that do not require it.

### 7.11 Lifecycle Verification

Verify applicable:

- Initialization dependency ordering.
- Readiness enforcement.
- Historical-to-live continuity.
- Ownership transitions.
- Runtime affinity.
- Generation fencing.
- Localized invalidation and recovery.
- Temporary resource release.
- Shutdown correctness.
- Elimination of bootstrap-related steady-state overhead.

Use compiler validation, conformance suites, compiled-code inspection and comparative benchmarks.

### 7.12 Architectural Principle

Lifecycle composition determines when capabilities are constructed, initialized, activated, invalidated, restored and released.

Generate specialized lifecycle arrangements according to selected component contracts.

Do not impose universal lifecycle interfaces, controllers or runtime state machines.

Initialization complexity must remain isolated from steady-state execution.

Concrete lifecycle representations and transition-generation mechanisms remain TBD.

See:

- [Bootstrap Lifecycle](../../live/infrastructure/bootstrap-lifecycle.md)
- [Recording and State Initialization](../../live/infrastructure/recording-bootstrap.md)
- [Financial Recovery](../../live/recovery/recovery.md)
- [Static Execution Topology](execution-topology.md)

## 8. Static Code Generation

### 8.1 Generation Model

Translate the resolved execution plan into concrete Rust source.

The generated source establishes:

- Concrete component types and generic parameters.
- Component construction and configuration.
- State ownership and borrowing relationships.
- Connection-specific message dispatch.
- Direct computational invocation.
- Required communication boundaries.
- Lifecycle transitions.
- Selected instrumentation and failure handling.

Generate composition logic rather than reimplementing component algorithms.

Production behavior must originate from registered implementations and authoritative SDK interfaces.

### 8.2 Concrete Type Resolution

Resolve applicable specialization dimensions:

| Dimension | Generated realization |
|---|---|
| Implementation | Concrete Rust type. |
| Numerical representation | Concrete numerical type and parameters. |
| Metadata | Required metadata type or zero-sized alternative. |
| Normalization | Selected transformation policies. |
| Integrity | Selected verification and synchronization policies. |
| Storage | Concrete storage and auxiliary indexing implementations. |
| Instrumentation | Individually selected measurement policies. |
| Ownership | Compatible borrowed or owned representations. |

Use generics, associated types and const generics where appropriate.

Do not generate independently maintained implementations for every parameter combination.

Resolve Cargo features at build level. Do not treat Cargo features as independently selectable instance-level parameters.

### 8.3 Component Construction

Generate concrete construction and initialization logic from resolved configurations.

Distinguish:

- Compile-time structural parameters.
- Initialization-time resource parameters.
- Operational configuration.
- Runtime state.

Pass validated typed configuration directly to implementations.

Do not retain untyped configuration containers, runtime component factories or registry references in executing components.

Do not embed credentials or sensitive configuration values into generated source.

### 8.4 Direct Invocation

Generate direct statically resolved calls between components sharing an execution context.

Illustrative composition:

```rust
fn process(&mut self, payload: &[u8]) -> Result<(), Error> {
    let trades = self.decoder.decode(payload)?;
    let trades = self.normalizer.normalize(trades)?;
    self.integrity.accept(trades, &mut self.analytics)?;
    Ok(())
}
```

The example illustrates static wiring rather than a finalized SDK interface.

Support borrowed representations, direct state access and implementation-specific interaction patterns.

Do not introduce mandatory:

- Trait objects.
- Boxed futures or iterators.
- Intermediate event collections.
- Runtime graph traversal.
- Universal execution contexts.
- Queues between directly compatible components.

Preserve applicable asynchronous interfaces and protocol requirements.

### 8.5 Connection-Specific Dispatch

Generate classification and dispatch according to the resolved physical connection and subscription composition.

| Connection composition | Generation strategy |
|---|---|
| Dedicated subscription | Direct invocation where permitted. |
| Multiple feed types | Specialized feed classification. |
| Multiple instruments | Specialized instrument or subscription identification. |
| Binary protocols | Compatible native template dispatch. |
| Larger subscription sets | Generated lookup structures where justified. |

Include only configured subscriptions and required control-message handling.

Share classification and decoding work wherever supported.

Preserve native identity, heartbeat, acknowledgment and error semantics.

Do not generate unnecessary routing layers between downstream computational components.

### 8.6 Representation and Computational Specialization

Support native, separated and fused processing arrangements.

Generate the shortest contract-compatible processing path.

Eliminate unnecessary:

- Field extraction.
- Metadata materialization.
- Quantity conversions.
- Numerical representation conversions.
- Intermediate canonical structures.
- Snapshot differencing.
- Change collection.
- Repeated traversal.
- Duplicate computational state.

Reuse equivalent calculations across compatible consumers.

Use registered fused implementations or statically composable interfaces where available.

Do not automatically invent new financial algorithms or assume that compiler inlining guarantees successful computational fusion.

### 8.7 Optional Capability Elimination

Generate only selected capabilities and their required dependencies.

| Disabled capability | Excluded machinery |
|---|---|
| Trade deduplication | Identity history and associated checks. |
| Optional sequence verification | Unnecessary sequence extraction and processing. |
| Quantity conversion | Unrequested conversion arithmetic. |
| Auxiliary indexing | Index storage and maintenance. |
| Recording | Persistence and encoding dependencies. |
| Individual metrics | Corresponding timers, counters and aggregation state. |
| Bootstrap | Historical initialization machinery where not required. |

Use structural specialization, zero-sized policies and dependency exclusion where appropriate.

Preserve mandatory validation and reconstruction guarantees.

Do not substitute runtime Boolean checks for statically resolved capability exclusion.

Retain runtime optionality where native message availability genuinely varies.

### 8.8 Ownership and Communication Generation

Generate component ownership according to the resolved execution topology.

Within execution groups, prefer direct invocation and borrowing.

Across execution groups, generate only the required communication mechanisms.

Preserve:

- Required ordering.
- Message boundaries.
- Ownership and lifetime constraints.
- Buffer validity.
- Runtime affinity.
- Backpressure and failure semantics.

Apply Send and Sync bounds only where required by actual execution boundaries.

Do not introduce shared ownership or synchronization merely to simplify generated code.

### 8.9 Lifecycle Generation

Generate distinct concrete compositions for applicable lifecycle phases.

Support ownership transfer from initialization into steady-state execution.

Generate recovery and invalidation paths according to affected component dependencies.

Release temporary initialization resources before entering ordinary processing.

Do not retain unnecessary bootstrap-specific branches, buffers, workers or synchronization mechanisms.

Generate shutdown behavior according to selected component requirements.

### 8.10 Generated Source Organization

Generated source must remain:

- Deterministic.
- Inspectable.
- Reproducible.
- Traceable to the resolved execution plan.
- Suitable for ordinary Rust compiler diagnostics.

Maintain associations between generated source locations and originating components, configuration properties and bindings.

Treat generated source as a reproducible construction artifact rather than manually maintained application code.

Keep component implementations independent of generated instance source.

Avoid embedding component-specific construction rules directly into the general-purpose generator where reusable construction declarations are sufficient.

### 8.11 Generation Verification

Verify generated compositions using:

- Rust compilation and targeted compatibility probes.
- Applicable composition conformance suites.
- Differential comparison against equivalent handwritten compositions.
- Compiled-code inspection.
- Comparative performance benchmarks.

Inspect applicable:

- Remaining dynamic dispatch.
- Redundant branches.
- Unnecessary allocations.
- Intermediate materialization.
- Repeated parsing.
- Synchronization overhead.
- Disabled capability elimination.
- Bootstrap-related steady-state overhead.

Successful compilation establishes static feasibility, not zero abstraction overhead or financial correctness.

### 8.12 Architectural Principle

The execution plan describes resolved composition.

Code generation realizes that composition through concrete Rust types, ownership and direct execution wiring.

The compiler optimizes the resulting implementation.

Conformance and benchmarking establish correctness and performance evidence.

Generated instances must remain independent of Builder, Registry and development infrastructure during execution.

The [implementation guide](../../../../workshop/builder/README.md#build-a-standalone-diagnostic-executable)
describes the Python emitters, concrete Rust calls, private workspaces
and artifact layout for current diagnostics. Other constructors remain open.

See:

- [Connection-Specific Dispatch Specialization](dispatch-specialization.md)
- [Parsing Pipeline Composition](parsing-composition.md)
- [Financial Representation Specialization](representation-specialization.md)
- [Static Execution Topology](execution-topology.md)


## 9. Compilation

### 9.1 Compilation Model

Builder translates generated Rust compositions into independently executable artifacts using reproducible build configurations.

Compilation must support:

- Concrete dependency resolution.
- Cargo feature resolution.
- Compiler profile selection.
- Deployment-target specialization.
- Optional compiler optimization stages.
- Compilation diagnostics.
- Executable verification.

Reuse existing Rust and Cargo infrastructure.

Do not implement custom compilation infrastructure where established tools are sufficient.

### 9.2 Build Specification

Generate an explicit build specification from the resolved execution plan.

| Domain | Required information |
|---|---|
| Source | Generated composition and selected implementation revisions. |
| Dependencies | Required crates, versions and dependency sources. |
| Features | Resolved Cargo feature configuration. |
| Toolchain | Rust compiler, Cargo and applicable LLVM versions. |
| Target | Architecture, operating system and ABI. |
| CPU | Target CPU and required instruction-set capabilities. |
| Profile | Optimization and code-generation settings. |
| Verification | Applicable compilation and executable validation requirements. |

The build specification must be independently inspectable and reproducible.

Distinguish build-time configuration from operational instance configuration.

### 9.3 Dependency and Feature Resolution

Include only dependencies required by the selected composition and its necessary infrastructure.

Resolve applicable:

- Component dependencies.
- SDK contract dependencies.
- Runtime and transport dependencies.
- Numerical and representation dependencies.
- Platform-specific dependencies.
- Selected operational instrumentation.

Account for Cargo feature unification across the complete dependency graph.

Do not assume features can independently specialize different instances of the same component within one executable.

Use concrete types and generic parameters for instance-level specialization.

Exclude Registry, Conformance, Benchmarking and other development infrastructure from production dependencies.

Preserve resolved dependency identities and lockfile information.

### 9.4 Compiler Profiles

Support independently selectable compiler profiles.

| Parameter | Candidate configurations |
|---|---|
| Optimization level | Standard release and alternative optimization levels. |
| LTO | Disabled, Thin LTO, Fat LTO. |
| Codegen units | Compatible partition counts. |
| Incremental compilation | Development-oriented or disabled. |
| Panic strategy | Unwind or abort where compatible. |
| Overflow checks | Required contractual behavior. |
| Debug assertions | Explicitly selected configuration. |
| Debug information | Applicable diagnostic and profiling requirements. |
| CPU specialization | Generic, native or explicit deployment target. |
| PGO | Disabled or profile-guided compilation. |

Establish standard optimized release compilation as the initial baseline.

Treat alternative compiler profiles as measurable performance candidates.

Do not assume maximum optimization settings produce minimum execution latency.

Preserve financial semantics, numerical guarantees and required failure behavior.

### 9.5 Deployment-Target Specialization

Resolve compilation targets against the intended deployment environment rather than exclusively the build environment.

Support:

- Portable architecture-compatible builds.
- Explicit deployment CPU specialization.
- Build-host specialization for compatible local deployment.
- Separate artifacts for incompatible deployment targets.

Use `target-cpu=native` only where build-host specialization is appropriate.

Do not generate executables requiring unsupported CPU instructions.

Account for applicable architecture, ABI, runtime library and operating-system constraints.

Builder declares artifact requirements. Runner validates actual deployment compatibility.

### 9.6 Compilation Isolation

Keep generated instance builds isolated from unrelated Workspace modifications and incompatible build configurations.

Support independent compilation of:

- Trading instances.
- Recorder instances.
- Experimental compositions.
- Benchmark executables.
- Instrumented verification builds.
- Alternative compiler configurations.

Do not require recompiling unrelated component implementations unnecessarily.

Reuse compatible Cargo build caches.

Do not reuse incompatible compilation products merely because their generated source is identical.

### 9.7 Profile-Guided Optimization

Support optional LLVM profile-guided optimization for selected executable compositions.

    Resolved composition
            ↓
    Instrumented compilation
            ↓
    Representative workload execution
            ↓
    Profile collection and merging
            ↓
    Profile-guided compilation
            ↓
    Independent correctness and performance verification

Reuse Workshop benchmark workloads and historical observations for profile generation.

Ensure profiling workloads exercise the actual selected implementations and relevant execution paths.

Validate compatibility between collected profiles, source revisions, toolchain and build configuration.

Use independent representative workloads for final comparative verification.

Do not retain PGO training instrumentation in deployment artifacts.

Do not require PGO for ordinary instance construction.

Retain PGO-optimized artifacts only where applicable correctness and performance evidence justify their selection.

### 9.8 Compilation and Optimizer Separation

Builder provides configurable compilation capabilities.

Optimizer may evaluate alternative:

- Optimization levels.
- LTO configurations.
- Codegen-unit counts.
- CPU specialization settings.
- Compatible compiler options.
- PGO configurations.

Builder must remain usable without automated compiler optimization.

Treat compilation duration, compilation memory consumption and executable size as additional optimization considerations.

Do not launch optimization campaigns implicitly during ordinary instance construction.

### 9.9 Compilation Diagnostics

Preserve compiler diagnostics and associate failures with the originating execution plan.

Distinguish:

- Invalid generated source.
- Incompatible concrete interfaces.
- Unsatisfied ownership or lifetime constraints.
- Incompatible dependency or feature configurations.
- Unsupported deployment targets.
- Toolchain failures.
- Resource exhaustion.

Compilation failures must not trigger silent substitution of user-selected implementations or relaxation of mandatory requirements.

Expose actionable diagnostics to Forge and development tooling.

### 9.10 Compilation Verification

Verify applicable:

- Concrete component construction.
- Interface and ownership compatibility.
- Dependency and feature resolution.
- Deployment-target compatibility.
- Required numerical and financial behavior.
- Disabled capability elimination.
- Static dispatch.
- Compiler-profile correctness.

Use compiled-code inspection and comparative benchmarks where performance guarantees require verification.

Successful compilation establishes executable feasibility but does not independently establish financial correctness or performance superiority.

### 9.11 Build Provenance and Reuse

Associate compiled artifacts with their complete build identities.

Preserve:

- Implementation and source revisions.
- Generated source identity.
- Resolved dependency identities.
- Structural specialization parameters.
- Compiler and toolchain configuration.
- Target architecture and CPU requirements.
- Relevant profile-guided optimization artifacts.

Reuse previously compiled artifacts only when their build identities and compatibility requirements match.

Changes to purely operational configuration must not require recompilation unless explicitly specialized.

Artifact identity, persistence, caching and retrieval are specified separately.

### 9.12 Architectural Principle

Compilation realizes a resolved composition as machine code.

Compiler settings are independently selectable within applicable correctness and deployment constraints.

Reuse established Rust compilation infrastructure.

Evaluate compiler optimizations empirically rather than assuming aggressive settings improve performance.

Concrete build orchestration, compiler-profile schemas and PGO automation mechanisms remain TBD.

See:

- [Rust Compiler Optimization](compiler-tuning.md)
- [Profile-Guided Optimization](profile-guided-optimization.md)

## 10. Artifact Management

### 10.1 Artifact Model

An artifact is a compiled realization of a resolved composition and build specification.

Artifacts must remain independently executable without requiring Builder, Registry, Conformance or Benchmarking infrastructure.

Distinguish executable identity, configuration identity and running instance identity.

Multiple instances may execute the same artifact with different compatible operational configurations.

### 10.2 Identity Model

| Identity | Responsibility |
|---|---|
| Specification identity | User-defined construction requirements. |
| Composition identity | Resolved implementations, representations and execution topology. |
| Build identity | Complete compilation inputs and structural specialization. |
| Artifact identity | Identity of the resulting executable and associated build products. |
| Configuration identity | Resolved operational parameters. |
| Instance identity | Individual deployment or running process. |

Do not conflate implementation versions, build identities and executable identities.

Equivalent build identities permit artifact reuse but do not independently guarantee byte-identical compilation results.

Preserve a content digest of the actual executable.

### 10.3 Build Fingerprint

Derive deterministic build identities from applicable:

- Generated source.
- Component implementation revisions.
- SDK contract and interface revisions.
- Structural configuration.
- Execution topology.
- Resolved dependency identities and lockfile.
- Cargo features.
- Rust toolchain.
- Compiler and linker configuration.
- Target architecture and CPU requirements.
- Relevant build scripts and external build inputs.
- PGO profile identity.

Include all inputs capable of materially changing generated machine code.

Do not include unrelated Workspace modifications or purely operational configuration.

Do not include credentials or sensitive configuration values.

### 10.4 Artifact Contents

Associate each artifact with an inspectable manifest.

| Content | Responsibility |
|---|---|
| Executable | Compiled instance. |
| Execution plan | Resolved computational composition. |
| Build specification | Reproducible compilation configuration. |
| Generated source | Traceable construction output. |
| Configuration schema | Admissible operational parameters. |
| Deployment requirements | Platform, CPU and runtime dependencies. |
| Conformance references | Applicable correctness evidence. |
| Benchmark references | Applicable performance evidence. |
| Provenance | Source, dependency and construction identities. |

Large or independently stored artifacts may be referenced through immutable identifiers.

Do not require all associated development information to be distributed with deployment executables.

### 10.5 Artifact Caching

Reuse existing artifacts when complete build identities match.

    Resolved build specification
                ↓
    Calculate build fingerprint
                ↓
    Search artifact cache
           /          \
        Found        Missing
          ↓             ↓
       Validate       Compile
          ↓             ↓
        Reuse         Commit

Validate cached artifact integrity and deployment compatibility before reuse.

Distinguish artifact-cache reuse from Cargo intermediate-build caching.

Do not invalidate compatible artifacts merely because unrelated components have changed.

Missing, incomplete or corrupted artifacts must not be treated as valid cache entries.

### 10.6 Recompilation Requirements

| Modification | Expected behavior |
|---|---|
| Component implementation revision | Recompile. |
| Numerical representation | Recompile. |
| Structural metadata specialization | Recompile. |
| Execution topology | Recompile. |
| Compile-time instrumentation selection | Recompile. |
| Compiler configuration | Recompile. |
| Target CPU configuration | Recompile. |
| Operational timeout | Reuse where not structurally specialized. |
| Runtime instrument parameters | Reuse where supported by the compiled composition. |
| Credentials | Reuse executable. |
| Unrelated Workspace changes | Reuse executable. |

Actual recompilation requirements derive from the complete resolved build specification.

Do not infer structural or operational classification solely from parameter names.

### 10.7 Persistence and Commitment

Initially store executables, generated source, manifests and associated build products in Workspace-managed filesystem storage.

Reuse existing PostgreSQL infrastructure where structured artifact discovery and evidence associations are required.

Keep large binary artifacts outside PostgreSQL.

Support:

- Immutable committed artifacts.
- Atomic artifact commitment.
- Concurrent construction attempts.
- Integrity validation.
- Failed-build isolation.
- Reproducible artifact retrieval.

Incomplete builds must not become discoverable as committed executable artifacts.

Do not overwrite existing immutable artifacts during subsequent builds.

### 10.8 Verification Status

Distinguish artifact availability from verification and deployment eligibility.

| Status | Meaning |
|---|---|
| Compiled | Compilation completed successfully. |
| Verified | Applicable correctness requirements satisfied. |
| Benchmarked | Applicable performance measurements available. |
| Deployment-eligible | Required correctness and deployment constraints satisfied. |

These properties are independently established.

Compilation does not independently establish correctness.

Benchmarking does not independently establish deployment eligibility.

Evidence invalidation must affect artifact eligibility without destroying historical artifact provenance.

### 10.9 Deployment Boundary

Builder produces executable artifacts and declares their deployment requirements.

Runner owns:

- Artifact selection and retrieval.
- Host compatibility validation.
- Operational configuration.
- Credential provisioning.
- CPU and resource assignment.
- Process initialization and supervision.

Do not embed deployment-specific credentials or mutable host configuration into executable artifacts.

Permit multiple deployments of the same compatible artifact.

Production execution must remain independent of artifact discovery and construction infrastructure.

### 10.10 Artifact Retention

Support explicit retention and removal policies.

Distinguish:

- Deployment artifacts.
- Experimental artifacts.
- Benchmark executables.
- PGO training artifacts.
- Temporary compilation products.
- Superseded artifacts.

Preserve artifacts referenced by active deployments or explicitly retained experiments.

Allow removal of unreferenced artifacts and reproducible intermediate build products.

Do not delete correctness or performance provenance merely because an associated executable has been removed.

For private C06 builds, [explicit intermediate cleanup](compiler-tuning.md#5-private-intermediate-retention)
preserves published artifacts and all receipts. Removing published builds
requires authoritative deployment and experiment references. The current
diagnostic store does not track those references.

### 10.11 Reproducibility

Preserve sufficient construction information to reconstruct equivalent builds.

Record applicable source, dependency, toolchain, configuration and environment identities.

Distinguish reproducible construction from byte-for-byte deterministic compilation.

Do not claim deterministic binary reproduction unless independently verified.

### 10.12 Architectural Principle

Implementation identity establishes what is selected.

Composition identity establishes how implementations interact.

Build identity establishes what must be compiled.

Artifact identity establishes what was actually produced.

Instance identity establishes what is executing.

Separate these identities to enable reliable caching, independent deployment, comparative experimentation and reproducible construction.

Concrete fingerprint algorithms, manifest schemas, storage layout and retention mechanisms remain TBD.


## 11. Composition Verification

### 11.1 Verification Model

Verify generated compositions at multiple levels.

| Level | Verification objective |
|---|---|
| Specification | Validity and consistency of user requirements. |
| Compatibility | Satisfaction of component requirements and guarantees. |
| Execution plan | Global composition constraints and resource feasibility. |
| Compilation | Concrete type, ownership and dependency compatibility. |
| Behavioral | Correct interaction between generated components. |
| Structural | Elimination of unnecessary execution machinery. |
| Performance | Empirical characteristics of the complete executable. |
| Deployment | Compatibility with the intended execution environment. |

Successful verification at one level does not independently establish correctness at subsequent levels.

### 11.2 Responsibility Separation

| Subsystem | Responsibility |
|---|---|
| Builder | Determine required verification and coordinate its execution. |
| SDK | Authoritative contracts and verification requirements. |
| Conformance | Execute correctness verification and establish evidence. |
| Benchmarking | Execute performance experiments and establish measurements. |
| Registry | Associate evidence with implementation revisions. |
| Rust compiler | Establish static feasibility. |
| Runner | Validate actual deployment conditions. |

Reuse existing verification infrastructure.

Do not implement independent testing or benchmarking frameworks within Builder.

### 11.3 Verification Planning

Derive verification requirements from the resolved execution plan.

Account for:

- Selected implementations and specializations.
- Component bindings and representation conversions.
- Execution topology and communication boundaries.
- Shared-state ownership.
- Lifecycle and recovery arrangements.
- Enabled integrity and instrumentation policies.
- Deployment and compilation constraints.

Reuse applicable existing conformance evidence.

Generate additional verification cases where composition introduces guarantees not established by individual component verification.

Do not repeat unrelated verification solely because a new instance is constructed.

### 11.4 Static Verification

Use Rust compilation and targeted compilation probes to establish:

- Concrete interface compatibility.
- Generic and associated type compatibility.
- Ownership and lifetime constraints.
- Required Send and Sync properties.
- Feature and dependency compatibility.
- Valid component construction.
- Valid lifecycle ownership transitions.

Reuse applicable compile-pass and compile-fail verification mechanisms.

Compilation must not substitute for semantic verification.

### 11.5 Behavioral Verification

Verify observable behavior of the complete generated composition.

Applicable scenarios include:

- Native message classification and decoding.
- Numerical and financial normalization.
- Integrity admission and recovery.
- Market-state reconstruction.
- Auxiliary state consistency.
- Analytical calculations.
- Multi-stream ordering and causal reference selection.
- Strategy and execution interactions.

Use independently established expected results and applicable reference implementations.

Compare equivalent compositions through differential verification.

Preserve distinctions between native, canonical and approximate financial contracts.

### 11.6 Execution Topology Verification

Verify behavior introduced by the selected execution arrangement.

Applicable requirements include:

- Message ordering and completeness.
- Ownership transfer.
- Buffer lifetime validity.
- State consistency.
- Backpressure and overload behavior.
- Runtime affinity.
- Worker termination.
- Failure propagation.

Compare alternative execution topologies under equivalent financial contracts.

Do not assume multithreaded compositions preserve single-threaded semantics without verification.

### 11.7 Lifecycle Verification

Verify applicable:

- Initialization dependency ordering.
- Subscription and financial readiness.
- Historical-to-live reconciliation.
- Bootstrap ownership transitions.
- Recovery generation fencing.
- State invalidation propagation.
- Restoration of dependent computational state.
- Shutdown and resource release.

Prevent uninitialized, partially reconstructed or invalidated state from reaching consumers requiring authoritative inputs.

### 11.8 Structural Verification

Verify declared specialization properties through compiled-code inspection and appropriate resource measurements.

| Property | Verification objective |
|---|---|
| Static dispatch | No unintended dynamic dispatch. |
| Disabled capabilities | No unnecessary state or processing. |
| Representation specialization | No redundant materialization or conversion. |
| Communication specialization | No unnecessary queues or synchronization. |
| Metadata specialization | No unused extraction or storage. |
| Bootstrap isolation | No persistent initialization overhead. |
| Instrumentation exclusion | No disabled measurement operations. |
| Allocation guarantees | No unexpected allocations within declared operating conditions. |

Compare generated compositions against equivalent handwritten or direct-call implementations where appropriate.

Do not infer zero abstraction overhead solely from static dispatch, generics or compiler optimization settings.

### 11.9 Performance Verification

Reuse Workshop Benchmarking workloads and measurement backends.

Evaluate applicable:

- End-to-end processing latency.
- Tail latency.
- Sustainable throughput.
- CPU and memory consumption.
- Allocation behavior.
- Communication overhead.
- Initialization and recovery costs.
- Performance under representative bursts and sustained load.

Preserve equivalent financial guarantees during comparative evaluation.

Distinguish required performance constraints from optional optimization objectives.

Missing comparative performance evidence does not independently invalidate an otherwise correct composition.

Do not require extensive benchmarking for every ordinary instance construction.

### 11.10 Verification Evidence

Associate composition verification results with applicable:

- Execution plan identity.
- Build identity.
- Executable artifact identity.
- Component and contract revisions.
- Resolved configurations.
- Verification suite and fixture identities.
- Compiler and execution environment.
- Verified requirements and applicability conditions.
- Outcomes and unresolved limitations.

Reuse existing PostgreSQL Conformance and Benchmarking evidence infrastructure.

Preserve historical verification results.

Do not duplicate evidence persistence mechanisms within Builder.

### 11.11 Evidence Reuse and Invalidation

Reuse verification evidence only within its established applicability domain.

Determine affected verification requirements when changes occur in:

- Component implementations.
- Contracts.
- Structural specialization.
- Execution topology.
- Generated wiring.
- Dependencies.
- Compiler configuration.
- Verification fixtures and assumptions.
- Relevant deployment conditions.

Reverify affected guarantees rather than invalidating all evidence indiscriminately.

Changes to operational configuration require reassessment where existing guarantees depend on those parameters.

Do not automatically transfer executable-specific verification results between different build configurations.

### 11.12 Deployment Eligibility

Distinguish:

| State | Meaning |
|---|---|
| Resolved | Execution plan constructed. |
| Compiled | Executable artifact produced. |
| Partially verified | Some required evidence remains unavailable. |
| Verified | All applicable mandatory correctness requirements satisfied. |
| Benchmarked | Applicable performance evidence available. |
| Deployment-eligible | Mandatory correctness, performance and deployment requirements satisfied. |

Allow experimental compositions without complete verification.

Clearly identify their unresolved guarantees.

Do not permit unverified experimental artifacts to be presented as verified production compositions.

Required runtime financial validation remains active independently of development-time verification.

### 11.13 Verification Diagnostics

Report:

- Failed requirement.
- Affected component, binding or execution context.
- Verification method and observed failure.
- Applicable configuration and artifact identity.
- Missing or invalidated evidence.
- Relevant corrective alternatives where known.

Distinguish correctness failures, compilation failures, measurement uncertainty and unavailable verification evidence.

Do not silently weaken requirements to achieve successful verification.

### 11.14 Architectural Principle

Component conformance establishes individual guarantees.

Composition verification establishes that those guarantees remain valid when implementations interact.

Structural verification establishes whether specialization achieves its declared execution properties.

Benchmarking establishes empirical performance.

Builder coordinates these mechanisms without duplicating their infrastructure.

Concrete verification-plan schemas, evidence reuse algorithms and generated verification mechanisms remain TBD.


## 12. Extensibility

### 12.1 Extension Model

Builder must support independently developed implementations and evolving SDK contracts.

Distinguish extension categories:

| Extension | Expected integration |
|---|---|
| New implementation | Registration against existing contracts. |
| New numerical representation | Representation declarations and applicable compatibility constraints. |
| New financial representation | Supported semantic and interface contracts. |
| New configuration parameter | Implementation-owned typed schema. |
| New capability | SDK contract and corresponding implementation declarations. |
| New composition pattern | Reusable resolution and construction rules. |
| New execution mechanism | Compatible topology and communication generation. |

Adding an implementation satisfying existing contracts should not require modifying Builder's core logic.

New capabilities or interaction semantics may require explicit Builder extensions.

### 12.2 Implementation Extension

Integrate new implementations through:

1. Authoritative SDK contract implementation.
2. Implementation metadata declaration.
3. Typed configuration definition.
4. Concrete construction information.
5. Registry registration.
6. Applicable conformance verification.
7. Optional performance evidence.

Builder discovers compatible registered implementations through Registry.

Do not require manually extending a central enumeration of every available component implementation.

Do not require runtime plugin loading or dynamic dispatch.

### 12.3 Contract Extension

Support independent evolution of SDK capabilities and contracts.

New contracts must define applicable:

- Financial and operational semantics.
- Typed interaction interfaces.
- Machine-readable requirements.
- Compatibility properties.
- Verification requirements.

Builder must consume structured contract requirements rather than embedding financial semantics within general-purpose resolution algorithms.

Extend compatibility resolution where genuinely new requirement classes cannot be represented by existing mechanisms.

Do not introduce a universal contract language before concrete requirements justify it.

### 12.4 Representation Extension

Allow developers to introduce alternative:

- Numerical types.
- Financial structures.
- Native exchange representations.
- Metadata layouts.
- Borrowed and owned representations.
- Storage and communication representations.

Resolve compatibility through declared semantics, concrete types and applicable evidence.

Do not require new representations to implement a universal conversion interface.

Introduce explicit adapters only where necessary and financially valid.

### 12.5 Construction Extension

Support reusable construction declarations describing how registered implementations are instantiated and connected.

Allow implementation-specific construction requirements without embedding them into the general-purpose generator.

Prefer existing Rust interfaces, generics and associated types.

Introduce specialized generation mechanisms only where ordinary construction declarations are insufficient.

Do not require custom procedural macros, reflection or a universal code-generation language.

### 12.6 Composition Pattern Extension

Support reusable composition patterns for capabilities requiring coordinated resolution.

Examples:

- Native, separated and fused decoding.
- Storage and auxiliary-index composition.
- Protocol-specific integrity and recovery.
- Connection allocation and specialized dispatch.
- Bootstrap and steady-state ownership transitions.

Keep domain-specific composition rules separate from general compatibility and execution-plan mechanisms.

New patterns must preserve mandatory requirements, explicit user selections and applicable evidence.

### 12.7 Execution Extension

Allow additional execution and communication implementations without changing financial component algorithms.

Support extensions involving:

- Networking runtimes.
- Worker arrangements.
- Ownership-transfer mechanisms.
- Buffering and communication implementations.
- Specialized computational resources.

Validate applicable ownership, concurrency, ordering, lifecycle and resource constraints.

Do not impose new execution requirements on unrelated components.

### 12.8 Versioning and Compatibility

Preserve independent contract and implementation versioning.

Extensions must not silently alter existing:

- Contract semantics.
- Registered implementation revisions.
- Resolved configurations.
- Execution plans.
- Build identities.
- Verification evidence.

Reassess affected compatibility and conformance guarantees when interfaces or semantics change.

Use explicit migration or adaptation mechanisms where necessary.

Preserve reproducibility of previously constructed artifacts.

### 12.9 Verification Requirements

Every extension must satisfy applicable:

- Metadata consistency.
- Configuration validation.
- Contract conformance.
- Compiler compatibility.
- Composition verification.
- Reproducible construction.

Performance-oriented extensions require comparative evidence before being preferred on empirical grounds.

Unverified extensions may participate in controlled development experiments but must not be presented as verified production alternatives.

### 12.10 Extension Boundaries

Keep extension discovery, registration, compatibility resolution and generation outside production execution.

Do not introduce mandatory:

- Runtime reflection.
- Dynamic implementation loading.
- Registry dependencies.
- Universal component factories.
- Generalized runtime scheduling.
- Compatibility layers for unrelated implementations.

Generated instances retain only selected executable functionality.

### 12.11 Architectural Principle

Builder must remain extensible without becoming a universal computational framework.

Reuse existing resolution and generation mechanisms wherever sufficient.

Introduce new mechanisms when concrete contracts, implementations or execution requirements justify them.

Prefer extending declarative implementation properties over modifying core Builder algorithms.

Concrete extension interfaces and registration mechanisms remain TBD pending representative implementations.



