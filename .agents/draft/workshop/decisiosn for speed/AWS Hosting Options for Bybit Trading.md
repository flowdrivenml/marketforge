# MarketForge — AWS Hosting Options for Bybit Trading

**Status:** Infrastructure research reference
**Date:** December 2026
**Exchange:** Bybit
**Preferred AWS Region:** Tokyo (`ap-northeast-1`)
**Target Availability Zone:** `apne1-az4`
**Objective:** Compare AWS hosting options by monthly cost, latency potential, resource allocation, and Linux optimization capabilities.

## 1. AWS Hosting Comparison

Ranked by estimated monthly price, descending.

Assumptions:
- Linux hosting.
- Continuous operation: 730 hours/month.
- On-Demand pricing.
- USD.
- Prices are indicative estimates, not verified AWS quotations.
- EC2 estimates exclude storage, public IPv4, data transfer, and taxes.
- Container estimates depend on allocated CPU/memory and networking.
- Availability in `apne1-az4` must be verified separately.

| Rank | AWS Service | Instance / Configuration | Approx. Monthly | Latency Suitability |
|---:|---|---|---:|---|
| 1 | EC2 Bare Metal | m8azn.metal-24xl | $9,345 | Extreme |
| 2 | EC2 Bare Metal | m8azn.metal-12xl | $4,673 | Extreme |
| 3 | EC2 High Frequency | m8azn.xlarge | $389 | Excellent |
| 4 | EC2 Network Optimized | c8gn.xlarge | $218 | Strong |
| 5 | EC2 High Frequency | m8azn.large | $195 | Excellent |
| 6 | EC2 Compute Optimized | c8i.xlarge | $172 | Strong |
| 7 | EC2 High Frequency | m8azn.medium | $97 | Excellent CPU potential; limited capacity |
| 8 | EC2 Compute Optimized | c8i.large | $86 | Strong |
| 9 | EC2 ARM Compute | c8g.large | $73 | Good |
| 10 | ECS Fargate x86 | 1 vCPU / 2 GB | $45 | Moderate |
| 11 | Lightsail VM | 8 GB RAM | $44 | General |
| 12 | Lightsail Container | 1 vCPU / 2 GB | $40 | General |
| 13 | ECS Fargate ARM | 1 vCPU / 2 GB | $36 | Moderate |
| 14 | EC2 Burstable | t4g.medium | $32 | General |
| 15 | Lightsail VM | 4 GB RAM | $24 | General |
| 16 | EC2 Burstable | t4g.small | $16 | Basic |
| 17 | Lightsail VM | 2 GB RAM | $12 | Basic |

**Important:** Instance SKUs, regional availability, and current prices must be checked before deployment. This table is a planning reference, not a confirmed price list.

Latency suitability is qualitative. No comparable Bybit event-to-decision measurements are available for these configurations.

## 2. AWS Hosting Categories

| Service | Execution Environment | Linux Control | Best Application |
|---|---|---|---|
| EC2 | Virtual machine | High within guest | Standard live trading |
| EC2 M8azn | High-frequency virtual machine | High within guest | Low-latency execution |
| EC2 Bare Metal | Physical server | Very high | Extreme optimization |
| Lightsail VM | Simplified VPS | Moderate | Lightweight strategies |
| ECS on EC2 | Containers on owned EC2 instance | High at host level | Multiple independent strategies |
| ECS Fargate | Managed containers | Limited | Managed deployment |
| Lightsail Containers | Managed containers | Limited | Simple applications |
| EKS | Kubernetes orchestration | Backend-dependent | Large distributed systems |
| Lambda | Serverless execution | Very limited | Auxiliary event-driven tasks |

ECS on EC2 uses the underlying EC2 instance's CPU and memory. Containerization does not automatically improve computational performance.

## 3. MarketForge Deployment Profiles

### Economical

Candidates:
- Lightsail 2–4 GB.
- EC2 T4g.
- ECS Fargate.

Use cases:
- Longer-horizon trading strategies.
- Lightweight Rust execution.
- Small ML models.
- Low-frequency market-data processing.

Limitations:
- Burstable CPU behavior.
- Limited host tuning on managed services.
- Less predictable latency under contention.

### Standard

Candidates:
- EC2 C8i.
- EC2 C8g.
- EC2 C8gn.

Use cases:
- Microstructure processing.
- Moderate-frequency strategies.
- Multiple market-data feeds.
- Statistical features.
- Native Rust inference.

Advantages:
- Predictable compute capacity relative to burstable instances.
- More flexibility for CPU affinity and scheduling.
- Suitable performance benchmarking baseline.

### Low Latency

Candidates:
- EC2 M8azn Medium.
- EC2 M8azn Large.
- EC2 M8azn Xlarge.

Use cases:
- Latency-sensitive arbitrage.
- Rapid market-data processing.
- Low-latency order execution.
- Dedicated Rust processing pipelines.

Advantages:
- High-frequency processors.
- Strong single-thread performance potential.
- Suitable for statically compiled Rust executables.
- Support for Linux runtime optimization within VM limitations.

Larger instances provide more cores and memory but are not necessarily faster for one sequential trading pipeline.

### Extreme Performance

Candidates:
- EC2 M8azn Bare Metal.
- Other suitable AWS bare-metal families.

Use cases:
- Specialized low-latency trading.
- Advanced CPU and IRQ isolation.
- Physical NIC optimization.
- Kernel-bypass investigations.
- Hardware-specific execution tuning.

Limitations:
- High cost.
- Greater operational complexity.
- Performance advantages must be measured.

## 4. Native Rust vs Containers

### Native EC2

    EC2 Instance
         |
         v
    Linux Kernel
         |
         v
    MarketForge Rust Binary

### ECS / Docker on EC2

    EC2 Instance
         |
         v
    Linux Kernel
         |
         v
    Container Runtime
         |
         v
    MarketForge Rust Binary

Both can execute the same compiled Rust application.

Containers do not require a separate guest operating-system kernel.

However, network namespaces, virtual network interfaces, CPU limits, storage layers, and container configuration can influence latency.

**Default preference:** Native Rust on EC2 for maximum host-level control.

**Alternative:** Containers on EC2 for deployment convenience and multi-instance management.

## 5. Latency Considerations

Actual trading latency depends on:

1. Exchange-side event publication.
2. Exchange API routing.
3. Network propagation.
4. AWS region and availability zone.
5. Cloud instance CPU performance.
6. Virtualization and resource contention.
7. Linux network processing.
8. TLS/WebSocket decoding.
9. MarketForge computational pipeline.
10. Order-submission and acknowledgment path.

A more expensive instance does not necessarily reduce exchange-to-server network latency.

### Bybit Location

Primary candidate:

    AWS Tokyo
      Region: ap-northeast-1
      AZ ID:  apne1-az4

Bybit has documented optimized Tokyo connectivity associated with this availability zone.

Access to certain institutional connectivity paths is restricted.

Running in the same AZ does not guarantee access to those paths or minimum latency through ordinary public APIs.

AWS availability-zone names may differ between accounts. Use AZ IDs for comparisons.

## 6. Initial Benchmark Candidates

| Instance | Approx. Monthly | Purpose |
|---|---:|---|
| c8i.large | $86 | Standard x86 baseline |
| m8azn.medium | $97 | High-frequency single-vCPU candidate |
| m8azn.large | $195 | Primary low-latency candidate |
| c8gn.xlarge | $218 | ARM networking alternative |
| m8azn.xlarge | $389 | Additional workers and CPU resources |

Benchmark all candidates using identical MarketForge workloads.

Measure:
- p50/p99/p99.9 event-to-decision latency.
- Maximum sustainable event throughput.
- CPU cycles per event.
- Scheduling jitter.
- WebSocket reception latency.
- Order-request acknowledgment latency.
- CPU utilization.
- Memory usage.
- Cost per unit of useful performance.

Compare results under equivalent conditions.

ARM-based instances require an appropriate AArch64 Rust build.

## 7. MarketForge Integration

    MarketForge Lab
          |
          v
    Component Pipeline
          |
          v
    Static Rust Builder
          |
          v
    Target Architecture Selection
          |
          v
    Optimized Executable
          |
          v
    Deployment Manager
          |
          +── Lightsail
          +── EC2 Standard
          +── EC2 High Frequency
          +── ECS on EC2
          +── ECS Fargate
          +── EC2 Bare Metal
          |
          v
    Remote Runner
          |
          v
    Live Execution

### Builder Responsibilities

- Compile for target CPU architecture.
- Apply validated compiler optimization profiles.
- Verify binary compatibility.
- Package deployment artifacts.
- Record build provenance.

### Runner Responsibilities

- Verify host capabilities.
- Apply supported Linux performance profiles.
- Launch and supervise instances.
- Monitor resources and latency.
- Support controlled upgrades and rollback.

### Optuna Responsibilities

- Compare supported runtime configurations.
- Optimize CPU affinity and scheduling.
- Evaluate alternative execution topologies.
- Benchmark host-specific performance.
- Preserve reproducible results.

## 8. Architectural Recommendations

1. Use AWS Tokyo as the initial Bybit hosting candidate.
2. Benchmark `apne1-az4` where instance capacity is available.
3. Prefer native Rust EC2 execution initially.
4. Use C8i as a standard x86 performance baseline.
5. Use M8azn as the primary low-latency candidate.
6. Avoid assuming that additional vCPUs reduce sequential latency.
7. Support ARM64 as an alternative target.
8. Keep containers optional.
9. Reserve bare metal for measured requirements.
10. Compare actual exchange latency, not only local CPU benchmarks.
11. Avoid coupling MarketForge to AWS-specific implementations.
12. Preserve provider-independent deployment contracts.

## 9. References

Official AWS documentation to consult before deployment:

- AWS EC2 Instance Types
- AWS EC2 On-Demand Pricing
- AWS Pricing Calculator
- AWS Availability Zone IDs
- AWS M8azn Instance Specifications
- AWS C8i and C8gn Specifications
- AWS Lightsail Pricing
- AWS ECS Pricing
- AWS Fargate Pricing
- AWS EC2 Bare Metal Documentation

Verify:
- Exact instance type availability in Tokyo.
- Availability specifically in `apne1-az4`.
- Current regional hourly prices.
- EC2 network bandwidth and bandwidth baselines.
- EBS and public IPv4 charges.
- Regional data-transfer costs.
- CPU architecture and instruction-set support.

## Decision

**MarketForge should support multiple AWS execution targets without coupling computational components to the hosting environment.**

Initial preferred options:

- **Economical:** Lightsail / EC2 T4g.
- **Standard:** EC2 C8i.
- **Low latency:** EC2 M8azn.
- **Extreme:** EC2 Bare Metal.

Use reproducible benchmarks to determine whether additional infrastructure expenditure produces meaningful improvements in trading performance.
