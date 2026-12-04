# MarketForge — Lab Architecture & Research-to-Live Integration

**Status:** Architectural decision — Planned  
**Scope:** Lab, Historical Infrastructure, Feature Engineering, Research, Workshop, Workspace, and Live.

## 1. Core Principle

**Lab is a research environment supported by efficient computational infrastructure, not a second component-based pipeline engine.**

Lab and Live serve fundamentally different purposes:

- **Lab:** Discover, develop, train, backtest, and evaluate algorithms.
- **Live:** Execute finalized, validated algorithms through optimized Rust components.
- **Workshop:** Validate, register, and compile implementations required by Live.

Research should remain unrestricted. Only algorithms and artifacts necessary for production execution need to cross into Live.

**Principle:** Lab discovers what works. Workshop validates and packages what must run. Live executes it efficiently.

## 2. Lab vs. Live

| Property | Lab | Live |
|---|---|---|
| **Purpose** | Research and experimentation | Production execution |
| **Workflow** | Exploratory and iterative | Predictable and validated |
| **Environment** | Python, Jupyter, Rust | Optimized Rust |
| **Data** | Historical datasets | Streaming observations |
| **Processing** | Batch, vectorized, parallel | Incremental, latency-sensitive |
| **Composition** | Python and existing orchestration | Static Workshop Builder |
| **Flexibility** | Unrestricted research algorithms | Validated component interfaces |
| **Outputs** | Research results, models, algorithms | Trading decisions and actions |
| **Component System** | Optional, specialized extensibility | Core execution architecture |

Lab does not require the complete Live component SDK, Registry, or static compilation infrastructure.

Both environments must preserve compatible financial semantics wherever research results are intended for Live execution.

## 3. Lab Architecture

Lab consists of three principal areas.

~~~text
                          LAB
                           |
            +--------------+--------------+
            |              |              |
            v              v              v
       Historical      Feature Engine    Research
       Infrastructure                    Environment
            |              |              |
            v              v              v
       Acquisition      Feature         Jupyter
       Normalization    Extraction      Python
       Merge            Rolling State   ML Training
       Conversion       Batch Compute   Optimization
       Datasets         Extensible      Backtesting
                                        Evaluation
                           |
                           v
                    Research Results
~~~

### A. Historical Infrastructure

Preserve existing functionality:

- Historical acquisition.
- Normalization.
- Merging.
- Quote conversion.
- Dataset construction.
- Data integrity and validation.
- Existing orchestration and TUI integration.

These workflows already have established processing relationships.

**No additional component architecture or general-purpose pipeline builder is required.**

Existing functionality should remain operationally unchanged unless a concrete improvement justifies modification.

### B. Feature Engine

Introduce a dedicated, high-performance feature-computation mechanism when financial feature development begins.

The Feature Engine provides standardized computational infrastructure while allowing feature algorithms to be extended independently.

~~~text
Historical Market Data
          |
          v
      Feature Engine
          |
     +----+----+----+
     |         |    |
     v         v    v
    OFI    Absorption Entropy
     |         |    |
     +----+----+----+
          |
          v
      Feature Outputs
          |
          v
     Python / Jupyter
~~~

Potential responsibilities:

- Efficient historical data traversal.
- Feature initialization.
- Stateful and rolling computations.
- Shared memory and reusable buffers.
- Incremental calculations where appropriate.
- Batch and parallel processing.
- Timestamp and data alignment.
- Feature output construction.
- Integration with Python research workflows.

### Feature Extensibility

The computational mechanism should remain relatively stable.

New features extend the available algorithms without requiring changes to the underlying data-processing infrastructure.

Examples:

- Order Flow Imbalance.
- Absorption and exhaustion.
- Liquidity withdrawal and replenishment.
- Entropy.
- Trade arrival intensity.
- Market impact.
- Order-book churn.
- Custom microstructure features.

**Extend feature implementations, not the processing framework for every new feature.**

A small, specialized feature-extension interface is sufficient initially.

The Feature Engine does not need the complete production component lifecycle or static pipeline infrastructure.

Its exact architecture should be determined when actual feature requirements become clear.

### C. Research Environment

Research remains flexible and largely unrestricted.

Supported workflows may include:

- Jupyter notebooks.
- Python and Rust algorithms.
- Feature engineering.
- Statistical analysis.
- Machine learning.
- Model training.
- Hyperparameter optimization.
- Backtesting.
- Walk-forward validation.
- Experimental strategy development.
- Research visualization.

Researchers should be free to use external libraries and arbitrary experimental methods.

**Not every algorithm, model, notebook, transformation, or experiment needs to become a registered MarketForge component.**

Avoid imposing production abstractions on exploratory research.

## 4. Workspace Organization

Research and component development remain organized within Workspace.

~~~text
workspace/
│
├── research/           Notebooks and investigations
├── experiments/        Experiment configurations and results
├── models/             Model development and artifacts
├── pipelines/          Relevant workflow configurations
│
└── components/         Components under development
    ├── features/
    ├── strategies/
    └── custom/
~~~

The directory structure is illustrative.

Research code may remain entirely within notebooks or experimental projects.

Only implementations intended for registration need to follow Workshop component-development requirements.

## 5. Research-to-Live Boundary

**Live should consume validated research results, not the research infrastructure used to produce them.**

Example:

~~~text
                        LAB
                         |
                  Historical Data
                         |
                         v
                 Feature Engineering
                         |
                         v
                   Model Training
                         |
                         v
                  Validated Results
                         |
                +--------+--------+
                |                 |
                v                 v
          Model Artifact     Algorithm Definition
                |                 |
                |                 v
                |          Workspace Component
                |                 |
                |                 v
                |          Workshop Validation
                |                 |
                +--------+--------+
                         |
                         v
                    Live Builder
                         |
                         v
                 Compiled Executable
~~~

Two principal outcomes are supported.

### A. Model Artifacts

Research may produce:

- Trained model weights.
- Statistical parameters.
- Calibration results.
- Optimization parameters.
- Other immutable computational artifacts.

Live requires only the corresponding inference or evaluation implementation and its validated inputs.

The training methodology remains in Lab.

Example:

~~~text
LAB                         LIVE

HMM Training
     |
     v
Trained Parameters --------> HMM Inference
                                  |
                                  v
                            Regime Estimate
                                  |
                                  v
                               Strategy
~~~

Live does not need to reproduce:

- Training procedures.
- Hyperparameter searches.
- Optimization algorithms.
- Notebook execution.
- Research visualizations.
- Historical dataset traversal.

A trained model is an artifact, not necessarily a component.

Its inference implementation may be a registered component.

### B. Algorithm Implementations

Some research results require executable algorithms rather than static model artifacts.

Examples:

- Incremental microstructure features.
- Custom signal calculations.
- Strategy logic.
- Online inference algorithms.
- Specialized statistical processors.

These algorithms may be implemented or adapted as components under:

~~~text
workspace/components/
~~~

Workshop then validates, registers, and compiles the necessary production implementations.

**Research algorithms do not automatically become Live components. Promotion is explicit and requirement-driven.**

## 6. Feature Consistency Between Lab & Live

The primary shared requirement is **financial and computational semantic consistency**, not identical execution infrastructure.

For example:

| Property | Lab | Live |
|---|---|---|
| Feature | Order Flow Imbalance | Order Flow Imbalance |
| Computation | Historical batch | Incremental streaming |
| Implementation | Vectorized Rust | Stateful Rust |
| Output | Historical observations | Live observations |
| Mathematical definition | Shared | Shared |
| Numerical semantics | Compatible | Compatible |
| Temporal semantics | Compatible | Compatible |
| Execution architecture | Flexible | Static |

Where practical, reuse the same computational implementation.

Where implementations differ, establish equivalence through:

- Shared mathematical definitions.
- Compatible data contracts.
- Numerical correctness tests.
- Deterministic replay.
- Reference implementations.
- Explicit timestamp semantics.
- Defined initialization and state behavior.

### Temporal Correctness

Historical research must respect the information available to the Live algorithm at each decision point.

A batch implementation must not silently use future observations unavailable during Live execution.

Differences in event ordering, feed timing, initialization, or data completeness must be accounted for.

**Equivalent mathematical formulas do not automatically imply equivalent observations under different information-availability conditions.**

Feature consistency must be validated where it matters for deployment.

## 7. Lab Feature Extensibility vs. Workshop Components

The Lab Feature Engine and Workshop component architecture serve different purposes.

| Concern | Lab Feature Extension | Workshop Component |
|---|---|---|
| Primary purpose | Historical feature computation | Reusable validated capability |
| Execution | Batch or research-oriented | Contract-driven |
| Integration | Feature Engine interface | Component SDK |
| Lifecycle | Minimal, feature-specific | Capability-specific |
| Validation | Research and correctness testing | Formal conformance and compatibility |
| Registration | Not necessarily required | Required for registered implementations |
| Static compilation | Not required | Required for generated Live pipelines |
| Production deployment | Not primary | Supported |

A feature may exist only in Lab.

A production feature may share code with Lab or have a separate implementation satisfying the same semantic definition.

No automatic conversion between these architectures is required.

## 8. Lab Pipeline Construction

**Decision: Do not implement a general-purpose Lab Pipeline Builder initially.**

Existing Lab infrastructure already provides established processing workflows.

Python and Jupyter provide sufficient flexibility for experimental research.

The proposed Feature Engine supplies specialized high-performance feature computation.

Therefore, Lab does not initially require:

- General-purpose graph construction.
- A component execution planner.
- A static pipeline code generator.
- Universal component lifecycle orchestration.
- A production component registry for research algorithms.
- Arbitrary computational DAG configuration.

Existing Forge orchestration remains available for supported historical workflows.

Future specialized orchestration may be introduced if actual research requirements justify it.

### Potential Future Requirements

Examples include:

- Efficient dependent-feature computation.
- Large-scale automated feature extraction.
- Reproducible ML training workflows.
- Parallel experiment execution.
- Advanced resource scheduling.

These requirements should be evaluated independently rather than anticipated through a universal pipeline framework.

## 9. Workshop Scope

Workshop primarily supports the development and construction of components intended for reusable or production execution.

Responsibilities remain:

- Component SDK.
- Component development.
- Registry and versioning.
- Contract validation.
- Conformance testing.
- Performance benchmarking.
- Compatibility resolution.
- Static pipeline compilation.
- Artifact preparation.

Workshop does not need to manage arbitrary Lab experiments.

Lab may reuse selected Workshop capabilities when beneficial, but should not become dependent on the complete Workshop development infrastructure.

## 10. Incremental Implementation Strategy

### Preserve Immediately

- Existing historical processing.
- Existing Forge orchestration.
- Current dataset infrastructure.
- Python research workflows.
- Existing tests and financial semantics.

### Develop When Needed

1. High-performance Lab Feature Engine.
2. Minimal feature-extension interface.
3. Feature correctness and replay testing.
4. Integration with Python/Jupyter.
5. Shared feature definitions where production compatibility is required.
6. Live-compatible feature implementations.
7. Model and algorithm promotion workflows.

### Defer

- General-purpose Lab component pipelines.
- Automatic conversion of research code into Live components.
- Universal research algorithm registration.
- Complex Lab scheduling frameworks.
- Broad abstractions for unknown future research methods.

**Implementation should follow demonstrated research requirements rather than hypothetical workflows.**

## 11. Architectural Decisions

1. Lab is a research environment, not a second static component pipeline engine.
2. Preserve existing historical infrastructure and orchestration.
3. Keep Python/Jupyter research flexible and unrestricted.
4. Develop a specialized high-performance Feature Engine when required.
5. Keep feature-processing infrastructure stable while allowing new feature implementations.
6. Use minimal feature-extension interfaces rather than the full production SDK.
7. Do not require every research algorithm to become a component.
8. Do not require every trained model to become a component.
9. Keep training and optimization algorithms in Lab.
10. Transfer only required validated results, models, and executable algorithms into Live.
11. Promote production-bound algorithms through Workspace and Workshop.
12. Share financial feature definitions and computational semantics where applicable.
13. Reuse implementations across Lab and Live when practical.
14. Validate equivalence when batch and streaming implementations differ.
15. Preserve temporal correctness and avoid research look-ahead bias.
16. Do not introduce a general-purpose Lab Pipeline Builder initially.
17. Maintain Workshop's primary focus on reusable components and static Live compilation.
18. Expand Lab infrastructure only when concrete requirements justify it.

---

## Final Architecture

~~~text
                           MARKETFORGE
                                |
                 +--------------+--------------+
                 |                             |
                 v                             v
                LAB                           LIVE
                 |                             ^
        +--------+--------+                    |
        |        |        |                    |
        v        v        v                    |
    Historical Feature  Research               |
    Processing Engine   Environment            |
        |        |        |                    |
        |        |        v                    |
        |        |     Jupyter                 |
        |        |     Training                |
        |        |     Backtesting             |
        |        |     Optimization            |
        |        |        |                    |
        +--------+--------+                    |
                 |                             |
                 v                             |
          Validated Results                    |
                 |                             |
        +--------+--------+                    |
        |                 |                    |
        v                 v                    |
    Model Artifacts   Algorithms               |
        |                 |                    |
        |                 v                    |
        |         Workspace Components         |
        |                 |                    |
        |                 v                    |
        |             Workshop                 |
        |             Validation               |
        |             Registration             |
        |             Compilation              |
        |                 |                    |
        +--------+--------+                    |
                 |                             |
                 v                             |
          Compiled Artifacts ------------------+
~~~

### Final Principle

**Lab discovers and evaluates algorithms through flexible research workflows and efficient computational infrastructure.**

**Workshop validates and compiles only the capabilities required for reusable or production execution.**

**Live executes the finalized algorithms and artifacts through specialized, statically compiled Rust pipelines.**

Keep research unrestricted, computational infrastructure efficient, and the production boundary explicit.

**Do not build architectural machinery until real requirements demonstrate that it is necessary.**
