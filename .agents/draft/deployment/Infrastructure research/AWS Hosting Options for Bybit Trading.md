# AWS Hosting — Bybit Live Execution

**Status:** Infrastructure research
**Date:** December 2026
**Region candidate:** Tokyo (`ap-northeast-1`)
**Availability zone candidate:** `apne1-az4`

## Objective

Identify cost-effective AWS deployment targets for statically compiled
MarketForge instances through reproducible latency, throughput, and
resource benchmarks.

## Hosting Candidates

Indicative monthly USD estimates: Linux, On-Demand, 730 hours/month.
EC2 estimates exclude storage, public IPv4, data transfer, and taxes.
Container costs depend on allocated resources and networking.

| Service | Configuration | USD/month | Qualitative suitability |
|---|---|---:|---|
| EC2 Bare Metal | m8azn.metal-24xl | 9,345 | Extreme |
| EC2 Bare Metal | m8azn.metal-12xl | 4,673 | Extreme |
| EC2 High Frequency | m8azn.xlarge | 389 | Excellent |
| EC2 Network Optimized | c8gn.xlarge | 218 | Strong |
| EC2 High Frequency | m8azn.large | 195 | Excellent |
| EC2 Compute Optimized | c8i.xlarge | 172 | Strong |
| EC2 High Frequency | m8azn.medium | 97 | High CPU potential; limited capacity |
| EC2 Compute Optimized | c8i.large | 86 | Strong |
| EC2 ARM Compute | c8g.large | 73 | Good |
| ECS Fargate x86 | 1 vCPU / 2 GB | 45 | Moderate |
| Lightsail VM | 8 GB | 44 | General |
| Lightsail Container | 1 vCPU / 2 GB | 40 | General |
| ECS Fargate ARM | 1 vCPU / 2 GB | 36 | Moderate |
| EC2 Burstable | t4g.medium | 32 | General |
| Lightsail VM | 4 GB | 24 | General |
| EC2 Burstable | t4g.small | 16 | Basic |
| Lightsail VM | 2 GB | 12 | Basic |

Prices, SKUs, regional availability, and suitability require verification.
No comparable Bybit event-to-decision measurements have been established.

## Deployment Profiles

| Profile | Candidates | Intended Workload |
|---|---|---|
| Economical | Lightsail, T4g, Fargate | Lightweight, longer-horizon strategies |
| Standard | C8i, C8g, C8gn | Market-data processing, statistical features, inference |
| Low latency | M8azn | Latency-sensitive static pipelines |
| Extreme | Bare metal | Advanced CPU, IRQ, NIC, and kernel optimization |

Additional cores do not necessarily reduce sequential processing latency.
Burstable instances may introduce performance variability.

## Execution Environments

| Environment | Host Control | Application |
|---|---|---|
| Native EC2 | High within guest | Preferred initial deployment |
| EC2 Bare Metal | Very high | Specialized host optimization |
| Lightsail VM | Moderate | Economical execution |
| ECS on EC2 | High at host level | Containerized multi-instance deployment |
| Fargate / Lightsail Containers | Limited | Managed execution |
| EKS | Backend-dependent | Large distributed systems |
| Lambda | Very limited | Auxiliary event-driven workloads |

Prefer native Rust executables on EC2 initially.
Keep containers optional.

Containers share the host kernel but may introduce networking,
resource-management, and storage overhead depending on configuration.

## Exchange Proximity

Initial Bybit hosting candidate:

- Region: `ap-northeast-1`.
- Availability zone ID: `apne1-az4`.

The source research identifies this zone as associated with optimized
Bybit connectivity; current applicability requires verification.

Use AZ IDs rather than account-specific AZ names.
Institutional connectivity may require restricted access.
Physical proximity does not guarantee minimum public-API latency.

Total latency depends on exchange publication, API routing, network
propagation, virtualization, Linux networking, protocol decoding,
computational execution, and order acknowledgment.

## Initial Benchmark Matrix

| Instance | Purpose |
|---|---|
| c8i.large | Standard x86 baseline |
| m8azn.medium | Limited-capacity high-frequency candidate |
| m8azn.large | Primary low-latency candidate |
| c8gn.xlarge | ARM networking alternative |
| m8azn.xlarge | Additional execution resources |

Use equivalent workloads and compatible build configurations.

Measure:

- Event-to-decision latency: p50, p99, p99.9.
- WebSocket reception and order acknowledgment latency.
- Sustainable event throughput.
- CPU cycles per event and scheduling jitter.
- CPU and memory consumption.
- Cost per unit of useful performance.

Authenticated order-related measurements require separate authorization
and an appropriate test environment.

ARM instances require compatible AArch64 builds.

## Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| Builder | Target architecture, compiler profiles, binary compatibility, artifact provenance |
| Runner | Host capability validation, performance profiles, supervision, upgrades, rollback |
| Optimizer | Configuration search, controlled trials, host comparison, reproducible results |
| Live | Provider-independent financial execution |

Do not couple computational components to AWS infrastructure.

## Deployment Prerequisites

Verify against current AWS and Bybit documentation:

- Instance SKUs and regional/AZ availability.
- On-Demand pricing and additional infrastructure charges.
- Network bandwidth and baseline limits.
- CPU architecture and instruction-set support.
- Host optimization capabilities.
- Bybit connectivity requirements and restrictions.

## Decision

Prefer C8i as the standard baseline and M8azn as the initial
low-latency candidate. Evaluate ARM alternatives. Reserve bare-metal
deployment for empirically justified requirements.

Infrastructure expenditure must be justified by measured
improvements rather than theoretical hardware advantages.