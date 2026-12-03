# MarketForge — CPU & Scheduling Optimization

**Status:** Planned  
**Scope:** Linux host-level optimizations requiring minimal Rust code or configuration changes.  
**Objective:** Reduce CPU migrations, scheduling delays, cache interference, and tail latency without modifying live pipeline components.

## 1. Optimization Parameters

| # | Optimization | Mechanism | Difficulty | Rebuild |
|---|---|---|---|---|
| 1 | CPU affinity | Pin process/threads to selected logical CPUs | 1/10 | No |
| 2 | Scheduling priority | Adjust `nice` values or real-time scheduling policies | 2/10 | No |
| 3 | SMT-aware placement | Avoid competing workloads on sibling logical CPUs | 2/10 | No |
| 4 | CPU frequency governor | Select `performance` or other supported governors | 2/10 | No |
| 5 | CPU frequency limits | Configure supported minimum/maximum frequencies | 3/10 | No |
| 6 | Network IRQ affinity | Assign supported network interrupts to selected CPUs | 4/10 | No |
| 7 | CPU isolation via cgroups | Restrict competing workloads using CPU sets | 4/10 | No |
| 8 | Memory locking | Reduce page-fault risk using `mlockall` or equivalent | 3/10 | No |

Difficulty estimates describe basic configuration, not complete production automation.

All optimizations require verification. None guarantees improved latency.

## 2. Configuration Example

Illustrative MarketForge Runner configuration:

```toml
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
```

These are proposed MarketForge configuration keys, not existing Linux APIs.

## 3. Implementation Requirements

### CPU Affinity

- Discover available logical CPUs.
- Apply affinity using Linux APIs or process-launch configuration.
- Verify effective thread affinity.
- No changes to computational components.

### Scheduling

- Support normal scheduling and configurable `nice` values.
- Optionally support `SCHED_FIFO` / `SCHED_RR`.
- Validate privileges and safe priority limits.
- Prevent starvation and unsafe scheduling configurations.

### SMT-Aware Placement

- Discover physical cores and logical CPU siblings.
- Select CPUs based on topology.
- Keep competing workloads off reserved siblings where possible.
- Affinity alone does not reserve a physical core.

### CPU Frequency

- Detect available CPU frequency policies.
- Configure supported governors and frequency limits.
- Record effective settings.
- Account for thermal and power constraints.

### Network IRQ Affinity

- Identify relevant NIC interrupt vectors.
- Configure supported IRQ affinity masks.
- Account for `irqbalance` and driver-managed interrupts.
- Verify effective interrupt placement.

### CPU Isolation

- Use supported cgroup v2 CPU-set facilities.
- Restrict unrelated workloads from designated CPUs.
- Validate parent cgroup and controller configuration.
- Avoid changing global host isolation without authorization.

### Memory Locking

- Optionally lock process memory to reduce paging.
- Validate `RLIMIT_MEMLOCK` and privileges.
- Understand that memory locking does not eliminate all page faults.
- Prefer controlled initialization and memory prefaulting.

## 4. Optuna Integration

Treat supported parameters as experimental variables.

    Optuna
       |
       v
    Generate Host Configuration
       |
       v
    MarketForge Runner
       |
       v
    Apply Linux Settings
       |
       v
    Launch Existing Live Binary
       |
       v
    Benchmark Latency
       |
       v
    Collect Results
       |
       v
    Next Trial

### Candidate Parameters

- Logical CPU selection.
- Number of permitted CPUs.
- SMT sibling reservation.
- Scheduling policy and priority.
- CPU frequency governor.
- CPU frequency constraints.
- Network IRQ placement.
- CPU-set placement.
- Memory locking enabled/disabled.

Only test supported and safe configurations.

## 5. Benchmarking

**Primary objective:** Minimize p99/p99.9 processing latency.

Measure:

- p50/p99/p99.9 latency.
- Maximum observed latency.
- CPU migrations.
- Voluntary/involuntary context switches.
- CPU utilization.
- Cache misses.
- CPU frequency.
- Throughput.
- Network processing delays.

### Experimental Rules

1. Establish an untuned baseline.
2. Use the same compiled executable.
3. Execute trials sequentially.
4. Use identical replay or controlled socket workloads.
5. Apply host settings before each trial.
6. Verify effective Linux configuration.
7. Warm up before measuring.
8. Repeat promising configurations.
9. Restore modified host settings after each trial.
10. Validate results under real exchange traffic.

Host-wide modifications require appropriate privileges and controlled experiments.

## 6. MarketForge Integration

| Subsystem | Responsibility |
|---|---|
| Lab | Optuna studies and performance analysis |
| Builder | Record execution requirements |
| Runner | Apply and verify host profiles |
| Live Binary | Execute unchanged computational pipeline |
| Linux | Enforce scheduling and resource policies |

**No separate binary compilation is required for these host-level parameter changes.**

Thread-layout changes are outside this scope and may require additional Rust implementation.

## 7. Exclusions

The following require more substantial implementation or infrastructure changes and are excluded:

- Custom event loops.
- Tokio replacement.
- Kernel bypass.
- DPDK / AF_XDP.
- Userspace TCP/IP.
- Advanced `nohz_full` kernel isolation.
- Kernel rebuilding.
- Custom network drivers.
- Pipeline threading redesign.
- NUMA-specific memory architecture.

## 8. Architectural Decision

Implement CPU and scheduling optimization through **configurable MarketForge Runner host profiles**.

Prioritize existing Linux facilities requiring minimal application code.

Use Optuna to evaluate configurations empirically without recompiling live executables.

Keep host optimization independent of component implementations and static pipeline compilation.

**Goal:** Improve execution predictability and tail latency through Linux configuration rather than unnecessary Rust engine modifications.

## References

- [Linux CPU Affinity](https://man7.org/linux/man-pages/man2/sched_setaffinity.2.html)
- [Linux Scheduling](https://man7.org/linux/man-pages/man7/sched.7.html)
- [Linux CPU Isolation](https://docs.kernel.org/admin-guide/cpu-isolation.html)
- [Linux IRQ Affinity](https://docs.kernel.org/core-api/irq/irq-affinity.html)
- [Linux CPU Frequency](https://docs.kernel.org/admin-guide/pm/cpufreq.html)
- [Linux Memory Locking](https://man7.org/linux/man-pages/man2/mlock.2.html)
