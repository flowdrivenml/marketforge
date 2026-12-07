# MarketForge — Architectural Interconnections

**Status:** Design reference — Planned  
**Scope:** Engine, Workshop, Forge, Component SDK, Builder, and execution environments.

## 1. System Responsibilities

| System | Responsibility |
|---|---|
| **Engine Lab** | Existing historical processing, research computation, replay, and experimentation |
| **Engine Live** | Statically compiled, latency-sensitive component execution |
| **Workshop SDK** | Rust interfaces, contracts, data types, lifecycle, and execution requirements |
| **Workshop Registry** | Component discovery, identity, versions, implementations, and compatibility |
| **Workshop Development** | Scaffolding, developer environment, debugging, and component testing |
| **Workshop Validation** | Component conformance and pipeline compatibility |
| **Workshop Builder** | Graph construction, execution planning, Rust code generation, and compilation |
| **Workshop Benchmarks** | Performance measurement, implementation comparisons, and Optuna integration |
| **Forge** | Python CLI/TUI, Lab orchestration, configuration, workflows, and deployment |

Rust packages use a shared Cargo workspace. Package boundaries remain independent; Cargo features control optional functionality.

Components may physically reside under `engine/src/live/` or Lab-related directories. Their declared contracts determine where they can execute.

## 2. Critical Interconnections

| Relationship | Required Agreement |
|---|---|
| **SDK ↔ Builder** | Interfaces must support generated Rust wiring and static dispatch |
| **SDK ↔ Validation** | Contracts must define verifiable guarantees |
| **SDK ↔ Registry** | Metadata must identify actual implementations and capabilities |
| **Registry ↔ Builder** | Registered implementations must resolve to compilable Rust dependencies and types |
| **Data Contracts ↔ Memory** | Ownership, lifetimes, borrowing, and copying must be explicit |
| **Graph ↔ Execution Semantics** | Dependencies, triggers, ordering, and synchronization must be distinguished |
| **Lifecycle ↔ Recovery** | Readiness, invalidation, reset, and recovery must propagate correctly |
| **Planner ↔ Concurrency** | Worker boundaries require explicit ownership transfer, buffering, and backpressure |
| **Builder ↔ Compiler** | Generated code must satisfy Rust types, traits, generics, and lifetimes |
| **Validation ↔ Benchmarks** | Performance comparisons require equivalent outputs and correctness |
| **Builder ↔ Forge** | Builds, diagnostics, artifacts, and execution must be accessible through existing CLI/TUI |

## 3. Component Development Flow

    Forge CLI/TUI
         |
         v
    Workshop Development
         |
         v
    Component + SDK Contracts
         |
         v
    Testing & Validation
         |
         v
    Registry
         |
         v
    Workshop Builder
         |
         v
    Validated Graph + Execution Plan
         |
         v
    Generated Rust Wiring
         |
         v
    Cargo Compilation
         |
         v
    Specialized Engine Executable

Registration, validation, compilation, and production eligibility are distinct states.

## 4. Important Architectural Rules

1. **Contracts first:** Define component semantics before implementation-specific optimization.
2. **One authority:** Rust interfaces and corresponding metadata must not become contradictory duplicate definitions.
3. **Logical ≠ physical:** Component DAGs do not imply threads, queues, allocations, or runtime dispatch.
4. **Static Live:** Resolve implementations and execution topology before compilation.
5. **Explicit ownership:** Same-thread borrowing and cross-thread ownership transfer have different requirements.
6. **Explicit triggers:** Input dependencies alone do not determine execution timing.
7. **Correct recovery:** Invalid upstream state must not silently produce valid downstream signals.
8. **Implementation variants:** Alternatives share contracts and applicable conformance tests.
9. **No silent adapters:** Numerical, financial, or ownership conversions must be explicitly validated and costed.
10. **Benchmark complete paths:** Component microbenchmarks do not establish end-to-end improvements.
11. **Independent execution:** Compiled Live binaries must not require Workshop or Forge during continuous processing.
12. **Preserve Lab:** Existing functionality remains intact; stricter Live performance requirements do not automatically apply to Lab.

## 5. Design Dependencies

Some subsystems can be developed sequentially, but their interfaces must be designed together.

**Most critical:**

    SDK Contracts
         |
         +── Data Semantics
         +── Ownership & Lifetimes
         +── Execution Triggers
         +── Lifecycle & Recovery
         |
         v
    Graph Validation
         |
         v
    Execution Planner
         |
         v
    Rust Code Generator

Do not finalize SDK interfaces without proving that the Builder can generate a working static pipeline.

### Recommended Development Sequence

1. Component taxonomy and minimal SDK contracts.
2. Handwritten pipeline proving component interoperability.
3. Minimal Builder generating the equivalent Rust pipeline.
4. Registry, scaffolding, and conformance testing.
5. Stateful components, multi-input graphs, and lifecycle handling.
6. Implementation variants and benchmarking.
7. Advanced execution topology, optimization, and deployment.

## 6. Cargo Workspace Considerations

- SDK is an independent Rust crate.
- Builder depends on SDK contracts, not concrete Engine internals.
- Components depend on SDK and explicitly declared dependencies.
- Generated binaries depend only on selected implementations and necessary runtime infrastructure.
- Built-in components do not automatically require separate crates.
- External components may be independent Cargo packages.
- Cargo features are additive; verify the resolved dependency graph.
- Existing Engine builds and tests must remain functional during migration.

## 7. Central Design Principle

**Workshop describes, validates, and compiles relationships. Engine executes them. Forge provides the development and operational interface.**

Keep financial semantics independent of execution topology, and preserve the ability to reuse compatible component implementations across Lab and Live.

**Priority:** Correctness → Contract compatibility → Static composition → Performance measurement → Optimization.
