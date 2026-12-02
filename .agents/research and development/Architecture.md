# MarketForge — Research, Build & Deployment Architecture

**Status:** Architectural proposal  
**Date:** 2026-12-02

## 1. Vision

MarketForge should evolve into an integrated platform for developing,
researching, validating, compiling, deploying, and operating quantitative
trading systems.

The central architectural principle is:

> Keep complexity in the development environment while producing minimal,
> independent, statically optimized executables for live trading.

MarketForge should act as a laboratory and deployment platform rather than
requiring its entire infrastructure to run on production servers.

The proposed architecture consists of three major subsystems:

1. **MarketForge Lab** — Research, experimentation, and component development.
2. **MarketForge Builder** — Pipeline generation, compilation, and packaging.
3. **MarketForge Runner** — Remote deployment and execution management.

---

## 2. MarketForge Lab

The Lab provides the primary development environment.

### Responsibilities

- Historical market-data acquisition and preparation.
- Dataset management and replay.
- Component development and testing.
- Feature engineering.
- Machine-learning training and inference validation.
- Strategy development.
- Backtesting and simulation.
- Experiment tracking and reproducibility.
- Pipeline configuration through CLI/TUI.
- Component registry and dependency management.

The Lab can use flexible execution mechanisms, including dynamic dispatch,
Python integrations, and external services.

Performance remains important, but maximum execution speed is not a
mandatory architectural constraint outside latency-sensitive workflows.

Existing historical infrastructure should be preserved and progressively
integrated into the component ecosystem rather than rewritten unnecessarily.

---

## 3. Component Architecture

Components are independently developed computational building blocks.

Examples include:

- Exchange parsers and normalizers.
- Order-book reconstruction engines.
- Market microstructure features.
- Statistical estimators.
- ML inference models.
- Strategy implementations.
- Risk management systems.
- Order execution engines.
- Data persistence adapters.
- External communication interfaces.

Components may range from simple mathematical functions to complex,
stateful subsystems.

### Component Contracts

Each component declares its external capabilities and requirements.

Contracts may include:

- Component identity and version.
- Input and output types.
- Semantic data requirements.
- Dependencies.
- State and lifecycle requirements.
- Initialization and recovery behavior.
- Execution characteristics.
- Memory allocation constraints.
- Threading requirements.
- Determinism guarantees.
- Required conformance tests.
- Performance benchmarks.

Components should remain independent of their data source whenever
their responsibilities permit it.

The same computational component should ideally operate with historical
replay, backtesting, and live market data.

### Component Validation

MarketForge should provide a standardized development and testing environment.

Validation includes:

1. Interface compatibility.
2. Semantic contract verification.
3. Component-specific conformance tests.
4. State initialization and recovery tests.
5. Deterministic replay tests where applicable.
6. Integration tests.
7. Performance benchmarks.
8. Allocation and latency measurements.

Component registration, validation, and production eligibility are
separate concepts.

A registered component is not automatically approved for live execution.

---

## 4. MarketForge Builder

The Builder transforms configured component pipelines into specialized
execution artifacts.

### Responsibilities

- Resolve component implementations.
- Construct and validate dependency graphs.
- Validate execution compatibility.
- Generate Rust pipeline wiring.
- Compile specialized executables.
- Execute build and integration tests.
- Perform performance verification.
- Package deployment artifacts.
- Maintain build provenance and reproducibility.

### Compilation Workflow

    Component Registry
            |
            v
    Pipeline Configuration
            |
            v
    Dependency Resolution
            |
            v
    Graph Validation
            |
            v
    Intermediate Representation
            |
            v
    Rust Code Generation
            |
            v
    Rust Compiler
            |
            v
    Specialized Executable
            |
            v
    Deployment Bundle

The generator should primarily produce orchestration code rather than
duplicate existing component implementations.

### Static Live Execution

Live pipelines should prioritize:

- Static dispatch.
- Concrete Rust types.
- Compiler monomorphization.
- Cross-component inlining opportunities.
- Minimal allocations.
- Efficient memory layouts.
- Minimal data copying.
- Cache locality.
- Predictable execution behavior.
- Low tail latency.

Generics and traits are encouraged where they enable compile-time
specialization.

Runtime component discovery, dynamic graph interpretation, and mandatory
virtual dispatch should be excluded from latency-critical execution paths.

The objective is to produce machine code comparable in performance to a
manually assembled, purpose-built Rust application.

Performance claims must be verified through benchmarks rather than
inferred solely from architectural choices.

---

## 5. Native and External Components

Rust is the preferred live execution language.

External runtimes should remain optional compatibility mechanisms.

### Preferred Execution

    Market Data
        |
        v
    Rust Parser
        |
        v
    Rust Order Book
        |
        v
    Rust Features
        |
        v
    Rust ML Inference
        |
        v
    Rust Strategy
        |
        v
    Rust Execution

Python may be used for training, research, prototyping, and reference
implementations.

Models should preferably be exported into formats or implementations
that support native Rust inference.

Examples include ONNX-compatible runtimes and Rust-native ML libraries.

Where practical, specialized algorithms may be reimplemented and optimized
in Rust after establishing numerical equivalence with reference implementations.

### Optional Boundary Components

Supported boundaries may include:

- Unix sockets.
- Shared memory.
- Network streaming.
- Python processes.
- LEAN integrations.
- External inference services.
- Storage and recording systems.

These should not be mandatory dependencies of native live pipelines.

A boundary component explicitly introduces communication, serialization,
or scheduling costs that must be accounted for.

---

## 6. MarketForge Runner

The Runner is a lightweight service responsible for operating compiled
strategy instances on production servers.

Production machines should not require the complete MarketForge Lab.

### Responsibilities

- Receive approved deployment artifacts.
- Verify artifact integrity.
- Start and stop strategy instances.
- Supervise execution processes.
- Report health and operational metrics.
- Manage deployment versions.
- Support controlled upgrades and rollbacks.
- Enforce resource and operational constraints.
- Coordinate graceful shutdown.

The Runner should not participate in market-data processing or order
execution within the strategy's latency-sensitive path.

### Remote Architecture

    MARKETFORGE LAB
    Development Workstation
             |
             v
    Pipeline Configuration
             |
             v
    MarketForge Builder
             |
             v
    Deployment Artifact
             |
             | SSH / Secure Deployment
             |
             v
    PRODUCTION SERVER
             |
             v
    MarketForge Runner
             |
       +-----+-----+
       |           |
       v           v
    Strategy A  Strategy B
       |           |
       v           v
    Exchange A  Exchange B

Each strategy should operate as an independent executable.

The failure of one strategy should not ordinarily terminate unrelated
strategy instances.

---

## 7. Deployment Artifacts

The Builder should produce immutable, versioned deployment bundles.

A bundle may contain:

    deployment/
        manifest.toml
        bin/
            strategy
        models/
            model.onnx
        config/
            runtime.toml
        metadata/
            provenance.json

Artifacts should record:

- Pipeline identity.
- Component versions.
- Source revision.
- Build configuration.
- Rust toolchain.
- Target architecture.
- CPU optimization profile.
- Model artifact hashes.
- Pipeline configuration fingerprint.
- Validation results.
- Artifact integrity hashes.

Secrets and machine-specific credentials must remain outside deployment
artifacts.

Content-addressed artifacts should support reproducibility, verification,
deduplication, and reliable rollbacks.

---

## 8. Compilation and Deployment Targets

MarketForge should support multiple build strategies.

### Local Compilation

Compile on the development workstation and deploy a compatible executable.

### Remote Compilation

Build using a remote machine or isolated build environment configured for
the target server.

### Dedicated Build Infrastructure

Compile and validate artifacts on dedicated build machines.

Build profiles should account for:

- CPU architecture.
- Available instruction sets.
- Target operating system.
- Native dependencies.
- Compiler optimization flags.
- Runtime compatibility.

Build artifacts should be reusable across compatible deployment targets.

---

## 9. CLI and TUI Integration

The existing CLI/TUI should become the primary orchestration interface.

Potential sections include:

    MarketForge
      ├── Historical Data
      ├── Components
      ├── Research
      ├── Training
      ├── Backtesting
      ├── Pipelines
      ├── Builds
      └── Deployments

Users should be able to:

1. Develop and register components.
2. Construct pipelines.
3. Validate component compatibility.
4. Run historical experiments.
5. Train and validate models.
6. Generate specialized live executables.
7. Select target servers.
8. Compile and package artifacts.
9. Deploy strategy instances.
10. Monitor and manage running strategies.

The TUI should orchestrate these operations through the same underlying
capabilities available to the CLI.

It must not introduce mandatory overhead into live execution.

---

## 10. Live Deployment Safety

Deploying a strategy and authorizing it to trade are separate operations.

A deployment workflow should support:

    Build
      |
      v
    Validate
      |
      v
    Deploy
      |
      v
    Start in Shadow Mode
      |
      v
    Verify Runtime Behavior
      |
      v
    Validate Risk Controls
      |
      v
    Authorize Trading
      |
      v
    Live Execution

Production operations should account for:

- Exchange connectivity.
- Credential permissions.
- Position and order reconciliation.
- Risk limits.
- Strategy ownership and execution authority.
- Duplicate order prevention.
- Safe state transitions.
- Controlled deployment handover.
- Rollback procedures.

A successful compilation does not automatically imply production readiness.

---

## 11. Architectural Separation

| Subsystem | Primary Responsibility | Execution Model |
|-----------|------------------------|-----------------|
| Lab | Research and development | Flexible |
| Component SDK | Reusable computational contracts | Rust interfaces |
| Registry | Component discovery and metadata | Development/build-time |
| Validator | Component and pipeline correctness | Development/build-time |
| Builder | Static pipeline generation | Build-time |
| Live Binary | Market processing and trading | Optimized native execution |
| Runner | Deployment and supervision | Independent control plane |
| TUI/CLI | User interaction and orchestration | Control plane |

The Lab and Builder may contain substantial infrastructure complexity.

The Runner should remain operationally lightweight.

The live executable should contain only the functionality required by
its selected pipeline and necessary runtime dependencies.

---

## 12. Design Principles

1. **Performance-first live execution.**
   Avoid mandatory runtime abstractions that introduce unnecessary overhead.

2. **Development-time extensibility.**
   Components should be independently developed, validated, and composed.

3. **Shared computational implementations.**
   Reuse components across historical research, backtesting, and live execution.

4. **Static specialization.**
   Generate and compile concrete execution pipelines whenever appropriate.

5. **Explicit execution boundaries.**
   IPC, external processes, and additional runtimes must be deliberate choices.

6. **Independent deployments.**
   Production strategies should not depend on the complete MarketForge Lab.

7. **Reproducibility.**
   Track component versions, models, configurations, and build provenance.

8. **Operational safety.**
   Separate deployment, startup, and trading authorization.

9. **Incremental integration.**
   Preserve working historical and live infrastructure where possible.

10. **Measured optimization.**
    Validate performance through realistic benchmarks and profiling.

---

## 13. Long-Term Direction

MarketForge should provide an integrated workflow:

    Historical Data
          |
          v
    Feature Research
          |
          v
    Model Training
          |
          v
    Strategy Development
          |
          v
    Backtesting
          |
          v
    Validation
          |
          v
    Static Pipeline Generation
          |
          v
    Compilation
          |
          v
    Deployment
          |
          v
    Live Execution
          |
          v
    Monitoring

The development platform may grow into a large, sophisticated research
environment.

However, that complexity should not propagate unnecessarily into
production execution.

## Central Architectural Goal

**MarketForge should function as a comprehensive quantitative research,
compilation, and deployment laboratory capable of producing minimal,
independent, high-performance trading executables for local or remote
operation.**
