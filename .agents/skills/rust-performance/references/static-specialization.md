# Static Specialization

## 1. Objective

Preserve component extensibility during development without introducing avoidable runtime abstraction overhead into compiled Live instances.

Resolve implementation selection, structural configuration, concrete types and component bindings before execution wherever possible.

Follow mandatory repository standards and authoritative component contracts.

## 2. Specialization Mechanisms

| Mechanism | Application |
|---|---|
| Generic parameters | Compile-time implementation and representation selection. |
| Associated types | Implementation-specific input, output and state types. |
| Const generics | Compile-time capacities, dimensions and numerical parameters. |
| Associated constants | Implementation-specific compile-time properties. |
| Marker types | Compile-time algorithm, policy and capability selection. |
| Generic associated types | Lifetime-dependent interfaces and borrowed representations. |
| Conditional compilation | Optional capabilities, instrumentation and dependencies. |
| Static futures | Asynchronous interfaces without mandatory type erasure or heap allocation. |

Select the simplest mechanism satisfying the actual requirements.

Do not introduce generic parameters or type-level machinery without a meaningful specialization requirement.

## 3. Static Dispatch

Live component composition must resolve concrete implementations and interface bindings statically.

- Prefer generic trait bounds and concrete types.
- Use direct invocation for statically resolved component interactions.
- Prohibit trait-object dispatch and runtime function selection for resolved Live component bindings.
- Avoid type erasure, boxed trait objects and universal runtime value containers.
- Preserve borrowing and ownership semantics across component interfaces.
- Keep Lab-specific dynamic adapters external to core component implementations.

Static dispatch does not require every function to be inlined.

Runtime branching remains appropriate for behaviour genuinely dependent on runtime inputs.

## 4. Configuration Specialization

Distinguish structural, operational and mutable configuration.

| Configuration | Resolution | Representation |
|---|---|---|
| Structural | Compilation | Concrete types, const generics, associated constants, marker types. |
| Operational | Initialization | Validated typed configuration. |
| Mutable | Execution | Explicitly supported runtime state. |

Specialize parameters at compilation when they affect concrete types, structural behaviour or empirically significant execution costs.

Do not convert every configuration parameter into a generic parameter or compile-time constant.

Operational parameters must remain directly accessible without repeated parsing, validation, registry lookup or untyped configuration access.

## 5. Cargo Features

Use Cargo features for additive, build-level capabilities:

- Optional dependencies.
- Platform-specific functionality.
- Observability and instrumentation.
- Optional implementation availability.
- Development and verification capabilities.

Cargo features may be unified across dependency paths within the applicable resolution context.

Do not use Cargo features as the primary mechanism for selecting per-instance algorithms or structural parameters.

Multiple differently specialized instances of the same component must be able to coexist within one compiled pipeline where their contracts permit.

Inspect resolved feature configurations and verify that unrelated dependencies do not activate excluded functionality.

## 6. Asynchronous Specialization

Use asynchronous interfaces only where execution semantics justify them.

Prefer statically dispatched futures and concrete asynchronous implementations.

Avoid:

- Mandatory `Pin<Box<dyn Future>>` interfaces.
- Heap allocation introduced solely by future type erasure.
- Unnecessary asynchronous wrappers around synchronous computation.
- Mandatory task spawning or channel communication at component boundaries.
- Unnecessary `Send`, `Sync` or `'static` constraints.

Preserve required cancellation, ownership, scheduling and concurrency semantics.

Boxing, pinning and asynchronous execution have distinct costs. Evaluate the actual implementation rather than assuming equivalent overhead.

## 7. Monomorphization and Inlining

Generic specialization enables concrete code generation but does not independently establish optimal machine code.

- Keep performance-critical interfaces sufficiently narrow for optimization.
- Evaluate cross-crate inlining where relevant.
- Apply `#[inline]` selectively.
- Use `#[inline(always)]` only when justified by evidence.
- Keep uncommon failure and recovery paths separate from frequently executed paths where appropriate.
- Evaluate link-time optimization under representative production profiles.

Do not assume compiler annotations guarantee a particular machine-code transformation.

Avoid restructuring clear implementations solely to encourage speculative compiler optimizations.

## 8. Specialization Costs

Excessive specialization may increase:

- Compilation time.
- Binary size.
- Instruction-cache pressure.
- Duplicated machine code.
- Configuration and verification complexity.

Specialize performance-sensitive behaviour selectively.

Retain shared non-generic implementations for operations that do not benefit from specialization.

Compare specialization benefits against resulting resource and maintenance costs.

## 9. Verification

Where applicable, verify:

- Multiple concrete implementations satisfy the same contract.
- Differently specialized instances coexist correctly.
- Supported feature configurations compile.
- Excluded instrumentation and dependencies remain excluded.
- Structural parameters are resolved before execution.
- Statically resolved component bindings introduce no runtime dispatch.
- Specialization preserves numerical, lifecycle and execution guarantees.

Compare performance against equivalent direct-call or handwritten implementations using representative optimized builds.

Use compiled-code inspection when stronger evidence of abstraction elimination is required.

## Core Principle

Flexibility belongs primarily to development, configuration and composition.

Compiled Live instances should retain only the runtime variability required by their resolved contracts and operational behaviour.

Static specialization is a mechanism, not proof of performance.
