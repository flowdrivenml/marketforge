# Component Implementation Architecture

## 1. Implementation Ownership

Workshop components contain actual executable Rust implementations, not merely metadata, configuration or references to external functionality.

Components constitute the reusable computational and operational library consumed by Lab and Live.

| Domain | Responsibility |
|---|---|
| `engine/src/shared/` | Canonical financial definitions, foundational algorithms and reusable domain infrastructure. |
| `workshop/sdk/` | Component contracts, typed interfaces and development abstractions. |
| `workshop/components/` | Independently selectable implementations satisfying component contracts. |
| `engine/src/lab/` | Historical execution, research, simulation and backtesting. |
| `engine/src/live/` | Production execution of statically composed pipelines. |

Implementation placement is determined by architectural responsibility rather than abstraction level.

## 2. Dependency Direction

```text
Engine Lab ─────┐
                ├── Components ──→ SDK ──→ Shared
Engine Live ────┘         └───────────────→ Shared
```

Lab and Live may also consume `shared` directly.

Component consumers depend on selected implementation crates or modules, not Workshop registry, Builder, conformance or benchmarking infrastructure.

`shared` must remain independent of the component ecosystem and Workshop tooling.

## 3. Existing Implementation Reuse

Preserve existing implementations in `shared` until concrete component requirements justify their modification or relocation.

Prefer adapting existing functionality to component contracts rather than duplicating or unnecessarily rewriting it.

Available implementation strategies:

| Strategy | Application |
|---|---|
| Direct implementation | An existing type can satisfy a component contract directly without violating dependency boundaries. |
| Thin adapter | Existing functionality requires interface adaptation or component-specific configuration. |
| Extraction | Existing functionality belongs architecturally within an independently selectable component. |
| Specialization | Existing functionality requires an alternative representation or algorithm to satisfy different operational requirements. |
| New implementation | No suitable implementation exists. |

Thin adapters must preserve underlying semantics and avoid unnecessary allocation, copying, synchronization or runtime indirection.

Evaluate adapter overhead through compiled-code inspection and representative benchmarks where material.

## 4. Shared Infrastructure Evolution

Canonical financial definitions remain authoritative in `shared`.

New domain primitives and algorithms should be introduced into `shared` only when their foundational or genuinely reusable nature is established.

Do not move functionality into `shared` merely because multiple components consume it. Independently composable capabilities remain components.

Do not mechanically migrate existing Lab or legacy Live modules into Workshop.

Extract semantic capabilities, preserve established correctness guarantees and determine implementation ownership individually.

## 5. Lab and Live Reusability

Components should remain execution-environment independent wherever their contracts permit.

For example, an incremental volatility estimator may consist of:

- Reusable mathematical primitives in `shared`.
- An independently selectable estimator implementation in `workshop/components/analytics/`.
- Historical replay and research orchestration in Lab.
- Statically generated execution wiring in Live.

Environment-specific orchestration must remain outside reusable component implementations.

## 6. Implementation Strategy

Develop Workshop components alongside representative Live vertical slices.

Establish concrete requirements from existing implementations, protocol semantics, fixtures and regression tests before extending SDK abstractions.

Introduce alternative implementations to validate contract substitutability, representation flexibility and static specialization.

Avoid speculative abstractions, unnecessary relocation and duplicated financial functionality.

## Core Principle

Shared infrastructure defines the domain. Components implement reusable capabilities. Lab and Live compose and execute them.

Reuse existing implementations through direct integration or thin adapters wherever architectural boundaries and performance requirements permit.
