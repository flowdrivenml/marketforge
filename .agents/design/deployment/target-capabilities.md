# Deployment Target Capabilities

Status: Planned architecture.

## 1. Objective

Establish the compatibility and optimization capabilities of local and remote execution environments before compilation, benchmarking and deployment.

Initial platform scope is Linux.

## 2. Target Discovery

Collect applicable:

### Processor

- Architecture.
- CPU model.
- Vendor.
- Instruction-set extensions.
- Physical core topology.
- Logical processors.
- SMT relationships.
- Cache topology.
- Available frequency policies.

### Memory

- Physical memory.
- Effective memory limits.
- NUMA topology.
- Page configuration.
- Memory locking limits.

### Operating System

- Linux distribution.
- Kernel release.
- libc and runtime-library compatibility.
- Available systemd capabilities.
- Cgroup configuration.
- Scheduling policies.
- Effective permission boundaries.

### Networking

- Network interfaces.
- Driver and firmware information.
- Receive and transmit queues.
- Interrupt topology.
- Supported socket options.
- Interrupt moderation capabilities.
- Busy-polling support where discoverable.

### Accelerators

Where applicable:

- GPU model.
- Device availability.
- Runtime and driver versions.
- Supported inference providers.
- Accelerator memory.

## 3. Capability Classification

Distinguish:

| Classification | Purpose |
|---|---|
| Build compatibility | Determine valid executable targets |
| Runtime requirements | Determine executable admissibility |
| Optimization capabilities | Determine permissible search dimensions |
| Environmental evidence | Establish measurement applicability |
| Effective configuration | Verify actual execution conditions |

Reported hardware capability does not automatically establish availability to the selected process.

Account for virtualization, cgroups, affinity, permissions and resource contention.

## 4. Target Profiles

Maintain versioned target definitions.

Separate:

- User-declared requirements.
- Discovered capabilities.
- Selected execution configuration.
- Effective measured configuration.

Do not silently overwrite user requirements with discovered values.

Report incompatible requirements before deployment.

## 5. Build Compatibility

Resolve applicable:

- Rust compilation target.
- Architecture.
- Minimum required CPU features.
- libc baseline.
- Native runtime dependencies.
- Linker requirements.
- Required external libraries.
- Inference provider compatibility.

Build separate artifacts for incompatible targets.

Avoid assuming workstation-native compilation is portable.

## 6. Environment Fingerprinting

Generate deterministic fingerprints for relevant compatibility and experimental properties.

Maintain separate identities for:

- Build compatibility.
- Execution capabilities.
- Effective performance environment.

Avoid invalidating executable caches solely because transient host measurements change.

Invalidate applicable performance claims when relevant hardware, kernel or configuration changes undermine comparability.

## 7. Local Target Simulation

Support:

| Environment | Verification purpose |
|---|---|
| Linux container | Build dependencies and userspace compatibility |
| Linux VM | Deployment, SSH, service lifecycle and rollback |
| Architecture emulation | Functional compatibility |
| Equivalent physical host | Hardware-specific profiling |
| Actual target | Final performance validation |

Treat simulated performance evidence according to its declared applicability.

## 8. Verification

Verify:

- Capability discovery.
- Restricted CPU allocation.
- Unsupported instruction sets.
- Missing runtime dependencies.
- Restricted permissions.
- Changed host environments.
- Incompatible release rejection.
- Effective resource configuration.

Preserve machine-readable capability reports for applicable optimization and deployment records.
