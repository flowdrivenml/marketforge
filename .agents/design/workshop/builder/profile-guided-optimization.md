# MarketForge — Profile-Guided Optimization (PGO)

**Status:** Experimental generated shared-trio infrastructure. Representative training and timing are deferred.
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

## 10. Readiness for a generated trade trial

The [portable control](compiler-tuning.md#3-shared-trio-portable-controls)
supplies an ordinary release comparator for a fixed Bitget SBE trio.
The following prerequisites apply to a future trial on this subject.

| Prerequisite | Evidence available or still required |
|---|---|
| Baseline and behavioral oracle | C06 recipe, compiler, graph, executable and assessment identities; C04 controls check reverse confirmation and allowance exhaustion at the actual invocation settings. |
| Representative training population | Missing. Identify historical source, venue and symbol coverage, burst and event mix, acquisition provenance, and concrete replay through the generated components under study. |
| Independent evaluation population | Missing. Pin training and held-out event identities, boundaries and hashes; demonstrate disjoint observations before training. |
| Profile compatibility | The [generated shared-trio control](../../../../workshop/builder/pgo.py) binds the release recipe, exact rustc and LLVM versions, merge tool digest, target flags, instrumented executable, raw-profile set, merged profile digest and consuming identity. |
| Correctness and metric | Apply the same behavioral controls to baseline and candidate and compare financial outputs on holdout. Select an objective, host, acceptance threshold and run budget with user approval. |
| Resource authorization | Synthetic correctness exercises the real LLVM pipeline. Representative training, capture and timing remain deferred. Ordinary construction remains independent of this work. |

The [processing-counter evaluator](../../../../workshop/benchmarking/composition/compiler_study.py)
requires a separately pinned comparison before launch. It verifies the
plan assessment, training and holdout identities, existing release and
checked builds, profile set, merge tool and driver. Admission repeats
the correctness controls and holdout using those retained files.
Missing inputs stop the trial without compilation or training.
The independent audit checks the
control and trial digests, behavior, absolute session order and aggregate
C04 processing counters. These counters cover a session and cannot
establish per-event tails or the other metrics in §7. Campaign execution
and any promotion decision remain deferred.

E08's instrumented financial sink measures another workload. Neither
its synthetic comparisons nor the loopback C04 scripts establish
representative PGO training or held-out gains.
