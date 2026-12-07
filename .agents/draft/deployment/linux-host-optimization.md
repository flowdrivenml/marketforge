# MarketForge — Linux Host Performance Optimization

**Status:** Planned architectural capability
**Scope:** CPU, IRQ, NUMA, scheduling, memory, and Linux host tuning.
**Approach:** Existing Linux tools + MarketForge Runner + Optuna.
**Objective:** Optimize the execution environment of statically compiled live instances without modifying their computational components.

## 1. Core Concept

Linux already provides most low-latency optimization mechanisms.

MarketForge should integrate existing tools rather than reimplement operating-system functionality.

**Principle:** Configure → Benchmark → Optimize → Validate → Preserve.

    MarketForge Lab
          |
          v
    Optuna Study
          |
          v
    Generate Host Configuration
          |
          v
    MarketForge Runner
          |
          v
    Existing Linux Tools
          |
          v
    Launch Static Rust Instance
          |
          v
    Measure Performance
          |
          v
    Next Trial / Validated Profile

Optuna handles parameter optimization. Linux handles resource management. MarketForge orchestrates experiments.

## 2. Existing Linux Tools

| Tool | Responsibility | Primary Use |
|---|---|---|
| TuneD | System performance profiles | Host-wide latency tuning |
| systemd | Process supervision and resource control | Instance deployment and CPU policies |
| tuna | CPU, thread, and IRQ configuration | Targeted scheduling and interrupt optimization |
| taskset | CPU affinity | Logical CPU assignment |
| chrt | Scheduling policies | Thread priority and real-time scheduling |
| numactl | NUMA placement | CPU and memory locality |
| irqbalance | Interrupt distribution | Automatic IRQ management |
| cpupower | CPU frequency management | Governor and frequency tuning |
| ethtool | Network-interface configuration | NIC-specific tuning |
| cgroups v2 | Resource isolation | CPU partitions and workload restrictions |

Prefer **systemd + TuneD + tuna** as the initial integration stack.

Other tools remain available for specialized operations.

Avoid multiple tools independently modifying the same settings.

## 3. Optimization Capabilities

| Optimization | Mechanism | Reboot | Optuna |
|---|---|---|---|
| CPU affinity | taskset / systemd | No | Yes |
| Scheduling priority | chrt / systemd | No | Yes |
| SMT-aware placement | CPU topology + affinity | No | Yes |
| NUMA placement | numactl / systemd | No | Yes |
| CPU frequency governor | cpupower / TuneD | Usually no | Yes |
| CPU frequency limits | cpupower / sysfs | Usually no | Yes |
| IRQ affinity | tuna / procfs | No | Yes, controlled |
| CPU isolation | cgroups v2 | No, if dynamically supported | Conditional |
| Memory locking | mlockall / process integration | No | Conditional |
| NIC settings | ethtool | Usually no | Conditional |
| Kernel housekeeping | Kernel configuration | Depends | Separate experiments |
| nohz_full | Kernel boot parameters | Usually yes | Separate experiments |
| BIOS power management | Firmware configuration | Yes | Separate experiments |

Optuna eligibility depends on hardware support, permissions, isolation, and safe restoration.

Memory locking may require a small Rust initialization change; resource limits alone do not lock memory.

## 4. Configuration Categories

### Runtime-Adjustable

Usually configurable without rebuilding the executable:

- CPU affinity.
- Scheduling policy and priority.
- SMT-aware CPU placement.
- NUMA binding.
- Supported CPU frequency settings.
- Supported interrupt affinity.
- Process resource limits.

### Host-Level Configuration

May require privileged host management:

- CPU isolation.
- IRQ steering.
- TuneD performance profiles.
- NIC-specific tuning.
- CPU frequency policies.
- cgroup resource partitions.

### Advance Provisioning

May require rebooting or preparing the server beforehand:

- `nohz_full`.
- Kernel housekeeping isolation.
- Boot-time CPU isolation parameters.
- Certain firmware power settings.
- Hardware-specific configurations.

**Rule:** Do not modify boot parameters during ordinary Optuna trials.

Treat reboot-dependent configurations as separate prepared environments.

## 5. MarketForge Integration

### MarketForge Lab

- Defines optimization studies.
- Runs Optuna.
- Stores benchmark results.
- Compares host configurations.
- Publishes validated execution profiles.

### MarketForge Runner

- Discovers hardware capabilities.
- Validates requested settings.
- Applies supported Linux configurations.
- Launches existing live executables.
- Verifies effective configuration.
- Collects performance measurements.
- Restores previous settings after experiments.
- Rejects unsupported or unsafe configurations.

### Live Executable

- Remains independent of host-tuning machinery.
- Uses the existing statically compiled computational pipeline.
- Does not execute Optuna or Linux configuration utilities.
- Requires no recompilation for ordinary host-parameter changes.

## 6. Host Performance Profiles

Illustrative MarketForge configuration:

```toml
[host.cpu]
affinity = [4]
reserve_smt_sibling = true
isolation = "cpuset"

[host.scheduler]
policy = "normal"
nice = 0

[host.network]
irq_policy = "housekeeping"

[host.numa]
policy = "local"

[host.memory]
lock = false

[host.frequency]
governor = "performance"

[host.kernel]
require_nohz_full = false
```

These are proposed MarketForge configuration keys, not existing Linux-native settings.

Profiles must be validated against actual host capabilities before application.

## 7. Optuna Optimization

### Workflow

    Optuna
       |
       v
    Select Host Parameters
       |
       v
    Validate Supported Combination
       |
       v
    Apply Linux Configuration
       |
       v
    Verify Effective Settings
       |
       v
    Launch Existing Live Binary
       |
       v
    Warm-up
       |
       v
    Run Benchmark
       |
       v
    Collect Latency / Resource Metrics
       |
       v
    Restore Host State
       |
       v
    Evaluate Objective
       |
       v
    Next Trial
       |
       v
    Validate Best Configuration
       |
       v
    Publish Host Performance Profile

### Optimization Objective

Minimize **p99/p99.9 event-processing latency** while preserving:

- Correctness.
- Throughput.
- Connection stability.
- Resource limits.
- Acceptable CPU utilization.
- Safe host operation.

### Measurements

- p50/p99/p99.9 latency.
- Maximum observed latency.
- CPU migrations.
- Context switches.
- CPU frequency.
- Cache misses.
- Interrupt activity.
- NUMA locality.
- CPU utilization.
- Throughput.
- Memory usage.

## 8. Experimental Requirements

1. Establish an untuned baseline.
2. Use identical compiled binaries.
3. Execute trials sequentially on controlled hardware.
4. Use reproducible replay or socket workloads.
5. Apply one complete configuration per trial.
6. Verify that every requested setting took effect.
7. Perform warm-up before measurement.
8. Repeat promising configurations.
9. Record hardware, kernel, and tool versions.
10. Restore host configuration after each trial.
11. Validate improvements against independent workloads.
12. Confirm results under real exchange connectivity.

Optuna optimizes parameter selection; it does not guarantee experimental validity.

Host-wide modifications must be reversible and must not jeopardize remote access.

## 9. Important Constraints

### CPU Isolation

CPU affinity does not imply exclusive CPU ownership.

Full isolation requires coordinated workload placement and appropriate Linux configuration.

### NUMA

NUMA optimization is useful only when hardware exposes meaningful memory-locality differences.

Single-node systems may receive no benefit.

### IRQ Placement

Moving network interrupts away from application CPUs can reduce interference but may increase cross-core communication.

Benchmark both arrangements.

### nohz_full

May improve latency for long-running userspace computation.

Can increase kernel entry/exit overhead and may be unsuitable for frequently polling Tokio/WebSocket workloads.

Keep experimental and disabled by default.

### Real-Time Scheduling

Can improve scheduling priority but risks starving essential processes.

Require explicit safeguards and permission checks.

### TuneD

Use existing profiles as baselines, not assumed optimal configurations.

Custom profiles may be necessary.

## 10. Implementation Strategy

### Phase 1 — Existing Tools

- Integrate systemd process configuration.
- Detect CPU and NUMA topology.
- Support affinity and scheduling policies.
- Support basic TuneD profiles.
- Validate effective host settings.

### Phase 2 — Experimental Optimization

- Integrate Optuna.
- Automate configuration trials.
- Benchmark CPU placement.
- Benchmark scheduling and NUMA policies.
- Record reproducible results.

### Phase 3 — Advanced Host Tuning

- Integrate tuna and IRQ placement.
- Support validated cgroup isolation.
- Evaluate CPU frequency policies.
- Support dedicated host-performance profiles.

### Phase 4 — Specialized Provisioning

- Investigate nohz_full.
- Investigate kernel housekeeping isolation.
- Support prepared low-latency host environments.
- Compare advanced profiles against conventional optimized Linux.

## 11. Architectural Decision

**MarketForge should not implement its own Linux performance-tuning mechanisms.**

Instead:

- Reuse established Linux utilities.
- Integrate them through the remote Runner.
- Expose capabilities through host-performance profiles.
- Use Optuna to optimize safe, adjustable parameters.
- Separate runtime tuning from advance host provisioning.
- Verify every configuration experimentally.
- Preserve the existing Rust component architecture.
- Avoid recompilation for host-only changes.

**Goal:** Automatically discover and reproduce low-latency Linux execution environments for MarketForge's statically compiled live instances, using existing operating-system infrastructure.

## 12. References

- [TuneD](https://tuned-project.org/)
- [TuneD Documentation](https://tuned-project.org/docs/manual.html)
- [systemd Execution Configuration](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html)
- [systemd Resource Control](https://www.freedesktop.org/software/systemd/man/latest/systemd.resource-control.html)
- [Linux CPU Isolation](https://docs.kernel.org/admin-guide/cpu-isolation.html)
- [Linux cgroups v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)
- [Linux IRQ Affinity](https://docs.kernel.org/core-api/irq/irq-affinity.html)
- [Linux NUMA Memory Policy](https://docs.kernel.org/admin-guide/mm/numa_memory_policy.html)
- [Linux CPU Frequency](https://docs.kernel.org/admin-guide/pm/cpufreq.html)
- [Linux Scheduling](https://man7.org/linux/man-pages/man7/sched.7.html)
- [numactl](https://man7.org/linux/man-pages/man8/numactl.8.html)
- [Linux Memory Locking](https://man7.org/linux/man-pages/man2/mlock.2.html)
