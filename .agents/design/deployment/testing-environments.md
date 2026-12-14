# Development and Testing Environments

Status: Planned architecture.

## 1. Objective

Provide reproducible, isolated environments for MarketForge development, integration testing, research, optimization and deployment verification.

Support local execution of representative infrastructure without requiring manual installation of every development dependency.

## 2. Environment Categories

| Environment | Responsibility |
|---|---|
| Native workstation | Interactive development and debugging |
| Docker container | Isolated dependency and application execution |
| Docker Compose | Multi-service integration testing |
| Linux virtual machine | Deployment and operating-system lifecycle verification |
| Dedicated benchmark host | Controlled performance experiments |
| Actual deployment target | Final operational validation |

Select the minimum environment capable of establishing the required evidence.

## 3. Development Environment

Support optional containerized development infrastructure containing applicable:

- Rust toolchain.
- Python environment.
- Forge application.
- JupyterLab.
- Research dependencies.
- PostgreSQL testing database.
- Optuna storage.
- Native build dependencies.

Permit development through ordinary workstation tools.

Preserve compatibility with existing native development workflows.

## 4. Docker Compose Architecture

Proposed organization:

```text
docker/compose/
├── development.yaml
├── research.yaml
└── integration.yaml
```

Potential services:

| Service | Responsibility |
|---|---|
| postgres-test | Isolated Forge testing database |
| optuna-storage | Persistent optimization storage |
| jupyter | Interactive notebook environment |
| exchange-mock | Simulated exchange endpoints |
| workload-generator | Controlled market-data traffic |
| collector | Recording integration |
| live | Compiled Live instance verification |
| test-runner | Automated integration execution |

Use profiles or separate Compose definitions to activate only required services.

Avoid mandatory startup of unrelated infrastructure.

## 5. PostgreSQL Testing

Integrate containerized PostgreSQL with existing Forge database contracts.

Requirements:

- Use explicitly isolated testing storage.
- Preserve existing `marketforge_test` safeguards.
- Apply existing migrations.
- Verify effective database identity.
- Support reproducible initialization.
- Support controlled cleanup.
- Preserve independent production configuration.

Do not use production credentials or production storage during containerized tests.

## 6. Exchange Simulation

Develop reusable exchange simulation capabilities where existing test infrastructure is insufficient.

Reuse existing Workshop fixtures, loopback peers and protocol testing utilities.

Support applicable:

- WebSocket subscriptions.
- Subscription acknowledgments.
- JSON messages.
- Binary messages.
- Heartbeats.
- REST responses.
- Historical recovery.
- Connection termination.
- Reconnection.
- Delayed messages.
- Duplicate observations.
- Missing observations.
- Out-of-order observations.
- Invalid payloads.
- Burst workloads.
- Backpressure.

Keep financial expectations independently defined from the implementation being tested.

Avoid introducing another exchange implementation framework solely for container testing.

## 7. Recording and Bootstrap Integration

Support independent collector and Live processes sharing an explicitly mounted filesystem.

Illustrative topology:

```text
Exchange simulator
    ├── Collector
    │      ↓
    │   Committed Parquet
    │      ↓
    └── Live Bootstrap
           ↓
       Live execution
```

Verify:

- Independent exchange connections.
- Concurrent recording and replay.
- Atomic segment visibility.
- Financial overlap reconciliation.
- Historical-to-live continuity.
- Retention protection.
- Reader termination.
- Collector restart.
- Interrupted writes.
- Generation changes.
- Buffer exhaustion.
- Successful handover.
- Initialization resource cleanup.

Preserve filesystem-only coordination between independent collector and Live instances.

## 8. Network Condition Simulation

Support controlled network impairment experiments where required.

Potential mechanisms include Linux traffic control and `netem` inside isolated testing environments.

Simulate applicable:

- Latency.
- Jitter.
- Packet loss.
- Packet duplication.
- Packet reordering.
- Bandwidth restriction.
- Connection interruption.

Distinguish transport-layer impairment from application-level financial observation loss.

TCP retransmission may produce delayed delivery rather than missing application messages.

Use explicit application-level fault injection for financial sequence discontinuities.

Keep impairment configuration isolated from ordinary workstation and remote administration traffic.

## 9. Research Environment

Support optional reproducible Jupyter environments containing selected:

- Python scientific dependencies.
- MarketForge dataset interfaces.
- Arrow and Polars.
- Optuna.
- Machine learning libraries.
- Native Rust extensions.

Mount maintained research source separately from generated artifacts.

Support read-only access to authoritative financial datasets.

Preserve generated notebook content and experimental results across container replacement.

Permit GPU-enabled research environments when required.

## 10. Linux Virtual Machine Testing

Use clean Linux virtual machines to exercise the actual remote deployment workflow.

Initial target candidates:

- Ubuntu.
- Debian.

Test through:

- SSH.
- Host enrollment.
- Capability discovery.
- Executable transfer.
- Release installation.
- systemd activation.
- Application readiness.
- Controlled shutdown.
- Failed deployment recovery.
- Rollback.

Support repeatable VM preparation and restoration where practical.

Verify deployment without preinstalled MarketForge development infrastructure.

## 11. Benchmark Environment

Use controlled benchmark environments for:

- Runtime configuration optimization.
- Native and container execution comparisons.
- CPU placement.
- Scheduling.
- Network configuration.
- Compilation specialization.
- PGO evaluation.

Record relevant environmental evidence.

Distinguish virtualized, containerized and native measurements.

Avoid treating workstation container performance as proof of remote production performance.

## 12. Forge Integration

Consider a unified environment management interface.

Illustrative commands:

```text
mf env list
mf env inspect <environment>
mf env up <environment>
mf env down <environment>
mf env status <environment>
mf env logs <environment>
```

Potential environment selections:

```text
mf env up development
mf env up research
mf env up integration
```

Reuse Docker Compose and existing infrastructure rather than implementing a separate container orchestration engine.

Avoid duplicating existing Forge CLI responsibilities.

Environment teardown must preserve persistent user data unless deletion is explicitly requested.

## 13. Implementation Sequence

| Stage | Deliverable |
|---|---|
| T01 | Reproducible Rust build container |
| T02 | Native executable extraction and verification |
| T03 | Isolated PostgreSQL integration environment |
| T04 | Docker Compose integration infrastructure |
| T05 | Exchange simulation and workload generation |
| T06 | Collector and Live integration |
| T07 | Linux VM deployment verification |
| T08 | Native-versus-container performance comparisons |
| T09 | Research and optimization environments |

Implement stages independently according to actual project requirements.

## 14. Acceptance Criteria

Verify:

- Clean environment initialization.
- Repeated initialization.
- Dependency compatibility.
- Isolation from production resources.
- Selective service startup.
- Service readiness.
- Controlled termination.
- Persistent data preservation.
- Test fixture reproducibility.
- Native artifact execution.
- Deployment rollback.
- Existing native workflow compatibility.

## 15. Deferred Capabilities

- Distributed testing clusters.
- Kubernetes-based testing.
- Cloud infrastructure provisioning.
- Automatic remote benchmark fleet management.
- Distributed GPU orchestration.
- Multi-host workload scheduling.

Introduce advanced environment orchestration only when required by demonstrated workloads.
