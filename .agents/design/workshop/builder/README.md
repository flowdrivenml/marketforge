# Workshop Builder

## Purpose

Builder transforms user-defined instance requirements into statically composed, independently executable Rust instances.

It resolves implementations, configurations, representations, compatibility, execution topology and lifecycle requirements before generating and compiling concrete Rust compositions.

Builder operates exclusively during instance construction.

## Architectural Boundaries

| Subsystem | Responsibility |
|---|---|
| SDK | Authoritative contracts and interfaces. |
| Registry | Implementation discovery and metadata. |
| Conformance | Correctness evidence. |
| Benchmarking | Performance evidence. |
| Workspace | Instance specifications and configuration profiles. |
| Builder | Resolution, specialization, code generation and compilation. |
| Optimizer | Optional empirical exploration of admissible alternatives. |
| Runner | Deployment, host resource assignment and process lifecycle. |

## Architectural Principles

- Consumer-driven requirement resolution.
- Evidence-backed compatibility and implementation selection.
- Joint resolution of representations, parameters and execution topology.
- Preservation of mandatory guarantees and explicit user selections.
- Static composition and direct invocation.
- Minimal communication, synchronization and materialization.
- Compile-time elimination of unused capabilities.
- Independent bootstrap and steady-state compositions.
- Reproducible compilation and artifact management.
- Independence from automated optimization.
- Development infrastructure excluded from production execution.

## Documentation

| Document | Responsibility |
|---|---|
| [DESIGN.md](DESIGN.md) | Authoritative Builder architecture and construction requirements. |
| [Builder implementation guide](../../../../workshop/builder/README.md) | Supported constructors, selection, generated Rust, compilation, assessment and verification. |
| [Conformance guide](../../../../workshop/conformance/README.md#archive-checked-composition-attempts) | Session verdicts and read-only inspection of archived composition attempts. |

### Design Navigation

Consult only the sections of `DESIGN.md` relevant to the assigned task. Expand reading scope when architectural dependencies require it.

| Subject | Section |
|---|---|
| Fundamental model and subsystem boundaries | §1 |
| Instance specification and configuration | §2 |
| Logical composition and requirement propagation | §3 |
| Compatibility resolution and evidence | §4 |
| Implementation and parameter selection | §5 |
| Connection allocation and execution topology | §6 |
| Initialization, bootstrap, recovery and shutdown | §7 |
| Static Rust code generation | §8 |
| Compilation and compiler optimization | §9 |
| Artifact identity, caching and persistence | §10 |
| Composition verification | §11 |
| Extensibility | §12 |

### Specialized Design References

Load supporting specifications only when relevant to the assigned task.

| Document | Responsibility |
|---|---|
| [COMPATIBILITY.md](COMPATIBILITY.md) | Evidence-backed compatibility graph and compliance matrices. |
| [execution-topology.md](execution-topology.md) | Worker allocation and communication boundaries. |
| [dispatch-specialization.md](dispatch-specialization.md) | Connection-specific classification and generated dispatch. |
| [parsing-composition.md](parsing-composition.md) | Native, separated and fused processing arrangements. |
| [representation-specialization.md](representation-specialization.md) | Numerical types, metadata, ownership and thread-safety specialization. |
| [order-book-composition.md](order-book-composition.md) | Storage, traversal, auxiliary indexing and analytical composition. |
| [event-integrity-composition.md](event-integrity-composition.md) | Trade and liquidation integrity specialization. |
| [depth-integrity-composition.md](depth-integrity-composition.md) | Reconstruction-dependent integrity and synchronization. |
| [compiler-tuning.md](compiler-tuning.md) | Rust compiler profiles and CPU specialization. |
| [profile-guided-optimization.md](profile-guided-optimization.md) | Optional LLVM profile-guided optimization. |

### Workshop Dependencies

Consult the relevant subsystem specifications when implementing integration boundaries.

| Subsystem | Reference |
|---|---|
| Components | [components/README.md](../components/README.md) |
| SDK | [sdk/DESIGN.md](../sdk/DESIGN.md) |
| Registry | [registry/DESIGN.md](../registry/DESIGN.md) |
| Conformance | [conformance/DESIGN.md](../conformance/DESIGN.md) |
| Benchmarking | [benchmarking/DESIGN.md](../benchmarking/DESIGN.md) |

## Development References

Mandatory repository standards remain applicable.

| Reference | Responsibility |
|---|---|
| `.agents/skills/rust-performance/` | Static specialization, optimization and compiled-code inspection. |
| `.agents/skills/testing/` | Conformance, compilation verification and benchmarking. |
| `.agents/skills/tasks/` | Task execution, review and evidence management. |

Paths are repository-relative. Specialized skills are activated only according to `AGENTS.md`.

## Development Strategy

Develop Builder incrementally alongside representative component compositions.

Establish minimal valid static composition before introducing generalized resolution, advanced code generation or automated optimization.

Reuse existing Rust libraries and Workshop infrastructure.

Extend construction mechanisms through concrete requirements rather than speculative abstraction.

## Implementation Status

The [implementation guide](../../../../workshop/builder/README.md)
describes the supported experimental plan schemas, compatibility checks,
static generation, local construction and diagnostic verification.
The wider topology, optimization and complete instance designs remain
partially implemented. Supported paths include [linked depth consumers and
measured parameter selection](COMPATIBILITY.md#7-linked-depth-consumers),
[OKX trade pairs](dispatch-specialization.md#5-two-okx-trade-subscriptions),
[recovery output placement](execution-topology.md#115-output-during-bybit-reset-recovery)
and [checked attempt history](../conformance/DESIGN.md#111-recording-checked-composition-attempts).

Architectural documentation does not independently authorize implementation.
