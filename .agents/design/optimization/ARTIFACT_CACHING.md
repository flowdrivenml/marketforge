# Optimization Artifact Caching

Status: Planned architecture.

## 1. Objective

Reduce redundant computation during extensive optimization studies by reusing compatible immutable artifacts.

Preserve correctness, reproducibility and explicit dependency relationships.

## 2. Cache Categories

| Category | Examples |
|---|---|
| Financial inputs | Prepared datasets, selected partitions |
| Research | Feature matrices, labels, transformations |
| Training | Fitted models, compatible preprocessing state |
| Inference | Out-of-sample predictions |
| Compilation | Specialized Rust executables |
| Benchmarking | Prepared workloads and fixtures |
| Deployment | Uploaded executable and workload artifacts |

Cache ownership belongs to the subsystem producing the artifact.

## 3. Dependency-Based Reuse

Recompute only stages affected by changed inputs or parameters.

Examples:

| Changed parameter | Potential recomputation boundary |
|---|---|
| Numerical feature window | Affected feature calculations |
| Prediction horizon | Labels and dependent training |
| Model configuration | Model training |
| Signal threshold | Strategy evaluation |
| Commission | Execution and accounting |
| Parser implementation | Static composition and compilation |
| Runtime configuration | Executable initialization |
| CPU affinity | Deployment environment |

Validate actual dependencies before reuse.

State-dependent interactions may require earlier recomputation.

## 4. Build Fingerprint

Include applicable:

- Resolved composition identity.
- Participating component identities.
- Source content fingerprints.
- Cargo dependency graph.
- Cargo lockfile digest.
- Rust toolchain identity.
- Compilation target.
- CPU instruction requirements.
- Enabled features.
- Compiler and linker configuration.
- Build-affecting environment.
- Generated source fingerprints.
- PGO profile identity.

Reuse existing Workshop Builder identity mechanisms.

Exclude runtime-only parameters from build fingerprints where they cannot influence executable generation.

Preserve the final executable content digest independently.

## 5. Research Artifact Fingerprint

Include applicable:

- Dataset identities and content fingerprints.
- Selected financial streams.
- Temporal boundaries.
- Feature definitions.
- Transformation configuration.
- Numerical representation.
- Training and validation partitions.
- Model configuration.
- Random seeds.
- Implementation identity.
- Dependency environment.
- Output schema version.

Prevent fitted artifacts from crossing incompatible evaluation partitions.

## 6. Cache Publication

Use immutable completed cache entries.

Requirements:

- Deterministic fingerprint construction.
- Isolated temporary generation.
- Validation before publication.
- Atomic finalization.
- Concurrent generation coordination.
- Corruption detection.
- Explicit cache invalidation.
- Configurable storage limits.

Prevent incomplete cache entries from satisfying artifact requests.

## 7. Remote Artifact Reuse

Maintain target-local executable and workload caches where supported.

Before transferring an artifact:

1. Resolve its expected identity.
2. Determine target availability.
3. Validate compatible existing content.
4. Transfer missing artifacts.
5. Verify transferred content.

Keep temporary trial artifacts independent of active deployment releases.

## 8. Measurement Constraints

Compilation artifacts and workload preparation may be cached.

Repeated performance trials must perform actual measurements when independent samples are required.

Do not reuse previous timing measurements as newly observed evidence.

## 9. Resource Management

Support:

- Memory budgets.
- Disk budgets.
- Explicit cache inspection.
- Selective invalidation.
- Eviction policies.
- Protection of active artifacts.

Preserve registered research results, active deployments and authoritative evidence independently of disposable caches.
