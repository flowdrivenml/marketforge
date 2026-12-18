# MarketForge — Implementation Roadmap

## 1. Objective

Develop Workshop and the new Live concurrently through representative end-to-end integrations. Develop Forge, Lab and Linux deployment in parallel as their own prerequisites become available.

Live acts as the first practical consumer and validation environment for Workshop contracts, component implementations, compatibility resolution, static composition and performance.

Do not complete Workshop as an isolated framework before developing Live.

Preserve historical functionality and Shared infrastructure. Archive the Live prototype as reference material outside active builds. Consult its algorithms and tests only where the relevant component specification permits. Develop new Live independently as a consumer of reusable implementations in `workshop/components/`.

See [current acceptance and open dependencies](37-roadmap/ACCEPTANCE.md),
the [implementation journal](37-roadmap/RESULT.md) and
[review findings](37-roadmap/REVIEW.md). The task definitions and
milestone criteria below remain in force. A successful local rehearsal
does not satisfy a native, empirical or VM gate.

## 2. Architectural References

Resolve relevant architectural context automatically according to `.agents/skills/tasks/references/architecture.md`.

Primary design directories:

- `.agents/design/workshop/`
- `.agents/design/live/`

Subsystem READMEs provide documentation navigation.

Do not duplicate architectural specifications in task assignments. Reference applicable documents and sections.

## 3. Execution Model

Represent implementation dependencies as a directed acyclic graph (DAG).

- Execute independent tasks concurrently where beneficial.
- Establish shared contracts before delegating dependent implementations.
- Begin dependent tasks when their actual prerequisites are satisfied.
- Do not impose synchronization barriers between entire development stages.
- Coordinate shared interfaces, manifests, schemas and integration boundaries.
- Use isolated worktrees for concurrent modifications.
- Verify each track through its intended consumer. Exercise Workshop through representative Live compositions.
- Select specialized agents and verification mechanisms according to task requirements.

Task identifiers establish dependency relationships, not mandatory execution order.

Stages represent integration milestones rather than sequential execution barriers.

## 4. Implementation Tasks

### Stage A — Foundation

| ID | Task | Dependencies |
|---|---|---|
| A01 | Repository organization and preservation of existing functionality | None |
| A02 | Minimal SDK foundation and dependency boundaries | A01 |
| A03 | Minimal independent Live executable and integration environment | A02 |
| A04 | Exchange protocol and endpoint research | None |

Establish only the infrastructure required for subsequent concrete implementations.

Preserve canonical financial definitions and foundational infrastructure in `engine/src/shared/`.

### Stage B — Connectivity and Development Infrastructure

| ID | Task | Dependencies |
|---|---|---|
| B01 | WebSocket transport contracts and implementations | A02 |
| B02 | HTTP transport contracts and implementations | A02 |
| B03 | Exchange endpoint and feed definitions | A04 |
| B04 | Subscription protocols and connection-specific message classification | B01, B03 |
| B05 | Exchange-specific heartbeat and liveness mechanisms | B01, B03 |
| B06 | Native WebSocket and REST fixture acquisition | B02, B04 |
| B07 | SDK metadata and configuration declaration mechanisms | A02, B01 |
| B08 | Registry infrastructure and PostgreSQL integration | B07 |
| B09 | Shared Conformance infrastructure and evidence persistence | A02, B01 |
| B10 | Shared measurement primitives and Benchmarking infrastructure | A02, B01 |

Develop reusable SDK interfaces and verification cases alongside the first implementations.

Live validation:

- Establish actual exchange connectivity.
- Subscribe to representative market-data feeds.
- Maintain connection liveness.
- Capture authentic native messages independently of decoders.

### Stage C — Trade Processing and Initial Builder

| ID | Task | Dependencies |
|---|---|---|
| C01 | Numerical representation contracts and initial implementations | A02 |
| C02 | Native trade representations and decoding | B06, C01 |
| C03 | Trade normalization and representation compatibility | C02 |
| C04 | First end-to-end typed Live trade composition | A03, B04, B05, C03 |
| C05 | Initial Builder execution-plan representation and compatibility resolution | B07, B08, B09, C04 |
| C06 | Static Rust generation, compilation and artifact management | C05 |
| C07 | Trade and liquidation integrity policies | C03 |
| C08 | Historical trade acquisition, reconciliation and recovery | B02, C07 |

Live validation:

    Exchange
        → WebSocket transport
        → Subscription
        → Native decoding
        → Trade normalization
        → Typed consumer

Establish the first handwritten static composition before automating its construction through Builder.

Introduce additional representation and implementation alternatives where they validate substitutability or provide measurable benefits.

### Stage D — Market State and Financial Observations

| ID | Task | Dependencies |
|---|---|---|
| D01 | Depth semantics, representation and order book SDK contracts | C01, B03 |
| D02 | Native depth decoding and normalization | D01, B06 |
| D03 | Generic BTreeBook implementation | D01 |
| D04 | DenseBook implementation | D01 |
| D05 | SortedVecBook implementation | D01 |
| D06 | Shared order book conformance suites | D01, B09 |
| D07 | Shared order book benchmark workloads | D01, B10 |
| D08 | Depth integrity and synchronization policies | D02 |
| D09 | REST snapshot acquisition and depth recovery | B02, D03, D08 |
| D10 | Complete Live order book composition | D09, B04, B05 |
| D11 | Comparative order book verification and benchmarking | D03–D07 |
| D12 | Liquidation, BBO, ticker, funding, open interest and reference-price processing | B06, C01 |
| D13 | Builder market-state composition and representation specialization | C06, D10, D11 |

Develop order book implementations, conformance suites and benchmark workloads concurrently after establishing their shared contracts.

Verify financial equivalence before comparing performance.

Live validation:

- Establish synchronized order books.
- Process incremental updates and snapshots.
- Detect integrity violations.
- Recover following disconnection or invalidation.
- Substitute compatible storage implementations.
- Process additional financial observations.

### Stage E — Analytics, Persistence and Observability

| ID | Task | Dependencies |
|---|---|---|
| E01 | Multi-stream merge and ordering components | C04 |
| E02 | Financial conversion components and causal reference selection | C03 |
| E03 | Book traversal, auxiliary indexing and analytical components | D01, D03 |
| E04 | Independent [trade collector](../design/live/infrastructure/collector-implementation.md), atomic rolling Parquet, pinned replay and retention | C04, C07 |
| E05 | Depth Recorder and reconstruction metadata | D10, E04 |
| E06 | Optional operational measurement and observability components | B10, C04 |
| E07 | Alternative execution topologies and communication mechanisms | C06, C04 |
| E08 | Comparative end-to-end composition benchmarking | E07, D13 |

Reuse existing shared merge, conversion, persistence and measurement infrastructure where architecturally appropriate.

Keep recording and observability independently selectable.

Avoid introducing mandatory communication, synchronization or instrumentation overhead.

### Stage F — Bootstrap and Lifecycle

| ID | Task | Dependencies |
|---|---|---|
| F01 | Select historical coverage and consume committed segments through the E04 reader | E04 |
| F02 | Historical-to-Recorder reconciliation | F01 |
| F03 | Recorder-to-live reconciliation and buffered catch-up | F02, C08 |
| F04 | Depth bootstrap and reconstruction handover | F03, E05, D09 |
| F05 | Bootstrap-to-steady-state ownership transition | F03, C06 |
| F06 | Dependent analytical state initialization | F05, applicable analytics components |
| F07 | Complete lifecycle and recovery composition verification | F04–F06 |

Follow the [bootstrap lifecycle](../design/live/infrastructure/bootstrap-lifecycle.md). Prove both joins from feed evidence, bound catch-up and gate activation on valid state. Compare the applied trace with uninterrupted execution.

Develop initialization and steady-state execution as distinct specialized compositions.

Release temporary bootstrap resources after successful handover.

Verify that steady-state execution does not retain unnecessary bootstrap overhead.

### Stage G — Execution

| ID | Task | Dependencies |
|---|---|---|
| G01 | Authenticated execution connectivity and signing | A04, B01, B02 |
| G02 | Order, execution and account event contracts | A02, A04 |
| G03 | Order submission, modification and cancellation mechanisms | G01, G02 |
| G04 | Order lifecycle tracking and uncertain-outcome reconciliation | G03 |
| G05 | Bybit Testnet execution integration and acceptance | G04 |
| G06 | OKX Demo execution integration and acceptance — deferred | G04 |
| G07 | Generated execution composition and end-to-end verification per accepted venue | G04, C06, applicable venue integration |
| G08 | Hyperliquid Testnet connectivity, wallet signing, execution integration and acceptance | G04, B01, B02 |

Prioritize G05 and G08 independently.

Preserve G06 implementations and verification evidence. Defer further authenticated OKX integration until account availability is established.

G07 may proceed independently for each accepted venue. Unavailable credentials or Testnet funding for one venue must not block verification of another.

Follow [Hyperliquid Execution Integration](../design/live/execution/hyperliquid.md).

Restrict authenticated execution verification to explicitly authorized testing environments.

Do not use production execution or real funds.

### Robot engineering

Use the same decision logic for recorded and live inputs. Keep simulated execution local, with no route to real funds. The [public roadmap](../../ROADMAP.md) places robot engineering alongside research and optimization. Neither optimization nor deployment is a prerequisite for local simulation.

| ID | Task | Dependencies |
|---|---|---|
| RB01 | Compose decision components from declared observations and state. Produce typed intents and record input availability | A02, G02, C03 and applicable D10, E01–E03 inputs |
| RB02 | Replay recorded inputs through decisions and simulated fills, accounting for fees, latency and available liquidity without look-ahead | RB01, G02, existing historical replay and applicable reconstruction |
| RB03 | Apply robot risk controls before submission and on invalid state, exposure changes or uncertain outcomes. Verify refusal and stop behavior | RB01, G02, G04 for venue reconciliation |
| RB04 | Run paper trading on current market data with simulated execution. Verify recovery and risk controls without venue writes | RB02, RB03, C04, D10 where books are required |
| RB05 | Generate and validate a complete robot. Compare decisions, risk actions, orders and lifecycle traces across simulation and paper operation | RB04, C06, D13 for generated book inputs, G07 only for a separate Demo/Testnet execution path |

The [bounded spot simulator](../../workshop/components/execution/src/paper.rs)
and generated replay and loopback policies exercise one local decision
interface and deterministic fill model. General strategy interfaces,
venue-specific fidelity, risk limit ownership, persistence and restart
policy remain open.

### Stage H — Advanced Builder and Optimization

| ID | Task | Dependencies |
|---|---|---|
| H01 | Evidence-backed compatibility graph and global constraint resolution | C05, D13 |
| H02 | Advanced implementation and parameter selection | H01, D11 |
| H03 | Connection allocation and specialized dispatch generation | C06, B04 |
| H04 | Execution-topology selection and specialization | H02, E07 |
| H05 | Composition-level verification and evidence reuse | H01, C06 |
| H06 | Compiler profile evaluation and CPU specialization | C06, B10 |
| H07 | Profile-guided optimization | H06, E08 |
| H08 | Complete generated Live instance validation | Applicable preceding capabilities |

Introduce advanced mechanisms only where representative compositions establish their requirements.

Automated optimization remains optional. Builder must construct valid instances independently of optimization infrastructure.

The [Builder audit](36-builder-audit/README.md) covers the C05, C06 and D13
diagnostic constructors. M04 is met. M10 remains open.

| Scope | Verified boundary and remaining work |
|---|---|
| H01 | The supported trade, depth and paired-depth families enforce provider, consumer, provenance and aggregate resource constraints. Unverified optional guarantees remain visible. New constructors need their own admission and execution evidence. |
| H03 | Bitget partitions and explicit OKX spot feed requests exercise native connection eligibility and static dispatch. Public grouped and business individual trades require dedicated connections. Real-market eligibility remains deferred. |
| H05 | Exact composition suites reuse checked verdicts within the active session. Stored receipts support read-only inspection under [P1](34-builder-milestone-closure/APPROVALS.md). |
| H02 and H04 | Explicit alternatives, resource objectives and the scoped E08 selector are available. Broader selection and topology work awaits Spectra integration and personal architecture review. An additional matched choice and computational placement evidence remain necessary. |
| H06 and H07 | Portable controls, explicit CPU requirements and [synthetic LLVM profiling](../../workshop/builder/README.md#check-llvm-profile-generation-and-use-locally) are available. P3 timing, representative training, holdout provenance and independent measured validation require separate authorization. |
| H08 | Current trade and single-generation REST paths and the bounded P2 WebSocket pair have loopback coverage. Wider instance acceptance awaits Spectra integration and personal review. Any REST retry across generations needs a lifecycle contract. |

### Workspace and Lab

Follow [Workspace](../design/workspace/README.md), [templates](../design/workspace/TEMPLATES.md) and [Lab R01–R05](../design/lab/IMPLEMENTATION.md). Keep research projects separate from generated experiments.

| ID | Task | Dependencies |
|---|---|---|
| R01 | Local project UUIDs, discovery, validation, notebook creation and JupyterLab launch | Existing Forge paths and CLI |
| W01 | Built-in, user and project templates with preview and collision checks | R01 for notebook generation |
| R02 | Notebook API and exact dataset selection through MarketData | R01 |
| R03 | Explicit immutable result registration, provenance, artifacts and safe retries | R02 |
| R04 | Notebook-defined Optuna objectives, persistent studies and compatible resume | R02 and O01. Only trial registration requires R03. |
| R05 | Compare results, input compatibility and reproducibility | R03 |

Keep local projects and studies usable without PostgreSQL. Consume external research libraries through their public APIs and record their versions.

### Optimization and Python–Rust integration

Use the [optimization plan](../design/optimization/README.md) and [Python–Rust integration](../design/integration/python-rust.md). R04 and O01 share one Optuna implementation.

| ID | Task | Dependencies |
|---|---|---|
| O01 | Shared study storage, compatibility and continuation | None |
| O02 | Python objectives and isolated Rust workloads with structured reports | O01, representative workload |
| O03 | Controlled static Live trials with correctness checks and artifact reuse | O02, B10, C06 |
| O04 | Runtime and transport search | O03 |
| O05 | Component and compiler search | O03, applicable Builder capabilities |
| O06 | Linux host tuning | O03, controlled host |
| O07 | Remote benchmark trials | O03, verified remote runner |
| O08 | Advanced networking experiments | O03, supported host and network |
| O09 | Generate execution profiles and validate independently before explicit promotion | Applicable validated trials |

Add optional native bindings only where measurements justify them. Keep ordinary Live builds independent of Python, Optuna and the TUI.

### Linux deployment

Follow the [deployment plan](../design/deployment/remote-deployment-implementation.md). Use a deterministic fixture on a real Linux VM before deploying generated instances. Containers are optional for builds and tests.

| ID | Task | Dependencies |
|---|---|---|
| L01 | Target profiles, read-only SSH probe and `mf deploy <target> <instance> --plan` | Forge CLI |
| L02 | Repeatable enrollment, workstation packaging, verified SSH staging and immutable releases | L01 |
| L03 | Real systemd readiness, idempotent activation, interruption recovery and rollback on one VM | L02 |
| L04 | Require generated instances to signal runtime readiness after required connectivity and initialization. Validate that signal within the activation deadline before accepting deployment. Verify rollback and independent Live and collector lifecycles | L03, C06, E04 for collector, F05 for bootstrap-enabled Live |

### Interactive Forge workspace

Extend the existing [Textual workspace](../design/workspace/TUI.md) through shared services. Deliver each view when its owning capability is available.

| ID | Task | Dependencies |
|---|---|---|
| T01 | Isolate navigation and view registration while preserving existing interactions | Existing TUI |
| T02 | Local projects, notebooks and JupyterLab launch | T01, R01 |
| T03 | Data → Use in Research with exact registry, stream and interval scope. Preview the selected notebook template and prevent output collisions before creation | T02, R02, W01 notebook templates |
| T04 | Inspect results, persistent studies and comparisons incrementally | T02 plus the corresponding R03, R04 or R05 service |
| T05 | Workshop component inventory, validation and benchmark evidence | T01, B08–B10 as applicable |
| T06 | Inspect instance composition, compatibility, builds and lifecycle | T01, C05, C06 |
| T07 | Preview releases, deploy, inspect remote services and roll back | T01, L01–L03 as applicable |

Apply TUI sections 6–15 throughout T01–T07. Test keyboard and mouse navigation, state restoration, comparisons, stale queries and responsive monitoring.

Extend Runs alongside each producer. Preserve Owned, Retained and Indexed views. Link attempts, logs, artifacts and recovery actions by identity. Distinguish recorded status, liveness, readiness and ownership. Remote inspection is explicit. Emergency stop remains session-scoped.

## 5. Continuous Workstreams

| Subsystem | Development policy |
|---|---|
| SDK | Extend contracts through concrete implementation and consumer requirements. |
| Components | Develop independently selectable implementations. |
| Registry | Extend metadata and discovery mechanisms as implementations appear. |
| Conformance | Establish requirement-level correctness evidence continuously. |
| Benchmarking | Measure representative implementations and compositions. |
| Builder | Generalize construction mechanisms from working static compositions. |
| Live | Continuously exercise integrated Workshop capabilities. |

Conformance and benchmarking begin with the first components; their dedicated infrastructure tasks must not delay ordinary implementation verification.

## 6. Integration Milestones

| Milestone | Required outcome |
|---|---|
| M01 | Independent Live executable and initial SDK foundation. |
| M02 | Actual exchange connectivity and native message capture. |
| M03 | Correct end-to-end trade processing. |
| M04 | First Builder-generated executable. |
| M05 | Synchronized and recoverable live order books. |
| M06 | Verified interchangeable implementations and comparative performance evidence. |
| M07 | Financial analytics, Recorder and operational observability. |
| M08 | Historical-to-live bootstrap and specialized lifecycle transitions. |
| M09 | Verified Demo/Testnet execution. |
| M10 | Complete evidence-backed static composition and optimization capabilities. |
| M11 | Open a local project and reproduce a reviewed Data selection in JupyterLab. |
| M12 | Resume a study offline and explicitly register and compare selected results when connected. |
| M13 | Reproduce a static Live benchmark and independently validate a selected configuration. |
| M14 | Deploy a VM fixture, reject an incompatible release and recover from failed activation. |
| M15 | Inspect a build, deploy it and trace the release and its outcome through Runs. |

A future robot milestone requires reproducible decision traces and verified risk and lifecycle behavior through RB05.

## 7. Development Cycle

For each capability:

1. Resolve applicable architectural requirements.
2. Study existing implementations and authoritative specifications.
3. Establish or extend SDK contracts where applicable.
4. Acquire applicable fixtures and independently established expected results.
5. Implement representative components.
6. Verify contractual correctness.
7. Integrate with the intended consumer.
8. Measure applicable performance characteristics.
9. Introduce alternatives where justified.
10. Extend Registry and Builder integration as required.

Avoid developing generalized infrastructure without representative consumers.

## 8. Task Management

Use the `tasks` skill for planning, execution, review and revision.

Generate individual executable assignments from this roadmap when authorized.

Each assignment must establish:

- Objective and authorized scope.
- Applicable architectural references.
- Actual dependencies.
- Implementation requirements.
- Acceptance criteria.
- Relevant verification.
- Applicable skills selected under `AGENTS.md` §4 and any user overrides.
- Required integration boundaries.

Reassess dependencies against actual repository state before execution.

Unresolved architectural decisions remain TBD until required by concrete implementation.

This roadmap defines development direction and dependency relationships. It does not independently authorize implementation.

## Fundamental Principle

Develop Workshop through Live, validate abstractions through concrete implementations, introduce alternatives through evidence, and generalize only where demonstrated requirements justify it.
