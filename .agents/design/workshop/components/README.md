# Component Architecture

## 1. Component Model

A component is an independently developed, replaceable implementation of a defined semantic capability. Component boundaries represent meaningful functional responsibilities rather than arbitrary computational operations. Components encapsulate internal algorithms, state and resource management without owning pipeline orchestration.

Multiple implementations may provide the same capability with different performance characteristics, algorithms or resource requirements.

## 2. Taxonomy

Components are classified primarily by functional responsibility:

- **Connectivity:** network transport, exchange connectivity, IPC.
- **Data processing:** parsing, normalization, aggregation, conversion.
- **Market state:** order books, trade history, portfolio state.
- **Analytics:** indicators, features, statistical transformations.
- **Inference:** statistical and machine-learning models.
- **Decision:** signals, strategies, risk management.
- **Execution:** order generation, routing, execution management.
- **Infrastructure:** persistence, telemetry, data distribution.

Taxonomy supports discovery and validation without imposing a rigid inheritance hierarchy.

## 3. Interface Model

Components expose typed input/output interfaces and declare dependencies explicitly. Interfaces describe semantic capabilities independently of concrete implementations.

The SDK supports generic interfaces and specialized category-specific contracts where necessary. Live resolves implementations and interfaces statically; Lab may introduce dynamic composition adapters without imposing dynamic dispatch on Live.

No universal component interface should be imposed where fundamentally different execution semantics require distinct interfaces.

## 4. Data Contracts

Data contracts define the semantic meaning, validity, precision and compatibility of exchanged data.

Existing canonical financial definitions remain in `shared`. New definitions and representations are introduced only when justified by concrete requirements. Alternative representations may coexist where performance benefits justify them, provided their semantics and conversion requirements are explicit.

Components cannot independently redefine canonical financial concepts.

## 5. Execution Semantics

Logical component composition is independent of physical execution topology.

Components declare execution requirements concerning triggering, ordering, state ownership, concurrency, blocking, freshness and backpressure. Workshop validates composition and generates compatible execution plans.

Live supports statically connected synchronous execution and explicit concurrent boundaries. Same-thread direct invocation is preferred where appropriate; concurrency is an optimization or semantic requirement, not a mandatory component boundary.

## 6. Lifecycle

Components participate in an explicit lifecycle covering construction, initialization, readiness, execution, reset, recovery and shutdown.

Lifecycle capabilities are contract-specific. Stateless transformations should not be burdened with lifecycle machinery required by network connections, stateful processors or inference workers.

Pipeline-level lifecycle coordination belongs to orchestration rather than individual components.

## 7. Configuration

Components expose declarative, typed configuration schemas.

Configuration distinguishes:

- **Structural:** affects generated pipeline structure, concrete types or compilation.
- **Operational:** affects initialization or execution without recompilation.
- **Mutable:** explicitly supports modification during execution.

Configuration must be validated and reproducible. Runtime mutability is permitted only where component contracts explicitly support it.

## 8. Metadata

Each component implementation exposes metadata describing its identity, version, capabilities, supported contracts, configuration schema, execution constraints, dependencies and provenance.

Metadata supports Workshop discovery, compatibility validation, implementation selection and reproducible compilation. Registry and discovery machinery must remain outside the Live hot path.

## 9. Conformance

Component implementations must demonstrate compliance with their declared contracts before promotion into the registered component ecosystem.

Conformance covers semantic correctness, numerical validity, ordering, lifecycle behavior and failure handling where applicable. Performance benchmarking is distinct from functional conformance: a faster implementation cannot compensate for semantic violations.

Implementations satisfying equivalent contracts should be comparable through standardized workloads and reference fixtures.

## Architectural Decisions

| Decision | Direction |
|---|---|
| Component granularity | Semantic capability |
| Taxonomy | Functional, nonhierarchical |
| Universal component trait | Avoid mandatory universal execution interface |
| Data representation | Canonical semantics, potentially multiple representations |
| Execution topology | Independent of logical composition |
| Lifecycle | Capability-specific |
| Runtime configuration | Explicitly authorized |
| Metadata | Development/build-time by default |
| Conformance | Mandatory before promotion |

## Implementation Status

This document establishes the high-level component architecture rather than concrete implementation specifications.

Concrete Rust interfaces, data representations, registry schemas, lifecycle mechanisms and code-generation mechanisms remain subject to subsequent design and implementation specifications.
