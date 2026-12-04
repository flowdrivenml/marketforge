# MarketForge — Static Pipeline Compilation Architecture

**Status:** Architectural decision — Planned  
**Scope:** Workshop Builder, Execution Planning, Rust Code Generation, Static Specialization, Build System, Caching, and Artifact Management.

## 1. Purpose

Static Pipeline Compilation transforms validated component configurations into **specialized, optimized, and reproducible Rust executables**.

Workshop resolves component relationships and execution requirements before compilation. Rust and Cargo handle concrete type specialization, machine-code optimization, dependency management, and compilation.

**Principle:** Workshop determines what to compile; Rust determines how to optimize the resulting executable.

### Core Objectives

- Compile only selected component implementations.
- Generate concrete Rust connections.
- Eliminate unnecessary runtime component resolution.
- Prefer static dispatch and direct calls.
- Minimize unnecessary allocation, copying, and synchronization.
- Support alternative execution topologies when justified.
- Reuse existing Rust compilation infrastructure.
- Preserve financial correctness and component contracts.
- Produce immutable, identifiable deployment artifacts.
- Keep production executables independent of Workshop.

## 2. Compilation Responsibilities

| Responsibility | Purpose |
|---|---|
| **Execution Planner** | Select compatible execution topology and boundaries |
| **Code Generator** | Generate concrete Rust component wiring |
| **Static Specialization** | Apply concrete types, generics, and compiler optimizations |
| **Build System** | Orchestrate Cargo, targets, toolchains, and profiles |
| **Build Cache** | Reuse compilation results and existing artifacts |
| **Artifact Manager** | Package binaries, configurations, models, and provenance |

These represent responsibilities rather than mandatory independent subsystems.

### Simplified Organization

| Subsystem | Responsibilities |
|---|---|
| **Planning** | Execution topology, worker boundaries, dataflow decisions |
| **Compilation** | Code generation, specialization, Cargo integration, caching |
| **Artifacts** | Immutable builds, packaging, versioning, provenance |

Static Specialization and Build Cache do not initially require dedicated frameworks.

## 3. Overall Architecture

~~~text
                  WORKSPACE
                      |
                      v
              Pipeline Configuration
                      |
                      v
                  WORKSHOP
                      |
                      v
             Registry Resolution
                      |
                      v
              Contract Validation
                      |
                      v
              Resolved Pipeline
                      |
                      v
              Execution Planner
                      |
                      v
               Physical Plan
                      |
                      v
               Rust Codegen
                      |
                      v
             Generated Rust Crate
                      |
                      v
                Cargo / rustc
                      |
                      v
              Optimized Executable
                      |
                      v
               Artifact Manager
                      |
                      v
              Deployment Bundle
~~~

Workshop handles construction and compilation.

The resulting executable directly executes its selected components without a runtime registry or graph interpreter.

## 4. Execution Planner

The Execution Planner converts a validated logical pipeline into a **concrete physical execution arrangement**.

It determines how components execute, where boundaries exist, and how information moves between execution contexts.

### Default Live Execution

Prefer synchronous, same-thread processing whenever practical.

~~~text
              Network / Tokio I/O
                      |
                      v
                  WS Message
                      |
                      v
                    Parser
                      |
                      v
                Normalization
                      |
                      v
                  Order Book
                      |
               +------+------+
               |             |
               v             v
              OFI        Absorption
               |             |
               +------+------+
                      |
                      v
                   Strategy
~~~

Characteristics:

- Concrete component implementations.
- Direct Rust function calls.
- Minimal thread transitions.
- No mandatory intermediate queues.
- Borrowed data where permitted.
- Explicit state ownership.
- Minimal runtime scheduling overhead.

Tokio handles asynchronous I/O. Synchronous computational stages execute directly on the selected execution thread when their processing cost permits.

### Alternative Execution Topologies

Additional workers may be introduced for:

- Expensive feature computation.
- ML inference.
- Blocking operations.
- Independent computational branches.
- Workloads benefiting from parallel execution.

Example:

~~~text
Processing Worker                  Inference Worker

Parser
   |
   v
Order Book
   |
   v
Features
   |
   +------- Bounded Queue -------> ML Inference
                                       |
                                       v
                                    Prediction
~~~

Worker boundaries require explicit consideration of:

- Data ownership and transfer.
- Queue capacities.
- Scheduling latency.
- Input freshness.
- Ordering guarantees.
- Backpressure.
- State validity.
- Result synchronization.

**An execution plan is valid only when it preserves the pipeline's declared semantics.**

### Initial Scope

| Capability | Decision |
|---|---|
| Same-thread execution | Default |
| Direct Rust calls | Default |
| Known stage ordering | Automatically resolved |
| Multiple feature consumers | Supported |
| Dedicated workers | On demand |
| Automatic CPU allocation | Deferred |
| Arbitrary execution topologies | Deferred |
| Automatic scheduling optimization | Deferred |

Begin with one valid topology.

Introduce alternatives only when component requirements or performance measurements justify them.

## 5. Code Generator

The Code Generator transforms the resolved physical plan into **ordinary Rust source code using concrete component implementations**.

It generates component composition, not component algorithms.

### Example Selection

~~~text
Source:        Bybit WebSocket
Parser:        SIMD
Order Book:    Dense
Feature:       Incremental OFI
Strategy:      Custom Strategy
~~~

### Generated Rust

~~~rust
// Illustrative generated structure.

struct Pipeline {
    parser: BybitSimdParser,
    book: DenseOrderBook,
    ofi: IncrementalOfi,
    strategy: CustomStrategy,
}
~~~

The generator is responsible for:

1. Constructing selected components.
2. Resolving initialization dependencies.
3. Connecting concrete input/output interfaces.
4. Generating execution order and trigger handling.
5. Coordinating declared lifecycle behavior.
6. Implementing validated execution boundaries.
7. Connecting error and invalidation propagation.
8. Generating executable entry points.
9. Producing the necessary Cargo configuration.

### Generated Project

~~~text
generated/
└── btc_strategy/
    ├── Cargo.toml
    └── src/
        ├── main.rs
        └── pipeline.rs
~~~

The generated project references registered components through supported Rust modules and package dependencies.

**Do not duplicate component algorithms inside generated source.**

### Design Principles

- Generate minimal, inspectable Rust.
- Prefer concrete types and statically resolved calls.
- Avoid runtime component lookup.
- Avoid mandatory dynamic dispatch.
- Avoid unnecessary intermediate representations in the hot path.
- Preserve Rust ownership and lifetime guarantees.
- Keep component algorithms independent of generated wiring.
- Generate only functionality required by the selected pipeline.

The Code Generator consumes validated inputs rather than independently repeating contract resolution.

## 6. Static Specialization

Static Specialization uses Rust's existing language and compiler capabilities to optimize selected component combinations.

It is primarily achieved through Code Generator decisions and compilation settings.

### Supported Mechanisms

| Mechanism | Purpose |
|---|---|
| **Concrete Types** | Select implementations before compilation |
| **Generics** | Reuse infrastructure without mandatory dynamic dispatch |
| **Monomorphization** | Compile generic code for concrete type combinations |
| **Const Generics** | Specialize suitable compile-time parameters |
| **Inlining** | Allow compiler optimization across call boundaries |
| **Cargo Features** | Enable optional implementations and dependencies |
| **Target CPU** | Optimize for supported processor capabilities |
| **LTO** | Enable broader compiler optimization |
| **PGO** | Optimize using representative execution profiles |

### Generic Infrastructure

~~~rust
struct Pipeline<P, B, F> {
    parser: P,
    book: B,
    feature: F,
}
~~~

### Concrete Selection

~~~rust
type SelectedPipeline = Pipeline<
    BybitSimdParser,
    DenseOrderBook,
    IncrementalOfi,
>;
~~~

Rust monomorphizes generic code for selected concrete types.

This enables reusable infrastructure without requiring runtime dynamic dispatch.

### Implementation Selection

Prefer:

- Concrete Rust types for implementation selection.
- Cargo features for optional capabilities and dependencies.
- Build profiles for compiler optimization.

Cargo features are additive and may be unified across dependencies. They should not be treated as a general mechanism for exclusive implementation selection.

### Specialization Constraints

- Compile only selected combinations.
- Avoid unnecessary monomorphization.
- Monitor binary size and compilation cost.
- Do not assume specialization automatically improves performance.
- Avoid requiring recompilation for ordinary configuration changes without justification.
- Use measured performance to guide additional specialization.

**The objective is efficient generated machine code, not maximum specialization at any cost.**

## 7. Build System

Workshop should use **Cargo and rustc rather than implementing a custom compiler or dependency-management system**.

### Responsibilities

- Generate or prepare Cargo projects.
- Resolve package dependencies.
- Configure selected Cargo features.
- Select compilation targets.
- Select optimization profiles.
- Invoke Cargo.
- Capture compiler diagnostics.
- Verify compilation outputs.
- Record build provenance.
- Prepare artifacts for packaging.

### Build Profiles

| Profile | Purpose |
|---|---|
| **Development** | Fast compilation and debugging |
| **Release** | General optimized production builds |
| **Latency** | Aggressive optimization for latency-sensitive execution |
| **PGO** | Profile-guided compilation and validation |

These are proposed MarketForge profiles.

### Example Latency Profile

~~~toml
# Illustrative Cargo profile.

[profile.latency]
inherits = "release"
opt-level = 3
lto = "fat"
codegen-units = 1
incremental = false
~~~

Optimization settings must be evaluated using actual workloads.

More aggressive settings may increase compilation time without improving every executable.

### Target-Specific Compilation

Distinguish:

- **Portable builds:** Target a compatible CPU baseline.
- **Host-optimized builds:** Target a known deployment processor.
- **Specialized builds:** Require explicitly supported instruction sets or hardware capabilities.

Avoid assuming that `target-cpu=native` is appropriate when compilation and deployment occur on different machines.

The Builder should record target requirements and verify compatibility with the intended deployment environment.

### Build Validation

A successful build must establish:

- Expected executable exists.
- Compilation completed successfully.
- Selected dependencies and components were resolved.
- Required target and compiler settings were applied.
- Necessary runtime artifacts are available.
- Generated binaries and resources have recorded checksums.

Rust remains the final authority for generated type, trait, and lifetime correctness.

## 8. Build Cache

Build caching should initially rely on existing Cargo infrastructure.

Do not introduce a custom build-cache framework prematurely.

### Compilation Cache

Cargo manages reusable compilation outputs and incremental build behavior.

Workshop should:

- Preserve stable generated project layouts.
- Avoid rewriting unchanged generated files.
- Reuse compatible Cargo build directories.
- Allow ordinary dependency compilation reuse.
- Support external compiler caches when beneficial.
- Keep development and optimized build configurations appropriately separated.

### Artifact Cache

An optional Workshop-level cache may reuse previously compiled executables when their complete build-relevant inputs match.

~~~text
Resolved Build Configuration
            |
            v
       Build Fingerprint
            |
            v
         Cache Lookup
            |
       +----+----+
       |         |
       v         v
      HIT       MISS
       |         |
       v         v
     Reuse     Compile
     Artifact  Artifact
~~~

A build fingerprint must account for relevant:

- Component source content.
- Implementation versions.
- Dependency resolution.
- Generated Rust source.
- Compile-time configuration.
- Target architecture and CPU requirements.
- Rust toolchain.
- Compiler options.
- Cargo features.
- Embedded resources.

Pipeline names or implementation version strings alone are insufficient.

### Initial Decision

**Use Cargo's existing compilation cache first.**

Introduce artifact-level caching only when repeated builds demonstrate a meaningful benefit.

Distributed caching and advanced cache management are deferred.

## 9. Artifact Manager

The Artifact Manager produces **immutable, identifiable deployment bundles** containing everything required to execute a compiled pipeline.

A build is more than an executable when it depends on configuration, models, or external resources.

### Example Artifact

~~~text
artifacts/
└── btc_absorption/
    └── <build-id>/
        ├── bin/
        │   └── strategy
        │
        ├── config/
        │   └── runtime.toml
        │
        ├── models/
        │   └── model.bin
        │
        ├── manifest.toml
        └── checksums
~~~

Only required resources are included.

### Artifact Manifest

| Field | Responsibility |
|---|---|
| **Build ID** | Identify the compiled build |
| **Pipeline Identity** | Identify the logical pipeline |
| **Component Versions** | Record selected implementations |
| **Source Digests** | Identify exact implementation source |
| **Dependency Resolution** | Record resolved Rust dependencies |
| **Toolchain** | Identify compiler and build environment |
| **Target Platform** | Establish deployment compatibility |
| **CPU Requirements** | Identify required processor capabilities |
| **Optimization Profile** | Record compiler settings |
| **Compile-Time Parameters** | Record specialization decisions |
| **Runtime Configuration** | Identify required initialization settings |
| **Model Artifacts** | Identify required ML models |
| **Checksums** | Verify artifact integrity |

The manifest should reference the validated pipeline configuration and resolved execution plan.

### Reproducibility

Each artifact must identify the exact inputs used for compilation.

- Registered component versions remain stable.
- Workspace modifications do not alter existing builds.
- Dependency resolution is recorded.
- Generated source and compiler configuration are traceable.
- Artifacts are immutable after publication.
- Deployment uses an explicitly selected build.

Reproducibility requires preserving build inputs and environment information; a manifest alone does not guarantee bit-for-bit reproducible binaries.

### Model Artifacts

ML inference may depend on trained model weights stored separately from the executable.

- Record exact model identities and content digests.
- Support immutable model artifacts.
- Keep model versions associated with deployments.
- Permit external model loading where appropriate.
- Consider embedding models only when justified.

Changing model weights may change strategy behavior without changing the executable.

Therefore, the complete deployment identity must include applicable model artifacts.

### Runtime Configuration

Distinguish:

| Configuration | Behavior |
|---|---|
| **Compile-Time** | Affects generated code or selected implementations |
| **Runtime** | Initializes an existing compiled executable |
| **External Artifact** | Provides models or other immutable resources |
| **Secret** | Supplied securely at runtime |

Examples:

- Parser implementation: Compile-time.
- Order-book implementation: Compile-time.
- Execution topology: Compile-time.
- Instrument symbol: Usually runtime.
- Strategy thresholds: Runtime unless specialization is justified.
- Model weights: Usually external initialization artifact.
- Exchange credentials: Runtime secret.

**Secrets must not be embedded in generated source, ordinary artifact manifests, or deployment bundles.**

### Deployment Boundary

Artifact Manager prepares the deployment bundle.

Forge handles deployment orchestration and process management.

A dedicated Runner daemon is not required initially.

## 10. User-Facing Build Workflow

Compilation should be exposed through one unified Forge command.

~~~bash
mf builder build btc_microstructure
~~~

The command is illustrative and not yet implemented.

### Internal Workflow

~~~text
1. Load pipeline configuration
2. Resolve registered components
3. Validate contracts and dependencies
4. Construct the execution plan
5. Generate concrete Rust code
6. Prepare Cargo dependencies and features
7. Select compilation target and profile
8. Reuse existing compilation results
9. Compile the executable
10. Validate build outputs
11. Package the artifact
12. Record provenance
~~~

Users should not need to invoke individual compilation subsystems manually.

The Forge TUI should expose the same workflow.

### Example Build Result

~~~text
BUILD COMPLETED

Pipeline:
    btc_microstructure

Target:
    linux-x86_64

Execution:
    Same-thread processing

Components:
    BybitSimdParser
    DenseOrderBook
    IncrementalOfi
    CustomStrategy

Profile:
    latency

Artifact:
    btc_microstructure/<build-id>

Validation:
    PASS
~~~

## 11. Workshop Organization

Recommended logical structure:

~~~text
workshop/
│
├── sdk/
├── registry/
├── validation/
├── development/
├── testing/
├── benchmarking/
│
└── builder/
    ├── pipeline/       Resolution and pipeline validation
    ├── planning/       Physical execution plans
    ├── codegen/        Rust wiring and project generation
    ├── compilation/    Cargo, targets, profiles, caching
    └── artifacts/      Bundles and provenance
~~~

These are logical responsibilities.

Only introduce directories, crates, and additional abstractions when implementation requirements justify them.

No independent static-specialization framework or custom build-cache service is necessary initially.

## 12. Incremental Implementation

| Priority | Deliverable |
|---|---|
| **1** | Minimal execution planner supporting same-thread execution |
| **2** | Rust generator producing concrete component wiring |
| **3** | Cargo integration with development and release profiles |
| **4** | Basic immutable artifact packaging and provenance |
| **5** | Reuse existing Cargo compilation caching |
| **6** | Additional optimization profiles |
| **7** | Dedicated worker boundaries when required |
| **8** | Optional artifact-level caching |
| **9** | PGO and advanced compilation optimizations |

### First Milestone

~~~text
Registered Parser
       |
       v
Registered Order Book
       |
       v
Registered Feature
       |
       v
Generated Rust
       |
       v
Cargo Compilation
       |
       v
Executable
       |
       v
Immutable Artifact
~~~

The initial milestone must verify:

1. Correct component resolution.
2. Valid generated Rust connections.
3. Successful static compilation.
4. Correct lifecycle and execution behavior.
5. Financial equivalence with a reference pipeline.
6. Minimal overhead compared with equivalent handwritten Rust.
7. Reproducible component and build provenance.

Expand the compiler only after this path works correctly.

## 13. Architectural Decisions

1. **Use Cargo and rustc rather than implementing a custom compiler.**
2. Keep the Execution Planner constrained by supported pipeline structures.
3. Use same-thread direct execution as the initial Live default.
4. Introduce worker boundaries only when justified.
5. Generate concrete Rust wiring rather than duplicating algorithms.
6. Use stable Rust generics, monomorphization, and concrete types.
7. Select component implementations at build time.
8. Use Cargo features primarily for optional capabilities and dependencies.
9. Avoid unnecessary compile-time specialization of ordinary runtime parameters.
10. Generate only selected component combinations.
11. Preserve ownership, lifecycle, execution, and financial contracts.
12. Use existing Cargo caching before developing additional caching infrastructure.
13. Support development, release, and optional optimized build profiles.
14. Validate target CPU and deployment compatibility.
15. Produce immutable artifacts with recorded provenance.
16. Include required model and configuration identities in deployment records.
17. Never embed credentials or secrets into generated artifacts.
18. Keep Workshop and Registry infrastructure outside production execution.
19. Reuse Forge for build orchestration and deployment management.
20. Expand compilation capabilities incrementally as real components require them.

---

## Final Architecture

~~~text
                       WORKSPACE
                           |
                           v
                    Pipeline Config
                           |
                           v
                       WORKSHOP
                           |
                    Resolve Components
                           |
                           v
                     Validate
                           |
                           v
                  Execution Planner
                           |
                           v
                    Physical Plan
                           |
                           v
                     Rust Codegen
                           |
                           v
                      Cargo/rustc
                           |
                           v
                   Optimized Binary
                           |
                           v
                   Artifact Manager
                           |
                           v
                  Immutable Build
                           |
                           v
                        FORGE
                           |
                           v
                   Deployment / Run
~~~

### Final Principle

**Resolve components → Select execution arrangement → Generate Rust → Compile with Cargo → Package immutable artifacts.**

Workshop should perform only the work necessary to construct valid, efficient executables.

Rust and Cargo should handle the functionality they already provide.

**Optimize runtime execution without unnecessarily complicating component development, compilation, or reproducibility.**
