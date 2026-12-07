# MarketForge — Profile-Guided Optimization (PGO)

**Status:** Planned
**Difficulty:** 4/10
**Scope:** Statically compiled live instances only.
**Objective:** Optimize generated machine code using actual execution behavior.

## 1. Concept

PGO allows LLVM to optimize a Rust executable based on how its code behaves under representative workloads.

Instead of relying exclusively on compiler heuristics, LLVM receives execution statistics collected from an instrumented version of the application.

**PGO optimizes machine code, not trading algorithms or model predictions.**

## 2. Workflow

    Static Live Pipeline
            |
            v
    Compile with PGO Instrumentation
            |
            v
    Instrumented Executable
            |
            v
    Replay Representative Market Data
            |
            v
    Collect Execution Profiles (.profraw)
            |
            v
    Merge Profiles (.profdata)
            |
            v
    Recompile Same Rust Source with PGO
            |
            v
    PGO-Optimized Executable
            |
            v
    Benchmark Against Normal Release
            |
            v
    Validate / Package / Deploy

The final executable contains no PGO recording instrumentation.

## 3. What Gets Collected?

The instrumented executable records execution behavior, including:

- Function execution frequencies.
- Branch execution frequencies.
- Frequently executed code paths.
- Observed indirect-call targets where supported.

Example:

    process_book()      9,000,000 executions
    process_trade()       900,000 executions
    process_heartbeat()    10,000 executions

    Branch A:
        True:  95%
        False:  5%

LLVM uses this information during recompilation.

Market data, feature values, and trading predictions are not the profiling information supplied to LLVM.

## 4. What LLVM Optimizes

| Optimization | Purpose |
|---|---|
| Branch optimization | Favor frequently executed paths |
| Function inlining | Improve call-site optimization decisions |
| Code layout | Improve instruction-cache locality |
| Hot/cold separation | Separate frequently and rarely executed paths |
| Indirect-call promotion | Specialize suitable frequently observed targets |

Actual improvements depend on workload characteristics and compiler optimization opportunities.

## 5. MarketForge Integration

Each statically compiled live pipeline can optionally undergo PGO.

    MarketForge Builder
           |
           v
    Generated Static Rust Pipeline
           |
           v
    Standard Release Build
           |
           v
    Optional PGO Training
           |
           v
    PGO Release Build
           |
           v
    Independent Performance Validation
           |
           v
    Best Verified Deployment Artifact

### Builder Responsibilities

- Automate instrumented compilation.
- Run representative replay workloads.
- Collect and merge LLVM profiles.
- Recompile with profile guidance.
- Benchmark normal and PGO builds.
- Cache compatible profiling artifacts.
- Record compiler, source, workload, and profile hashes.

## 6. Implementation Difficulties

1. **Representative workloads:** Cover relevant exchanges, instruments, event distributions, and bursts.
2. **Profile compatibility:** Profiles must correspond to compatible source code, compiler versions, and build configurations.
3. **Build orchestration:** Manage two compilation stages, replay execution, profile collection, and merging.
4. **Validation:** Compare against normal release builds using held-out market-data traces.
5. **Optimization regressions:** PGO may provide no improvement or occasionally reduce performance.

If networking code should also benefit from PGO, the profiling workload must exercise the actual TCP/TLS/WebSocket paths rather than only injecting already-decoded events.

## 7. Performance Verification

Compare PGO and non-PGO executables using identical held-out workloads.

**Metrics:**
- p50 / p99 / p99.9 processing latency.
- Maximum sustainable throughput.
- CPU cycles per event.
- Instruction-cache misses.
- Binary size.
- Compilation cost.
- Execution correctness.

Retain the PGO build only when improvements are reproducible.

## 8. Relationship to Optuna

- **Optuna:** Searches execution configurations and component implementations.
- **PGO:** Optimizes machine code for an already selected executable.

Recommended sequence:

    Optuna Configuration Optimization
                |
                v
       Select Best Configuration
                |
                v
          Static Compilation
                |
                v
            PGO Training
                |
                v
       Independent Benchmarking
                |
                v
          Deployment Artifact

PGO can become an optional final optimization pass rather than requiring full profiling for every Optuna trial.

## 9. Architectural Decision

- Apply PGO exclusively to generated static live executables.
- Reuse MarketForge historical datasets as representative profiling inputs.
- Execute the actual live component implementations during profiling.
- Keep LLVM profiling outside production execution.
- Preserve profiling provenance for reproducibility.
- Always validate improvements against ordinary release builds.
- Integrate PGO into MarketForge Builder as an optional compilation stage.

**Goal:** Automatically produce machine code optimized for the observed execution patterns of each MarketForge live pipeline.

## Reference

[Rust Profile-Guided Optimization](https://doc.rust-lang.org/rustc/profile-guided-optimization.html)
