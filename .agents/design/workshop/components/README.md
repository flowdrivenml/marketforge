# Workshop Components

## Purpose

Workshop Components provides independently developable, replaceable and verifiable Rust implementations of semantic capabilities consumed by Lab and Live.

Components encapsulate computation, state and external interaction without owning pipeline orchestration.

The component ecosystem is extensible. Its inventory evolves according to concrete development, research and execution requirements rather than a predefined exhaustive catalogue.

## Architectural Boundaries

| Domain | Responsibility |
|---|---|
| `engine/src/shared/` | Canonical financial definitions and foundational domain infrastructure. |
| `workshop/sdk/` | Component contracts, interfaces and development abstractions. |
| `workshop/components/` | Concrete, independently selectable component implementations. |
| Workshop tooling | Validation, registration, benchmarking and composition. |
| Lab | Historical execution, research and simulation. |
| Live | Statically specialized production execution. |

## Architectural Principles

- Semantic capability boundaries rather than arbitrary computational decomposition.
- Extensible functional taxonomy.
- Contract-driven implementation and composition.
- Centralized canonical financial definitions.
- Static specialization in Live.
- Independence of logical composition and physical execution topology.
- Explicit ownership, lifecycle, configuration and failure semantics.
- Reusable conformance and benchmarking suites.
- Development infrastructure isolated from production execution.
- Reuse of existing implementations through direct integration or thin adapters.

## Documentation

| Document | Responsibility |
|---|---|
| [DESIGN.md](DESIGN.md) | Authoritative component architecture, contracts, semantics and invariants. |
| [IMPLEMENTATION.md](IMPLEMENTATION.md) | Implementation ownership, dependency boundaries, reuse and integration strategy. |

### Design Navigation

Consult the relevant sections of `DESIGN.md` according to the task.

| Subject | Section |
|---|---|
| Fundamental entities | §1 |
| Component anatomy | §2 |
| Architectural independence | §3 |
| Component boundaries | §4 |
| Composition, dependencies and identity | §6 |
| Contract architecture | §7 |
| Interface architecture | §8 |
| Execution semantics | §9 |
| Data architecture | §10 |
| Lifecycle | §11 |
| Configuration | §12 |
| Metadata and identity | §13 |
| Failure semantics | §14 |
| Conformance | §15 |
| Benchmarking | §16 |
| Implementation boundaries | §17 |

## Development References

Mandatory repository standards remain applicable to all development.

Relevant specialized methodologies are maintained under:

| Reference | Responsibility |
|---|---|
| `.agents/skills/rust-performance/` | Rust optimization, static specialization, memory efficiency and compiled-code inspection. |
| `.agents/skills/testing/` | Contract verification, conformance, differential testing and benchmarking. |
| `.agents/skills/tasks/` | Task planning, execution, review and evidence management. |

Paths are repository-relative. Specialized skills are activated only according to `AGENTS.md`.

## Development Strategy

Develop components incrementally alongside representative Live vertical slices.

Reuse existing domain infrastructure, legacy Live protocol knowledge, fixtures and regression tests.

Extend abstractions through concrete implementation requirements. Validate substitutability through alternative implementations where justified.

## Implementation Status

Component architectural design is established.

Concrete SDK interfaces, component inventory, configuration schemas, crate boundaries and tooling integration remain subject to subsequent implementation specifications.

Architectural documentation does not independently authorize implementation.
