# MarketForge — Component SDK Architecture

**Status:** Architectural design — Planned  
**Location:** `workshop/sdk/`  
**Purpose:** Define the common interfaces, contracts, and development foundations that allow independently developed components to be validated, connected, and compiled by Workshop.

## 1. Core Principle

The SDK establishes **how components interact**, not how their algorithms are implemented.

It must support:

- Independent component development.
- Atomic and composite components.
- Multiple implementations of the same component definition.
- Static Rust composition for Live.
- Flexible composition for Lab.
- Explicit ownership, lifecycle, and execution semantics.
- Third-party component implementations.
- Minimal runtime overhead.

The SDK must remain independent of Engine implementations and the Workshop Builder.

## 2. Component Hierarchy

| Level | Responsibility |
|---|---|
| Category | Optional organizational grouping |
| Component Type | General capability and SDK interface |
| Family | Optional grouping of related definitions |
| Component Definition | Specific behavior and semantic contract |
| Implementation | Concrete code satisfying the definition |
| Instance | Configured implementation in a pipeline |

**Atomic and composite** describe component structure independently of this hierarchy.

Component definitions establish compatibility; implementations provide alternative algorithms.

## 3. SDK Responsibilities

### A. Interfaces & Capabilities

Define how components expose functionality.

Examples:

- Sources and transports.
- Parsers and decoders.
- Stateful processors.
- Computational features.
- Strategies and execution adapters.
- Output and persistence interfaces.

Prefer small, capability-specific Rust traits over one universal component interface.

Stateless components should not be required to implement unnecessary lifecycle methods.

### B. Input & Output Contracts

Define component communication through typed ports.

Contracts describe:

- Input and output types.
- Required and optional inputs.
- Multiple inputs and outputs.
- Semantic compatibility.
- Data validity requirements.
- Supported representations.
- Required dependencies.

**Logical ports do not imply runtime channels, queues, allocations, or dynamic dispatch.**

### C. Data Contracts

Define the meaning and guarantees of exchanged data.

Examples:

- Financial event schemas.
- Price and quantity semantics.
- Numerical precision.
- Timestamp domains and provenance.
- Sequence identifiers.
- Snapshot and delta semantics.
- Instrument metadata.
- Event ordering.
- Data completeness and validity.

Different physical representations are permitted when their semantic contracts are compatible.

### D. Execution Contracts

Describe when and how components execute.

- Event-driven or timer-driven triggering.
- Input ordering.
- Multi-input synchronization.
- Data freshness requirements.
- Blocking behavior.
- Determinism guarantees.
- Thread-safety requirements.
- Backpressure expectations.
- Resource constraints.

The SDK declares requirements.

**The Builder determines the physical execution topology.**

### E. Ownership & Memory Contracts

Define how data is transferred and retained.

- Borrowed versus owned inputs.
- Borrowed versus owned outputs.
- Buffer lifetime requirements.
- Reusable scratch memory.
- Persistent state ownership.
- Cross-thread transfer requirements.
- Allocation and memory bounds.

The Builder must validate connections and introduce explicit adapters when necessary.

Same-thread connections should support direct calls and borrowing without mandatory copying.

### F. Lifecycle Contracts

Define optional lifecycle capabilities:

- Initialization.
- Warmup and historical bootstrap.
- Readiness.
- Execution.
- Reset.
- Invalidation.
- Recovery.
- State restoration.
- Shutdown.

Components implement only applicable capabilities.

Upstream invalidation must propagate according to declared downstream requirements.

### G. Identity, Metadata & Configuration

Define standardized descriptors for:

- Component identity.
- Definition and implementation identity.
- Versioning.
- Rust implementation location.
- Configuration parameters and defaults.
- Dependencies.
- Supported execution environments.
- Required capabilities.
- Compatibility restrictions.
- Required validation suites.

The descriptor schema must remain consistent with actual Rust interfaces.

Registration, validation, and production eligibility are separate concepts.

## 4. Developer Experience

Workshop uses the SDK to provide:

    mf component new
          |
          v
    Generated Component Template
          |
          v
    Implement Rust Logic
          |
          v
    Contract Validation
          |
          v
    Conformance Testing
          |
          v
    Benchmarking
          |
          v
    Component Registration

The SDK supplies interfaces and reusable development APIs.

Scaffolding, test orchestration, benchmarking, and registration belong to their corresponding Workshop subsystems rather than the SDK runtime crate.

Component developers should not need to modify Engine or Builder internals.

## 5. SDK ↔ Builder Relationship

    SDK Contracts
         |
         v
    Component Implementation
         |
         v
    Registry Metadata
         |
         v
    Builder Compatibility Validation
         |
         v
    Execution Planning
         |
         v
    Generated Concrete Rust Wiring
         |
         v
    Static Compilation

The SDK must expose enough information for the Builder to determine:

1. Which implementations are compatible.
2. Which inputs connect to which outputs.
3. When components must execute.
4. How data ownership is maintained.
5. How lifecycle and invalidation events propagate.
6. Which execution topologies are permitted.
7. Which concrete Rust types and methods must be compiled.

**Rust compilation validates type and lifetime correctness; Workshop validates semantic compatibility.**

## 6. Lab & Live Compatibility

The SDK remains shared.

| Property | Lab | Live |
|---|---|---|
| Composition | Flexible | Static |
| Runtime dispatch | Permitted | Avoid in hot paths |
| Python integration | Permitted | Optional boundary |
| Memory allocation | Workload-dependent | Explicitly controlled |
| Threading | Flexible | Planned and validated |
| Latency requirements | Workload-dependent | Strict where required |
| Financial correctness | Mandatory | Mandatory |

The same implementation may support both environments.

The existing Lab infrastructure does not require immediate restructuring.

## 7. SDK Boundaries

The SDK must **not** contain:

- Concrete financial algorithms.
- Exchange-specific implementations.
- Component registry storage.
- Pipeline graph construction.
- Execution topology planning.
- Rust code generation.
- Cargo build orchestration.
- Benchmark execution frameworks.
- Deployment or process supervision.

These responsibilities belong to Engine, Workshop's other subsystems, or Forge.

## 8. Implementation Principles

1. Keep the SDK small and independently compilable.
2. Prefer ordinary Rust types, traits, generics, and associated types.
3. Avoid unnecessary runtime abstractions.
4. Do not force identical interfaces onto fundamentally different capabilities.
5. Keep component semantics separate from physical execution topology.
6. Preserve one authoritative definition of each contract.
7. Support independently developed custom implementations.
8. Avoid imposing strict Live performance requirements on Lab.
9. Design SDK interfaces alongside a minimal Builder prototype.
10. Introduce abstractions only when demonstrated by real component requirements.

## 9. Initial Development Strategy

Validate the SDK using three representative cases:

| Component | Purpose |
|---|---|
| Numeric Decoder | Stateless component with simple input/output |
| Order Book | Stateful component with readiness and recovery requirements |
| Financial Feature | Multi-input component with explicit execution triggers |

Start with a handwritten Rust pipeline, then generate equivalent wiring through the Builder.

Expand SDK capabilities only when actual implementations require them.

**Goal:** A minimal, extensible Rust contract system enabling Workshop to assemble independently developed components into correct, efficient, statically compiled Live executables while preserving compatibility with flexible Lab execution.
