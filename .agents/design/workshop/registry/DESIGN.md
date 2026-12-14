# Registry Design

## 1. Purpose

Registry provides a structured, discoverable catalogue of component implementations available for Workshop development, verification and static composition.

Registry is development infrastructure and must not participate in production execution.

## 2. Registration Unit

The independently versioned implementation is the primary registration unit.

Distinguish:

| Entity | Identity |
|---|---|
| Capability | Functional responsibility. |
| Contract | Versioned specification of required behavior. |
| Implementation | Independently versioned realization of contracts. |
| Configuration | Resolved implementation parameters. |
| Instance | Configured occurrence within a composition. |
| Artifact | Compiled realization with reproducible provenance. |

An implementation may satisfy multiple contracts.

Generic implementations are registered once. Do not separately register every numerical, metadata or configuration specialization.

Changing instance configuration does not create a new implementation revision.

Independent registration does not require independent Cargo crates.

## 3. Implementation Metadata

Each implementation declares applicable:

| Domain | Information |
|---|---|
| Identity | Identifier, version, category, family and description. |
| Contracts | Supported contract identities and versions. |
| Interfaces | Input/output capabilities and representations. |
| Configuration | Typed parameter schemas, defaults and constraints. |
| Specialization | Supported structural parameters and combinations. |
| Execution | Ownership, concurrency, ordering, blocking and affinity constraints. |
| Dependencies | Required capabilities, resources, crates and features. |
| Compatibility | Supported environments, platforms and CPU requirements. |
| Construction | Information required to instantiate the concrete implementation. |

Registry associates implementations with reproducible source identities, conformance evidence and benchmark records.

Do not duplicate authoritative SDK contract definitions.

## 4. Metadata Declaration

Prefer typed Rust declarations maintained alongside implementations.

Derive machine-readable metadata and configuration schemas where practical.

Support external serialization for inspection, discovery and tooling.

Avoid manually maintaining equivalent Rust and external metadata definitions.

Avoid custom procedural macros until repetitive implementation patterns justify them.

## 5. Conditional Properties

Support properties dependent on:

- Numerical representation.
- Metadata specialization.
- Configuration parameters.
- Enabled capabilities.
- Cargo features.
- Platform and CPU architecture.
- Execution environment.

Represent applicability conditions structurally.

For example, DenseBook may guarantee allocation-free mutation only within its configured price range.

Do not declare conditional guarantees as unconditional.

Do not maintain manually asserted Send or Sync properties where compiler validation can establish them.

## 6. Configuration Discovery

Expose implementation-owned configuration schemas.

Distinguish:

| Parameter category | Resolution |
|---|---|
| Structural | Before compilation. |
| Initialization | Before component execution. |
| Operational | Typed component configuration. |
| Mutable | Only where explicitly supported by the contract. |

Expose required values, defaults, admissible ranges and interparameter constraints.

Registry describes configuration availability. Builder resolves concrete configurations.

Workspace owns user-selected configuration values and reusable profiles.

Sensitive configuration values must remain outside registry metadata.

## 7. Discovery and Registration

Support explicit discovery of built-in and user-developed implementations.

Registration procedure:

1. Discover implementation declarations.
2. Validate metadata structure and identity uniqueness.
3. Resolve referenced SDK contracts.
4. Validate configuration declarations and construction information.
5. Associate reproducible source provenance.
6. Associate available verification and performance evidence.
7. Promote implementations satisfying applicable conformance requirements.

Distinguish discoverable development candidates from verified registered implementations.

Allow unverified candidates to participate in conformance and benchmarking.

Do not require runtime plugin loading or dynamic library discovery.

## 8. Versioning and Provenance

Contracts and implementations evolve independently.

Registered revisions must remain immutable and reproducibly identifiable.

Preserve applicable:

- Source revision.
- Implementation version.
- SDK contract revisions.
- Dependency identities.
- Relevant build features.
- Authoritative metadata identity.

Source, dependency or metadata changes must not silently modify an existing registered revision.

Reassess affected conformance and benchmark evidence.

Do not infer compatibility solely from version numbers.

## 9. Evidence Association

Distinguish:

| Property | Authority |
|---|---|
| Declared | Implementation metadata. |
| Compiler-established | Rust type system and compilation probes. |
| Verified | Conformance evidence. |
| Measured | Benchmarking evidence. |

Associate evidence with exact implementation revisions and applicable configurations.

Preserve verification scope, workload and environment.

A successful test or benchmark for one specialization does not establish correctness or performance for every specialization.

Registry indexes evidence; Conformance and Benchmarking own its generation and verification semantics.

## 10. Discovery Interface

Support querying implementations by:

- Category and family.
- Capability.
- Contract and version.
- Supported representation.
- Configuration parameters.
- Platform and execution constraints.
- Available verification evidence.

Expose machine-readable results for Forge, Workshop tooling and Builder.

Registry provides candidate discovery and declared properties.

Builder owns final compatibility resolution, compiler validation, implementation selection and composition.

## 11. Persistence

Reuse existing MarketForge PostgreSQL infrastructure and applicable database configuration and migration mechanisms.

Introduce independent Workshop schemas:

| Schema | Responsibility |
|---|---|
| `workshop_registry` | Implementation registration, metadata, revisions and configuration schemas. |
| `workshop_conformance` | Contract verification and correctness evidence. |
| `workshop_benchmarking` | Performance measurements and benchmark evidence. |

Requirements:

- Transactional registration and revision management.
- Referential integrity across implementations, contracts and evidence.
- Indexed implementation and capability discovery.
- Immutable registered revisions.
- Versioned database migrations.
- Support concurrent developer contributions.
- Preserve reproducible source and configuration provenance.

Source code and authoritative implementation declarations remain within their respective repositories.

Large fixtures, reports and compiled artifacts remain external to PostgreSQL, referenced through reproducible identifiers.

Do not duplicate authoritative SDK definitions.

Registry database access remains restricted to development, verification and composition tooling.

Concrete table structures must emerge from representative implementations and the Conformance and Benchmarking designs.

## 12. Production Isolation

Compiled instances must not require:

- Registry lookups.
- Metadata discovery.
- Schema generation.
- Runtime capability resolution.
- Dynamic implementation loading.
- Registry synchronization.

Retain only metadata required for operational behavior, diagnostics and provenance.

## 13. Implementation Strategy

1. Establish typed implementation metadata declarations.
2. Register representative existing and new implementations.
3. Implement discovery and configuration schema extraction.
4. Establish revision identity and metadata validation.
5. Implement indexed discovery using the existing PostgreSQL infrastructure and `workshop_registry` schema (§11).
6. Integrate conformance and benchmark evidence.
7. Expose candidate discovery to Builder.

Develop metadata requirements from representative implementations rather than attempting to define an exhaustive universal schema.

Keep extension mechanisms simple and independently testable.
