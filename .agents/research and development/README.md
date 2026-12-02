# MarketForge Research and Development — Architectural Reference

## 1. Status

Status: Planned — deferred development.

Location:

```text
.agents/research-and-development/README.md
```

MarketForge Research and Development is a planned extension of the
MarketForge ecosystem.

Its objective is to establish an integrated environment for financial
research, custom component development, experimentation, verification
and subsequent deployment through existing MarketForge execution
environments.

This document preserves the architectural direction.

Detailed implementation milestones, configuration schemas and development
interfaces will be established later.

Do not begin implementation during the completion of the existing
Live, Bootstrap, Static or Spectra milestones.

---

## 2. Vision

MarketForge should evolve beyond financial data acquisition and
processing infrastructure into an extensible quantitative research
and development framework.

Users should be able to:

- Acquire historical and continuous financial data.
- Explore financial observations.
- Develop research hypotheses.
- Experiment with financial representations.
- Develop custom financial algorithms.
- Construct reusable processing components.
- Verify financial and computational correctness.
- Benchmark implementation performance.
- Register reusable components.
- Construct historical and continuous execution pipelines.
- Train and evaluate machine learning models.
- Deploy selected computational components into continuous execution.
- Monitor their operational behavior.

The objective is to establish a continuous workflow between research,
development, verification and execution.

Users should not need to recreate the surrounding financial infrastructure
whenever they develop a new indicator, feature, statistical estimator
or computational algorithm.

---

## 3. Architectural Overview

```text
MarketForge
│
├── Forge
│   ├── Workspace management
│   ├── CLI
│   ├── Unified TUI
│   └── Execution orchestration
│
├── Historical
│   ├── Acquisition
│   ├── Normalization
│   ├── Merge
│   ├── Convert
│   └── Historical pipelines
│
├── Live
│   ├── Dynamic execution
│   ├── Static execution
│   ├── Bootstrap
│   ├── Recording
│   └── Streaming
│
├── Spectra
│   └── Financial feature engineering
│
├── Research and Development
│   ├── Research workspace
│   ├── Component development
│   ├── SDK
│   ├── Testing
│   ├── Benchmarking
│   ├── Model management
│   └── Component registration
│
└── Shared infrastructure
    ├── Financial domain models
    ├── Financial algorithms
    ├── Configuration
    ├── Catalogue
    └── Persistence
```

Research and Development should consume the capabilities established
by the other MarketForge subsystems rather than introduce independent
implementations of them.

---

## 4. Separation of Responsibilities

| Environment | Responsibility |
|---|---|
| Research | Discover useful financial relationships and computational methods |
| Development | Implement reusable and independently verifiable components |
| Historical | Execute finite financial data preparation and processing workloads |
| Dynamic Live | Execute dynamically managed continuous financial workloads |
| Static | Execute specialized immutable processing topologies |
| Bootstrap | Prepare historical initialization for stateful components |
| Spectra | Provide reusable financial feature engineering capabilities |
| Forge | Provide configuration, orchestration and user-facing control |

These environments should cooperate through explicit contracts.

Research and Development must not become another independent financial
execution engine.

---

## 5. Workspace Organization

MarketForge should eventually provide a dedicated user workspace for
research, development and execution recipes.

The existing `data/` directory must remain in its current location.

Moving the established data infrastructure would require unnecessary
changes throughout the existing configuration, storage, catalogue,
pipeline and execution implementations.

Proposed organization:

```text
marketforge/
│
├── data/
│   ├── raw/
│   ├── normalized/
│   ├── merged/
│   ├── converted/
│   ├── .config/
│   └── Existing data infrastructure
│
├── workspace/
│   ├── research/
│   │   ├── notebooks/
│   │   ├── experiments/
│   │   ├── backtests/
│   │   ├── datasets/
│   │   └── reports/
│   │
│   ├── development/
│   │   ├── components/
│   │   ├── tests/
│   │   ├── benchmarks/
│   │   └── examples/
│   │
│   ├── pipelines/
│   │   ├── historical/
│   │   ├── live/
│   │   ├── static/
│   │   └── research/
│   │
│   ├── models/
│   │   ├── training/
│   │   ├── artifacts/
│   │   └── evaluation/
│   │
│   └── components/
│       └── Locally available component artifacts
│
├── engine/
├── forge/
└── .agents/
```

This organization is conceptual.

The exact workspace structure must be established using the completed
MarketForge implementation.

The research datasets directory may contain experiment-specific datasets,
references and derived research artifacts.

It must not become a duplicate of the authoritative MarketForge data
storage infrastructure.

Existing pipeline recipes and configuration locations must not be moved
without an explicit compatibility and migration plan.

---

## 6. User-Owned Development Space

Users should be able to develop their own components without modifying
the MarketForge engine source code.

The development workspace should provide an independently maintainable
environment for custom implementations.

For example:

```text
workspace/development/
│
├── Cargo.toml
│
├── components/
│   ├── absorption-estimator/
│   ├── liquidity-tracker/
│   ├── regime-classifier/
│   └── custom-imbalance/
│
├── tests/
├── benchmarks/
└── examples/
```

A custom Rust component may have its own package:

```text
absorption-estimator/
│
├── Cargo.toml
├── README.md
├── src/
│   └── lib.rs
├── tests/
├── benches/
└── examples/
```

The development environment should support ordinary Rust development
tools and conventions.

Users should remain free to use their preferred editor, terminal,
version-control workflow and development tooling.

Forge should facilitate development rather than attempt to replace
existing development environments.

---

## 7. Research Environment

The Research environment should facilitate investigation of historical
and continuous financial observations.

Potential capabilities include:

- Dataset discovery.
- Dataset inspection.
- Financial data replay.
- Jupyter notebook integration.
- Python research environments.
- Exploratory data analysis.
- Statistical analysis.
- Financial feature experimentation.
- Microstructure research.
- Backtesting.
- Model training.
- Model evaluation.
- Experiment comparison.
- Research result visualization.

Research should consume existing MarketForge datasets and financial
representations wherever practical.

Do not introduce a separate acquisition and normalization system
exclusively for research.

Research-generated artifacts should preserve sufficient provenance
to identify the data, configuration and computational methods used
to produce them.

---

## 8. Development Environment

The Development environment should facilitate the transition from
experimental research into reusable computational implementations.

Users should be able to develop:

- Financial indicators.
- Microstructure estimators.
- Order-flow calculations.
- Statistical transformations.
- Financial state processors.
- Alternative bar constructions.
- Custom normalization mechanisms.
- Custom financial integrity mechanisms.
- Feature engineering components.
- Market regime classifiers.
- Machine learning inference components.
- Strategy research components.
- Custom publication mechanisms.

The framework must not restrict custom development to the capabilities
already implemented by MarketForge.

MarketForge should provide reusable infrastructure so that users can
concentrate primarily on their own computational logic.

---

## 9. MarketForge SDK

MarketForge should eventually expose a development SDK.

The SDK should provide independently usable financial and operational
building blocks.

Potential SDK capabilities include:

- Financial domain types.
- Native acquisition interfaces.
- Normalized financial observations.
- Trade and depth integrity interfaces.
- Reconstructed financial state.
- Open interest observations.
- Funding rate observations.
- Financial timestamp and provenance contracts.
- Component construction interfaces.
- Component configuration contracts.
- Financial replay.
- Historical initialization.
- Resource requirements.
- Publication interfaces.
- Testing utilities.
- Benchmarking utilities.

The SDK must not require the complete Dynamic Live daemon merely to
execute an individual financial component.

Where possible, it should expose the same reusable implementations
consumed internally by MarketForge.

The exact public Rust interfaces, Python interfaces and package
organization remain deferred.

---

## 10. Custom Component Development Framework

The development framework should establish a consistent mechanism
through which users implement and prepare custom components.

Conceptually:

```text
Custom component source code
        │
        ▼
Component configuration
        │
        ▼
Input and output contracts
        │
        ▼
Independent component verification
        │
        ▼
Performance benchmarking
        │
        ▼
Component build
        │
        ▼
Component registration
        │
        ▼
Pipeline construction
```

A component should establish its applicable:

- Component identity.
- Implementation version.
- Configuration requirements.
- Input contracts.
- Output contracts.
- Financial semantics.
- State requirements.
- Initialization requirements.
- Resource requirements.
- Execution compatibility.

The framework should support components with multiple inputs and
multiple outputs.

For example:

```text
Trades ────────────┐
Depth ─────────────┤
Open interest ─────┼── Custom liquidity estimator
Funding rates ─────┤
Reference prices ──┘
                          │
                          ▼
                  Derived observations
```

The component developer should not need to independently implement
the acquisition, financial interpretation and delivery mechanisms
already provided by MarketForge.

---

## 11. Reusable Component Library

MarketForge should establish a unified component library.

The library may contain:

- Built-in MarketForge components.
- Spectra components.
- User-developed components.
- Research-derived components.
- Machine learning inference components.
- Compatible third-party components.

A component should become available for pipeline construction only
when its implementation and applicable compatibility contracts can
be resolved.

The same component definition may be instantiated multiple times
with different configurations.

For example:

```text
Component:

    Liquidity lifetime estimator

Instances:

    Binance BTCUSDT liquidity lifetime
    Bybit ETHUSDT liquidity lifetime
    OKX BTC-USDT-SWAP liquidity lifetime
```

Component definitions and configured instances must remain distinct.

---

## 12. Persistent Component Registration

Custom components should be registered within the MarketForge database.

The persistent component catalogue should establish an authoritative
inventory of available reusable implementations.

Potential registration metadata includes:

| Property | Responsibility |
|---|---|
| Component ID | Stable component identity |
| Name | Human-readable component name |
| Description | Component responsibility |
| Version | Implementation and contract version |
| Origin | Built-in, user-developed or external |
| Source reference | Associated source project |
| Source revision | Reproducible implementation identity |
| Artifact reference | Compiled implementation location |
| Artifact digest | Build artifact identity |
| Configuration contract | Supported configuration |
| Input contracts | Required financial representations |
| Output contracts | Produced financial representations |
| Execution compatibility | Supported execution environments |
| Resource requirements | Applicable resource constraints |
| Build status | Implementation availability |
| Verification status | Available correctness evidence |
| Registration timestamp | Catalogue provenance |

The exact database schema must be established during implementation.

The database should primarily maintain component metadata, registration
state and artifact references.

Source code and potentially large compiled artifacts should remain in
appropriate workspace or artifact storage locations unless a demonstrated
requirement justifies database storage.

Registration must not imply that a component is automatically loaded,
trusted, financially correct or compatible with every execution
environment.

---

## 13. Component Versioning and Reproducibility

A registered component may have multiple implementation versions.

For example:

```text
liquidity-estimator
├── 0.1.0
├── 0.2.0
└── 1.0.0
```

Pipeline recipes must be able to reference an explicitly resolved
component version.

Reproducing a historical experiment must not silently select a newer
implementation with different financial behavior.

Applicable reproducibility information should include:

- Component version.
- Source revision.
- Build artifact identity.
- Dependency versions.
- Financial input provenance.
- Effective component configuration.
- Execution configuration.
- Relevant model artifact identities.

Existing running pipelines must not change behavior merely because
a new component version is registered.

Replacing an implementation must require an explicit execution or
deployment transition.

---

## 14. Historical Pipeline Integration

Custom components should eventually become available as building
blocks within Historical pipelines.

For example:

```text
Historical acquisition
        │
        ▼
Normalization
        │
        ▼
Merge
        │
        ▼
Convert
        │
        ▼
Custom financial component
        │
        ▼
Feature dataset publication
```

This would allow users to extend the existing Historical pipeline
beyond its standard financial data preparation operations.

Potential applications include:

- Custom financial bars.
- Microstructure feature generation.
- Historical order-book analysis.
- Statistical transformations.
- Model feature preparation.
- Research-specific dataset construction.

Historical execution should reuse the registered component implementation
where its execution contract permits.

The framework must distinguish components capable of finite historical
processing from components requiring continuous execution or external
runtime services.

Registration alone does not establish historical compatibility.

---

## 15. Static Pipeline Integration

Registered components should become selectable building blocks within
the Static pipeline constructor.

```text
Registered component library
        │
        ▼
Forge Static constructor
        │
        ▼
Component selection
        │
        ▼
Configuration and connections
        │
        ▼
Execution-plan compilation
        │
        ▼
Standalone Static execution
```

For example:

```text
Native acquisition
        │
        ▼
Financial normalization
        │
        ▼
Financial integrity
        │
        ▼
User-developed feature component
        │
        ▼
User-developed inference component
        │
        ▼
MarketForge publication
```

The Static execution-plan compiler must validate component compatibility
before constructing the pipeline.

Static must not dynamically discover or replace processing components
during continuous execution.

The selected component population and implementation versions must
remain fixed throughout the applicable execution lifetime.

---

## 16. Dynamic Live Compatibility

Some registered components may eventually be compatible with Dynamic
Live execution.

However, this capability must not be assumed universally.

Dynamic Live components may require additional contracts concerning:

- Dynamic subscription ownership.
- Runtime activation and deactivation.
- Dependency management.
- StreamRouter integration.
- Demand propagation.
- Runtime resource allocation.
- Financial readiness.
- Runtime failure isolation.

A component compatible with Static does not automatically satisfy
these requirements.

Supported execution environments must be explicitly established.

Initial implementation may prioritize Historical and Static integration
before introducing additional Dynamic Live extension capabilities.

---

## 17. Component Build Architecture

For performance-oriented Rust execution, compile-time integration
should be investigated before introducing dynamic plugin loading.

Conceptually:

```text
MarketForge reusable library
        +
User-developed component crates
        │
        ▼
Executable build
        │
        ▼
Available component implementations
        │
        ▼
Execution-plan compilation
        │
        ▼
Financial execution
```

Distinguish:

- Compiling a new Rust component.
- Building an executable containing that component.
- Registering the component and its artifacts.
- Compiling a declarative execution plan.
- Executing the selected pipeline.

Adding new Rust code may require rebuilding the applicable executable.

Changing the configuration or arrangement of already available
components should not ordinarily require recompilation of Rust source.

Database registration alone does not make arbitrary Rust code executable
inside an existing binary.

The exact component loading, build, linking and executable registration
mechanisms remain deferred.

Do not introduce dynamic library loading, custom plugin ABIs, JIT
compilation or runtime code generation without a demonstrated requirement.

---

## 18. Component Trust and Execution Isolation

User-defined components execute computational logic supplied outside
the core MarketForge implementation.

The framework must distinguish:

- Component availability.
- Component registration.
- Component authorization.
- Component verification.
- Component execution.

Registering a component must not automatically execute its code.

Custom native components linked into a Rust executable generally operate
with the permissions of that process.

They must not be described as sandboxed merely because they implement
a MarketForge component interface.

Potential future requirements include:

- Explicit build authorization.
- Artifact integrity verification.
- Restricted execution environments.
- Process isolation.
- Resource constraints.
- Dependency inspection.
- Explicit access to external services.

The appropriate trust and isolation architecture must be established
before supporting untrusted third-party components.

---

## 19. Historical and Continuous Execution Equivalence

Where practical, the same financial component implementation should
support historical and continuous execution.

```text
Historical observations ──┐
                          │
                          ▼
                  Reusable component
                          ▲
                          │
Continuous observations ──┘
```

This reduces the risk of maintaining different implementations of
the same financial algorithm for research and production.

However, historical and continuous execution may establish different
operational conditions.

Applicable differences include:

- Observation arrival timing.
- Data availability.
- Financial continuity.
- Initialization requirements.
- Recovery behavior.
- External reference availability.
- Publication timing.

The component must define how these conditions affect its behavior.

Historical verification must avoid introducing future information
that would not have been available during continuous execution.

---

## 20. Testing and Verification Framework

The Development environment should provide facilities for independently
verifying custom components.

Potential facilities include:

- Unit testing.
- Synthetic financial observations.
- Native fixture replay.
- Normalized financial replay.
- Historical dataset replay.
- Deterministic execution.
- Financial output comparison.
- State initialization testing.
- Discontinuity and recovery testing.
- Configuration validation.
- Input and output compatibility testing.
- Historical and continuous execution comparison.

Verification should reuse existing MarketForge financial fixtures,
datasets and correctness contracts wherever applicable.

The framework should facilitate verification without claiming that
user-defined financial algorithms are automatically correct.

---

## 21. Benchmarking Framework

Custom components should be independently benchmarkable.

Potential measurements include:

- Processing latency.
- Tail latency.
- Sustained throughput.
- Memory consumption.
- Allocation behavior.
- Computational complexity.
- Initialization duration.
- State growth.
- Batch processing efficiency.
- Instrumentation overhead.

Benchmarks should use representative release-mode execution and
reproducible financial workloads.

Users should be able to compare several implementations of the same
financial algorithm before selecting one for a Static pipeline.

For example:

```text
Liquidity estimator A
Liquidity estimator B
Liquidity estimator C
        │
        ▼
Equivalent financial replay
        │
        ▼
Correctness and performance comparison
```

Performance improvements must not be established by silently changing
the underlying financial contract.

---

## 22. Machine Learning Integration

The Research and Development environment should eventually facilitate
machine learning workflows.

Potential capabilities include:

- Feature dataset construction.
- Feature provenance.
- Training dataset preparation.
- Time-aware validation.
- Experiment tracking.
- Model training.
- Model evaluation.
- Model artifact management.
- Inference component development.
- Continuous feature generation.
- Model deployment.

Model training and continuous inference should remain separate
responsibilities.

A trained model may become an artifact consumed by a registered
inference component.

For example:

```text
Historical data
        │
        ▼
Financial feature pipeline
        │
        ▼
Training dataset
        │
        ▼
Model training
        │
        ▼
Versioned model artifact
        │
        ▼
Registered inference component
        │
        ▼
Static execution
```

The specific machine learning frameworks, artifact representations
and inference mechanisms remain deferred.

---

## 23. Forge Development Tooling

Forge should eventually provide development-oriented orchestration.

Potential operations include:

```text
mf development new
mf development inspect
mf development validate
mf development test
mf development benchmark
mf development build
mf development register
mf development list
```

These commands are illustrative.

Forge should facilitate:

- Project scaffolding.
- Component template selection.
- Development environment preparation.
- SDK dependency configuration.
- Component validation.
- Test execution.
- Benchmark execution.
- Artifact construction.
- Component registration.
- Component catalogue inspection.

Forge should reuse established development tools rather than implement
independent Rust compilers, package managers or test frameworks.

---

## 24. Unified TUI Integration

Research and Development should become part of the unified Python
Forge TUI.

Conceptually:

```text
MARKETFORGE
│
├── Historical
├── Live
├── Static
├── Research
├── Development
├── Components
├── Models
├── Resources
└── Runs
```

The exact navigation and workspace organization remain deferred.

The Development interface should facilitate:

- Creating custom component projects.
- Selecting development templates.
- Opening source files in an external editor.
- Inspecting component contracts.
- Executing tests.
- Executing benchmarks.
- Inspecting build results.
- Registering components.
- Inspecting component versions.
- Viewing available execution environments.

The component library should integrate directly with the Historical
and Static pipeline constructors.

Users should be able to select registered custom components in the
same general manner as built-in MarketForge components.

The TUI should make sophisticated configuration and development
workflows intuitive.

It must not become the authoritative implementation of financial
compatibility, component execution or build correctness.

---

## 25. Complete Research-to-Execution Workflow

A representative workflow could be:

```text
Acquire historical financial data
        │
        ▼
Explore observations in Research
        │
        ▼
Develop a financial hypothesis
        │
        ▼
Experiment with an algorithm
        │
        ▼
Implement a reusable Rust component
        │
        ▼
Test against historical observations
        │
        ▼
Benchmark implementation performance
        │
        ▼
Build and register the component
        │
        ▼
Select the component in the TUI
        │
        ▼
Construct a Historical or Static pipeline
        │
        ▼
Validate and compile execution requirements
        │
        ▼
Execute the selected workload
        │
        ▼
Inspect financial and operational results
```

This workflow should allow researchers to progressively transform
experimental financial ideas into reusable execution capabilities.

---

## 26. Deferred Architectural Decisions

The following decisions remain intentionally unresolved:

- Exact workspace organization.
- Existing pipeline recipe migration.
- Rust SDK organization.
- Python SDK organization.
- Public component interfaces.
- Component descriptor representation.
- Database registration schema.
- Component versioning mechanism.
- Build artifact management.
- Custom executable construction.
- Component loading strategy.
- Historical component execution contracts.
- Static component integration.
- Dynamic Live extension compatibility.
- Component trust and authorization.
- Research environment management.
- Experiment tracking.
- Backtesting architecture.
- Machine learning integration.
- Model artifact representation.
- Testing framework.
- Benchmarking framework.
- Forge CLI organization.
- Unified TUI integration.

These decisions should be established through dedicated architectural
discussions after the prerequisite MarketForge infrastructure has
been completed.

---

## 27. Development Constraints

Future implementation must preserve the following principles:

- Keep the existing `data/` infrastructure in its current location.
- Avoid unnecessary migrations of established storage and configuration.
- Reuse existing financial algorithms.
- Reuse existing acquisition infrastructure.
- Reuse existing financial domain models.
- Reuse existing catalogue and persistence infrastructure.
- Keep user-developed code separate from the core engine.
- Maintain explicit component versioning and provenance.
- Support independent component verification.
- Preserve financial correctness.
- Preserve execution reproducibility.
- Keep optional functionality optional.
- Avoid unnecessary runtime overhead.
- Keep orchestration outside the financial execution path.
- Facilitate custom development without restricting users to built-in
  financial algorithms.

Do not implement speculative infrastructure solely to satisfy this
architectural reference.

---

## 28. Final Architectural Principle

MarketForge should provide an extensible financial construction
environment.

```text
Research
    Discovers which building blocks are useful.

Development
    Creates and verifies new building blocks.

Component catalogue
    Registers and identifies reusable building blocks.

Historical
    Executes building blocks against finite financial history.

Dynamic Live
    Manages continuous financial execution dynamically.

Static
    Assembles building blocks into specialized immutable pipelines.

Bootstrap
    Establishes historical initialization.

Spectra
    Supplies reusable financial feature engineering capabilities.

Forge
    Makes the entire environment accessible.
```

MarketForge should provide as many useful reusable components as
practical while preserving the freedom to develop new ones.

The built-in component population must not define the limits of what
users can construct.

Static is the construction environment.

Development is the workshop where new building blocks are created.

Research is where users discover which building blocks they need.

The persistent component catalogue connects these environments.

The unified TUI makes the complete workflow accessible without requiring
users to manually manage its underlying architectural complexity.
