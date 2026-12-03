# MarketForge — Optuna-Driven Live Execution Optimization

**Status:** Planned architectural capability  
**Scope:** Live runtime, networking, protocol implementations, and execution configuration.  
**Objective:** Automatically discover high-performance configurations through controlled benchmarking.

## 1. Concept

Optuna acts as an optimization controller that constructs, launches, benchmarks, and compares specialized MarketForge live instances.

Optimization operates entirely outside the live execution path.

## 2. Optimization Categories

| Category | Examples | Trial Execution |
|---|---|---|
| Runtime | Tokio scheduling, worker count, WebSocket buffers, TCP options | Reuse binary; change configuration |
| Compile-time | TLS provider, parser implementation, compiler flags, static components | Build specialized binary |
| Deployment | CPU affinity, scheduling policy, thread placement | Reconfigure instance environment |
| Architecture | Tokio vs Mio, buffering strategies, pipeline composition | Generate and compile implementation |

## 3. Workflow

    Optuna Study
         │
         ▼
    Generate Trial Parameters
         │
         ▼
    Validate Configuration
         │
         ▼
    MarketForge Builder
         │
         ├── Reuse Cached Binary
         └── Generate / Compile Binary
         │
         ▼
    Launch Isolated Instance
         │
         ▼
    Warm-up
         │
         ▼
    Execute Benchmark Workload
         │
         ▼
    Collect Performance Metrics
         │
         ▼
    Evaluate Objective
         │
         ▼
    Store Trial Results
         │
         ▼
    Optuna Selects Next Trial
         │
         ▼
    Validate Best Candidates
         │
         ▼
    Publish Optimized Execution Profile

## 4. Search Space

### Tokio
- Runtime flavor: `current_thread` / `multi_thread`.
- Worker count.
- Event polling interval.
- Global queue interval.
- I/O event batch limits.

### TCP
- `TCP_NODELAY`.
- Receive/send buffer capacities.
- Connection and buffering policies.

### TLS
- Cryptographic provider.
- Buffering strategy.
- Standard vs unbuffered processing.

### WebSocket
- Read/write buffer capacities.
- Flushing behavior.
- Compression settings where supported.
- Decoder implementation.

### Parsing
- Existing parser.
- Borrowed deserialization.
- SIMD JSON.
- Specialized native parser.

### Execution
- CPU affinity.
- Scheduling policy.
- Thread placement.
- Processing budgets.
- Buffer reuse strategies.

### Compilation
- Optimization profile.
- LTO.
- Codegen units.
- Target CPU.
- Profile-guided optimization.

Only expose compatible, implemented alternatives. Search spaces must respect component and deployment constraints.

## 5. Experimental Strategy

1. Establish baseline performance.
2. Select a representative live pipeline.
3. Generate candidate configurations through Optuna.
4. Compile only when necessary.
5. Cache binaries by build fingerprint.
6. Execute trials sequentially on controlled hardware.
7. Warm up before measurements.
8. Repeat measurements to reduce noise.
9. Reject incorrect or unstable configurations.
10. Validate promising candidates on unseen workloads.
11. Confirm results under real exchange connectivity.
12. Publish reproducible execution profiles.

## 6. Benchmark Modes

| Mode | Purpose |
|---|---|
| Deterministic replay | Computational latency and correctness |
| Socket simulation | Network readiness, TLS, WebSocket, scheduling |
| Live exchange | Real-world latency, stability, and recovery |

Live exchange trials cannot guarantee identical network conditions. Use controlled benchmarks for primary comparisons.

## 7. Optimization Objectives

**Primary:** Minimize p99/p99.9 processing latency.

**Secondary:**
- Minimize p50 latency.
- Maximize throughput.
- Reduce CPU consumption.
- Reduce allocations and memory usage.
- Minimize scheduling jitter.
- Preserve connection stability.

**Constraints:**
- Correct event processing and ordering.
- No unacceptable backlog.
- No protocol violations.
- No recovery regressions.
- Resource limits respected.

Support multi-objective optimization when performance metrics conflict.

## 8. Trial Provenance

Record for every trial:

- Trial ID and parameters.
- Component implementations and versions.
- Pipeline/build fingerprint.
- Compiler version and flags.
- Hardware and CPU topology.
- Kernel and network environment.
- Dataset and benchmark workload.
- Warm-up and measurement conditions.
- Latency distributions.
- Throughput and resource consumption.
- Correctness and stability results.

## 9. Integration

    MARKETFORGE LAB
          │
          ▼
    Optimization Toolkit (Optuna)
          │
          ▼
    Component Registry
          │
          ▼
    Pipeline Constructor / Optimizer
          │
          ▼
    MarketForge Builder
          │
          ▼
    Specialized Rust Executable
          │
          ▼
    Benchmark Runner
          │
          ▼
    Results / Execution Profiles
          │
          ▼
    MarketForge Runner

Optuna controls experimentation; Rust performs execution.

The Builder handles compilation and caching. The benchmark runner handles isolated execution and measurements.

## 10. Design Principles

- Optimize measured performance, not theoretical assumptions.
- Keep Optuna and Python outside production hot paths.
- Preserve static Rust composition.
- Separate runtime, compile-time, and deployment parameters.
- Avoid recompilation for runtime-only changes.
- Cache identical build artifacts.
- Benchmark configurations under equivalent conditions.
- Preserve correctness and reliability.
- Prefer reproducible performance over isolated best-case measurements.
- Permit hardware-specific optimized profiles.
- Do not require replacing existing Tokio infrastructure.

## 11. Implementation Order

1. Benchmark harness and instrumentation.
2. Single-instance Tokio configuration studies.
3. TCP/TLS/WebSocket parameter studies.
4. Optuna integration and automated trial execution.
5. Build caching and compile-time parameter optimization.
6. Alternative parser and protocol implementations.
7. CPU scheduling and memory optimization.
8. Automated execution-profile publication.
9. Integration with static pipeline Builder and remote Runner.

## Architectural Decision

**MarketForge Lab will include an Optuna-driven execution optimization toolkit capable of generating, compiling, launching, and benchmarking alternative live configurations.**

The system should optimize both numerical parameters and implementation choices through reproducible experiments.

The resulting validated configurations become reusable execution profiles for local or remote deployment.

**Goal:** Replace manual performance tuning and architectural guesswork with automated, evidence-based optimization of MarketForge's live execution infrastructure.
