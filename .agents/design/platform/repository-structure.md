# Repository Architecture

**Status:** Planned architecture

## 1. Architectural Boundaries

| Subsystem | Responsibility |
|---|---|
| Engine | Rust computation, financial processing, execution |
| Forge | Python application, orchestration, CLI/TUI |
| Workshop | Component development, validation, registration, compilation |
| Workspace | Mutable component development, research, experiments, configurations |

Preserve the established Engine/Forge separation.

Workshop provides development and build-time infrastructure.
Workspace contains user development artifacts.
Engine executes computational workloads.
Forge provides the unified application interface.

Compiled Live executables must operate independently of Workshop,
Workspace, and Forge during continuous execution.

## 2. Target Repository Structure

~~~text
marketforge/
├── Cargo.toml
├── Cargo.lock
│
├── engine/
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs
│   │   ├── bin/
│   │   ├── shared/
│   │   ├── lab/
│   │   │   └── components/
│   │   ├── live_legacy/
│   │   └── live/
│   │       ├── runtime/
│   │       ├── infrastructure/
│   │       └── components/
│   └── tests/
│
├── workshop/
│   ├── sdk/
│   ├── development/
│   ├── registry/
│   ├── validation/
│   ├── testing/
│   ├── benchmarking/
│   ├── templates/
│   └── builder/
│       ├── graph/
│       ├── ir/
│       ├── planning/
│       ├── codegen/
│       ├── compilation/
│       └── artifacts/
│
├── workspace/
│   ├── components/
│   ├── research/
│   ├── experiments/
│   ├── pipelines/
│   └── models/
│
├── forge/
├── data/
├── docs/
├── scripts/
└── .agents/
~~~

The structure represents the intended architectural organization,
not a mandatory inventory of directories to create immediately.

Preserve unrelated existing repository infrastructure.

Directory boundaries do not independently imply Rust crate boundaries,
services, runtime processes, or abstraction layers.

## 3. Rust Workspace

Coordinate Rust packages through a repository-level Cargo workspace.

- Preserve Engine as an identifiable package.
- Maintain Workshop SDK as an independently usable Rust crate.
- Introduce additional crates only where dependency isolation,
  independent versioning, or package reuse justifies them.
- Built-in components may remain ordinary Rust modules.
- External components may be independent Cargo packages.
- Preserve locked dependency resolution and reproducible builds.

Distinguish the Cargo workspace from the user-facing `workspace/`.

Cargo features control conditional compilation and dependency
activation; they do not establish independent package boundaries.

The intended Engine feature organization distinguishes `lab`,
`live-legacy`, and `live`. Preserve existing build compatibility
during migration.

## 4. Engine

### Shared

Location: `engine/src/shared/`

Maintain reusable domain types, financial representations,
contracts, algorithms, and infrastructure that are genuinely
shared across execution environments.

Maintain one authoritative implementation of shared functionality.

Do not relocate functionality into `shared/` solely because
potential future reuse is conceivable.

### Lab

Location: `engine/src/lab/`

Lab succeeds the existing Historical Engine.

Preserve normalization, merge, conversion, dataset processing,
validation, execution infrastructure, and existing tests.

The migration from `engine/src/historical/` is organizational.
It does not authorize rewriting functioning historical infrastructure.

Lab prioritizes research flexibility and workload-appropriate
performance. Compatible components may be reused without imposing
the complete Live SDK, lifecycle, or static compilation architecture.

### Legacy Live

Location: `engine/src/live_legacy/`

Preserve the existing dynamic Live implementation during migration.

Its primary purposes are:

- Exchange-protocol reference.
- Financial correctness reference.
- Algorithm and fixture reuse.
- Regression and acceptance verification.

Maintain a working legacy build while required.

Do not extend the legacy architecture as the foundation of the
new Live execution system.

Retirement requires replacement of required functionality,
verification of applicable contracts, and removal of required
legacy consumers.

### Live

Location: `engine/src/live/`

Develop a new statically compiled component-based execution system.

- Resolve concrete implementations before compilation.
- Preserve explicit ownership and execution semantics.
- Minimize unnecessary allocation, copying, synchronization,
  serialization, and runtime indirection.
- Generate independent executable instances.
- Separate logical component composition from physical topology.
- Introduce worker boundaries and runtime infrastructure only
  when required by actual execution contracts.

Potential component categories include acquisition, parsing,
normalization, integrity, recovery, order books, features,
inference, strategies, risk, and execution.

These categories do not prescribe mandatory abstractions.

## 5. Workshop

Location: `workshop/`

Workshop owns component development infrastructure:

| Area | Responsibility |
|---|---|
| SDK | Interfaces, contracts, capabilities, metadata |
| Development | Scaffolding and development workflows |
| Registry | Identity, discovery, versioning, registration, promotion |
| Validation | Contract compliance and compatibility |
| Testing | Component conformance and integration |
| Benchmarking | Reproducible performance verification |
| Templates | Component development foundations |
| Builder | Graph construction, execution planning, static compilation, artifacts |

Runtime-facing SDK interfaces must remain usable independently
of Workshop development and compilation tooling.

Registry, validation orchestration, benchmarking, and build tooling
must not become mandatory Live runtime dependencies.

Detailed mechanisms belong to the corresponding Workshop
design specifications.

## 6. Workspace

Location: `workspace/`

Workspace is the mutable user development environment.

| Directory | Responsibility |
|---|---|
| `components/` | Unregistered component implementations |
| `research/` | Research code, notebooks, investigations |
| `experiments/` | Experimental configurations and results |
| `pipelines/` | Pipeline specifications |
| `models/` | Model development and artifacts |

Develop new components under `workspace/components/` by default.

Workshop provides development, validation, and registration
functionality; Workspace contains their development inputs and outputs.

Mutable Workspace changes must not modify previously registered
implementation versions or compiled executables.

Do not indiscriminately exclude Workspace from version control.
Distinguish maintained source and configurations from generated
artifacts, datasets, and credentials.

## 7. Registered Component Placement

| Implementation | Authoritative Location |
|---|---|
| Built-in Live | `engine/src/live/components/` |
| Built-in Lab | `engine/src/lab/components/` |
| Shared built-in | Appropriate shared module or reusable package |
| External | Versioned component package store |
| Unregistered | `workspace/components/` |

Registration promotes an identifiable, reproducible implementation.

Physical placement does not determine execution compatibility;
component contracts and dependencies determine compatibility.

Do not duplicate implementation source across Lab and Live.

External components must not automatically become built-in Engine
implementations.

Detailed promotion, versioning, and registration semantics belong
to the Workshop Registry design.

## 8. Forge

Location: `forge/`

Forge remains the unified Python application and user-facing
interface for:

- CLI and TUI.
- Workspace management.
- Historical workflows and dataset management.
- Research and optimization orchestration.
- Workshop development and registration workflows.
- Pipeline configuration and Builder invocation.
- Execution and deployment management.

Expose Workshop and Engine capabilities through existing Forge
interfaces rather than creating competing application systems.

## 9. Research Migration

Move the existing root `research/` directory to `workspace/research/`.

Preserve the distinction between:

| Location | Responsibility |
|---|---|
| `workspace/research/` | User research and investigations |
| `forge/lab/` | Research orchestration |
| `engine/src/lab/` | Rust computational infrastructure |

Preserve existing research content and functioning workflows.

Update affected paths, imports, configurations, scripts,
CLI/TUI behavior, and documentation references.

Do not relocate existing Lab infrastructure merely because
research artifacts change location.

## 10. Migration Constraints

Repository restructuring must preserve:

- Existing historical functionality and public interfaces.
- Existing financial semantics and canonical representations.
- Exchange-protocol behavior.
- Relevant regression and acceptance tests.
- Working build and verification configurations.
- Existing research content and user data.

Separate organizational migration from behavioral changes.

Introduce new Workshop and Live infrastructure incrementally.

Do not create speculative crates, component categories,
runtime frameworks, or deployment services.

Repository restructuring does not authorize implementation
of every subsystem shown in the target structure.

Implementation scope and sequencing belong to approved
task specifications.

## 11. Deferred Architectural Decisions

- External package-store implementation and location.
- Public SDK distribution.
- Remote component registries.
- Advanced component publishing and deployment.
- General-purpose distributed execution.
- Dedicated Runner daemon.
- Automated implementation selection and optimization.
- Additional execution topologies and component categories.

Resolve these when concrete implementation requirements justify them.
