# MarketForge — Repository Architecture, Workspace & Component Development

**Status:** Architectural decision — Planned  
**Updated:** 2026-12-04  
**Scope:** Repository structure, Rust Engine, Lab, Live, Workshop, Workspace, Forge, and component development.

**Objective:** Preserve MarketForge's existing functionality while introducing a unified component development environment, a component registry, and a statically compiled Live Engine.

---

## 1. Fundamental Architecture

MarketForge is organized into four principal areas:

1. **Engine** — Rust computation and execution.
2. **Forge** — Python application, orchestration, CLI, and TUI.
3. **Workshop** — Component development infrastructure, validation, registration, optimization, and compilation.
4. **Workspace** — User-facing environment for component development, research, experiments, and pipeline configuration.

The distinction between Engine and Forge remains intact.

Workshop introduces development and compilation infrastructure without becoming part of the production execution path.

Workspace provides a standardized location for development activities without mixing experimental work with registered implementations.

### Core Principles

- Preserve existing Engine and Forge functionality.
- Preserve the existing Lab implementation during migration.
- Replace the dynamic Live architecture with statically compiled components.
- Retain the old Live implementation as a reference until migration is complete.
- Develop new components through Workspace rather than directly modifying production component directories.
- Use Workshop to scaffold, validate, test, benchmark, register, and promote components.
- Promote registered implementations to appropriate destinations.
- Maintain one authoritative source for each registered implementation.
- Support independently developed components.
- Keep component interfaces and financial semantics consistent across Lab and Live.
- Preserve existing acceptance tests and exchange-protocol behavior.
- Keep production executables independent of Workshop and Workspace.
- Introduce abstractions and infrastructure incrementally.
- Avoid unnecessary source duplication, relocation, and runtime overhead.

**Architectural principle:** Workspace develops, Workshop validates and constructs, Engine executes, and Forge orchestrates.

---

## 2. Target Repository Structure

```text
marketforge/
│
├── Cargo.toml                      RUST WORKSPACE
├── Cargo.lock
│
├── engine/                         RUST EXECUTION
│   ├── Cargo.toml
│   │
│   ├── src/
│   │   ├── lib.rs
│   │   ├── bin/
│   │   │
│   │   ├── lab/                   HISTORICAL & RESEARCH COMPUTATION
│   │   │   ├── components/
│   │   │   └── Existing functionality
│   │   │
│   │   ├── live_legacy/           OLD DYNAMIC LIVE
│   │   │   └── Existing implementation
│   │   │
│   │   ├── live/                  NEW STATIC LIVE
│   │   │   ├── runtime/
│   │   │   ├── infrastructure/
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
├── workshop/                       COMPONENT DEVELOPMENT INFRASTRUCTURE
│   │
│   ├── sdk/                       CONTRACTS & INTERFACES
│   │   ├── Cargo.toml
│   │   └── src/
│   │
│   ├── development/               SCAFFOLDING & DEVELOPMENT TOOLS
│   ├── registry/                  DISCOVERY & REGISTRATION
│   ├── validation/                CONTRACTS & COMPATIBILITY
│   ├── testing/                   CONFORMANCE & INTEGRATION
│   ├── benchmarking/              PERFORMANCE MEASUREMENT
│   ├── templates/                 COMPONENT TEMPLATES
│   │
│   └── builder/                   STATIC PIPELINE CONSTRUCTION
│       ├── graph/
│       ├── ir/
│       ├── planning/
│       ├── codegen/
│       ├── compilation/
│       └── artifacts/
│
├── workspace/                      USER DEVELOPMENT ENVIRONMENT
│   │
│   ├── components/                UNREGISTERED COMPONENT DEVELOPMENT
│   │   ├── bybit_parser/
│   │   ├── orderbook/
│   │   ├── absorption/
│   │   └── custom_strategy/
│   │
│   ├── research/                  RESEARCH & INVESTIGATIONS
│   ├── experiments/               EXPERIMENT CONFIGURATIONS & RESULTS
│   ├── pipelines/                 PIPELINE DEFINITIONS
│   └── models/                    MODEL DEVELOPMENT & ARTIFACTS
│
├── forge/                          PYTHON APPLICATION
│   ├── cli/
│   ├── tui/
│   ├── lab/
│   ├── orchestration/
│   ├── datasets/
│   └── Existing functionality
│
├── data/                           DATASETS & APPLICATION DATA
├── docs/                           DOCUMENTATION
├── scripts/                        DEVELOPMENT & MAINTENANCE
└── .agents/                        DEVELOPMENT INSTRUCTIONS
```

This represents the intended architecture after migration.

It does not require immediately creating every directory or relocating existing functionality.

The Rust Cargo workspace and MarketForge's user-facing `workspace/` are separate concepts.

Individual components do not necessarily require independent Cargo crates.

---

## 3. Workspace

**Location:**

```text
workspace/
```

Workspace becomes the standard user-facing environment for developing components, conducting research, configuring pipelines, and running experiments.

It separates mutable development work from registered and reusable implementations.

### Responsibilities

- Component development.
- Custom algorithm implementation.
- Component testing and experimentation.
- Research notebooks and investigations.
- Feature development.
- Pipeline configuration.
- Experimental model development.
- Benchmark exploration.
- Preparation of components for registration.

Workspace does not implement component validation, compilation, or registration infrastructure.

Those responsibilities belong to Workshop.

### Structure

```text
workspace/
│
├── components/
│   ├── my_parser/
│   ├── my_feature/
│   └── my_strategy/
│
├── research/
├── experiments/
├── pipelines/
└── models/
```

### Component Development Location

All newly developed components should initially reside under:

```text
workspace/components/<component>/
```

This applies to:

- MarketForge built-in components.
- User-developed components.
- Alternative implementations of existing definitions.
- Experimental implementations.
- Components intended for Lab.
- Components intended for Live.
- Components intended for both environments.

Developers should not need to navigate Engine internals or modify Builder source code to create new components.

Workshop provides the required development environment through Forge CLI/TUI.

### Development Source

Workspace component directories are mutable.

Developers may edit, test, benchmark, and experiment freely.

Changes made to an unregistered component must not affect previously registered implementations or compiled executables.

---

## 4. Research Migration

The existing root directory:

```text
research/
```

is moved to:

```text
workspace/research/
```

### Purpose

Research becomes part of the user-facing Workspace rather than a separate top-level application subsystem.

Research content may include:

- Financial microstructure investigations.
- Feature engineering experiments.
- Mathematical and statistical research.
- Algorithm prototypes.
- Notebooks.
- Model investigations.
- Research configurations.
- Experimental results.

### Important Distinction

Research artifacts are not equivalent to Lab infrastructure.

```text
workspace/research/       User research and investigations

forge/lab/                Research and training orchestration

engine/src/lab/           Rust computational infrastructure
```

Existing Lab functionality must not be relocated merely because the root research directory is moving.

### Migration Requirements

- Preserve all existing research content.
- Update references to the previous root directory.
- Update affected CLI/TUI paths.
- Update relevant scripts and configuration.
- Update documentation and development instructions.
- Preserve relative paths where practical.
- Maintain compatibility with existing research workflows.
- Avoid unnecessary changes to functioning Lab infrastructure.

Large generated artifacts, temporary results, and credentials should remain subject to appropriate storage and version-control policies.

Do not indiscriminately ignore all Workspace content: component source, research definitions, and pipeline configurations may need version control.

---

## 5. Component Development Lifecycle

All new components follow a consistent development workflow.

```text
                    WORKSPACE
                        |
                        v
                 Component Created
                        |
                        v
                  Development
                        |
                        v
                  SDK Contracts
                        |
                        v
               Contract Validation
                        |
                        v
               Conformance Testing
                        |
                        v
              Optional Benchmarking
                        |
                        v
                   Registration
                        |
                        v
                Source Promotion
                        |
              +---------+---------+
              |         |         |
              v         v         v
          Engine Lab  Engine Live  Package Store
              |         |         |
              +---------+---------+
                        |
                        v
                 Registry Resolution
                        |
                        v
                      Builder
                        |
                        v
                Compiled Pipeline
```

The sequence is conceptual.

Validation and testing may be repeated throughout development.

Benchmarking is not universally required for registration.

### Development Workflow

A developer creates a new component:

```text
workspace/components/absorption/
```

Workshop generates an appropriate development template.

The developer implements the component using the SDK.

Workshop provides:

- Interface and contract definitions.
- Configuration schemas.
- Development templates.
- Compilation checks.
- Unit testing.
- Conformance testing.
- Replay testing.
- Integration testing.
- Performance benchmarking.
- Compatibility checks.

The developer works within the component directory rather than changing Engine or Builder internals.

### Registration

Registration is the transition from a mutable development component to an identified, reusable implementation.

Registration should:

1. Locate the component source.
2. Read its metadata and referenced contracts.
3. Resolve its component definition.
4. Verify structural validity.
5. Apply the selected registration validation policy.
6. Determine the appropriate destination.
7. Promote a reproducible source version.
8. Register its identity, version, capabilities, and source location.
9. Make it available for subsequent pipeline resolution.

Registration must not imply that every possible integration or performance requirement has been satisfied.

Additional deployment policies may require further testing.

---

## 6. Component Promotion & Placement

**Architectural decision:** Components are developed in Workspace and promoted to appropriate destinations during registration.

Workspace is the development location.

Registered implementations are maintained separately.

### Destination Selection

| Component | Destination |
|---|---|
| Built-in Live component | `engine/src/live/components/` |
| Built-in Lab component | `engine/src/lab/components/` |
| Built-in component shared by Lab and Live | One authoritative shared source location |
| Independently packaged component | Versioned component package store |
| Experimental or unregistered component | `workspace/components/` |

Registration must determine placement from the component's intended role, ownership, and supported execution environments.

### Built-in Components

For built-in components, registration promotes the implementation into the relevant Engine source tree.

Example:

```text
BEFORE REGISTRATION

workspace/components/bybit_parser/
    src/
    tests/
    Cargo.toml
    Component metadata


AFTER SUCCESSFUL PROMOTION

engine/src/live/components/parsing/
    Registered Bybit parser implementation
```

Workshop must ensure that promoted source is integrated into the relevant Rust modules or packages.

Registration must not merely copy source files without establishing a valid compilation path.

### Shared Components

Some components may be usable by both Lab and Live.

For example:

```text
                Order Book Component
                         |
                +--------+--------+
                |                 |
                v                 v
             Lab Replay        Live Pipeline
```

Such a component should maintain one authoritative implementation.

Possible placements include an appropriate shared Engine module or a reusable Rust package.

Do not duplicate implementation source solely because two execution environments consume it.

The exact placement should follow actual dependency and ownership requirements.

### External Components

Independently developed third-party components should not automatically be copied into MarketForge's built-in Engine source directories.

Instead, registration may promote them into a versioned component package store.

The Builder can reference these implementations through supported Rust package dependencies.

The package store location may be configurable.

### Promotion Safety

Promotion must be reproducible and must not corrupt existing registered implementations.

Required properties:

- Source identity and version are recorded.
- The promoted source is associated with a source revision or content digest.
- Existing registered versions are not silently overwritten.
- The selected destination is validated.
- Registry records are updated only after successful promotion.
- Failed promotion does not leave a partially registered implementation.
- Previous registered versions remain available when required by existing builds.

The original Workspace source should remain intact until promotion succeeds.

A successful promotion should preserve development history and permit further work without modifying previously registered versions.

### Development After Registration

Example:

```text
workspace/components/absorption/
    Development version 0.2.0

Registered:
    absorption@0.1.0

Existing Binary:
    Uses absorption@0.1.0
```

Changes to the Workspace implementation do not automatically modify the registered implementation.

A new registration promotes a new version or revision.

**Principle:** Workspace is mutable; registered implementations and compiled builds must be reproducible.

---

## 7. Engine

**Location:**

```text
engine/
```

Engine remains responsible for Rust computation and execution.

Its internal organization separates Lab, legacy Live, new Live, and shared functionality.

### Responsibilities

- Historical computational workloads.
- Market-data processing.
- Live streaming execution.
- Reusable computational components.
- Stateful financial processing.
- Strategy execution.
- Execution infrastructure.
- Rust binaries and shared domain functionality.

### Rust Build Organization

A Cargo workspace may coordinate the Engine, SDK, Builder tooling, and other Rust packages.

The existing Engine remains an identifiable package within that organization.

A Cargo workspace does not require every component to become an independent crate.

Use Rust modules, traits, generics, associated types, const generics, and Cargo features where appropriate.

Independent crates should be introduced when package boundaries provide concrete benefits, such as:

- External component development.
- Stable SDK dependencies.
- Independent package versioning.
- Reusable implementations.
- Clear build-time versus runtime dependency separation.

Built-in components may remain Rust modules inside the Engine.

### Cargo Features

The intended feature organization distinguishes:

```toml
# Illustrative feature organization.

[features]
default = []

lab = []
live-legacy = []
live = []
```

Additional features may select optional infrastructure or implementations.

Examples:

- Networking backends.
- Parser implementations.
- Optional observability.
- Optional recording.
- External communication.
- Specialized computation.
- Hardware-specific functionality.

Cargo features control conditional compilation and dependency activation.

They do not automatically provide independent package boundaries.

The Builder must verify the resolved dependency and feature configuration.

---

## 8. Engine Lab

**Target location:**

```text
engine/src/lab/
```

Lab is the broader name for the existing Historical Engine.

### Migration

The existing:

```text
engine/src/historical/
```

is intended to become:

```text
engine/src/lab/
```

The rename is organizational.

It does not authorize rewriting functioning historical infrastructure.

### Existing Functionality

Preserve:

- Historical data acquisition integration.
- Historical normalization.
- Historical merging.
- Quote conversion.
- Existing execution infrastructure.
- Data integrity and validation.
- Dataset processing.
- Existing tests.
- Existing performance characteristics.

### Component Integration

Registered Lab components may be located under:

```text
engine/src/lab/components/
```

Lab may use flexible component composition and dynamic execution where appropriate.

Existing Lab systems are not required to adopt the new Live architecture.

### Important Principles

- Preserve existing historical workflows.
- Do not prematurely componentize functioning Lab infrastructure.
- Reuse compatible components from Live or shared implementations.
- Maintain financial semantic consistency.
- Keep Lab operational during Live migration.
- Migrate source paths and configuration references deliberately.

---

## 9. Engine Live — Legacy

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
- Preserve working functionality and relevant tests.
- Reuse proven algorithms and protocol semantics.
- Migrate functionality incrementally through component development.
- Validate behavioral equivalence where applicable.
- Maintain a working legacy build during migration.
- Retire legacy functionality only after replacement coverage is established.

New components should be developed through Workspace rather than directly modifying the legacy implementation.

Legacy code serves as a reference, not as the new production architecture.

---

## 10. Engine Live — New Architecture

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

They are not mandatory abstractions or independently compiled packages.

Component definitions may expose multiple implementations.

### Example

```text
components/
└── parsing/
    └── bybit/
        ├── mod.rs
        ├── serde.rs
        ├── simd.rs
        └── direct.rs
```

Each implementation must satisfy its applicable component definition and contracts.

The Builder selects concrete implementations before compilation.

### Development Policy

New Live components are initially developed under:

```text
workspace/components/
```

After validation and registration, built-in implementations are promoted into the appropriate Live component location.

Registered external packages remain separately packaged and are integrated through the Builder.

### Component Reusability

Components are not restricted to Live merely because they are maintained within the Live implementation.

A compatible component may also be consumed by Lab.

Reusability is determined by interfaces, contracts, visibility, and execution compatibility.

Do not duplicate components solely because another environment needs them.

---

## 11. Workshop

**Location:**

```text
workshop/
```

Workshop provides the infrastructure required to develop, validate, register, optimize, compose, and compile components.

It is independent of the production financial execution path.

### Responsibilities

1. Component development SDK.
2. Component scaffolding.
3. Component metadata and contracts.
4. Component discovery and registration.
5. Source promotion and package integration.
6. Contract validation.
7. Compatibility resolution.
8. Conformance testing.
9. Replay and integration testing.
10. Performance benchmarking.
11. Pipeline graph construction.
12. Execution planning.
13. Rust code generation.
14. Static compilation.
15. Build artifact preparation.

### Structure

```text
workshop/
│
├── sdk/
│   └── Interfaces and contracts
│
├── development/
│   └── Scaffolding and development tools
│
├── registry/
│   └── Discovery, registration, versions, promotion
│
├── validation/
│   └── Contracts and compatibility
│
├── testing/
│   └── Unit, conformance, replay, integration
│
├── benchmarking/
│   └── Performance measurement and reports
│
├── templates/
│   └── Component development templates
│
└── builder/
    ├── graph/
    ├── ir/
    ├── planning/
    ├── codegen/
    ├── compilation/
    └── artifacts/
```

This is a logical organization.

Not every directory requires an independent Rust crate or service.

### SDK Boundary

The SDK defines:

- Component interfaces.
- Component and data contracts.
- Lifecycle capabilities.
- Execution requirements.
- Ownership expectations.
- Metadata structures.
- Configuration contracts.

Runtime-facing SDK functionality must remain independently usable by compiled Rust implementations.

Development tools must not become mandatory runtime dependencies.

Avoid independently maintained duplicate contract definitions.

### Production Constraint

Workshop must not be required while a compiled Live executable is running.

Only code and dependencies explicitly selected for the executable may become part of its runtime dependency graph.

---

## 12. Component Hierarchy

The component hierarchy applies universally across component categories.

| Level | Responsibility |
|---|---|
| **Category** | Optional grouping for discovery |
| **Component Type** | General capability and SDK interface |
| **Family** | Optional grouping of related definitions |
| **Component Definition** | Specific behavior and semantic contract |
| **Implementation** | Concrete Rust implementation satisfying a definition |
| **Instance** | Configured implementation in a pipeline |

### Example

```text
Category:
    Data Transformation

Type:
    MarketDataParser

Definition:
    Bybit Spot Canonical Parser

Implementations:
    Serde
    SIMD
    Direct

Pipeline Instance:
    btcusdt_parser
```

### Principles

- Hierarchy describes component identity and organization.
- Contracts determine compatibility.
- Implementations satisfying the same definition may be interchangeable.
- Sharing a component type does not imply semantic equivalence.
- Atomic and composite components are independent structural classifications.
- Optional hierarchy levels must not introduce unnecessary bureaucracy.
- Instances belong to pipeline configurations, not the reusable component catalog.

---

## 13. Registry & Validation

### Registry

The Registry maintains discoverable information about registered definitions and implementations.

Responsibilities:

- Component discovery.
- Identity management.
- Metadata indexing.
- Version references.
- Implementation source resolution.
- Registration and promotion records.
- Available implementation lookup.

The Registry does not implement financial algorithms or execute components.

### Validation

Validation establishes whether implementations satisfy applicable requirements.

| Validation Area | Purpose |
|---|---|
| Structural | Rust interfaces and type compatibility |
| Semantic | Financial meaning and guarantees |
| Data | Input/output meaning and representation |
| Lifecycle | Readiness, invalidation, recovery |
| Execution | Triggers, ordering, ownership, concurrency |
| Compatibility | Valid combinations of implementations |
| Conformance | Actual implementation behavior |

The Rust compiler remains the authority for Rust type and lifetime correctness.

Workshop validates declared higher-level compatibility and coordinates behavioral testing.

### Testing

Workshop should reuse established tools and fixtures where possible.

Test categories:

- Unit.
- Conformance.
- Replay.
- Integration.

A registered implementation is not automatically production-certified.

Deployment eligibility depends on the selected validation policy.

### Performance

Benchmarking produces reproducible reports including:

- Latency distributions.
- Throughput.
- Allocation behavior.
- Memory usage.
- CPU consumption.
- Test workload.
- Compiler settings.
- Hardware and environment.

Performance evidence may support implementation selection.

Correctness and compatibility must be established before performance-based substitution.

---

## 14. Builder & Gluer

The Builder converts registered component implementations and a pipeline configuration into a statically compiled executable.

### Workflow

```text
Registered Component Definitions
              |
              v
       Pipeline Configuration
              |
              v
      Implementation Resolution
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
      Specialized Executable
```

### Builder Responsibilities

- Resolve registered implementations.
- Resolve Rust package dependencies.
- Validate declared compatibility.
- Validate input/output contracts.
- Validate execution semantics.
- Validate ownership and lifecycle requirements.
- Determine execution topology.
- Generate concrete Rust connections.
- Configure required Cargo dependencies and features.
- Compile the executable.
- Verify build artifacts.
- Record implementation and build provenance.

### Gluer Responsibilities

The gluer generates ordinary Rust code connecting selected components.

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

### Execution Topologies

One logical component graph may support multiple valid physical execution plans.

Examples:

- Single-thread direct calls.
- Multiple statically assigned workers.
- Dedicated I/O workers.
- Dedicated inference workers.
- Explicit bounded queues at selected boundaries.

Topology selection must respect component execution contracts.

### Constraints

- No mandatory runtime component registry.
- No mandatory dynamic graph traversal.
- No mandatory serialization between local components.
- No mandatory IPC between computational components.
- No automatic thread boundary between connected components.
- No unnecessary cloning.
- Preserve Rust type safety.
- Preserve financial semantics.
- Preserve lifecycle and execution guarantees.

### Build Reproducibility

Each build must identify:

- Selected component definitions.
- Selected implementation versions.
- Exact source revisions or content digests.
- Resolved configurations.
- Compile-time parameters.
- Rust package dependencies.
- Compiler/toolchain information.
- Relevant Cargo features.
- Execution-plan configuration.

Previously compiled executables must not change because a developer modifies Workspace source or registers a newer implementation.

---

## 15. Forge

**Location:**

```text
forge/
```

Forge remains the Python application and primary user-facing interface.

### Responsibilities

- CLI.
- TUI.
- Workspace management.
- Component development workflows.
- Configuration management.
- Lab orchestration.
- Dataset management.
- Research workflows.
- Training and optimization coordination.
- Workshop invocation.
- Registry interaction.
- Builder invocation.
- Execution and deployment management.

### Integration

```text
                       FORGE
                         |
                    CLI / TUI
                         |
            +------------+------------+
            |            |            |
            v            v            v
        WORKSPACE     WORKSHOP       ENGINE
            |            |            |
        Development    SDK / Tests    Lab / Live
        Research       Registry       Execution
        Pipelines      Builder
```

Forge exposes functionality provided by Workshop and Engine.

Avoid introducing competing CLI/TUI systems.

Reuse existing Forge services wherever practical.

---

## 16. User-Facing Component Workflow

The intended interface should make component development possible without manually navigating Engine internals.

### Proposed Commands

```bash
# Create a development component.
mf component new absorption --kind feature

# Open the component for editing.
mf component edit absorption

# Validate the component.
mf component validate absorption

# Run applicable tests.
mf component test absorption

# Benchmark the implementation.
mf component benchmark absorption

# Register and promote the component.
mf component register absorption

# Validate a pipeline.
mf builder validate my-pipeline

# Compile a pipeline.
mf builder build my-pipeline
```

These are planned interfaces, not claims that the commands are currently implemented.

### Default Development Path

```text
workspace/components/<component>/
```

The developer should not need to specify this path for ordinary component creation.

### TUI Integration

Forge TUI should eventually support:

- Component discovery.
- Component creation.
- Editing through `nvim`.
- Component metadata inspection.
- Validation and test execution.
- Benchmark comparison.
- Registration and promotion.
- Registered implementation selection.
- Pipeline construction.
- Build execution.
- Build artifact inspection.

The TUI should reuse Workshop functionality rather than implementing independent component logic.

### Registration Experience

Registration should make the intended destination and resulting identity explicit.

For example:

```text
Component:
    Bybit Spot Canonical Parser

Implementation:
    SIMD

Source:
    workspace/components/bybit_parser/

Target:
    engine/src/live/components/parsing/

Registration:
    Validated
    Promoted
    Indexed
```

The user should receive actionable errors when validation or promotion fails.

---

## 17. Lab & Live Relationship

Lab and Live have different execution priorities but share applicable financial semantics.

| Property | Lab | Live |
|---|---|---|
| Existing implementation | Preserve | Replace incrementally |
| Primary purpose | Research and data processing | Continuous execution |
| Execution flexibility | High | Build-time topology |
| Dynamic execution | Permitted | Avoid in hot paths |
| Static dispatch | Optional | Preferred |
| Performance requirements | Workload-dependent | Latency-sensitive |
| Component reuse | Supported | Supported |
| Research integration | Primary | Through validated components |
| Production trading | Not primary | Supported through explicit risk controls |

### Important Rule

**Components may be reused across Lab and Live without requiring Lab to adopt the new Live architecture.**

The component's contracts determine whether it is compatible with a particular environment.

Different internal representations and execution plans may be acceptable, but financial correctness must remain consistent.

---

## 18. Migration Strategy

### Phase 1 — Repository Structure

1. Establish the top-level Workspace.
2. Move root `research/` into `workspace/research/`.
3. Introduce `workspace/components/`.
4. Establish supporting Workspace directories only where needed.
5. Update affected paths, configuration, scripts, and documentation.
6. Preserve existing CLI/TUI and research workflows.
7. Maintain the existing Engine and Forge functionality.

### Phase 2 — Engine Organization

1. Establish the Lab naming migration.
2. Preserve the existing dynamic Live implementation under a legacy identity.
3. Establish the new Live module.
4. Establish the Rust workspace and SDK package boundaries as required.
5. Preserve existing public APIs and tests.
6. Maintain independent verification paths for Lab and legacy Live.

### Phase 3 — Component Foundation

1. Implement minimal SDK contracts.
2. Establish component identity and metadata.
3. Create Workspace component templates.
4. Implement component scaffolding.
5. Implement basic component validation.
6. Introduce initial reference components.

### Phase 4 — Registry & Promotion

1. Discover components under `workspace/components/`.
2. Validate component metadata.
3. Resolve component definitions.
4. Establish registration requirements.
5. Implement promotion into registered destinations.
6. Track implementation versions and source revisions.
7. Make registered implementations discoverable.
8. Verify that failed promotion preserves existing registered state.

### Phase 5 — Builder Foundation

1. Implement explicit component resolution.
2. Implement contract compatibility checks.
3. Introduce pipeline IR.
4. Generate basic concrete Rust wiring.
5. Compile a minimal static pipeline.
6. Verify generated execution behavior.
7. Record build provenance.

### Phase 6 — Live Migration

Develop replacement components through Workspace.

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

### Phase 7 — Optimization

1. Introduce alternative implementations.
2. Benchmark compatible implementations.
3. Optimize memory and dataflow.
4. Introduce additional valid execution topologies.
5. Integrate Optuna where justified.
6. Validate complete pipeline performance.
7. Preserve correctness across implementation substitutions.

### Phase 8 — Legacy Retirement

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

## 19. Explicitly Deferred Decisions

The initial architecture does not require finalizing:

- Independent crate packaging for every component.
- Public SDK distribution.
- Remote component registries.
- Third-party component publishing.
- Advanced package-store management.
- General-purpose distributed execution.
- Custom runtime schedulers.
- Automatic performance optimization.
- Automatic implementation selection.
- Advanced remote deployment.
- A dedicated Runner daemon.
- Every potential component category or contract.
- Every possible execution topology.

Introduce these only when actual development requirements justify them.

---

## 20. Final Architectural Decisions

1. Preserve the established Engine/Forge separation.
2. Introduce Workshop as the development and compilation infrastructure.
3. Introduce Workspace as the standard user development environment.
4. Move root `research/` to `workspace/research/`.
5. Develop all new components under `workspace/components/` by default.
6. Require registration before components become available as registered implementations.
7. Registration promotes reproducible implementations into appropriate destinations.
8. Maintain built-in Live components inside the new Live implementation.
9. Maintain Lab-specific components within Lab where appropriate.
10. Reuse shared components without duplicating implementation source.
11. Keep independently packaged external components separate from built-in Engine source.
12. Preserve existing registered versions when Workspace source changes.
13. Keep Registry and development tooling outside the Live execution path.
14. Use Rust interfaces and contracts to establish component compatibility.
15. Use Workshop validation and tests to verify declared behavior.
16. Use Builder-generated concrete Rust connections for static Live execution.
17. Support multiple implementations satisfying compatible component definitions.
18. Preserve Lab's existing computational functionality.
19. Retain the old dynamic Live implementation during migration.
20. Preserve existing exchange-protocol behavior and acceptance tests.
21. Use Forge as the unified CLI/TUI interface.
22. Maintain reproducible component and build provenance.
23. Avoid unnecessary runtime abstractions, source duplication, and premature infrastructure.
24. Expand the architecture incrementally as real components require additional capabilities.

---

## Architectural Summary

```text
                            MARKETFORGE
                                 |
              +------------------+------------------+
              |                  |                  |
              v                  v                  v
            FORGE             WORKSPACE          WORKSHOP
              |                  |                  |
          CLI / TUI          Development          SDK
          Orchestration      Research             Registry
          Configuration      Experiments          Validation
              |             Components           Testing
              |                  |                Benchmarking
              |                  |                Builder
              |                  |                  |
              |                  v                  |
              |           Component Development     |
              |                  |                  |
              |                  +----------------->+
              |                                     |
              |                              Validate & Register
              |                                     |
              |                                     v
              |                              Promote Source
              |                                     |
              |                           +---------+---------+
              |                           |         |         |
              |                           v         v         v
              |                         LAB       LIVE     PACKAGES
              |                           |         |         |
              |                           +---------+---------+
              |                                     |
              |                                     v
              |                              Static Builder
              |                                     |
              |                                     v
              |                              Compiled Engine
              |                                     |
              +-------------------> Execution <-----+
```

### Final Principle

MarketForge separates **development, validation, registration, compilation, and execution** into clearly defined responsibilities.

- **Workspace** provides the environment where components and research are developed.
- **Workshop** provides the infrastructure to validate, register, promote, benchmark, and compile components.
- **Registry** manages the identity and availability of registered implementations.
- **Builder** constructs statically compiled execution pipelines using validated components.
- **Engine** contains built-in computational functionality and executes compiled workloads.
- **Forge** provides the unified interface for development, orchestration, and execution.

**Development remains flexible and experimental. Registered implementations remain reproducible. Production execution remains minimal, independent, and performance-oriented.**
