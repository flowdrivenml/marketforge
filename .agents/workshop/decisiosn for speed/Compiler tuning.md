# MarketForge — Rust Compiler Optimization

**Status:** Planned — High Priority
**Difficulty:** 2/10
**Scope:** Static live pipeline compilation and CPU-specific optimization.
**Objective:** Maximize generated machine-code performance through LLVM and Rust compiler configuration.

## 1. Optimization Opportunities

| # | Optimization | Mechanism | Difficulty |
|---|---|---|---|
| 1 | `opt-level=3` | Aggressive LLVM optimization | 1/10 |
| 2 | `lto="thin"` | Cross-crate optimization with lower build cost | 2/10 |
| 3 | `lto="fat"` | More comprehensive cross-crate optimization | 2/10 |
| 4 | `codegen-units=1` | Improve optimization opportunities by reducing compilation partitions | 2/10 |
| 5 | `target-cpu=native` | Generate CPU-specific instructions | 2/10 |
| 6 | Explicit `target-cpu` | Optimize for a selected deployment CPU | 3/10 |
| 7 | `panic="abort"` | Remove panic-unwinding machinery where acceptable | 3/10 |
| 8 | Profile-guided optimization (PGO) | Optimize using representative execution profiles | 5/10 |

**Note:** `opt-level=3` is already Cargo's release default. Higher optimization settings do not guarantee faster execution.

## 2. Initial Compiler Profile

Add a dedicated profile to the workspace root `Cargo.toml`:

    [profile.live-optimized]
    inherits = "release"
    opt-level = 3
    lto = "fat"
    codegen-units = 1
    incremental = false

Build:

    cargo build --profile live-optimized

Optional local CPU specialization:

    RUSTFLAGS="-C target-cpu=native" cargo build --profile live-optimized

`target-cpu=native` targets the build machine, not necessarily the deployment server.

For remote deployments, select an explicit CPU target compatible with the destination hardware.

## 3. Implementation Challenges

### Compilation Cost
- Fat LTO increases linking time and memory consumption.
- One codegen unit reduces compilation parallelism.
- Large component graphs may significantly increase build times.
- Different compiler flags may invalidate cached build artifacts.

### CPU Compatibility
- CPU-specific instructions may be unsupported on another server.
- Detect target CPU architecture and instruction-set capabilities.
- Produce separate artifacts for incompatible deployment targets.
- Validate executable compatibility before deployment.

### Reproducibility
- Record Rust toolchain and LLVM version.
- Record compiler flags, dependencies, and source revision.
- Fingerprint optimization profiles and target CPU.
- Cache binaries using complete build configuration identifiers.

### Correctness
- Preserve numerical behavior and application invariants.
- Test optimized binaries independently.
- Evaluate floating-point reproducibility where relevant.
- Do not disable overflow checks or introduce unsafe arithmetic solely for performance.
- Use `panic="abort"` only when compatible with recovery and shutdown requirements.

### Performance Validation
- More aggressive optimization can worsen instruction-cache locality.
- Larger binaries may perform worse.
- Thin LTO can outperform fat LTO on some workloads.
- CPU-specific compilation may provide negligible gains for certain algorithms.
- Validate with real measurements.

## 4. Benchmark Matrix

| Profile | LTO | Codegen Units | CPU Target |
|---|---|---|---|
| Baseline | Cargo release default | 16 | Generic |
| Thin LTO | Thin | 16 | Generic |
| Fat LTO | Fat | 1 | Generic |
| CPU Optimized | Fat | 1 | Target CPU |
| Experimental | Optuna-selected | Optuna-selected | Target CPU |

Benchmark:
- Event-processing throughput.
- p50/p99/p99.9 processing latency.
- CPU cycles per event.
- Instruction count.
- Cache misses.
- Binary size.
- Compilation time.
- Peak compilation memory.

Use identical replay workloads, repeated measurements, controlled CPU conditions, and release-equivalent builds.

## 5. MarketForge Integration

    Component Registry
          ↓
    Validated Pipeline Graph
          ↓
    Static Rust Code Generator
          ↓
    Compiler Optimization Profile
          ↓
    Target CPU Selection
          ↓
    Cargo / rustc / LLVM
          ↓
    Optimized Executable
          ↓
    Performance Verification
          ↓
    Immutable Deployment Artifact

### Builder Responsibilities

- Maintain predefined compiler profiles.
- Detect deployment-target capabilities.
- Select compatible CPU optimization flags.
- Generate reproducible build configurations.
- Cache compiled artifacts.
- Track compiler settings and provenance.
- Benchmark optimized executables.
- Reject incompatible deployment targets.

### Optuna Integration

Compiler settings become compile-time optimization parameters.

For each trial:

1. Select compiler configuration.
2. Reuse an existing binary or compile a new one.
3. Execute an identical benchmark workload.
4. Collect performance metrics.
5. Compare against baseline.
6. Validate promising configurations.
7. Save the best verified build profile.

Compile-time trials are more expensive than runtime tuning trials; cache identical builds and prioritize promising configurations.

## 6. Implementation Order

1. Establish default release-build performance baseline.
2. Benchmark Thin LTO.
3. Benchmark Fat LTO with one codegen unit.
4. Benchmark target-specific CPU optimization.
5. Compare binary size, build time, and runtime performance.
6. Integrate profiles into MarketForge Builder.
7. Add compiler configurations to Optuna studies.
8. Investigate PGO as a separate advanced optimization.

## 7. Architectural Decision

- Preserve Rust generics and statically dispatched component interfaces.
- Generate concrete component composition at build time.
- Optimize the resulting executable through LLVM.
- Use target-specific builds when beneficial.
- Keep compiler optimization outside the live runtime.
- Benchmark configurations rather than assuming maximum optimization flags are fastest.
- Preserve reproducibility and CPU compatibility across deployment targets.

**Goal:** Automatically produce CPU-optimized, statically compiled Rust live executables without introducing additional runtime abstraction overhead.

## References

- [Cargo Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Rust Compiler Codegen Options](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [Rust Target CPU Configuration](https://doc.rust-lang.org/rustc/codegen-options/index.html#target-cpu)
- [Rust Link-Time Optimization](https://doc.rust-lang.org/rustc/codegen-options/index.html#lto)
- [Rust Profile-Guided Optimization](https://doc.rust-lang.org/rustc/profile-guided-optimization.html)
