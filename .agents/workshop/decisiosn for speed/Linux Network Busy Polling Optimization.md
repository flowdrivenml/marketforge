# MarketForge — Linux Network Busy Polling Optimization

**Status:** Planned investigation  
**Difficulty:** 3/10 for basic tuning; 7–8/10 for advanced integration  
**Target:** AWS EC2 `m8azn.large`, Tokyo (`ap-northeast-1`)  
**Scope:** Linux networking parameters, ENA driver, NAPI, interrupt moderation  
**Method:** Optuna-driven benchmarking  
**Objective:** Reduce packet-to-userspace latency and jitter without modifying MarketForge's computational pipeline.

## 1. Core Concept

Linux normally combines interrupt-driven networking with NAPI packet processing.

Busy polling allows supported networking paths to actively poll for incoming packets, potentially reducing interrupt and wake-up delays.

**Trade-off:** Lower receive latency may require additional CPU usage.

    Bybit
      |
      v
    AWS Nitro / ENA
      |
      v
    Linux NAPI
      |
      v
    TCP Socket
      |
      v
    Tokio / TLS / WebSocket
      |
      v
    MarketForge Static Pipeline

No changes to parsers, order books, features, models, or strategies are required.

## 2. Optimization Parameters

| # | Parameter | Mechanism | Rust Changes |
|---|---|---|---|
| 1 | `net.core.busy_read` | Socket-read busy-poll budget | No |
| 2 | `net.core.busy_poll` | Polling-operation busy-poll budget | No |
| 3 | `SO_BUSY_POLL` | Per-socket busy polling | Minimal |
| 4 | RX interrupt moderation | NIC interrupt batching | No |
| 5 | Adaptive RX moderation | Dynamic interrupt moderation | No |
| 6 | IRQ affinity | Network interrupt CPU placement | No |
| 7 | `EPIOCSPARAMS` | Per-epoll NAPI busy polling | Potential Tokio integration |
| 8 | `SO_PREFER_BUSY_POLL` | Advanced polling/IRQ coordination | Additional integration |

**Important:** Configuration availability and effectiveness depend on Linux kernel, AWS ENA driver, NIC capabilities, and Tokio's I/O behavior.

Basic `sysctl` settings may have no measurable effect on Tokio's nonblocking receive path. Verify actual polling activity.

## 3. Initial Linux Experiments

Inspect existing settings:

```bash
sysctl net.core.busy_read net.core.busy_poll | cpout
```

Inspect network interfaces:

```bash
ip -br link | cpout
```

Inspect ENA driver (replace interface as necessary):

```bash
ethtool -i ens5 | cpout
```

Inspect interrupt moderation:

```bash
ethtool -c ens5 | cpout
```

Example experimental configuration:

```bash
sudo sysctl -w net.core.busy_read=50 net.core.busy_poll=50 | cpout
```

Values are microseconds.

Record and restore original settings after testing.

Do not assume accepted settings imply that busy polling is active.

## 4. Optuna Search Space

Initial candidate values:

| Parameter | Candidate Values |
|---|---|
| Busy polling | Disabled / Enabled |
| `busy_read` | 0, 10, 25, 50, 100 µs |
| `busy_poll` | 0, 10, 25, 50, 100 µs |
| RX interrupt moderation | Supported driver values |
| Adaptive RX moderation | Enabled / Disabled |
| IRQ placement | Supported CPU assignments |

Search only valid combinations supported by the host.

On `m8azn.large`, account for the limited two-vCPU capacity.

Aggressive polling may compete with the trading pipeline for CPU resources.

## 5. Experimental Workflow

    MarketForge Lab
          |
          v
    Optuna Study
          |
          v
    Generate Network Configuration
          |
          v
    MarketForge Runner
          |
          v
    Apply Linux Parameters
          |
          v
    Verify Effective Configuration
          |
          v
    Launch Existing Rust Binary
          |
          v
    Controlled WebSocket Workload
          |
          v
    Collect Latency / CPU Metrics
          |
          v
    Restore Host Configuration
          |
          v
    Next Trial
          |
          v
    Validate Best Configuration

No recompilation is required for basic Linux parameter changes.

Advanced socket-level or epoll-level integration may require application changes.

## 6. Performance Measurements

**Primary objective:** Minimize packet-to-userspace latency without degrading event-to-decision performance.

Measure:

- NIC packet-arrival to userspace latency, where timestamping permits.
- Network-read-to-decoded-message latency.
- Event-to-decision latency.
- p50/p99/p99.9 latency.
- CPU utilization.
- CPU cycles per event.
- Interrupt frequency.
- Throughput.
- Packet drops.
- Backlog.
- Idle CPU consumption.
- Connection stability.

### Validation Requirements

1. Establish baseline with busy polling disabled.
2. Use identical controlled workloads.
3. Execute trials sequentially.
4. Verify driver and kernel support.
5. Confirm the selected busy-poll mechanism is active.
6. Measure CPU consumption alongside latency.
7. Test low, medium, and burst traffic.
8. Repeat measurements.
9. Restore host configuration after each trial.
10. Validate promising settings against real Bybit connections.

## 7. AWS-Specific Considerations

Target environment:

    AWS EC2
      Instance: m8azn.large
      Region:   ap-northeast-1
      AZ ID:    apne1-az4
      Network:  AWS ENA

Considerations:

- ENA driver support varies by kernel and driver version.
- Virtualized NIC capabilities may differ from bare metal.
- Not every interrupt or polling feature is exposed.
- Two vCPUs limit available processing capacity.
- Network tuning may affect other applications on the instance.
- Public Internet and exchange-side latency remain outside local optimization control.

Test `m8azn.xlarge` separately if CPU contention limits the usefulness of busy polling.

## 8. MarketForge Integration

| Subsystem | Responsibility |
|---|---|
| Lab | Optuna studies and analysis |
| Runner | Apply and restore Linux network settings |
| Host Profile | Store validated parameters |
| Tokio | Existing asynchronous networking |
| Live Binary | Unchanged computational execution |
| Linux/ENA | Actual network polling and interrupt handling |

### Implementation Policy

- Reuse existing Linux networking facilities.
- Preserve Tokio as the initial I/O backend.
- Do not modify computational components.
- Keep advanced NAPI/epoll integration optional.
- Avoid implementing custom polling machinery before demonstrating a bottleneck.
- Record kernel, driver, instance type, and network configuration for every result.

## 9. Investigation Priority

1. Establish standard Linux networking baseline.
2. Verify ENA and NAPI capabilities.
3. Test supported `busy_read` / `busy_poll` parameters.
4. Measure actual impact on Tokio's receive path.
5. Investigate RX interrupt moderation.
6. Evaluate IRQ placement.
7. Compare combined configurations.
8. Investigate per-socket busy polling if justified.
9. Consider per-epoll NAPI integration only after measurable evidence.

## 10. Architectural Decision

**Include Linux network busy polling in MarketForge's existing Host Performance Optimization toolkit.**

Use Linux configuration and Optuna for initial experimentation.

Avoid redesigning Tokio, TCP/TLS/WebSocket processing, or MarketForge components unless measurements justify deeper integration.

Busy polling is an optional deployment optimization, not a mandatory live-execution requirement.

**Goal:** Identify whether supported Linux networking settings reduce Bybit packet-reception latency on AWS EC2, and preserve only configurations with reproducible end-to-end performance benefits.

## References

- [Linux NAPI](https://www.kernel.org/doc/html/latest/networking/napi.html)
- [Linux Socket Options](https://man7.org/linux/man-pages/man7/socket.7.html)
- [Linux Epoll](https://man7.org/linux/man-pages/man7/epoll.7.html)
- [AWS ENA Network Latency Optimization](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ena-improve-network-latency-linux.html)
- [Linux IRQ Affinity](https://docs.kernel.org/core-api/irq/irq-affinity.html)
