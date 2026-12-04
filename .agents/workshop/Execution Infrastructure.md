# MarketForge — Execution Infrastructure

**Status:** Architectural considerations — Previously discussed  
**Scope:** Live Runtime, Memory Management, Concurrency, Boundary Adapters, Observability, and Pipeline Lifecycle.

## 1. Purpose

Execution Infrastructure defines the minimal runtime mechanisms and constraints required by statically compiled Live pipelines.

Most of these concerns have already been addressed through the SDK, component contracts, and Builder architecture.

**This section consolidates existing decisions rather than introducing new subsystems.**

### Core Principle

Components declare requirements and own their internal resources. The Builder resolves execution arrangements and generates the necessary coordination. The compiled executable includes only the infrastructure required by its selected configuration.

Avoid creating general-purpose runtime frameworks for functionality already handled by Rust, component implementations, or existing infrastructure.

## 2. Responsibilities

| Area | Responsibility | Primary Owner |
|---|---|---|
| **Runtime** | Minimal execution and I/O infrastructure | Compiled Live |
| **Memory Management** | Allocation, reuse, layout, and locality | Components / SDK contracts |
| **Concurrency** | Threads, workers, synchronization, communication | Builder / execution contracts |
| **Boundary Adapters** | Optional IPC and external runtime integration | Selected components |
| **Observability** | Metrics, tracing, health, and diagnostics | Optional runtime infrastructure |
| **Pipeline Lifecycle** | Initialization, readiness, recovery, shutdown | Components / generated coordination |

These responsibilities do not require six independent frameworks.

## 3. Runtime

Live uses a minimal Rust execution environment.

~~~text
Network I/O
     |
     v
Incoming Message
     |
     v
Generated Static Pipeline
     |
     v
Parser → Book → Features → Strategy
~~~

### Principles

- Prefer Tokio for initial asynchronous I/O.
- Keep synchronous computation directly connected where practical.
- Use concrete Rust types and static dispatch.
- Avoid mandatory runtime graph interpretation.
- Avoid generic component schedulers.
- Avoid unnecessary intermediate queues and allocations.
- Include only infrastructure required by the selected components.
- Preserve the option to benchmark alternative I/O backends later.

The runtime provides execution mechanisms, not component algorithms.

## 4. Memory Management

Memory requirements belong primarily to component contracts and implementations.

Components control:

- State ownership.
- Buffer allocation and reuse.
- Scratch memory.
- Data structures and layouts.
- Preallocation.
- Memory bounds.
- Cache locality.
- Incremental state updates.

The Builder validates ownership and transfer requirements.

### Principles

- Prefer borrowed views for compatible same-thread consumers.
- Reuse buffers where beneficial.
- Minimize unnecessary heap allocations.
- Avoid full-state copying when incremental observations suffice.
- Preserve explicit mutable-state ownership.
- Introduce shared allocators or memory utilities only when justified.
- Do not require a universal memory manager.

Memory optimization remains implementation-specific and benchmark-driven.

## 5. Concurrency

Concurrency requirements are declared through component execution contracts.

The Builder selects compatible execution arrangements.

### Supported Approaches

~~~text
A. Same-Thread Execution

Parser → Order Book → Feature → Strategy


B. Explicit Worker Boundary

Parser → Order Book ── Bounded Queue ──► Feature
~~~

### Principles

- Default to direct same-thread execution.
- Preserve component ordering and state ownership.
- Use dedicated workers only when justified.
- Introduce bounded queues at explicit boundaries.
- Validate cross-thread data ownership.
- Define backpressure behavior.
- Avoid unnecessary locking and synchronization.
- Preserve financial and temporal semantics across execution plans.

CPU affinity, worker counts, and other deployment-specific optimizations belong to execution planning and host configuration.

Automatic resource allocation is deferred.

## 6. Boundary Adapters

Boundary adapters provide optional communication with external processes or runtimes.

Examples:

- Unix sockets.
- External Python inference.
- Independent Rust processes.
- Specialized inference services.
- Other explicitly required IPC mechanisms.

~~~text
Rust Features
     |
     v
Boundary Adapter
     |
     v
External Runtime
     |
     v
Result
~~~

### Principles

- Model adapters as optional components or infrastructure implementations.
- Include them only when selected.
- Prefer in-process Rust execution where practical.
- Make serialization and ownership boundaries explicit.
- Account for latency, failure, and data validity.
- Validate semantic compatibility across boundaries.
- Avoid mandatory IPC between ordinary components.

No universal communication framework is required initially.

## 7. Observability

Observability supports development, benchmarking, diagnostics, and operational monitoring.

Instrumentation should be configurable through compile-time features and build profiles where appropriate.

| Profile | Intended Behavior |
|---|---|
| **Development** | Detailed logs, tracing, and diagnostics |
| **Benchmark** | Selected latency and resource measurements |
| **Production** | Essential health, errors, and operational metrics |
| **Minimal Latency** | Minimal instrumentation without removing required safety mechanisms |

### Potential Measurements

- Component and end-to-end processing latency.
- Throughput.
- Error counters.
- Connection health.
- Synchronization status.
- CPU and memory consumption.
- Queue utilization.
- Recovery events.

### Principles

- Avoid unnecessary hot-path instrumentation.
- Prefer compile-time elimination of disabled diagnostics.
- Keep measurements nonblocking where practical.
- Support targeted benchmarking and profiling.
- Preserve essential failure detection and operational safety.
- Introduce observability mechanisms only when required.

Observability profiles must not disable financial correctness checks or necessary execution safeguards.

## 8. Pipeline Lifecycle

Pipeline lifecycle coordinates component initialization, readiness, invalidation, recovery, and shutdown.

The SDK defines lifecycle capabilities.

Component implementations own their internal transitions and recovery algorithms.

The Builder generates the required coordination.

~~~text
START
  |
  v
Initialize Components
  |
  v
Establish Required State
  |
  v
READY
  |
  v
PROCESS EVENTS
  |
  +── Failure ──► Invalidate Dependencies
  |                       |
  |                       v
  |                    Recover
  |                       |
  +◄──────────────────────+
  |
  v
SHUTDOWN
~~~

### Responsibility Separation

| Responsibility | Owner |
|---|---|
| Internal initialization and recovery | Component |
| Readiness and validity requirements | SDK contracts |
| Dependency coordination | Generated pipeline |
| Process startup and termination | Forge / deployment infrastructure |
| Crash restart | Existing process supervisor |
| Remote deployment | Forge orchestration |

### Principles

- Reuse existing lifecycle contracts.
- Propagate invalidation through affected dependencies.
- Preserve readiness requirements.
- Avoid unnecessary global pipeline resets.
- Keep recovery logic outside the normal hot path where practical.
- Avoid introducing a universal lifecycle manager.
- Use existing process supervision mechanisms.

## 9. Compiled Live Structure

~~~text
                    COMPILED LIVE
                         |
             +-----------+-----------+
             |                       |
             v                       v
      GENERATED PIPELINE       RUNTIME SUPPORT
             |                       |
             |                  Network I/O
             |                  Optional Workers
             |                  Optional Adapters
             |                  Observability
             |                  Process Signals
             |
             v
         COMPONENTS
             |
        Internal State
        Memory Ownership
        Algorithms
        Recovery Logic
~~~

Runtime support may be distributed across selected component implementations and shared infrastructure.

A centralized runtime framework is not required.

## 10. Design Constraints

1. Keep runtime infrastructure minimal.
2. Reuse SDK contracts and Builder decisions.
3. Do not duplicate existing execution or lifecycle abstractions.
4. Components own their algorithms, memory, and internal state.
5. The Builder resolves physical execution requirements.
6. Prefer direct synchronous Rust execution.
7. Introduce concurrency only when justified.
8. Keep boundary adapters optional.
9. Make ownership and synchronization explicit.
10. Support compile-time observability configuration.
11. Preserve essential correctness and safety mechanisms.
12. Keep Workshop and Registry outside production execution.
13. Reuse Forge and existing process supervision.
14. Avoid generic schedulers, global memory managers, and mandatory IPC.
15. Expand infrastructure only when actual implementations require it.

## 11. Implementation Strategy

**No separate implementation phase is required for Execution Infrastructure.**

These concerns are addressed incrementally while implementing components and compiling pipelines.

| Requirement | Introduced When |
|---|---|
| Minimal runtime | First compiled Live pipeline |
| Buffer reuse | Component implementation requires it |
| Memory utilities | Repeated concrete requirements emerge |
| Worker boundaries | Performance or blocking requirements justify them |
| Boundary adapters | External integration is required |
| Observability | Development, benchmarking, or operational requirements demand it |
| Lifecycle coordination | Stateful components require readiness or recovery |

Avoid implementing infrastructure without a concrete consumer.

---

## Final Architectural Decisions

Execution Infrastructure is primarily a collection of **existing component requirements, Builder responsibilities, and minimal runtime mechanisms**.

- **SDK:** Declares requirements and capabilities.
- **Components:** Implement algorithms and manage internal resources.
- **Builder:** Resolves execution arrangements and generates coordination.
- **Live:** Executes statically connected Rust components.
- **Forge:** Handles deployment and process management.

**Final principle:** Minimize runtime infrastructure without removing functionality required for correctness, recovery, or operational safety.

These are established architectural considerations, not new independent subsystems. Implementation details will be refined on demand as real components and performance measurements reveal concrete requirements.
