# Container Integration

Status: Planned architecture.

## 1. Objective

Provide optional containerization capabilities for reproducible development, compilation, research, testing and deployment.

Preserve independently executable native Linux instances and existing deployment contracts.

Use Docker Engine and Docker Compose as the initial containerization technologies.

## 2. Supported Workloads

| Workload | Containerization policy |
|---|---|
| Development environment | Optional |
| Rust compilation | Supported |
| Python wheel compilation | Supported |
| Jupyter research | Supported |
| Machine learning training | Supported |
| Backtesting | Supported |
| PostgreSQL testing | Recommended |
| Integration testing | Recommended |
| Recording collectors | Optional |
| Live execution | Optional, performance-validated |
| Linux host optimization | Native execution preferred |

Containerization must remain independently selectable for compilation and execution.

## 3. Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| Forge | Container orchestration and user-facing configuration |
| Workshop Builder | Compilation requirements and artifact generation |
| Deployment Runner | Container lifecycle and effective resource configuration |
| Docker Engine | Container execution and isolation |
| Docker Compose | Multi-service testing and development environments |

Keep container-specific infrastructure outside financial computation components.

## 4. Repository Organization

Proposed layout:

```text
docker/
├── build/
│   ├── rust.Dockerfile
│   └── python.Dockerfile
├── research/
│   └── Dockerfile
├── runtime/
│   └── Dockerfile
├── testing/
│   └── Dockerfile
└── compose/
    ├── development.yaml
    ├── research.yaml
    └── integration.yaml
```

Introduce individual images and Compose definitions only when corresponding workloads exist.

Avoid maintaining redundant images with equivalent dependencies.

## 5. Deployment Backends

Support independent selection of build and deployment backends.

Illustrative native deployment:

```toml
[build]
backend = "docker"
target = "x86_64-unknown-linux-gnu"

[deployment]
backend = "native"
supervisor = "systemd"

[runtime]
cpu_affinity = [4]
```

Illustrative container deployment:

```toml
[build]
backend = "docker"
target = "x86_64-unknown-linux-gnu"

[deployment]
backend = "docker"

[runtime]
network = "host"
cpu_affinity = [4]
```

These are proposed configuration fields.

Reuse existing deployment CLI contracts.

```text
mf deploy <target> <instance>
```

Resolve backend-specific operations internally.

Avoid requiring users to manage Docker commands manually during ordinary deployment.

## 6. Runtime Images

Produce minimal runtime images containing applicable:

- Compiled executable.
- Required system libraries.
- Runtime configuration interfaces.
- Compatible inference artifacts.
- Required certificates.
- Explicit runtime dependencies.

Exclude development dependencies unless required by the selected workload.

Ordinary static Rust runtime images should exclude:

- Rust compiler.
- Cargo.
- Source repository.
- Python interpreter.
- Forge.
- Jupyter.
- Optuna.
- Workshop development tools.

Use multi-stage builds where appropriate.

Support non-root execution with explicitly configured filesystem permissions.

## 7. Networking

Support applicable Docker networking modes.

| Mode | Application |
|---|---|
| Bridge | Ordinary isolated development and testing |
| Host | Linux latency-sensitive execution experiments |
| None | Offline workloads and isolated computational verification |

Evaluate networking behavior under representative workloads.

Account for:

- Network namespaces.
- NAT.
- Virtual interfaces.
- Packet filtering.
- Socket configuration.
- Driver behavior.
- Network queueing.
- Host resource contention.

Host networking may reduce additional networking overhead.

Verify effective performance empirically.

## 8. CPU and Resource Management

Support applicable:

- CPU affinity.
- CPU-set placement.
- CPU quotas.
- Memory limits.
- Shared memory allocation.
- Process resource limits.
- GPU assignment.
- NUMA-aware placement where supported.

Distinguish CPU placement from CPU bandwidth limitation.

Avoid unintended CPU throttling during latency-sensitive execution.

Record effective cgroup configuration alongside benchmark evidence.

Reuse the host capability discovery defined in `target-capabilities.md`.

## 9. Persistent Storage

Keep persistent application data outside disposable container layers.

Use appropriate bind mounts or managed volumes for:

- Financial datasets.
- Recording segments.
- Research artifacts.
- Optimizer storage.
- Model artifacts.
- Persistent runtime state.
- Applicable configuration.

Support read-only mounts where mutation is unnecessary.

Preserve ownership and permissions across container replacement.

For recording and Bootstrap, verify that shared filesystem mounts preserve required atomic publication, retention and locking semantics.

## 10. Host Optimization

Container execution remains subject to host kernel and hardware behavior.

Keep privileged host configuration under the Deployment Runner's authority.

Do not require ordinary application containers to manage:

- CPU governors.
- Kernel boot parameters.
- Host-wide network configuration.
- Interrupt placement.
- Host resource partitioning.

Resolve applicable host settings before container activation.

Avoid competing configuration authorities.

## 11. Image Identity

Record:

- Image content digest.
- Base image identity.
- Executable content digest.
- Build environment identity.
- Runtime dependencies.
- Target architecture.
- CPU requirements.
- Configuration compatibility.

Use immutable image identities for reproducible deployment.

Avoid relying exclusively on mutable image tags.

## 12. Lifecycle

Containerized instances must support:

- Controlled startup.
- Application readiness.
- Graceful termination.
- Explicit cancellation.
- Resource cleanup.
- Log collection.
- Failed deployment recovery.
- Previous release restoration.

Preserve independent Live and collector lifecycle management.

Ensure termination signals reach the intended application process.

Allow sufficient shutdown time for applicable recording finalization and state persistence.

## 13. Performance Verification

Establish a dedicated native-versus-container benchmark.

| Configuration | Networking | CPU placement |
|---|---|---|
| Native baseline | Native | Default |
| Native pinned | Native | Explicit |
| Container baseline | Bridge | Default |
| Container bridge pinned | Bridge | Explicit |
| Container host baseline | Host | Default |
| Container host pinned | Host | Explicit |

Use equivalent executable artifacts, workloads, hardware and measurement boundaries wherever possible.

Measure:

- p50, p99 and p99.9 latency.
- Maximum latency.
- Sustainable throughput.
- CPU utilization.
- CPU throttling.
- Scheduling jitter.
- Context switches.
- Memory consumption.
- Network processing delay.
- Backlog and observation loss.
- Filesystem throughput where applicable.

Evaluate containerization suitability independently for each workload.

Do not assume universal performance equivalence.

## 14. Deferred Capabilities

- Kubernetes.
- Distributed container orchestration.
- Automatic cluster management.
- Container autoscaling.
- Service meshes.
- Advanced container networking.
- Mandatory external image registries.
