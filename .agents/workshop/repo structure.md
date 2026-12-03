# MarketForge — Repository Architecture & Live Migration

**Status:** Architectural decision — Planned  
**Scope:** Repository structure, Rust Engine, Lab, Live, Workshop, Forge, and component development.  
**Objective:** Preserve MarketForge's existing architecture while introducing a statically compiled, component-based Live Engine and an independent component development environment.

---

## 1. Fundamental Architecture

MarketForge is organized into three principal subsystems:

1. **Engine** — Rust computation and execution.
2. **Forge** — Python application, orchestration, research, CLI, and TUI.
3. **Workshop** — Component development, validation, optimization, and compilation.

The existing distinction between Engine and Forge remains intact.

Workshop introduces development infrastructure without requiring a fundamental restructuring of existing Engine functionality.

### Core Principles

- Preserve the existing Engine crate.
- Do not introduce a Cargo workspace.
- Use Cargo features for conditional functionality and implementation selection.
- Keep the existing Lab functionality intact.
- Replace the existing dynamic Live architecture with a statically compiled component architecture.
- Preserve the old Live implementation during migration.
- Develop new Live functionality as reusable Rust components.
- Keep component development tools separate from production execution.
- Reuse existing Forge orchestration, CLI, and TUI infrastructure.
- Avoid unnecessary source-code relocation, abstraction, and duplication.
- Preserve established financial correctness and acceptance tests.
- Favor incremental migration over large rewrites.

**Architectural principle:** Engine executes, Workshop constructs, and Forge orchestrates.

---

## 2. Target Repository Structure

```text
marketforge/
│
├── engine/                         RUST EXECUTION
│   ├── Cargo.toml
│   ├── Cargo.lock
│   │
│   ├── src/
│   │   ├── lib.rs
│   │   ├── bin/
│   │   │
│   │   ├── lab/                   EXISTING LAB
│   │   │   └── Existing functionality
│   │   │
│   │   ├── live_legacy/           OLD DYNAMIC LIVE
│   │   │   └── Existing implementation
│   │   │
│   │   ├── live/                  NEW STATIC LIVE
│   │   │   ├── mod.rs
│   │   │   │
│   │   │   ├── runtime/
│   │   │   ├── infrastructure/
│   │   │   ├── contracts/
│   │   │   │
│   │   │   └── components/
│   │   │       ├── acquisition/
│   │   │       ├── parsing/
│   │   │       ├── normalization/
│   │   │       ├── integrity/
│   │   │       ├── recovery/
│   │   │       ├── orderbook/
│   │   │       ├── features/
│   │   │       ├── inference/
│   │   │       ├── strategies/
│   │   │       ├── risk/
│   │   │       └── execution/
│   │   │
│   │   └── shared/
│   │
│   └── tests/
│
├── workshop/                       COMPONENT DEVELOPMENT
│   ├── sdk/
│   ├── builder/
│   │   ├── registry/
│   │   ├── validation/
│   │   ├── graph/
│   │   ├── ir/
│   │   ├── planning/
│   │   ├── codegen/
│   │   └── compilation/
│   │
│   ├── testing/
│   ├── benchmarking/
│   └── templates/
│
├── forge/                          PYTHON APPLICATION
│   ├── cli/
│   ├── tui/
│   ├── lab/
│   ├── orchestration/
│   ├── datasets/
│   └── Existing functionality
│
├── data/
├── docs/
├── research/
├── scripts/
└── .agents/
```

This represents the intended architecture after migration.

It is not a requirement to create every directory immediately.

Existing source paths, public APIs, and configuration references must be migrated deliberately.

---

## 3. Engine

Engine remains the primary Rust implementation.

The existing `engine/Cargo.toml` continues defining the Engine package.

### Decisions

- Retain the existing Cargo package.
- Retain `engine/src/` as the source root.
- Do not introduce a Cargo workspace.
- Do not require separate crates for built-in components.
- Use Rust modules, traits, generics, and Cargo features.
- Preserve existing Engine functionality during migration.
- Maintain independent build and verification paths for Lab and Live.

### Cargo Features

The intended feature organization distinguishes:

```toml
# Illustrative target feature organization.
# Existing feature dependencies must be migrated carefully.

[features]
default = []

lab = []

live-legacy = []

live = []
```

Additional features may select optional implementations or infrastructure.

Examples include:

- Networking backends.
- Parser implementations.
- Optional observability.
- Optional recording.
- Optional external communication.
- Specialized computational capabilities.

Cargo features control conditional compilation and dependency activation.

They do not automatically provide independent package boundaries or eliminate dependencies enabled elsewhere in the package.

The Builder must verify the resolved feature configuration.

---

## 4. Engine Lab

**Target location:**

```text
engine/src/lab/
```

Lab is the broader name for the existing Historical Engine.

### Migration Decision

The existing:

```text
engine/src/historical/
```

is intended to become:

```text
engine/src/lab/
```

The rename is organizational.

It does not authorize rewriting the existing functionality.

### Existing Functionality

Preserve:

- Historical data normalization.
- Historical merging.
- Quote conversion.
- Existing execution infrastructure.
- Data integrity and validation.
- Dataset processing.
- Existing tests and performance characteristics.

Lab may expand later to support additional computational workflows.

However, no immediate componentization is required.

### Important Principle

**Lab remains operationally unchanged during the initial Live migration.**

Existing historical workflows must continue working through Forge.

Any module rename must preserve compatibility or update affected imports, binaries, configuration, tests, and documentation together.

Forge's existing historical modules may retain their implementation paths until a separately verified naming migration is performed.

---

## 5. Engine Live — Legacy

**Target location:**

```text
engine/src/live_legacy/
```

This contains the existing dynamic Live implementation.

### Purpose

The legacy implementation remains available as:

- A correctness reference.
- An exchange-protocol reference.
- A source of verified algorithms.
- A source of regression fixtures.
- A behavioral comparison target.
- A migration reference.

### Existing Functionality to Preserve

Relevant implementations include:

- WebSocket transport.
- Exchange subscriptions.
- Native market resolution.
- REST infrastructure.
- Exchange rate limiting.
- Financial normalization.
- Trade and depth integrity.
- Recovery mechanisms.
- Stream processing.
- Management infrastructure.
- Streaming interfaces.
- Metrics and observability.

### Migration Policy

- Do not immediately delete existing Live code.
- Do not assume existing implementations can be copied without modification.
- Preserve working functionality and relevant tests.
- Reuse proven algorithms and protocol semantics.
- Migrate incrementally into the new component architecture.
- Validate behavioral equivalence where applicable.
- Retire legacy functionality only after replacement coverage is established.

The existing Live module, feature gates, binaries, and tests must be migrated together.

Maintain a temporary working legacy build throughout the transition.

---

## 6. Engine Live — New Architecture

**Location:**

```text
engine/src/live/
```

The new Live implementation is component-based and statically compiled.

It replaces the previous dynamic execution architecture.

### Objectives

- Maximum practical performance.
- Static dispatch.
- Concrete Rust implementations.
- Minimal runtime indirection.
- Minimal unnecessary allocation.
- Minimal unnecessary copying.
- Explicit memory ownership.
- Predictable execution behavior.
- Configurable processing topology.
- Independent executable instances.
- Reusable components.
- User-provided implementations.
- Measurable end-to-end performance.

### Component Organization

```text
engine/src/live/
│
├── runtime/
├── infrastructure/
├── contracts/
│
└── components/
    ├── acquisition/
    ├── parsing/
    ├── normalization/
    ├── integrity/
    ├── recovery/
    ├── orderbook/
    ├── features/
    ├── inference/
    ├── strategies/
    ├── risk/
    └── execution/
```

These are logical categories.

Individual components may expose several implementations.

### Example

```text
components/
└── parsing/
    ├── mod.rs
    ├── serde.rs
    ├── borrowed.rs
    ├── simd.rs
    └── direct.rs
```

The Builder can select a compatible implementation and generate concrete Rust wiring.

### Component Reusability

Components are not restricted to Live execution merely because their source lives under Live.

A compatible component may also be consumed by Lab.

For example:

```text
Live OrderBook Component
           |
           +----> Static Live Pipeline
           |
           +----> Lab Historical Replay
```

Reusability is determined by component contracts, public interfaces, and execution compatibility.

Do not duplicate a component solely because another execution environment requires it.

---

## 7. Workshop

**Location:**

```text
workshop/
```

Workshop is the development and construction environment for MarketForge components.

It is independent of the financial execution path.

### Responsibilities

1. Component development SDK.
2. Component scaffolding.
3. Component registry.
4. Contract validation.
5. Conformance testing.
6. Performance benchmarking.
7. Pipeline construction.
8. Graph validation.
9. Execution planning.
10. Rust code generation.
11. Static compilation.
12. Build artifact preparation.

### Structure

```text
workshop/
│
├── sdk/
│   ├── descriptors/
│   ├── development/
│   └── schemas/
│
├── builder/
│   ├── registry/
│   ├── validation/
│   ├── graph/
│   ├── ir/
│   ├── planning/
│   ├── codegen/
│   └── compilation/
│
├── testing/
├── benchmarking/
└── templates/
```

The exact implementation language and internal organization can be determined during development.

### SDK Boundary

Workshop provides development tooling, component descriptors, templates, and validation utilities.

Rust contracts required by compiled components must remain accessible to Engine code without requiring the complete Workshop development environment.

The initial implementation may define runtime-facing contracts in Engine modules and maintain their development definitions and templates through Workshop.

Avoid creating duplicate, independently maintained contract definitions.

### Production Constraint

Workshop must not be required while a compiled Live executable is running.

Only functionality selected for the executable may become part of its runtime dependency graph.

---

## 8. Builder & Gluer

The Builder is responsible for converting a configured collection of components into a statically compiled execution pipeline.

### Workflow

```text
Component Registry
        |
        v
Pipeline Configuration
        |
        v
Component Resolution
        |
        v
Contract Validation
        |
        v
Logical Graph
        |
        v
Execution Planning
        |
        v
Validated IR
        |
        v
Rust Code Generation
        |
        v
Cargo Compilation
        |
        v
Specialized Live Executable
```

### Builder Responsibilities

- Resolve component implementations.
- Validate declared compatibility.
- Validate input and output contracts.
- Validate execution semantics.
- Validate ownership and lifecycle requirements.
- Determine execution topology.
- Generate concrete Rust connections.
- Configure relevant Cargo features.
- Compile the resulting executable.
- Verify and package build artifacts.

### Gluer Responsibilities

The gluer generates Rust code connecting selected components.

It must not reimplement component algorithms.

Example:

```rust
struct GeneratedPipeline {
    parser: SelectedParser,
    book: SelectedOrderBook,
    strategy: SelectedStrategy,
}
```

The generated implementation uses concrete types and statically resolved calls wherever supported.

### Important Constraints

- No mandatory runtime component registry.
- No mandatory dynamic graph traversal.
- No mandatory serialization between local components.
- No mandatory IPC between computational components.
- No automatic thread boundary between connected components.
- No unnecessary cloning.
- Preserve Rust type safety.
- Preserve component lifecycle and semantic contracts.

The Builder validates high-level compatibility.

The Rust compiler validates the generated source and its concrete type relationships.

---

## 9. User-Developed Components

Built-in components are maintained under Engine.

User-developed components may live in separate development directories.

Example:

```text
~/marketforge-workspace/
│
├── components/
│   ├── absorption/
│   ├── custom-parser/
│   └── my-strategy/
│
├── pipelines/
├── experiments/
└── models/
```

### Proposed CLI Workflow

```bash
mf component new absorption --kind feature
mf component test absorption
mf component benchmark absorption
mf component register absorption

mf builder validate my-pipeline
mf builder build my-pipeline
```

These commands are planned interfaces.

The existing Forge CLI should provide access to Workshop functionality.

### Development Workflow

```text
Forge CLI / TUI
       |
       v
Workshop Scaffolding
       |
       v
User Component Source
       |
       v
SDK Contracts
       |
       v
Testing & Validation
       |
       v
Component Registry
       |
       v
Builder
       |
       v
Generated Rust Wiring
       |
       v
Compiled Engine
```

### External Source Integration

The absence of a Cargo workspace does not prevent externally developed components.

However, external Rust source must still be integrated through a supported compile-time mechanism.

Possible mechanisms include:

- Generating module declarations for supplied source.
- Staging or vendoring source into a generated build tree.
- Using ordinary Cargo dependencies where independently packaged crates are required.

The initial implementation should select one reproducible integration mechanism.

Do not assume arbitrary external Rust crates can be included merely by enabling a Cargo feature.

---

## 10. Forge

**Location:**

```text
forge/
```

Forge remains the Python application.

### Responsibilities

- CLI.
- TUI.
- Workspace management.
- Configuration management.
- Lab orchestration.
- Dataset management.
- Research workflows.
- Training and optimization coordination.
- Component development commands.
- Builder invocation.
- Execution and deployment management.

### Integration

Forge is the user-facing interface to Workshop and Engine.

```text
                   FORGE
                     |
             CLI / TUI / Lab
                     |
           +---------+---------+
           |                   |
           v                   v
        WORKSHOP             ENGINE
           |                   |
       Development          Lab / Live
       Compilation          Execution
```

Avoid introducing competing CLI or TUI systems.

Reuse existing Forge services wherever practical.

---

## 11. Lab and Live Relationship

Lab and Live have different execution priorities.

| Property | Lab | Live |
|---|---|---|
| Existing implementation | Preserve | Replace incrementally |
| Primary purpose | Research and data processing | Continuous execution |
| Execution flexibility | High | Build-time topology |
| Dynamic execution | Permitted | Not required for component composition |
| Static dispatch | Optional | Preferred |
| Performance requirements | Workload-dependent | Latency-sensitive |
| Component reuse | Supported | Supported |
| Research integration | Primary | Through validated artifacts/components |
| Production trading | Not primary | Supported through explicit risk controls |

### Important Rule

**Components may be reused across Lab and Live without requiring Lab to adopt the new Live architecture.**

Lab's existing implementation remains intact.

Live is the initial target for the new component system.

---

## 12. Migration Strategy

### Phase 1 — Establish Structure

1. Preserve the existing Engine package.
2. Establish the Lab naming migration.
3. Preserve the existing dynamic Live implementation under a legacy identity.
4. Establish the new Live module.
5. Introduce Workshop.
6. Preserve existing CLI/TUI functionality.

### Phase 2 — Component Foundation

1. Define minimal component contracts.
2. Establish component identity and metadata.
3. Establish development templates.
4. Establish conformance testing.
5. Implement initial reference components.

### Phase 3 — Builder Foundation

1. Implement component discovery.
2. Implement contract validation.
3. Introduce pipeline IR.
4. Implement basic Rust code generation.
5. Compile a minimal static pipeline.
6. Validate generated execution behavior.

### Phase 4 — Live Migration

Migrate functionality incrementally:

1. Transport and acquisition.
2. Exchange parsing.
3. Numerical decoding.
4. Financial normalization.
5. Integrity validation.
6. Recovery.
7. Order-book reconstruction.
8. Feature computation.
9. Strategy and inference integration.
10. Execution and risk components.

Exact migration order should follow dependencies and existing tests.

### Phase 5 — Optimization

1. Introduce implementation variants.
2. Benchmark alternatives.
3. Optimize memory and dataflow.
4. Introduce alternative execution topologies.
5. Integrate Optuna.
6. Validate complete pipeline performance.

### Phase 6 — Legacy Retirement

Retire the old Live implementation only when:

- Required functionality has been replaced.
- Applicable acceptance tests pass.
- Financial semantics are preserved.
- Lifecycle and recovery behavior are verified.
- Generated binaries operate independently.
- Performance is measured.
- Documentation is updated.
- No required legacy consumers remain.

---

## 13. Explicitly Deferred Decisions

The initial architecture does not require finalizing:

- Independent component crate packaging.
- Public SDK distribution.
- A Cargo workspace.
- Remote component registries.
- Third-party component publishing.
- Advanced remote deployment.
- A dedicated Runner daemon.
- General-purpose distributed execution.
- Custom runtime schedulers.
- Automatic performance optimization.
- Every potential component variant.

Implement these only when justified by actual requirements.

---

## 14. Final Architectural Decisions

1. Preserve the existing Engine crate.
2. Do not introduce a Cargo workspace.
3. Use Rust modules and Cargo features for initial implementation separation.
4. Rename the existing Historical Engine concept to **Lab**.
5. Preserve Lab's existing computational functionality.
6. Retain the old dynamic Live implementation under `live_legacy` during migration.
7. Implement the new static Live architecture under `engine/src/live/`.
8. Maintain built-in Live components inside the new Live source tree.
9. Allow component implementations and variants to be selected before compilation.
10. Introduce Workshop as the component development and compilation environment.
11. Keep Workshop outside the production financial execution path.
12. Preserve Forge as the Python orchestration and user-interface system.
13. Support user-developed components through Workshop tooling.
14. Preserve existing acceptance tests and exchange-protocol behavior.
15. Migrate Live incrementally.
16. Avoid restructuring Lab merely to match Live.
17. Reuse compatible components across execution environments.
18. Keep the architecture simple until additional complexity is justified.

---

## Architectural Summary

```text
                       MARKETFORGE
                            |
              +-------------+-------------+
              |             |             |
              v             v             v
            FORGE        WORKSHOP       ENGINE
              |             |             |
          CLI / TUI       SDK / Builder    |
          Orchestration   Testing          |
          Research       Benchmarking      |
                            |             |
                            |      +------+------+
                            |      |             |
                            |      v             v
                            |     LAB           LIVE
                            |   Preserved    New Static
                            |                   |
                            |              Components
                            |                   |
                            +---- Compiles -----+
                                                |
                                                v
                                       Specialized Binary
```

**Final principle:**

MarketForge preserves its established Engine/Forge separation while introducing Workshop as the development and compilation layer.

Lab retains its existing functionality.

Live is progressively rebuilt using statically compiled Rust components.

Workshop provides the tools required to create, validate, benchmark, and assemble those components into specialized Engine executables.

Complexity remains in development and compilation, while production execution stays minimal, independent, and performance-oriented.
