# MarketForge — Component Contracts

**Status:** Architectural decision — Planned  
**Scope:** Workshop SDK, Registry, Validation, Builder, Lab, and Live.

## 1. Core Principle

Component contracts define **what an implementation requires, provides, and guarantees**, without prescribing its internal algorithms.

**Keep contracts minimal, explicit, composable, and verifiable.**

- Introduce contracts incrementally as real components require them.
- Avoid designing abstractions for hypothetical future requirements.
- Prefer simple Rust interfaces over complex frameworks.
- Avoid turning contract definitions into another programming language.
- Preserve extensibility without introducing unnecessary complexity.

## 2. Contract Layers

| Layer | Responsibility |
|---|---|
| **Interface** | Rust types, traits, methods, and ownership |
| **Semantic** | Meaning, correctness, and guarantees of data and behavior |
| **Execution** | Triggers, ordering, synchronization, and execution constraints |

Rust compilation verifies structural compatibility.

Workshop validation verifies declared semantic and execution compatibility.

## 3. Contract Ownership

| Hierarchy Level | Responsibility |
|---|---|
| Component Type | General interface and capabilities |
| Component Definition | Specific semantic requirements and guarantees |
| Implementation | Concrete code and implementation-specific constraints |
| Instance | Resolved configuration and connections |

Multiple implementations may satisfy the same component definition.

Implementation-specific requirements must not unnecessarily restrict the shared definition.

## 4. Initial Contract Foundation

Start with only the essential contract groups:

1. **Identity** — Component definition, implementation, and version.
2. **Inputs/Outputs** — Typed ports and compatible data.
3. **Semantics** — Meaning, precision, ordering, and guarantees.
4. **Requirements** — Dependencies and conditions for valid execution.
5. **Execution** — Triggering, ownership, and scheduling constraints.
6. **Lifecycle** — Initialization, readiness, reset, and recovery where applicable.

Not every component requires every capability.

Introduce specialized contracts only when an actual implementation demonstrates the need.

## 5. Requirements & Guarantees

Components declare:

- What they require from upstream components.
- What they guarantee to downstream consumers.
- Under which conditions their outputs are valid.
- How errors and invalidation affect those guarantees.

Composite components expose meaningful external contracts while maintaining compatible internal relationships.

**The Builder must never silently assume missing guarantees or introduce financially significant transformations.**

## 6. Validation

Distinguish three validation stages:

| Stage | Purpose |
|---|---|
| Definition validation | Verify contract consistency |
| Implementation conformance | Verify actual behavior against the contract |
| Pipeline validation | Verify compatibility between connected components |

Registration does not establish correctness.

Correctness does not automatically establish production eligibility.

Performance comparisons require implementations satisfying equivalent contracts.

## 7. Lab & Live

Both environments share the same applicable semantic contracts.

**Lab**
- Flexible composition.
- Dynamic execution permitted.
- Relaxed performance constraints.
- Existing functionality preserved.

**Live**
- Statically compiled composition.
- Explicit ownership and execution boundaries.
- Strict performance and resource requirements where applicable.
- No unnecessary hot-path indirection.

Performance constraints differ; financial correctness does not.

## 8. Development Strategy

Develop the contract system incrementally:

    Real Component Requirement
             |
             v
    Minimal Contract Definition
             |
             v
    Rust Implementation
             |
             v
    Conformance Testing
             |
             v
    Builder Integration
             |
             v
    Extend Only When Necessary

Validate SDK interfaces against generated Rust composition early.

Do not finalize abstractions before proving that the Builder can use them.

## 9. Architectural Decisions

- Contracts describe observable behavior, not algorithms.
- Prefer capability-specific interfaces over a universal component trait.
- Maintain one authoritative contract definition.
- Keep declarative metadata consistent with Rust interfaces.
- Do not require unnecessary lifecycle methods or capabilities.
- Logical ports do not imply runtime channels or allocations.
- Preserve explicit ownership and execution semantics.
- Support atomic and composite components.
- Allow independently developed custom implementations.
- Expand contracts on demand.
- Preserve backward compatibility where practical.
- Prioritize simplicity, correctness, and maintainability.

**Goal:** Establish the smallest contract system capable of supporting independently developed, validated, and statically composable Rust components.

**Guiding principle:** Build only the abstractions required by real components, and evolve the SDK alongside the Builder.
