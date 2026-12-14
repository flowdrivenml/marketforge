# SDK Implementation

## 1. Ownership and Dependency Isolation

Follow [DESIGN.md](DESIGN.md). Organize SDK functionality according to its consumers and dependency requirements.

| Logical unit | Implementation responsibility |
|---|---|
| Core | Capability interfaces, contract-specific interaction types and statically enforceable constraints. |
| Development | Typed declarations, configuration schema integration and development utilities. |
| Verification | Demonstrably reusable construction helpers, requirement associations and verification conventions. |

These units do not require three crates immediately. Introduce separate crates where they provide concrete dependency isolation; avoid empty scaffolding.

SDK Core may depend on foundational infrastructure in `engine/src/shared/`. Shared infrastructure must remain independent of SDK, concrete components and Workshop tooling.

Core must not depend on concrete component implementations, Registry, Builder or evidence persistence.

Keep development and verification libraries outside production dependency graphs. Serialization, schema generation and measurement dependencies require separation from Core unless a concrete core contract justifies their presence.

Component-specific dependencies remain with their implementations.

## 2. Implementing Contracts

Establish contracts from representative component and consumer requirements.

For each contract:

1. Define semantic requirements, stable identifiers, preconditions, guarantees and applicability.
2. Select the narrow Rust interfaces required to express operations, ownership and statically enforceable constraints.
3. Represent compatibility properties needed by Workshop through typed declarations referencing authoritative requirements.
4. Associate applicable verification cases with those requirements.
5. Validate the interfaces against concrete implementations and consumers.

Keep canonical financial definitions in `engine/src/shared/`. Do not duplicate domain semantics inside SDK declarations or component metadata.

Use associated types, generics and lifetime-dependent interfaces where representation or ownership requirements justify them. Use concrete canonical types where they already satisfy the contract.

Preserve applicable output cardinality, state-validity and failure semantics. Returning `Err` does not independently establish rollback, atomicity or recoverability.

Use alternative implementations where needed to validate substitutability. Do not invent implementations solely to justify an abstraction.

The Rust examples in `DESIGN.md` remain illustrative; implementation must establish actual signatures.

## 3. Existing Implementation Adaptation

Preserve existing functionality under its architectural owner unless concrete requirements justify relocation.

Where an existing type can implement an SDK interface without violating dependency direction or Rust coherence rules, direct integration is appropriate.

Where both the SDK trait and underlying type are external to the component crate, use a component-owned newtype for adaptation.

Adapters must preserve financial semantics, ownership and representation flexibility. Avoid unnecessary allocation, copying, synchronization or runtime indirection.

Static dispatch does not establish zero overhead by itself. Evaluate consequential adapter costs through compiled-code inspection and representative benchmarks.

Do not move algorithms into SDK merely because multiple components use them. Foundational algorithms remain in shared infrastructure; independently selectable capabilities remain components.

Reuse remains subject to the relevant component specifications. Do not mechanically transplant Lab or legacy Live implementations into SDK.

## 4. Configuration and Metadata Integration

Component implementations own their typed configuration and implementation-specific validation.

SDK Development supplies reusable declaration and validation conventions. Workshop owns external configuration loading, default resolution, specialization selection and composition-level validation.

Resolve structural parameters before compilation. Retain operational parameters as validated component state unless explicitly specialized.

Runtime configuration changes require contract-defined transitions and application boundaries.

Begin with typed Rust declarations. Derive machine-readable representations from authoritative definitions where practical.

Evaluate the existing library candidates identified in `DESIGN.md`:

| Candidate | Intended role |
|---|---|
| `serde` | Typed serialization and deserialization. |
| `schemars` | Configuration schema derivation. |
| `garde` | Declarative validation where justified. |

Adoption remains conditional on concrete requirements and existing repository integration. Do not introduce every candidate automatically or build equivalent infrastructure unnecessarily.

Generated schemas supplement semantic validation; they do not establish all configuration or composition constraints.

Metadata must distinguish declared properties, compiler-established constraints, verified guarantees and measured characteristics.

SDK declarations expose identities and applicability conditions. Registry owns discovery and indexing; Conformance and Benchmarking own their evidence.

Keep sensitive operational configuration separate from distributable metadata.

## 5. Conformance Integration

Begin with ordinary Rust tests and generic verification functions exercising authoritative SDK interfaces.

Shared conformance cases belong to their contracts. Family-specific cases and fixtures may remain beside the relevant component family.

Implementation-specific construction, configuration and initialization adapters belong in verification code. Do not expand production interfaces solely to satisfy a test harness.

Introduce SDK Verification helpers only when representative suites demonstrate recurring requirements. Avoid a mandatory universal test framework.

Reuse established testing libraries, including `trybuild` for applicable compile-pass and compile-fail cases. Invalid compositions must fail for the intended contractual reason.

SDK support associates cases with requirements and implementation identities. Conformance owns execution, result classification, evidence applicability and promotion evaluation.

Evidence persistence and eligibility aggregation must not migrate into SDK Core.

## 6. Benchmarking and Measurement Integration

Follow the existing [Benchmarking implementation architecture](../benchmarking/IMPLEMENTATION.md).

| Concern | Owner |
|---|---|
| Capability interfaces exercised by workloads | SDK Core |
| Reusable verification helpers where demonstrated | SDK Verification |
| Generic benchmark definitions and workloads | Workshop Benchmarking or the relevant component family |
| Measurement backend integration and experiment execution | Workshop Benchmarking |
| Performance evidence and PostgreSQL persistence | Workshop Benchmarking |
| Reusable optional measurement primitives | `engine/src/shared/measurement/` |
| Operational instrumentation components | `workshop/components/observability/` |

SDK Verification does not own a second benchmark framework, measurement engine or experiment runner.

Define reusable workloads against authoritative SDK interfaces. Keep workload preparation, state initialization and restoration separable from measured execution.

Reuse contract-compatible fixtures and construction helpers where appropriate without coupling benchmark execution to Conformance runners.

Operational instrumentation may reuse shared measurement primitives without depending on benchmark backends, workloads or evidence persistence.

Components must not require timing contexts or metrics collectors merely because they implement SDK interfaces. Disabled optional instrumentation must preserve the applicable static-elimination guarantees.

Correctness-critical operational validation remains independent of optional measurement.

## 7. Production and Workspace Integration

Integrate justified SDK crates into the existing MarketForge Cargo workspace. Reuse workspace dependency versions and compilation conventions.

Keep implementation details private and expose only intentionally supported interfaces. Avoid universal preludes and incidental dependency types leaking into public contracts.

Use Cargo features for additive build-level functionality and optional dependencies. Preserve coexistence of differently specialized component instances within one executable.

Inspect resolved dependencies and features for representative production builds. Feature declarations alone do not establish dependency isolation.

Verify relevant minimal and extended configurations without requiring an unjustified exhaustive feature matrix.

Preserve borrowed representations and topology-specific concurrency bounds. Do not add blanket `Send`, `Sync` or `'static` requirements for implementation convenience.

Components own lifecycle operations and state transitions. Builder-generated wiring coordinates them; SDK must not acquire an executor, scheduler, queue manager or universal recovery mechanism.

Where abstraction costs are material, compare representative compositions with equivalent direct Rust implementations under applicable build profiles.

## 8. Contract Evolution

Keep contract identities and revisions distinct from SDK package versions and implementation revisions.

Preserve requirement identities where semantics remain unchanged. Record affected guarantees and compatibility implications when contracts evolve.

Evaluate source, semantic, representational, operational and composition compatibility independently.

Expose changes needed for Registry, Conformance and Builder to reassess applicability. SDK does not own their persistence or promotion mechanisms.

Introduce explicit adapters only where they preserve the required semantics. Multiple contract versions may coexist where concrete consumers justify support.

Version numbering, deprecation conventions and migration mechanisms remain subject to implementation design.

## 9. Implementation Order

1. Inspect applicable shared infrastructure, concrete components and consumer requirements.
2. Select a representative composition and establish its required contract semantics.
3. Implement the necessary Core interfaces and component adaptations.
4. Establish reusable conformance cases and implementation-specific construction adapters.
5. Add typed configuration and metadata declarations required by Workshop.
6. Connect declarations and requirement identities to Registry and Conformance.
7. Reuse the same capability interfaces in Workshop benchmark workloads.
8. Verify production dependency isolation, applicable build configurations and composition behavior.
9. Generalize helpers and crate boundaries only where further implementations demonstrate the need.

Final Rust signatures, physical module boundaries, declaration extraction formats, library choices and contract evolution policies remain TBD until supported by representative implementations.
