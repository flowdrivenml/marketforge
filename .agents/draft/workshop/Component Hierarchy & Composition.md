# MarketForge — Component Hierarchy & Composition

**Status:** Architectural decision — Planned
**Scope:** Component taxonomy, hierarchy, implementations, Lab/Live compatibility, and validation.

## 1. Component Definition

A component represents meaningful, independently extensible functionality with explicit contracts.

A component should exist when independent development, replacement, reuse, or composition provides architectural value.

- Configurable parameters alone do not justify a component.
- Not every function, struct, or internal mechanism must become a component.
- Component boundaries are determined incrementally during development.
- Avoid excessive fragmentation and unnecessary degrees of freedom.
- Components should remain independent of their execution environment where practical.

**Principle:** Components represent extensible capabilities, not configuration options.

## 2. Component Hierarchy

### Atomic Components

Individual capabilities with clear responsibilities.

Examples:
- JSON parser.
- Numeric decoder.
- Order-book reconstruction.
- Heartbeat mechanism, when independently replaceable.
- Feature estimator.

### Composite Components

Combine related atomic components behind a meaningful external contract.

Example:

    WebSocket Feed
        ├── Connection
        ├── Subscription
        ├── Heartbeat
        ├── Reconnection
        └── Message Delivery

Composite components are preferred when they simplify integration without unnecessarily restricting extensibility.

Their internal implementations may remain independently replaceable where useful.

### Complete Pipelines

Not a separate component hierarchy level by default.

Pipelines belong primarily to the composition and execution machinery.

A complete subsystem may be packaged as a composite component when justified by its application and external contracts.

Avoid excessive nesting and unnecessary configurability.

## 3. Component Identity & Implementations

Distinguish:

| Concept | Meaning |
|---|---|
| Component | Logical capability with a defined contract |
| Implementation | Concrete code satisfying that contract |
| Configuration | Parameters controlling implementation behavior |
| Instance | Configured occurrence within an execution graph |

Example:

    Component:
        Bybit Spot → Canonical Parser

    Implementations:
        ├── Serde
        ├── Borrowed Serde
        ├── SIMD
        └── Direct Parser

    Configuration:
        Numerical precision policy
        Buffer capacities
        Validation options

Variants are interchangeable only when their declared contracts are compatible.

A restricted output projection is not automatically equivalent to a complete canonical event.

## 4. Lab & Live Composition

Component categories are independent of Lab and Live.

The same implementation may support either or both environments.

### Lab

- Flexible execution and composition.
- Dynamic graphs and dispatch permitted.
- Python orchestration and Rust integration.
- Intermediate representations and serialization acceptable.
- Performance requirements are workload-dependent.
- Existing Lab processing remains intact.

### Live

- Statically compiled Rust execution.
- Concrete implementations and static dispatch.
- Minimal allocations and unnecessary copying.
- Explicit ownership and execution boundaries.
- Predictable latency and resource behavior.
- Compile-time specialization through Workshop Builder.

**Both environments preserve the same applicable data semantics and correctness guarantees.**

Lab relaxes performance constraints, not financial correctness.

## 5. Component Validation

Each implementation must satisfy its declared contract.

Example: `Bybit Spot → Canonical Parser`.

### Correctness

- Valid inputs produce expected canonical events.
- Numerical values preserve required precision.
- Exchange-specific semantics are preserved.
- Required and optional fields are handled correctly.
- Malformed inputs are handled safely.
- Timestamps and identifiers retain their meaning.
- Outputs match a trusted reference implementation.
- Protocol and lifecycle behavior is validated where applicable.

### Performance

- Parsing latency.
- Throughput.
- CPU cycles per message.
- Allocations and bytes copied.
- Memory usage.
- p50/p99/p99.9 latency where relevant.

Performance requirements depend on the execution target.

### Implementation Variants

- Share applicable conformance tests.
- Compare equivalent inputs and outputs.
- Benchmark implementations independently.
- Verify complete pipeline performance.
- Reject incorrect implementations regardless of speed.

Registration, correctness validation, performance certification, and production eligibility remain separate.

## 6. Workshop Responsibilities

Workshop must support:

1. Atomic and composite component definitions.
2. Multiple implementations per component contract.
3. Independent component development.
4. Explicit compatibility and dependency declarations.
5. Shared conformance testing.
6. Performance benchmarking.
7. Lab-compatible flexible composition.
8. Live-specific static code generation.
9. User-developed custom implementations.

Component source may reside under Engine Lab or Live, or in an external development workspace.

Physical location does not determine execution compatibility.

## 7. Architectural Decisions

- Component boundaries are discovered incrementally.
- Prefer meaningful extensibility over excessive modularity.
- Atomic and composite components are supported.
- Composite components are encouraged where practical.
- Complete pipelines are not a mandatory component category.
- No fixed taxonomy should restrict future component development.
- Components may contain multiple implementations.
- Lab and Live share compatible component contracts.
- Lab composition prioritizes flexibility.
- Live composition prioritizes static execution performance.
- Workshop validates implementations before composition.
- Correctness is mandatory in both environments.
- Optimization variants are evaluated through reproducible benchmarks.

**Goal:** Build a flexible component ecosystem without introducing unnecessary abstractions, while allowing Workshop to assemble the same validated capabilities into either research-oriented Lab workflows or optimized Live executables.

## Component Hierarchy

The hierarchy applies universally to all component categories, not only financial features.

| Level | Responsibility |
|---|---|
| **Category** | Optional grouping for discovery and organization |
| **Component Type** | General capability and SDK interface |
| **Family** | Optional grouping of related definitions |
| **Component Definition** | Specific behavior, semantics, inputs, outputs, and guarantees |
| **Implementation** | Concrete Rust code satisfying a definition |
| **Instance** | Configured implementation used within a pipeline |

### Example

    Category:        Data Transformation
    Type:            MarketDataParser
    Definition:      Bybit Spot Canonical Parser
    Implementation:  SIMD
    Instance:        btcusdt_parser

### Principles

- The hierarchy applies to parsers, transports, order books, features, strategies, and other capabilities.
- Only implementations satisfying the same compatible definition are interchangeable.
- Sharing a component type does not imply semantic equivalence.
- Atomic and composite components are independent structural classifications.
- Optional hierarchy levels must not introduce unnecessary abstractions.
- Workshop uses definitions for compatibility and conformance testing, implementations for compilation and benchmarking, and instances for pipeline construction.
