# SDK Design

## 1. SDK Structural Model

The SDK consists of independently consumable abstractions rather than a monolithic framework. Component implementations consume only the SDK functionality required by their contracts.

### 1.1 Functional Decomposition

| Layer | Responsibility | Consumption |
|---|---|---|
| Core | Contracts, typed interfaces, execution and lifecycle abstractions, error semantics. | Components, Lab, Live |
| Development | Configuration schemas, metadata declarations, development utilities. | Component developers, Workshop |
| Verification | Shared verification conventions and reusable testing abstractions. | Conformance and benchmarking suites |

These are logical boundaries. Separate Cargo crates should be introduced where dependency isolation provides concrete value.

### 1.2 Dependency Constraints

```text
SDK Development ──→ SDK Core ──→ Shared
SDK Verification ─→ SDK Core
Components ───────→ SDK Core
Components ───────→ Shared
```

SDK Core must remain independent of serialization frameworks, schema generation, registry infrastructure and measurement backends unless a specific core contract genuinely requires such functionality.

Development and verification dependencies must not become mandatory production dependencies.

### 1.3 Contract-oriented Interfaces

The SDK exposes independently composable interfaces rather than requiring every component to implement a universal abstraction.

Illustrative example:

```rust
pub trait Update {
    type Input;
    type Output;
    type Error;

    fn update(
        &mut self,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Error>;
}

pub trait Reset {
    fn reset(&mut self);
}
```

A component may implement either or both interfaces. Neither is universally mandatory.

These traits illustrate interface separation, not finalized SDK interfaces.

### 1.4 Implementation Adaptation

The SDK must support integrating existing functionality without modifying its architectural ownership.

Rust's orphan rules prevent a component crate from implementing an SDK trait directly for a type defined in `shared` when neither is local to that crate. A component-owned newtype provides the appropriate adaptation boundary.

```rust
pub struct BTreeBook {
    inner: BookStore,
}
```

The adapter remains statically dispatched and can be optimized through inlining.

### 1.5 Abstraction Criteria

Introduce an SDK abstraction only when it:

- Expresses a meaningful component contract.
- Enables genuine composition, substitution or verification.
- Preserves ownership and representation flexibility.
- Does not impose unnecessary execution overhead.
- Cannot be adequately expressed through existing abstractions.

### 1.6 Architectural Principle

SDK Core defines interaction. Development infrastructure describes implementations. Verification infrastructure establishes evidence.

The SDK must not become the mechanism that executes, discovers or orchestrates components.

Concrete crate boundaries and Rust interfaces remain provisional until representative implementations establish their requirements.

## 2. Contract Representation

The SDK must represent contracts in forms suitable for developers, the Rust compiler, Workshop validation and conformance infrastructure. These forms serve different purposes but must not become competing sources of truth.

### 2.1 Representation Layers

| Layer | Responsibility |
|---|---|
| Semantic specification | Authoritative behaviour, invariants, preconditions and guarantees. |
| Rust interfaces | Statically enforceable types, operations, ownership and capability requirements. |
| Machine-readable specification | Properties required for automated compatibility validation. |
| Conformance evidence | Verification results associated with individual contractual requirements. |

Rust traits cannot express every semantic guarantee. Conversely, declarative specifications cannot replace compile-time type verification.

### 2.2 Requirement Representation

Each contract requirement must have a stable identifier and distinguish:

| Property | Purpose |
|---|---|
| Requirement | Behaviour or constraint being established. |
| Preconditions | Conditions under which the requirement applies. |
| Guarantee | Behaviour promised under those conditions. |
| Applicability | Mandatory, optional or conditional. |
| Verification | Appropriate methods for establishing compliance. |

Conditional guarantees may depend on configuration, representation, operational state or execution environment.

### 2.3 Concrete Example

Consider an illustrative best-price query contract:

```rust
pub trait BestPrice {
    type Error;

    fn best_price(
        &self,
        side: BookSide,
    ) -> Result<Option<Price>, Self::Error>;
}
```

The Rust interface establishes type and borrowing constraints but does not establish financial correctness.

The corresponding semantic requirements could include:

| Requirement ID | Guarantee |
|---|---|
| `BEST_PRICE.BID` | Return the highest available bid. |
| `BEST_PRICE.ASK` | Return the lowest available ask. |
| `BEST_PRICE.EMPTY` | Return `None` for an empty, valid book side. |
| `BEST_PRICE.INVALID` | Reject queries against invalid book state. |
| `BEST_PRICE.READ_ONLY` | Preserve observable market state during queries. |

Each requirement can be independently verified and associated with conformance evidence.

The Rust interface and requirement identifiers are illustrative, not finalized SDK definitions.

### 2.4 Machine-readable Contracts

Contract properties required for automated compatibility resolution must be represented structurally rather than exclusively through natural-language descriptions.

Do not develop a universal contract specification language prematurely.

Begin with typed declarations for concrete requirements exposed by representative components. Extend the representation as new compatibility dimensions emerge.

### 2.5 Source-of-truth Policy

- Canonical financial definitions remain in `shared`.
- Rust interfaces define statically enforceable interaction requirements.
- Semantic specifications define behavioural requirements.
- Machine-readable declarations reference authoritative requirements.
- Implementation metadata declares supported contracts and additional guarantees.
- Conformance evidence establishes the verified scope of those declarations.

Generate derived representations where practical. Do not manually maintain equivalent definitions across multiple sources.

### 2.6 Architectural Principle

Contracts combine static constraints, semantic requirements and machine-readable properties; implementations declare compliance; conformance establishes evidence.

The Builder compatibility graph consumes these representations but does not determine their underlying semantics.

Concrete declaration formats, requirement schemas and generation mechanisms remain TBD.

## 3. Rust Interface Architecture

The SDK must translate semantic contracts into narrow, composable Rust interfaces without imposing unnecessary ownership, allocation or execution constraints.

### 3.1 Interface Granularity

Prefer capability-specific traits over comprehensive component interfaces.

An order book may expose independent capabilities:

```rust
pub trait ApplyUpdate {
    type Update;
    type Error;

    fn apply(&mut self, update: Self::Update)
        -> Result<(), Self::Error>;
}

pub trait BestPrice {
    type Error;

    fn best_price(&self, side: BookSide)
        -> Result<Option<Price>, Self::Error>;
}
```

Consumers depend only on required capabilities. Additional capabilities must not require modifications to unrelated consumers.

### 3.2 Interface Representation

| Mechanism | Application |
|---|---|
| Associated types | Implementation-selected representations. |
| Generic parameters | Caller-selected types and interchangeable dependencies. |
| Generic associated types | Lifetime-dependent outputs and borrowed representations. |
| Trait bounds | Required capabilities and compile-time constraints. |
| Inherent methods | Implementation-specific operations outside shared contracts. |

Do not introduce generics where concrete canonical types already satisfy the requirements.

### 3.3 Output Cardinality

Interfaces must accommodate different output production patterns without requiring heap-allocated collections.

| Pattern | Candidate mechanism |
|---|---|
| Exactly one output | Direct return value. |
| Optional output | `Option<T>`. |
| Multiple outputs | Iterator, generic callback or reusable output buffer. |
| Borrowed state | References or lifetime-dependent views. |
| External side effect | Contract-specific operation result. |

Select mechanisms according to ownership, atomicity, failure semantics and measured execution costs.

### 3.4 Borrowed Representations

Interfaces must support outputs borrowing from inputs or component-owned state.

```rust
pub trait View {
    type Output<'a>
    where
        Self: 'a;

    fn view(&self) -> Self::Output<'_>;
}
```

Borrowed interfaces must not impose unnecessary cloning, ownership transfer or `'static` lifetime constraints.

### 3.5 Synchronous and Asynchronous Interfaces

Synchronous computation remains synchronous by default. Asynchronous interfaces are introduced where external interaction or execution semantics require them.

Use statically resolved futures without mandatory boxing, task spawning or executor-specific dependencies.

### 3.6 Interface Composition

Consumers may express compound capability requirements through trait bounds:

```rust
fn inspect<B: ApplyUpdate + BestPrice>(book: &B) {
    // Consumer logic
}
```

Composite traits should represent genuine recurring contractual requirements, not arbitrary combinations of interfaces.

### 3.7 Architectural Principle

Interfaces express required capabilities without prescribing internal representations or physical execution mechanisms.

Prefer the narrowest interface preserving semantic correctness, representation flexibility and compiler optimization opportunities.

All Rust examples are illustrative. Concrete signatures remain provisional until validated against representative component implementations.

## 4. Type System and Specialization

The SDK must preserve implementation and representation flexibility during development while allowing Live to resolve concrete component types and structural configuration during compilation.

### 4.1 Specialization Dimensions

| Dimension | Mechanism |
|---|---|
| Implementation selection | Concrete types and generic parameters. |
| Data representation | Associated types and generic parameters. |
| Structural parameters | Const generics and associated constants. |
| Algorithm selection | Concrete implementations or type-level policies. |
| Optional functionality | Cargo features and conditional compilation. |
| Operational parameters | Validated runtime fields. |

Specialization mechanisms must remain independent wherever their requirements differ.

### 4.2 Structural Specialization

Structural parameters may determine concrete types, memory layouts or algorithmic behaviour.

Illustrative example:

```rust
pub struct RollingMean<const N: usize> {
    samples: [f64; N],
    // Additional state
}
```

Different instances can coexist within the same executable:

```rust
let fast = RollingMean::<16>::new();
let slow = RollingMean::<128>::new();
```

The compiler knows both capacities and may optimize their implementations independently.

Compile-time specialization must not be mandatory for every numerical parameter. Runtime-configurable implementations remain appropriate where specialization offers no meaningful benefit.

### 4.3 Representation Compatibility

Associated types allow implementations to select concrete representations while preserving common semantic contracts.

Workshop must validate semantic compatibility; Rust must enforce concrete type compatibility.

Incompatible representations require explicit conversion boundaries. The SDK must not introduce universal value containers or automatic type-erasure mechanisms.

### 4.4 Type-level Constraints

Use the Rust type system to establish applicable invariants before execution, including ownership, lifetimes, interface compatibility and required capabilities.

Do not encode every semantic invariant into the type system. Excessive type-level complexity can increase implementation difficulty without improving runtime performance or correctness.

Runtime-dependent invariants must retain appropriate runtime validation.

### 4.5 Feature Isolation

Cargo features control build-level functionality, optional dependencies and instrumentation.

They must not serve as the primary mechanism for per-instance implementation selection. Differently specialized instances must be able to coexist within the same executable.

### 4.6 Specialization Costs

Specialization must account for:

- Monomorphization and compilation costs.
- Binary size and instruction-cache pressure.
- Configuration and verification complexity.
- Cross-crate optimization opportunities.

Follow the `rust-performance` specialization and compiled-code inspection methodologies when explicitly assigned.

### 4.7 Architectural Principle

Resolve structural variability during compilation; retain only operationally necessary variability during execution.

Static specialization must preserve semantic correctness and extensibility without introducing unnecessary generic complexity.

Concrete type-level mechanisms remain provisional. The examples illustrate specialization rather than finalized component implementations.


## 5. Configuration Architecture

The SDK must support typed, validated and reproducible component configuration while separating configuration processing from production execution.

### 5.1 Configuration Representation

| Representation | Responsibility |
|---|---|
| Declarative | User-facing parameters consumed by Workshop. |
| Typed | Rust representation of supplied parameters. |
| Resolved | Defaults and structural parameters established. |
| Validated | Applicable configuration constraints satisfied. |
| Operational | Parameters retained by the executing component. |

These represent conceptual processing stages, not mandatory intermediate types.

### 5.2 Configuration Ownership

Component implementations define their configuration types and implementation-specific constraints.

The SDK provides conventions and reusable mechanisms for configuration declaration and validation.

Workshop owns external configuration loading, resolution and composition-level validation.

Components must not depend on configuration file formats, registry lookups or untyped parameter containers.

### 5.3 Typed Validation

Prefer validated types and construction interfaces that prevent invalid operational state.

Illustrative example:

```rust
pub struct RollingMeanConfig<const N: usize> {
    min_samples: NonZeroUsize,
}

impl<const N: usize> RollingMeanConfig<N> {
    pub fn try_new(min_samples: usize) -> Result<Self, ConfigError> {
        let min_samples = NonZeroUsize::new(min_samples)
            .filter(|value| value.get() <= N)
            .ok_or(ConfigError::InvalidMinSamples)?;

        Ok(Self { min_samples })
    }
}
```

Here, `N` is structural configuration, while `min_samples` is operational configuration validated against the resolved structural parameter.

Validation occurs before execution. The component does not repeatedly validate this relationship.

### 5.4 Schema Generation

Investigate existing libraries before developing configuration infrastructure:

| Library | Responsibility |
|---|---|
| [`serde`](https://serde.rs/) | Typed serialization and deserialization. |
| [`schemars`](https://docs.rs/schemars/) | Derivation of machine-readable configuration schemas. |
| [`garde`](https://docs.rs/garde/) | Declarative validation where justified. |

Prefer deriving schemas from authoritative Rust definitions rather than manually maintaining equivalent schemas.

Generated schemas do not necessarily capture all semantic or intercomponent constraints. Additional validation remains necessary.

These dependencies must remain isolated from SDK Core wherever possible.

### 5.5 Structural Configuration Resolution

Workshop must distinguish parameters affecting:

- Concrete implementation and type selection.
- Compile-time specialization.
- Initialization and resource allocation.
- Runtime behaviour.

Structural parameters must be resolved before compilation. Operational parameters must not require recompilation unless explicitly specialized.

### 5.6 Runtime Configuration

Mutable configuration requires explicit contract support, validated transitions and defined application boundaries.

The SDK must not impose universal configuration managers, shared mutable configuration containers or synchronization mechanisms on components.

### 5.7 Reproducibility

Resolved configuration must support deterministic identification and provenance, including effective defaults and structural parameters.

Sensitive configuration values must remain separate from distributable metadata.

### 5.8 Architectural Principle

Configuration processing is a development and initialization concern; operational parameters are ordinary typed component state.

Concrete schemas, validation interfaces and library adoption remain provisional. The Rust example illustrates the intended separation and is not a finalized SDK interface.


## 6. Metadata Declaration

The SDK must provide a structured mechanism for declaring implementation properties required by Workshop without imposing metadata processing or discovery overhead on production execution.

### 6.1 Declaration Responsibilities

| Domain | Declared information |
|---|---|
| Identity | Implementation identifier and version. |
| Contracts | Supported contract identities and versions. |
| Interfaces | Ports, capabilities and supported representations. |
| Configuration | Parameter schemas and specialization requirements. |
| Execution | Ownership, concurrency, triggering and blocking constraints. |
| Dependencies | Required capabilities, resources and build dependencies. |
| Compatibility | Supported platforms and execution environments. |

Source provenance, conformance evidence and performance profiles are associated by Workshop rather than manually declared as verified properties.

### 6.2 Declaration Mechanisms

| Mechanism | Advantages | Limitations |
|---|---|---|
| External TOML/JSON | Easily inspected without compilation. | Potential divergence from Rust implementation. |
| Typed Rust declarations | Compiler-checked structure and proximity to implementation. | Requires compilation or extraction. |
| Procedural macros | Reduced boilerplate and potential automatic derivation. | Increased compilation and maintenance complexity. |

Initially prefer typed Rust declarations with external serialization where necessary.

Avoid custom procedural macros until repetitive implementation patterns justify their introduction.

### 6.3 Conditional Properties

Metadata must accommodate properties dependent on resolved configuration.

For example, an order book may support allocation-free steady-state updates only within a declared capacity and representation.

Distinguish unconditional guarantees, conditional guarantees and measured characteristics.

Conditional properties must expose their applicability constraints structurally.

### 6.4 Declaration Consistency

Metadata must reference authoritative contracts and configuration definitions rather than duplicate them.

Workshop must distinguish:

- Properties enforced by Rust.
- Properties declared by implementations.
- Properties established through conformance.
- Properties measured through benchmarking.

A declaration alone does not establish compliance.

### 6.5 Production Isolation

Metadata discovery, serialization, schema generation and compatibility evaluation belong outside production execution.

Components must not require runtime registration, metadata lookups or reflection to execute their capabilities.

### 6.6 Architectural Principle

Declare properties once, derive machine-readable representations where practical, and verify declarations independently.

The concrete metadata schema, extraction mechanism, procedural macros and serialization formats remain TBD pending representative implementations.


## 7. Execution and Lifecycle Interfaces

The SDK must expose execution and lifecycle capabilities without prescribing scheduling mechanisms, thread placement or a universal component state machine.

### 7.1 Execution Interfaces

Execution interfaces should reflect the interaction model required by the contract.

| Interaction | Interface direction |
|---|---|
| Event processing | Synchronous typed input and output. |
| State queries | Borrowed access through capability-specific methods. |
| External I/O | Asynchronous interfaces with statically resolved futures. |
| Scheduled execution | Explicit invocation with relevant temporal context. |
| Autonomous activity | Explicitly declared operational and resource requirements. |

The SDK defines interaction mechanisms, not execution scheduling.

### 7.2 Lifecycle Decomposition

Lifecycle capabilities should be independently implementable.

| Capability | Responsibility |
|---|---|
| Construction | Establish configured component state. |
| Initialization | Acquire resources and establish initial state. |
| Readiness | Establish eligibility for contractual execution. |
| Reset | Restore a defined baseline. |
| Recovery | Restore contractual validity following disruption. |
| Shutdown | Terminate activity and release resources. |

Do not require stateless components to implement unnecessary lifecycle interfaces.

### 7.3 Readiness and Validity

Distinguish successful initialization from operational readiness and state validity.

For example, an order book may be initialized but not synchronized; a rolling estimator may be operational but not sufficiently warmed.

Illustrative interface:

~~~rust
pub trait Readiness {
    fn is_ready(&self) -> bool;
}
~~~

More expressive readiness representations may be introduced where consumers need to distinguish unavailable, degraded or recovering states.

Readiness checks should occur at the narrowest necessary boundary rather than being repeated indiscriminately throughout the hot path.

### 7.4 Execution Context

Avoid universal execution-context objects containing unrelated services, metadata, configuration and runtime resources.

Pass only dependencies required by the specific interface, such as timestamps, borrowed market state or instrument information.

Context representations should remain typed and compatible with borrowing and static specialization.

### 7.5 Concurrency Constraints

Components must not be universally constrained by `Send`, `Sync` or `'static`.

Apply these bounds only where the corresponding execution interface or physical topology requires them.

This preserves support for thread-local state, borrowed representations and single-threaded execution without unnecessary synchronization.

### 7.6 Lifecycle Coordination

Components implement their own lifecycle operations.

Generated execution wiring and orchestration coordinate dependencies, invocation ordering, invalidation and recovery.

The SDK must not introduce mandatory executors, schedulers, queues or lifecycle managers.

### 7.7 Architectural Principle

The SDK exposes execution capabilities; contracts constrain their use; execution plans determine their invocation and coordination.

Concrete lifecycle traits, readiness representations and asynchronous signatures remain provisional until representative implementations establish their requirements.

## 8. Failure and Error Interfaces

The SDK must support typed failure propagation, explicit state validity and recoverability guarantees without imposing a universal error representation or runtime recovery framework.

### 8.1 Error Representation

| Mechanism | Application |
|---|---|
| Associated error types | Implementation-specific failure representation. |
| Contract-specific error types | Shared failure semantics across implementations. |
| Error classification | Machine-readable operational consequences. |
| Diagnostic context | Detailed information for investigation. |

Prefer concrete error types over mandatory boxed errors, dynamically typed errors or allocated diagnostic strings.

### 8.2 Error Classification

Failure interfaces must distinguish independent properties:

| Property | Meaning |
|---|---|
| Cause | What failed. |
| Recoverability | Whether and how operation can resume. |
| State validity | Whether existing state remains trustworthy. |
| Operational impact | Which capabilities remain available. |
| Outcome certainty | Whether external side effects are known to have occurred. |

Do not infer recoverability or state validity solely from the error category.

### 8.3 Contract-specific Failure Semantics

An unsuccessful operation must have defined consequences.

For example, an atomic order book update may distinguish:

```rust
pub enum UpdateError {
    InvalidInput,
    CapacityExceeded,
    SequenceGap,
}
```

The contract must separately specify which failures preserve state and which invalidate it.

Returning `Err` does not inherently establish rollback or atomicity.

### 8.4 Error Propagation

Components expose failures through typed interfaces. Generated execution wiring propagates them according to resolved contractual policies.

The SDK must not impose:

- Universal error conversion.
- Mandatory exception-like propagation.
- Automatic retries.
- Pipeline-wide termination policies.
- Mandatory logging on error creation.

### 8.5 Diagnostic Isolation

Separate operational error information from expensive diagnostic construction.

Prefer compact error representations and defer formatting, contextual enrichment and diagnostic collection until required.

Compile-time exclusion of optional diagnostics must not remove correctness-critical failure detection.

### 8.6 Panic Semantics

Recoverable operational failures must use explicit failure interfaces rather than panics.

Panics should be reserved for programming defects or violated internal invariants where continued execution is not contractually safe.

The SDK must not assume panic recovery restores component validity.

### 8.7 External Side Effects

Interfaces involving external operations must distinguish confirmed success, confirmed rejection and uncertain outcomes.

For example, an order submission timeout must not be interpreted automatically as rejection. Recovery and retry semantics must account for potentially completed external operations.

### 8.8 Architectural Principle

Errors describe failures; contracts define their consequences; orchestration determines coordinated responses.

Concrete error types, classification interfaces, diagnostic representations and propagation mechanisms remain provisional. The Rust example is illustrative rather than a finalized SDK definition.


## 9. Conformance Integration

The SDK must enable reusable, contract-specific verification without introducing testing infrastructure into production component implementations.

### 9.1 Responsibility Separation

| Domain | Responsibility |
|---|---|
| SDK Core | Statically enforceable interfaces and contractual constraints. |
| SDK Verification | Reusable verification abstractions and conventions. |
| Contract | Authoritative requirements and shared conformance cases. |
| Implementation | Implementation-specific tests and declared guarantees. |
| Workshop | Verification execution, evidence management and promotion. |

### 9.2 Generic Conformance Suites

Prefer ordinary generic Rust functions over a universal testing framework.

Illustrative example:

```rust
fn verify_best_bid<B: BestPrice>(
    book: &B,
    expected: Price,
) {
    assert!(matches!(
        book.best_price(BookSide::Bid),
        Ok(Some(price)) if price == expected
    ));
}
```

Every compatible implementation can execute the same verification case without dynamic dispatch or implementation-specific assertions.

### 9.3 Test Construction

Conformance suites must support implementation-specific construction, configuration and initialization without modifying production contracts solely for testing.

Use generic factories, explicit fixtures and lightweight test adapters where necessary.

### 9.4 Requirement Traceability

Verification cases must reference stable contractual requirement identifiers.

The SDK should facilitate associations between requirements, verification cases and implementation identities without owning evidence persistence or compatibility resolution.

### 9.5 Verification Mechanisms

| Mechanism | Application |
|---|---|
| Compiler constraints | Type compatibility, ownership and capabilities. |
| Compile-fail tests | Rejection of invalid interface usage. |
| Behavioural tests | Contractual semantics and state transitions. |
| Differential tests | Equivalence between implementations. |
| Property-based tests | Invariants across admissible inputs. |
| Resource verification | Declared allocation and capacity guarantees. |

Reuse existing testing libraries and established testing skill methodologies.

### 9.6 Production Isolation

Components must not require test registries, assertion frameworks, fixture loaders or evidence collectors during production execution.

Verification dependencies must remain isolated through appropriate development dependencies or separate verification crates.

### 9.7 Architectural Principle

Contracts define verification requirements; SDK interfaces enable reusable verification; Workshop manages execution and evidence.

Begin with native Rust tests and generic verification functions. Introduce additional SDK verification abstractions only when representative implementations demonstrate recurring requirements.

Concrete fixture interfaces, requirement association mechanisms and evidence schemas remain TBD.


## 9. Conformance Integration

The SDK must enable reusable, contract-specific verification without introducing testing infrastructure into production component implementations.

### 9.1 Responsibility Separation

| Domain | Responsibility |
|---|---|
| SDK Core | Statically enforceable interfaces and contractual constraints. |
| SDK Verification | Reusable verification abstractions and conventions. |
| Contract | Authoritative requirements and shared conformance cases. |
| Implementation | Implementation-specific tests and declared guarantees. |
| Workshop | Verification execution, evidence management and promotion. |

### 9.2 Generic Conformance Suites

Prefer ordinary generic Rust functions over a universal testing framework.

Illustrative example:

```rust
fn verify_best_bid<B: BestPrice>(
    book: &B,
    expected: Price,
) {
    assert!(matches!(
        book.best_price(BookSide::Bid),
        Ok(Some(price)) if price == expected
    ));
}
```

Every compatible implementation can execute the same verification case without dynamic dispatch or implementation-specific assertions.

### 9.3 Test Construction

Conformance suites must support implementation-specific construction, configuration and initialization without modifying production contracts solely for testing.

Use generic factories, explicit fixtures and lightweight test adapters where necessary.

### 9.4 Requirement Traceability

Verification cases must reference stable contractual requirement identifiers.

The SDK should facilitate associations between requirements, verification cases and implementation identities without owning evidence persistence or compatibility resolution.

### 9.5 Verification Mechanisms

| Mechanism | Application |
|---|---|
| Compiler constraints | Type compatibility, ownership and capabilities. |
| Compile-fail tests | Rejection of invalid interface usage. |
| Behavioural tests | Contractual semantics and state transitions. |
| Differential tests | Equivalence between implementations. |
| Property-based tests | Invariants across admissible inputs. |
| Resource verification | Declared allocation and capacity guarantees. |

Reuse existing testing libraries and established testing skill methodologies.

### 9.6 Production Isolation

Components must not require test registries, assertion frameworks, fixture loaders or evidence collectors during production execution.

Verification dependencies must remain isolated through appropriate development dependencies or separate verification crates.

### 9.7 Architectural Principle

Contracts define verification requirements; SDK interfaces enable reusable verification; Workshop manages execution and evidence.

Begin with native Rust tests and generic verification functions. Introduce additional SDK verification abstractions only when representative implementations demonstrate recurring requirements.

Concrete fixture interfaces, requirement association mechanisms and evidence schemas remain TBD.


## 10. Benchmarking Integration

The SDK must enable comparable performance evaluation of interchangeable component implementations without coupling production interfaces to measurement frameworks.

### 10.1 Responsibility Separation

| Domain | Responsibility |
|---|---|
| SDK Core | Authoritative interfaces exercised by benchmarks. |
| SDK Verification | Reusable benchmark abstractions where justified. |
| Contract | Standardized workloads and measurement semantics. |
| Implementation | Implementation-specific benchmarks and workloads. |
| Workshop Benchmarking | Backend integration, experiment execution, measurements, analysis and provenance. |

The SDK must not implement statistical analysis, profiling infrastructure or experiment orchestration.

### 10.2 Generic Benchmark Workloads

Benchmark workloads should be reusable across implementations satisfying equivalent contracts.

Illustrative example:

```rust
fn replay_updates<B: ApplyUpdate>(
    book: &mut B,
    updates: impl IntoIterator<Item = B::Update>,
) -> Result<(), B::Error> {
    for update in updates {
        book.apply(update)?;
    }

    Ok(())
}
```

The same workload function can exercise different concrete implementations through static specialization.

The measurement backend remains external to the workload.

### 10.3 Workload and Measurement Separation

Distinguish four independently configurable concerns:

| Concern | Responsibility |
|---|---|
| Implementation | Capability being evaluated. |
| Workload | Inputs, initial state and operation sequence. |
| Measurement boundary | Operations included in the measurement. |
| Backend | Timing, allocation tracking, profiling or statistical analysis. |

Workload preparation, component construction, warm-up and state restoration must be separable from measured execution.

### 10.4 Instrumentation Interfaces

External measurement should be preferred wherever sufficient.

Internal instrumentation may be introduced through compile-time features when internal execution boundaries require observation.

Components must not require mandatory timing hooks, measurement contexts or metrics collectors.

### 10.5 Backend Independence

Reuse established measurement libraries identified in the benchmarking research.

Benchmark-specific dependencies must remain outside SDK Core.

Avoid introducing a universal backend abstraction before representative experiments establish common requirements.

### 10.6 Performance Evidence

Benchmark definitions must be independently identifiable and associated with applicable contracts, configurations and workload versions.

Workshop owns measured results, environmental provenance, statistical interpretation and comparative performance profiles.

Measured characteristics must not automatically become contractual guarantees.

### 10.7 Architectural Principle

Define workloads once, specialize them for concrete implementations, and measure them through appropriate external backends.

Begin with ordinary generic Rust functions and existing benchmarking libraries.

Concrete SDK benchmarking abstractions and backend integration remain TBD pending representative implementations.

## 11. Extensibility and Contract Evolution

The SDK must support new capabilities, implementations and representations without requiring unrelated components to be modified or compromising existing contractual guarantees.

### 11.1 Extension Model

| Extension | Architectural impact |
|---|---|
| New implementation | Satisfies existing contracts without modifying SDK interfaces. |
| New configuration | Extends implementation-specific parameterization. |
| New representation | Extends supported representations without redefining canonical semantics. |
| New capability | Introduces an independent contract and corresponding interfaces. |
| Contract evolution | Modifies existing contractual requirements through explicit versioning. |
| New execution requirement | Extends execution constraints and interfaces where necessary. |

Adding an implementation of an existing contract should ordinarily require no SDK modifications.

### 11.2 Capability Extension

Prefer introducing independent capabilities over expanding existing interfaces with unrelated operations.

For example, adding market-depth queries to an order book should not require modifying the existing `BestPrice` contract.

Consumers declare only the capabilities they require. New functionality must not impose additional implementation obligations on unrelated components.

### 11.3 Compatibility Dimensions

Contract evolution must distinguish:

| Compatibility | Meaning |
|---|---|
| Source | Existing implementations and consumers continue to compile. |
| Semantic | Existing behavioural guarantees remain satisfied. |
| Representational | Existing data interfaces remain compatible. |
| Operational | Existing execution and lifecycle assumptions remain valid. |
| Composition | Existing component bindings remain admissible. |

Source compatibility alone does not establish semantic or operational compatibility.

Adding a default trait method, for example, may preserve compilation while introducing new behavioural assumptions.

### 11.4 Contract Versioning

Contract versions and SDK package versions must remain independently identifiable.

Changes to contractual requirements must:

- Preserve stable requirement identities where semantics remain unchanged.
- Identify affected guarantees and implementations.
- Declare compatibility explicitly.
- Trigger reassessment of affected conformance evidence.

Do not infer compatibility solely from version numbers.

### 11.5 Migration and Adaptation

Where compatibility cannot be preserved directly, introduce explicit migration mechanisms or statically specialized adapters where semantically valid.

Multiple contract versions may coexist when concrete requirements justify continued support.

Do not maintain obsolete interfaces indefinitely or introduce mandatory compatibility layers into production execution.

### 11.6 Extension Boundaries

The SDK must remain open to new capabilities without maintaining an exhaustive enumeration of component types.

Registry discovery, metadata processing and Builder resolution must accommodate SDK extensions without requiring runtime reflection or dynamic dispatch in Live.

### 11.7 Architectural Principle

Adding implementations should extend the component ecosystem; adding capabilities should extend the SDK; changing guarantees should evolve contracts.

These are distinct operations with different compatibility and verification implications.

Concrete versioning conventions, deprecation policies and migration mechanisms remain TBD.


## 12. Crate and Dependency Architecture

The SDK's physical organization must preserve architectural boundaries, dependency isolation, independent component development and compile-time specialization.

### 12.1 Crate Decomposition

| Crate | Responsibility | Availability |
|---|---|---|
| `sdk-core` | Contracts, traits, execution interfaces and contractual constraints. | Production |
| `sdk-development` | Metadata declarations, configuration schemas and development utilities. | Development |
| `sdk-verification` | Reusable conformance and benchmarking utilities. | Verification |

These are proposed crate boundaries. Initially implement only crates justified by concrete requirements.

Separate crates are preferable to relying exclusively on Cargo features for isolating development and verification dependencies.

### 12.2 Contract Organization

Organize contracts by semantic capability rather than concrete implementation.

```text
sdk/
├── core/
│   └── src/
│       ├── contracts/
│       │   ├── connectivity/
│       │   ├── market_state/
│       │   └── analytics/
│       ├── lifecycle/
│       └── lib.rs
├── development/
└── verification/
```

This structure is illustrative, not an exhaustive taxonomy.

Introduce modules incrementally. Avoid empty architectural scaffolding and speculative contract hierarchies.

### 12.3 Dependency Direction

```text
SDK Development ───→ SDK Core ──→ Shared
SDK Verification ──→ SDK Core
Components ────────→ SDK Core
Components ────────────────────→ Shared

Lab / Live ────────→ Selected Components
Workshop Tooling ──→ SDK Development
Workshop Tooling ──→ SDK Verification
```

SDK Core must remain independent of concrete implementations and higher-level Workshop infrastructure.

Component-specific dependencies must not become SDK-wide dependencies.

### 12.4 Feature Architecture

Use Cargo features for optional build-level functionality, instrumentation and dependency activation.

- Preserve additive feature semantics.
- Inspect actual transitive feature resolution.
- Prevent development dependencies from entering production dependency graphs unnecessarily.
- Keep per-instance specialization independent of Cargo features.
- Verify relevant minimal and extended build configurations.

### 12.5 Public API

Expose only authoritative contracts and intentionally supported development interfaces.

Keep implementation details private and avoid indiscriminate re-exports, universal preludes and dependency leakage through public interfaces.

Public interfaces must evolve according to established contract compatibility policies.

### 12.6 Workspace Integration

SDK crates participate in the MarketForge Cargo workspace.

Centralize dependency versions and applicable compilation settings through workspace configuration while preserving explicit crate-level dependency declarations.

Independent component identity does not require every implementation to occupy a separate crate.

### 12.7 Compilation and Optimization

Crate boundaries must not unnecessarily restrict compiler optimization.

Preserve concrete type information across interfaces, support cross-crate inlining where justified, and evaluate LTO under representative production profiles.

Verify consequential abstraction costs against equivalent handwritten implementations. Static dispatch alone does not establish zero overhead.

### 12.8 Architectural Principle

Separate crates according to dependency and architectural responsibilities, not merely conceptual classifications.

Concrete crate names, module boundaries and feature configurations remain provisional until repository restructuring and representative component implementations establish their requirements.
