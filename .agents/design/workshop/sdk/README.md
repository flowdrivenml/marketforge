# Workshop SDK

## Purpose

The SDK defines authoritative component contracts, typed Rust interfaces and reusable development and verification conventions.

Components consume only the capabilities required by their contracts. SDK abstractions support independent implementation, substitution, verification and static composition.

## Architectural Boundaries

| Domain | Responsibility |
|---|---|
| `engine/src/shared/` | Canonical financial definitions and foundational domain infrastructure. |
| SDK Core | Capability interfaces, contractual constraints and typed interaction semantics. |
| SDK Development | Configuration conventions, metadata declarations and development utilities. |
| SDK Verification | Reusable verification interfaces and helpers where justified. |
| [Components](../components/README.md) | Concrete algorithms, operational state and implementation-specific configuration. |
| [Registry](../registry/DESIGN.md) | Discovery, metadata indexing and revision associations. |
| [Conformance](../conformance/README.md) | Verification execution, correctness evidence and promotion eligibility. |
| [Benchmarking](../benchmarking/DESIGN.md) | Workloads, measurement integration, experiments and performance evidence. |
| [Builder](../builder/README.md) | Compatibility resolution, specialization and generated execution wiring. |

Core, Development and Verification are logical boundaries. Concrete Cargo crate decomposition remains subject to implementation requirements.

## Architectural Principles

- Narrow capability interfaces; no mandatory universal component trait, event container or execution context.
- Canonical financial semantics remain authoritative while representations remain independently selectable.
- Semantic requirements, compiler-enforced constraints, implementation declarations, conformance evidence and measured characteristics remain distinct.
- Preserve borrowing and static specialization without mandatory allocation, type erasure or dynamic dispatch.
- Apply `Send`, `Sync` and `'static` only where actual interfaces and execution boundaries require them.
- Separate structural specialization from operational configuration; Cargo features do not determine per-instance implementation selection.
- Keep development and verification dependencies outside production execution.
- Preserve explicit lifecycle, state-validity and failure semantics, including uncertain external outcomes.
- SDK interfaces expose capabilities; components implement them and execution wiring coordinates them.
- Contract versions and SDK package versions remain independently identifiable.

## Documentation

| Document | Responsibility |
|---|---|
| [DESIGN.md](DESIGN.md) | Authoritative SDK architecture, contracts, interfaces and dependency constraints. |
| [IMPLEMENTATION.md](IMPLEMENTATION.md) | Source ownership, implementation adaptation and integration with Workshop infrastructure. |

### Design Navigation

Read only the sections relevant to the assigned task. Expand scope when affected contracts or integration boundaries require it.

| Subject | Section |
|---|---|
| Logical SDK layers and abstraction criteria | §1 |
| Contract representation and requirement identity | §2 |
| Rust interfaces, borrowing and output cardinality | §3 |
| Type system, specialization and Cargo features | §4 |
| Typed configuration, validation and schemas | §5 |
| Metadata declarations and conditional properties | §6 |
| Execution, lifecycle and concurrency interfaces | §7 |
| Failure semantics and external outcome uncertainty | §8 |
| Reusable conformance integration | §9 |
| Benchmarking and measurement integration | §10 |
| Extensibility, compatibility and contract evolution | §11 |
| Crates, dependencies and workspace integration | §12 |

Rust examples, proposed crate names and illustrative layouts are not finalized implementation requirements.

## Development References

Mandatory repository standards remain applicable.

| Reference | Responsibility |
|---|---|
| `.agents/skills/rust-performance/` | Static specialization, ownership efficiency and compiled-code inspection. |
| `.agents/skills/testing/` | Contract verification, differential testing and compilation tests. |
| `.agents/skills/tasks/` | Task execution, review and evidence management. |

Paths are repository-relative. Specialized skills are activated only according to `AGENTS.md`.

## Implementation Status

Develop SDK abstractions incrementally alongside representative component implementations and compositions.

Concrete interfaces, crate boundaries, declaration formats, library adoption and contract evolution conventions remain subject to implementation design.

Architectural documentation does not independently authorize implementation.
