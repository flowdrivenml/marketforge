# MarketForge — Static Pipeline Execution Planning & Thread Optimization

**Status:** Architectural decision — High Priority
**Scope:** Component SDK, Pipeline Builder, Execution Planner, Static Code Generator, Optuna.
**Objective:** Generate and optimize alternative execution topologies from the same component graph without sacrificing static dispatch, correctness, or extensibility.

## 1. Core Principle

**Component composition and execution topology are independent decisions.**

- **Component Graph:** Defines what executes and how components depend on each other.
- **Execution Plan:** Defines where, when, and on which threads components execute.
- **Code Generator:** Produces statically specialized Rust implementations of the selected plan.
- **Optuna:** Benchmarks valid execution plans and identifies optimal configurations.

Component boundaries must not automatically introduce thread boundaries.

Prefer same-thread direct calls by default. Introduce concurrency only when justified by workload requirements or measured performance.

## 2. Logical Graph vs Execution Topology

One logical component graph:

    Parser → OrderBook → Features → ML Model → Strategy

Can produce multiple execution topologies.

### Plan A — Single Thread

    Thread 0
       ├── Parser
       ├── OrderBook
       ├── Features
       ├── ML Model
       └── Strategy

- Direct function calls.
- No inter-component queues.
- No cross-thread synchronization.
- Maximum opportunity for cache locality and compiler optimization.
- Expensive components can block subsequent processing.

### Plan B — Two Threads

    Thread 0                    Thread 1
       ├── Parser                  │
       ├── OrderBook               │
       ├── Features                │
       └── Bounded Queue ─────────►├── ML Model
                                   └── Strategy

- Market-data processing continues during inference.
- Introduces queue and synchronization overhead.
- Requires explicit prediction freshness and backpressure policies.

### Plan C — Three Threads

    Thread 0          Thread 1           Thread 2
       │                 │                  │
       ├── Parser        │                  │
       └── Queue ───────►├── OrderBook       │
                         ├── Features       │
                         └── Queue ────────►├── ML Model
                                            └── Strategy

- More concurrency opportunities.
- Additional communication and cache-coherence costs.
- Potentially higher throughput but worse event-to-decision latency.

All plans use the same underlying component implementations.

## 3. Component SDK Requirements

Components must declare sufficient execution constraints for safe composition.

| Contract | Purpose |
|---|---|
| Input/output types | Validate data compatibility |
| Event triggers | Define when processing occurs |
| Ordering requirements | Preserve dependent event sequences |
| State ownership | Identify mutable and persistent state |
| Thread safety | Determine legal worker placement |
| Blocking behavior | Identify potentially expensive operations |
| Input freshness | Define acceptable age of consumed data |
| Backpressure | Define behavior under processing overload |
| Memory requirements | Plan buffers and communication capacity |
| Lifecycle | Initialize, reset, recover, and shut down safely |

### Design Rules

- Components must not assume a dedicated thread.
- Components should remain independent of Tokio where practical.
- Synchronous components should expose ordinary Rust interfaces.
- Persistent state must have explicit ownership.
- Cross-thread execution must satisfy Rust `Send`/`Sync` requirements where applicable.
- Shared mutable state requires an explicit synchronization or ownership strategy.
- Expensive computations must declare scheduling constraints.
- Thread placement must not silently change algorithm semantics.

## 4. Execution Planner

The Execution Planner converts a validated logical graph into an executable topology.

### Responsibilities

1. Resolve component dependencies.
2. Establish valid event ordering.
3. Identify stateful execution constraints.
4. Determine legal worker groupings.
5. Assign components to workers.
6. Insert communication boundaries where required.
7. Select queue and buffering policies.
8. Validate backpressure and freshness semantics.
9. Produce an execution plan for static code generation.

### Architecture

    Component Registry
            |
            v
    Validated Component Graph
            |
            v
    Execution Constraints
            |
            v
    Execution Planner
            |
            +── Single-Thread Plan
            +── Two-Thread Plan
            +── Multi-Worker Plan
            |
            v
    Validated Execution Plan
            |
            v
    Static Rust Code Generator
            |
            v
    Specialized Live Executable

The planner must reject invalid topologies rather than generate unsafe or semantically incorrect pipelines.

## 5. Static Code Generation

The generator transforms worker groupings into concrete Rust implementations.

### Within a Worker

- Concrete component types.
- Static dispatch.
- Direct method calls.
- Borrowed data where possible.
- No runtime graph traversal.
- No mandatory serialization or message queues.

### Between Workers

- Explicit bounded communication.
- Defined ownership transfers.
- Ordering guarantees.
- Backpressure and overflow policies.
- Timestamp and freshness propagation.

**Static compilation does not imply single-threaded execution.**

Multiple workers can execute statically specialized pipelines independently.

## 6. Optuna Execution Topology Optimization

Thread count and component placement become optimization parameters.

### Candidate Parameters

| Parameter | Examples |
|---|---|
| Worker count | 1, 2, 3, 4 |
| Component grouping | Parser + Book + Features |
| Network placement | Inline / Dedicated worker |
| Inference placement | Inline / Dedicated worker |
| Queue capacity | 256, 512, 1024 |
| Queue implementation | Supported bounded alternatives |
| CPU affinity | Worker-to-CPU assignment |
| Scheduling priority | Supported Linux policies |
| Processing budget | Maximum work per scheduling iteration |

Only valid combinations generated or approved by the Execution Planner may enter the search space.

### Optimization Workflow

    Optuna
       |
       v
    Select Execution Parameters
       |
       v
    Validate Execution Topology
       |
       v
    Generate Static Rust Pipeline
       |
       v
    Compile / Reuse Cached Binary
       |
       v
    Execute Benchmark
       |
       v
    Collect Performance Metrics
       |
       v
    Evaluate Objective
       |
       v
    Next Trial
       |
       v
    Validate Best Execution Plan
       |
       v
    Publish Optimized Profile

Changing worker topology may require recompilation.

CPU affinity and other host-level settings can generally be changed without rebuilding.

## 7. Optimization Objectives

**Primary objective:** Minimize end-to-end event-to-decision p99/p99.9 latency.

Also measure:

- Network-read-to-event latency.
- Event-to-feature latency.
- Feature-to-prediction latency.
- Event-to-decision latency.
- Throughput.
- CPU utilization.
- Context switches.
- Cross-thread communication overhead.
- Queue depth and backlog.
- Cache misses.
- Prediction age and deadline misses.
- Memory usage.

### Constraints

- Correct event ordering.
- Equivalent intended computational semantics.
- No unacceptable backlog.
- No silent loss of critical events.
- Valid state ownership.
- Correct recovery behavior.
- Acceptable prediction freshness.
- Resource limits respected.

A topology improving ingress latency but significantly worsening decision latency must not automatically be considered superior.

## 8. Benchmarking Requirements

- Use identical representative workloads.
- Compare generated pipelines against equivalent manually wired implementations.
- Benchmark single-thread execution as the baseline.
- Include sustained traffic and burst scenarios.
- Repeat trials under controlled conditions.
- Separate computational latency from scheduling delays.
- Validate correctness independently of performance.
- Record hardware, compiler configuration, topology, and workload.
- Test promising configurations against held-out data.

Different scheduling policies may change observable timing behavior. Semantic equivalence must be demonstrated, not assumed.

## 9. Integration Responsibilities

| System | Responsibility |
|---|---|
| Component SDK | Execution contracts and constraints |
| Registry | Component capabilities and implementations |
| Graph Validator | Logical compatibility and dependencies |
| Pipeline IR | Validated computational graph |
| Execution Planner | Worker grouping and scheduling topology |
| Code Generator | Concrete Rust execution wiring |
| Builder | Compilation, caching, artifact provenance |
| Optuna Toolkit | Experimental topology optimization |
| Runner | CPU affinity and host scheduling configuration |

The computational graph must remain independent of hardware-specific placement settings.

## 10. Implementation Order

1. Define component execution contracts.
2. Implement synchronous single-thread static composition.
3. Validate generated code against hand-written pipelines.
4. Establish event ordering and ownership rules.
5. Introduce explicit worker groups.
6. Add bounded cross-worker communication.
7. Implement execution topology validation.
8. Generate alternative static execution plans.
9. Integrate topology selection into Optuna.
10. Benchmark, validate, and publish optimized configurations.

## 11. Architectural Decisions

- One component graph may produce multiple execution plans.
- Components do not own scheduling decisions.
- Same-thread direct execution is the default.
- Thread boundaries are explicit optimization decisions.
- The Execution Planner determines valid worker groupings.
- The Code Generator produces statically specialized implementations.
- Optuna searches valid execution topologies empirically.
- Parallelism must preserve correctness and required event semantics.
- CPU placement remains separate from logical component composition.
- Performance is evaluated end-to-end, not by thread count alone.
- Complex concurrency is introduced only when justified.

## Central Goal

**MarketForge should separate what a pipeline computes from how it executes.**

The Component SDK defines reusable computation.

The Execution Planner determines valid execution topologies.

The Builder generates optimized Rust executables.

Optuna identifies which topology performs best for a specific workload and hardware environment.

**Result:** Flexible component development with statically compiled, empirically optimized live execution.
