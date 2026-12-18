# Linux Network Optimization

The [offline host rehearsal](../../../../forge/deployment/HOST.md) supports
fixed receive moderation on a simulated dedicated interface. Driver and
kernel activation, busy polling and comparative experiments remain open.

## 1. Objective

Investigate Linux network configuration and packet-processing behavior to reduce latency and jitter under representative MarketForge workloads.

Preserve financial processing, protocol correctness and connection reliability.

## 2. Optimization Layers

| Layer | Responsibility |
|---|---|
| Physical or virtual NIC | Packet reception and queueing |
| Driver | Receive processing and interrupt behavior |
| Linux networking | NAPI, TCP processing and socket delivery |
| Runtime | Readiness notification and scheduling |
| Transport | TLS and WebSocket processing |
| MarketForge | Decoding, normalization and downstream computation |

Establish explicit measurement boundaries for each investigation.

## 3. Optimization Candidates

| Mechanism | Applicable investigation |
|---|---|
| Receive interrupt moderation | Interrupt batching and latency |
| Adaptive moderation | Workload-dependent interrupt handling |
| IRQ affinity | CPU placement of network processing |
| Receive queue configuration | Parallelism and contention |
| Receive buffer sizing | Burst tolerance and backlog |
| `SO_BUSY_POLL` | Per-socket busy polling |
| `net.core.busy_read` | Supported socket busy-poll defaults |
| `net.core.busy_poll` | Applicable polling operations |
| `EPIOCSPARAMS` | Per-epoll NAPI polling |
| `SO_PREFER_BUSY_POLL` | Advanced busy-poll and IRQ coordination |

Verify compatibility with the actual Linux kernel, network driver, socket implementation and asynchronous runtime.

## 4. Busy Polling

Busy polling may reduce interrupt and wake-up delays by exchanging additional CPU consumption for lower packet-processing latency.

Investigate independently:

- Disabled baseline.
- Supported global Linux parameters.
- Per-socket configuration.
- Applicable epoll integration.
- Interaction with asynchronous runtime scheduling.
- Interaction with CPU affinity and interrupt placement.

An accepted configuration value does not establish effective busy-poll operation.

Verify actual mechanism activation where possible through applicable kernel and runtime evidence.

## 5. Optimization Dimensions

Potential search dimensions include:

- Polling budget.
- Interrupt moderation duration.
- Adaptive moderation selection.
- IRQ placement.
- Receive queue allocation.
- CPU placement.
- Socket buffer configuration.

Construct search spaces from discovered host capabilities.

Keep network reliability limits and mandatory protocol constraints intact.

## 6. Experimental Workloads

Support:

- Low-frequency traffic.
- Steady-state traffic.
- Burst traffic.
- Multiple concurrent connections.
- Idle-to-active transitions.
- Sustained high-throughput traffic.

Measure the effect of configuration changes across multiple workload intensities.

## 7. Measurements

Collect applicable:

- Packet-to-userspace latency.
- Socket-read-to-decoded-message latency.
- Event-to-decision latency.
- p50, p99 and p99.9 latency.
- CPU utilization.
- Idle CPU consumption.
- Interrupt frequency.
- CPU cycles per event.
- Packet drops.
- Socket backlog.
- Scheduling delay.
- Connection stability.
- Recovery behavior.

Require compatible timestamping evidence before claiming packet-arrival latency.

Do not attribute externally observed exchange latency directly to local network-processing performance.

## 8. Cloud Deployment

Account for:

- Virtualized network interfaces.
- Hypervisor restrictions.
- Driver capabilities.
- Available virtual CPUs.
- Shared host resources.
- Network bandwidth limits.
- Interrupt configuration restrictions.
- Provider-specific acceleration mechanisms.

Keep provider-specific optimizations optional.

For AWS deployments, investigate applicable ENA capabilities against the selected instance and current driver.

Do not assume optimization results transfer between instance families.

## 9. Controlled Optimization Procedure

1. Establish the default host baseline.
2. Inspect network capabilities.
3. Verify effective runtime and transport configuration.
4. Select supported optimization candidates.
5. Execute controlled network workloads.
6. Collect latency and resource measurements.
7. Restore modified settings.
8. Repeat promising configurations.
9. Validate independently.
10. Confirm operational behavior through authorized exchange connectivity.

## 10. Deferred Investigations

- Custom network event loops.
- Kernel bypass.
- AF_XDP.
- DPDK.
- Userspace TCP/IP.
- Custom network drivers.
- Alternative asynchronous runtime architectures.

Require demonstrated performance limitations before introducing these mechanisms.

## 11. References

- [Linux NAPI](https://docs.kernel.org/networking/napi.html)
- [Linux IRQ affinity](https://docs.kernel.org/core-api/irq/irq-affinity.html)
- [Linux networking sysctl](https://docs.kernel.org/admin-guide/sysctl/net.html)
- [Linux socket options](https://man7.org/linux/man-pages/man7/socket.7.html)
