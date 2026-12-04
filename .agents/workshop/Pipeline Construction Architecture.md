# MarketForge — Pipeline Construction Architecture

**Status:** Architectural decision — Planned  
**Scope:** Workshop Builder, Pipeline Specification, Component Dependencies, Validation, Execution Semantics, and Static Compilation.

## 1. Core Principle

Pipeline construction should be **constrained, predictable, and as simple as possible**.

MarketForge already understands the natural processing order of most component categories. Users should not need to manually construct arbitrary computational graphs when valid relationships can be determined automatically.

**Principle:** Components provide extensibility; pipelines enforce meaningful structure.

- Prefer predefined pipeline kinds and processing stages.
- Automatically determine component placement and dependencies where unambiguous.
- Allow compatible implementations to be substituted.
- Support branching, multiple inputs, and custom connections only when required.
- Avoid unrestricted graph composition.
- Introduce additional flexibility incrementally.
- Preserve static compilation and minimal runtime overhead.

## 2. Lab & Live

Pipeline construction requirements differ between Lab and Live.

| Property | Lab | Live |
|---|---|---|
| Structure | Mostly predetermined workflows | Predetermined stages with limited branching |
| Composition | Existing orchestration | Statically compiled components |
| Execution | Flexible | Performance-oriented |
| Dependencies | Known processing relationships | Typed inputs and explicit requirements |
| Branching | Only when useful | Features, strategies, and other necessary cases |
| Graph framework | Unnecessary initially | Unnecessary initially |
| Optimization | Workload-dependent | Compilation and execution planning |

### Lab

Existing historical workflows already establish meaningful processing relationships.

~~~text
Acquisition
    |
    v
Normalization
    |
    v
Merge
    |
    v
Conversion
    |
    v
Datasets / Research
~~~

This illustrates common dependencies, not a mandatory sequence for every operation.

- Preserve existing Lab orchestration.
- Keep optional and independently executable operations.
- Automatically enforce valid stage dependencies.
- Allow implementation and configuration selection.
- Avoid rebuilding historical workflows as a general-purpose graph engine.

### Live

Live follows known processing relationships while allowing necessary branches.

~~~text
Market Data Source
        |
        v
      Parser
        |
        v
   Normalization
        |
        v
    Market State
        |
        v
     Features
        |
        v
     Strategy
        |
        v
       Risk
        |
        v
   Order Execution
~~~

The sequence is conceptual; individual components may consume data from earlier stages directly.

Branching and multiple inputs remain supported where required by component contracts.

## 3. Typed Pipeline Stages

Pipeline kinds define **which component roles are permitted and how they may interact**.

Component types declare supported capabilities and interfaces.

Pipeline stages constrain their usage.

Examples:

| Stage | Compatible Component Roles |
|---|---|
| Acquisition | Data sources and transports |
| Parsing | Message parsers and decoders |
| Normalization | Financial data normalization |
| Market State | Order books and state processors |
| Features | Financial feature computation |
| Strategy | Decision algorithms |
| Risk | Risk validation and controls |
| Execution | Order execution adapters |

These stages are illustrative and should not become a mandatory universal hierarchy.

### Rules

- Components may support multiple roles when appropriate.
- Component implementations are selected within compatible roles.
- Stages enforce required processing relationships.
- Optional stages are permitted where contracts allow.
- Stage placement must not override semantic or execution requirements.
- New pipeline kinds and roles are introduced only when needed.

**Component hierarchy defines identity; contracts define compatibility; pipeline kinds constrain composition.**

## 4. Pipeline Specification

Pipeline specifications should remain minimal and declarative.

They primarily describe:

- Pipeline kind and target environment.
- Selected component instances and implementations.
- Component configuration.
- Optional processing stages.
- Required inputs and dependencies.
- Execution settings where necessary.

Most connections should be inferred from stage relationships and component contracts.

Explicit connections are required only when automatic resolution is ambiguous or insufficient.

### Example

~~~text
Pipeline: LiveMarketData

Source:
    Bybit WebSocket

Parser:
    SIMD

Order Book:
    DenseArray

Features:
    OFI
    Absorption

Strategy:
    CustomStrategy
~~~

Workshop resolves the known stage relationships automatically.

No explicit graph construction is necessary for ordinary pipelines.

## 5. Dependencies & Branching

Some components require multiple inputs or support multiple consumers.

Example:

~~~text
                 Canonical Events
                       |
              +--------+--------+
              |                 |
              v                 v
            Trades          Order Book
              |                 |
              +--------+--------+
                       |
                       v
                Absorption
                       |
                       v
                    Strategy
~~~

These cases require dependency information but not necessarily a general-purpose graph framework.

Dependencies may be represented through component input bindings.

### Principles

- Infer unambiguous dependencies automatically.
- Require explicit bindings only when necessary.
- Support multiple inputs and consumers.
- Avoid unnecessary duplication of upstream state.
- Preserve ordering and synchronization requirements.
- Reject ambiguous or incompatible connections.
- Support feedback only through explicit stateful or asynchronous boundaries.

**A dependency graph may exist internally without becoming a user-facing graph construction system.**

## 6. Validation

Pipeline validation should reuse existing SDK contracts and Workshop Validation.

Required checks:

| Check | Purpose |
|---|---|
| **Stage Compatibility** | Component role is permitted |
| **Input/Output Compatibility** | Connected data satisfies required contracts |
| **Dependencies** | Required inputs are available |
| **Ordering** | Processing order preserves correctness |
| **Lifecycle** | Required state is ready and valid |
| **Execution** | Triggering and concurrency requirements are satisfied |
| **Ownership** | Borrowing and transfer are valid |
| **Environment** | Implementations support Lab or Live |

The Builder must not silently introduce transformations that alter financial semantics.

The Rust compiler remains responsible for final structural, type, and lifetime verification.

## 7. Execution Semantics

Pipeline execution should reuse component execution contracts rather than introduce a separate general-purpose scheduling language.

Components declare:

- Execution triggers.
- Required input ordering.
- Synchronization and freshness conditions.
- State ownership.
- Concurrency restrictions.
- Lifecycle dependencies.
- Permitted backpressure behavior.

Pipeline construction resolves these requirements within its supported processing structure.

### Live Execution

Prefer:

- Static component selection.
- Concrete Rust types.
- Direct synchronous calls.
- Borrowed data where permitted.
- Minimal copying and allocation.
- Explicit state ownership.
- No unnecessary queues or thread transitions.

Alternative physical execution topologies may be introduced when justified by actual requirements or performance measurements.

## 8. State, Errors & Recovery

Reuse existing SDK data, ownership, lifecycle, and execution contracts.

Do not create independent pipeline-level frameworks unless necessary.

### State

- Components own their mutable state.
- Other components access state through declared interfaces.
- Compatible consumers may share borrowed views.
- Cross-thread transfers require explicit ownership mechanisms.

### Error & Recovery

- Components implement their internal recovery behavior.
- Pipeline dependencies determine invalidation propagation.
- Invalid upstream data must not silently reach dependent computations.
- Independent branches may continue when contracts permit.
- Recovery restores downstream readiness only after their requirements are satisfied.

Recovery complexity should be introduced incrementally.

## 9. Pipeline IR

A minimal intermediate representation may be useful for static code generation.

It should contain only resolved information required by the Builder:

- Component instances.
- Selected implementations.
- Resolved configurations.
- Required dependencies.
- Validated connections.
- Execution requirements.
- Ownership and lifecycle constraints.

Avoid introducing a complex graph language or optimization framework.

~~~text
Pipeline Kind
     |
     v
Selected Components
     |
     v
Automatic Dependency Resolution
     |
     v
Contract Validation
     |
     v
Minimal Resolved Representation
     |
     v
Static Rust Code Generation
     |
     v
Compiled Executable
~~~

The intermediate representation remains a build-time artifact.

No runtime graph interpreter is required.

## 10. Workshop Responsibilities

| Subsystem | Responsibility |
|---|---|
| **SDK** | Define component roles, interfaces, and contracts |
| **Registry** | Discover and resolve implementations |
| **Pipeline Builder** | Apply stage templates and resolve dependencies |
| **Validation** | Verify compatibility and execution requirements |
| **Builder** | Generate and compile concrete Rust connections |
| **Forge** | Expose pipeline configuration through CLI/TUI |

Avoid duplicating responsibilities across subsystems.

## 11. Incremental Development

Start with the minimum pipeline functionality required by actual components.

### Initial Scope

1. Predefined pipeline kinds.
2. Known stage relationships.
3. Explicit component implementation selection.
4. Automatic dependency resolution.
5. Basic compatibility validation.
6. Static same-thread Live compilation.
7. Existing Lab orchestration preserved.

### Extend on Demand

Introduce additional functionality only when justified:

- Optional processing stages.
- Multiple inputs and consumers.
- Feature branching.
- Custom dependency bindings.
- Temporal synchronization.
- Stateful feedback.
- Alternative execution topologies.
- Advanced recovery coordination.
- More sophisticated graph representations.

These are capabilities to support when required, not mandatory features of the initial implementation.

## 12. Architectural Decisions

1. Replace general-purpose graph composition with **constrained, typed pipeline construction**.
2. Preserve established Lab workflows and their existing orchestration.
3. Define known processing stages through pipeline kinds.
4. Determine component placement automatically where possible.
5. Allow interchangeable implementations satisfying compatible contracts.
6. Infer dependencies rather than requiring users to connect every component manually.
7. Support branching and multiple inputs only where real requirements justify them.
8. Keep component capabilities independent of pipeline placement.
9. Reuse SDK contracts for validation, ownership, execution, and recovery.
10. Maintain a minimal internal representation for static compilation.
11. Avoid introducing a general-purpose graph framework prematurely.
12. Keep physical execution topology separate from logical processing requirements.
13. Prefer direct synchronous execution for initial Live pipelines.
14. Preserve financial correctness across implementation and execution changes.
15. Expand pipeline construction incrementally as real components require additional flexibility.

---

## Final Architecture

~~~text
                       WORKSPACE
                           |
                           v
                    Pipeline Kind
                           |
                           v
                    Stage Template
                           |
                           v
                 Select Implementations
                           |
                           v
                Resolve Dependencies
                           |
                           v
                   Validate Contracts
                           |
                           v
                        BUILDER
                           |
                           v
                   Static Rust Code
                           |
                           v
                    Compilation
                           |
                           v
                  SPECIALIZED ENGINE
~~~

**Final principle:** MarketForge should understand the natural structure of its workflows and automatically establish valid component relationships.

Users configure algorithms and implementations rather than manually constructing arbitrary graphs.

**Keep ordinary pipelines simple. Support exceptional composition requirements when they arise. Extend the architecture on demand, not in anticipation of hypothetical complexity.**
