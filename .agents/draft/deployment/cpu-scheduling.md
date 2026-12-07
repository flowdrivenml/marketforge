# CPU & Scheduling Optimization

**Status:** Planned
**Scope:** Linux host configuration without computational pipeline modifications.

## Objective

Reduce CPU migrations, scheduling delays, cache interference,
page-fault risk, and tail latency through configurable Runner
host profiles.

## Optimization Parameters

| Parameter | Mechanism | Difficulty |
|---|---|---:|
| CPU affinity | Process/thread placement | 1/10 |
| Scheduling priority | Nice values and scheduling policies | 2/10 |
| SMT-aware placement | Reduce sibling-core contention | 2/10 |
| CPU governor | Frequency scaling policy | 2/10 |
| Frequency limits | Minimum/maximum CPU frequency | 3/10 |
| Memory locking | Reduce paging risk | 3/10 |
| Network IRQ affinity | Interrupt placement | 4/10 |
| CPU isolation | cgroup v2 CPU sets | 4/10 |

Difficulty estimates concern basic configuration, not production
automation. None of these parameters guarantees lower latency.

No recompilation is required for host-level configuration changes
when the executable already supports the necessary controls.

## Host Profile

Illustrative Runner configuration; schema not finalized.

~~~toml
[performance.cpu]
affinity = [4]
reserve_smt_sibling = true

[performance.scheduler]
policy = "normal"
nice = -10

[performance.frequency]
governor = "performance"

[performance.network]
irq_affinity = "separate"

[performance.isolation]
mode = "cpuset"

[performance.memory]
lock = false
~~~

## Implementation Requirements

| Mechanism | Requirements |
|---|---|
| CPU affinity | Discover permitted CPUs; configure and verify effective thread placement |
| Scheduling | Support normal scheduling and nice values; optionally support `SCHED_FIFO`/`SCHED_RR`; validate privileges and prevent starvation |
| SMT placement | Discover physical cores and logical siblings; restrict competing workloads where supported |
| CPU frequency | Detect supported policies, governors and limits; record effective settings, thermal and power constraints |
| IRQ affinity | Identify NIC interrupt vectors; account for irqbalance and managed interrupts; verify effective placement |
| CPU isolation | Use cgroup v2 CPU sets; validate parent cgroups, controllers and competing workload placement |
| Memory locking | Validate `RLIMIT_MEMLOCK`, privileges and effective locking; prefer controlled initialization and prefaulting |

CPU affinity does not imply exclusive CPU ownership.
Memory locking does not eliminate all page faults.

Do not modify global host settings without authorization.
Host-level configuration must remain reversible.

## Optimizer Integration

Expose supported host-profile parameters as search dimensions:

- Logical CPU selection and permitted CPU count.
- SMT sibling reservation.
- Scheduling policy and priority.
- CPU governor and frequency constraints.
- IRQ placement.
- CPU-set placement.
- Memory locking.

The Optimizer selects configurations; the Runner applies and
verifies them before launching the existing executable.

Exclude unsupported, unsafe, or incompatible configurations
from the search space.

## Performance Verification

**Primary objective:** Minimize p99/p99.9 processing latency.

Measure:

- Latency: p50, p99, p99.9, maximum.
- CPU migrations.
- Voluntary and involuntary context switches.
- CPU utilization and frequency.
- Cache misses.
- Sustainable throughput.
- Network processing delays.

Experimental procedure:

1. Establish an untuned baseline.
2. Keep executable and workload unchanged.
3. Execute trials sequentially.
4. Apply and verify effective host configuration.
5. Warm up and measure.
6. Restore modified settings after each trial.
7. Repeat promising configurations.
8. Validate selected configurations under authorized real exchange traffic.

Use identical replay or controlled socket workloads.

Account for environmental variation and interactions between
host parameters.

## Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| Optimizer | Configuration search, trial orchestration, performance analysis |
| Builder | Record executable resource and execution requirements |
| Runner | Apply, verify, and restore host profiles |
| Live | Execute the unchanged computational pipeline |
| Linux | Enforce scheduling and resource policies |

Keep host optimization independent of component implementations
and static pipeline compilation.

## Exclusions

- Custom event loops and Tokio replacement.
- Kernel bypass, DPDK, AF_XDP, userspace TCP/IP.
- Advanced `nohz_full` isolation.
- Kernel rebuilding and custom network drivers.
- Pipeline threading redesign.
- NUMA-specific memory architecture.

These require separate architectural investigations.

Thread-layout changes may require additional Rust implementation.
Memory locking may require executable cooperation.

## Decision

Implement CPU and scheduling optimization through configurable
Runner host profiles using existing Linux facilities.

Select configurations empirically through the Optimizer rather
than assuming particular scheduling or placement policies are optimal.

## References

- [CPU Affinity](https://man7.org/linux/man-pages/man2/sched_setaffinity.2.html)
- [Linux Scheduling](https://man7.org/linux/man-pages/man7/sched.7.html)
- [CPU Isolation](https://docs.kernel.org/admin-guide/cpu-isolation.html)
- [IRQ Affinity](https://docs.kernel.org/core-api/irq/irq-affinity.html)
- [CPU Frequency](https://docs.kernel.org/admin-guide/pm/cpufreq.html)
- [Memory Locking](https://man7.org/linux/man-pages/man2/mlock.2.html)