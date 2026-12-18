# Linux Host Optimization

The [offline rehearsal](../../../../forge/deployment/HOST.md) implements
capability screening, exclusive ownership, effective readback and verified
restoration in an isolated file-backed target. Real host controls,
provisioning and comparative measurement remain unverified.

## 1. Objective

Optimize the execution environment of statically compiled MarketForge instances through existing Linux capabilities, controlled benchmarking and reproducible host profiles.

## 2. Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| Optimizer | Parameter selection and experimental analysis |
| Builder | Executable resource and compatibility requirements |
| Runner | Capability discovery, configuration, verification and restoration |
| Live | Financial workload execution |
| Linux | Resource enforcement and scheduling |

Avoid implementing redundant operating-system management infrastructure.

## 3. Existing Linux Facilities

| Tool or mechanism | Intended application |
|---|---|
| systemd | Process supervision and resource control |
| cgroups v2 | Resource allocation and isolation |
| taskset | CPU affinity |
| chrt | Scheduling policy |
| numactl | NUMA placement |
| TuneD | Host performance profiles |
| tuna | CPU, scheduling and IRQ configuration |
| cpupower | CPU frequency investigation |
| irqbalance | Interrupt distribution |
| ethtool | Network interface configuration |
| perf | Performance investigation |

Select facilities according to actual host availability.

Avoid multiple independent configuration authorities modifying the same settings.

## 4. Configuration Classes

### Process-Level

- CPU affinity.
- Scheduling priority.
- Resource limits.
- NUMA placement.
- Compatible memory policies.

### Host-Level

- CPU frequency policies.
- IRQ placement.
- TuneD profiles.
- NIC configuration.
- Cgroup resource partitioning.

### Advance Provisioning

- Boot-time CPU isolation.
- Kernel housekeeping configuration.
- `nohz_full`.
- Firmware settings.
- Reboot-dependent kernel parameters.

Treat advance provisioning alternatives as separate experimental environments.

Do not modify boot parameters during ordinary optimization trials.

## 5. Environment Management

Before temporary host modification:

1. Discover supported capabilities.
2. Validate permissions.
3. Establish exclusive ownership of affected resources.
4. Capture current configuration.
5. Prepare restoration information.
6. Apply selected settings.
7. Verify effective settings.
8. Execute controlled workload.
9. Restore original configuration.
10. Verify restoration.

Preserve restoration information across application or remote connection failure where necessary.

Avoid disrupting unrelated workloads and administrative connectivity.

## 6. Host Profile Validation

Validate applicable:

- Operating-system compatibility.
- Kernel support.
- Hardware topology.
- Virtualization restrictions.
- Effective CPU allocation.
- Resource availability.
- Required tools.
- Permissions.
- Conflicting system services.
- Reversibility.

Reject unsupported configurations before executing measurements.

## 7. Optimization Strategy

### Phase 1 — Process Placement

- systemd execution.
- CPU topology discovery.
- CPU affinity.
- Scheduling priority.
- Resource limits.

### Phase 2 — Resource Locality

- SMT-aware placement.
- NUMA placement.
- Memory behavior.
- Compatible cgroup isolation.

### Phase 3 — Host Performance

- Frequency policies.
- TuneD profiles.
- IRQ placement.
- NIC settings.

### Phase 4 — Specialized Provisioning

- Boot-time isolation.
- Kernel housekeeping.
- Experimental kernel policies.
- Dedicated low-latency environments.

Introduce each phase only where relevant workloads and measurement evidence justify it.

## 8. Deployment Profiles

Preserve validated host profiles independently of instance configuration and executable identity.

Associate each validated profile with:

- Hardware applicability.
- Kernel requirements.
- Required privileges.
- Effective settings.
- Workload identity.
- Benchmark evidence.
- Known limitations.
- Restoration requirements.

Revalidate profiles when target conditions materially change.

## 9. Verification

Compare applicable baseline and candidate configurations using identical workloads.

Measure both absolute performance and operational cost.

Preserve unsuccessful experiments and unsupported capability diagnostics.

Do not assume optimization techniques improve every workload or deployment environment.
