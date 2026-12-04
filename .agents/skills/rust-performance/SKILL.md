---
name: rust-performance
description: >
  Optimize Rust components through memory reuse, cache-aware layouts,
  efficient parsing, incremental computation, and compile-time
  observability. Explicit activation only.
---

# Rust Performance

## Scope

Develop, review, or optimize Rust implementations using selectively
loaded performance-engineering references.

Follow mandatory repository standards. Preserve existing architectural,
financial, and execution contracts.

## Reference Selection

Infer required references from the requested optimization.

When the user explicitly selects references, load only those references.
If an excluded reference is necessary, report the limitation.

| Reference | Load when |
|---|---|
| `references/preallocation.md` | Reducing allocations, copying, or unpredictable memory usage |
| `references/cache-aware-structures.md` | Optimizing memory layout, locality, indexing, or cache contention |
| `references/byte-oriented-parsing.md` | Optimizing protocol decoding, parsing, and numerical conversion |
| `references/incremental-algorithms.md` | Reducing redundant computation through stateful or selective updates |
| `references/compile-time-observability.md` | Eliminating optional instrumentation overhead at compilation |
| `references/diagrams.md` | Creating, rewriting, or reviewing technical diagrams embedded in documentation |

Load `references/diagrams.md` when diagram authoring is part of the
requested documentation operation.

Do not load it merely because existing documentation contains diagrams.

Scientific plotting, interactive visualization, and application-level
graph generation remain outside this skill's scope.

## Optimization Modes

| Mode | Purpose |
|---|---|
| `design` | Design a performance-conscious implementation |
| `optimize` | Improve an existing implementation |
| `review` | Identify performance problems and recommend improvements |
| `benchmark` | Measure and compare implementation performance |

Infer the mode unless explicitly specified.

Review and benchmark assignments do not independently authorize
production implementation changes.

## Execution

1. Establish the affected execution path and required guarantees.
2. Select relevant optimization references.
3. Inspect existing implementations and identify avoidable costs.
4. Establish a correctness reference and performance baseline where applicable.
5. Select the simplest justified optimization.
6. Implement within the authorized scope.
7. Verify correctness and measure relevant performance characteristics.
8. Report results, trade-offs, and remaining limitations.

## Common Requirements

- Preserve financial semantics, ordering, state validity, and recovery.
- Prefer safe Rust and established project infrastructure.
- Optimize measured bottlenecks or explicitly specified performance targets.
- Avoid speculative abstractions and unnecessary dependencies.
- Distinguish theoretical complexity from measured performance.
- Compare equivalent behavior under representative workloads.
- Do not remove required correctness checks to reduce latency.
- Do not claim allocation-free, zero-copy, or latency improvements without evidence.
- Do not impose specialized optimization policies on unrelated components.

## Invocation

All invocation parameters are optional.

~~~yaml
references: auto
mode: optimize
~~~

- `references: auto` — infer applicable references.
- `references: [...]` — load only the explicitly selected references.
- `mode` — select the requested optimization operation.

These parameters are instruction conventions, not executable configuration.

## Authorization

Activation does not independently authorize architectural redesign,
additional skills, unrelated reference loading, remote operations,
or publication.

Individual references may be assigned directly without activating
the parent skill.

## Completion

Report the selected references, implemented changes, correctness
verification, available performance measurements, significant decisions,
trade-offs, and unresolved limitations.

Distinguish measured improvements from expected improvements.
