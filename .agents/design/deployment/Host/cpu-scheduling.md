# CPU and Scheduling Optimization

The [host rehearsal](../../../../forge/deployment/HOST.md) checks supplied
processor groups, effective allocation, reservations and reversible nice
values. It models one selected thread per reserved core. Live configuration
and performance evaluation remain planned.

## 1. Objective

Reduce scheduling interference, CPU migrations, cache contention and execution jitter through configurable Linux execution profiles.

Evaluate improvements empirically against representative MarketForge workloads.

## 2. Optimization Parameters

| Capability | Mechanism |
|---|---|
| CPU affinity | Process and thread placement |
| Scheduling priority | Nice values and scheduling policy |
| SMT-aware placement | Physical core and sibling selection |
| CPU isolation | Cgroup CPU allocation |
| NUMA locality | CPU and memory placement |
| Frequency policy | Supported CPU governor and frequency controls |
| Interrupt placement | IRQ affinity |
| Memory locking | Supported process-level memory locking |

Expose only supported and authorized capabilities.

## 3. Host Profile

Illustrative configuration:

```toml
[host.cpu]
affinity = [4]
reserve_smt_sibling = true

[host.scheduler]
policy = "normal"
nice = 0

[host.memory]
lock = false

[host.isolation]
mode = "none"
```

These are proposed MarketForge configuration fields.

## 4. CPU Placement

Discover:

- Effective allowed CPU set.
- Physical cores.
- Logical processors.
- SMT siblings.
- NUMA nodes.
- Relevant cache relationships.

Support physical-core-aware placement.

Avoid assigning competing latency-sensitive workloads to the same physical core unless explicitly selected.

Verify effective thread placement after initialization.

CPU affinity alone does not establish exclusive CPU ownership.

## 5. Scheduling

Establish normal Linux scheduling as the initial baseline.

Evaluate:

- Default scheduling.
- Compatible nice values.
- Supported priority configurations.
- Controlled real-time scheduling experiments.

Require explicit authorization and starvation prevention for real-time scheduling policies.

Maintain adequate resources for:

- Network processing.
- Operating-system housekeeping.
- Remote administration.
- Recovery.
- Monitoring.

## 6. Optimization Integration

The Optimizer proposes compatible configurations.

The Runner:

1. Resolves available execution resources.
2. Validates permissions.
3. Applies the selected profile.
4. Launches the executable.
5. Verifies effective configuration.
6. Collects performance evidence.
7. Restores temporary changes.

Host-only changes should reuse compatible compiled executables.

Thread-specific placement may require executable cooperation.

## 7. Performance Measurements

Measure:

- p50, p99 and p99.9 latency.
- CPU migrations.
- Context switches.
- CPU utilization.
- Cache misses where available.
- Scheduling delay.
- Sustainable throughput.
- Frequency behavior.
- Measurement variability.

Use controlled workloads and sequential trials within affected resource domains.

## 8. Initial Experimental Sequence

1. Default scheduler and unrestricted permitted affinity.
2. Selected CPU affinity.
3. Physical-core-aware placement.
4. SMT sibling isolation.
5. Scheduling priority.
6. Memory locality.
7. Combined candidate validation.

Preserve the baseline and validate selected configurations independently.

## 9. References

- [Linux CPU affinity](https://man7.org/linux/man-pages/man2/sched_setaffinity.2.html)
- [Linux scheduling](https://man7.org/linux/man-pages/man7/sched.7.html)
- [Linux cgroups v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)
