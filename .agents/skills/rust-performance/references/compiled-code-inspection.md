# Compiled-Code Inspection

## 1. Objective

Verify that performance-sensitive Rust implementations compile into efficient machine code and that development-time abstractions do not introduce unnecessary execution overhead.

Compiled-code inspection complements correctness verification and empirical benchmarking. It does not replace either.

## 2. Inspection Tools

| Tool | Purpose |
|---|---|
| `cargo-show-asm` | Inspect assembly, LLVM IR and MIR. |
| `cargo-llvm-lines` | Investigate monomorphization and generated IR volume. |
| `objdump` / `llvm-objdump` | Inspect final compiled executables and object files. |
| `nm` | Inspect executable symbols and linked functionality. |
| `readelf` | Inspect ELF sections, symbols and executable metadata. |
| `cargo tree` | Inspect resolved dependencies and feature activation. |
| `perf` | Correlate compiled execution paths with hardware performance measurements. |
| `llvm-mca` | Estimate instruction throughput and processor resource utilization. |

Prefer existing installed tools. Introduce additional development tooling only when justified.

Inspection tools must not become production runtime dependencies.

## 3. Inspection Levels

| Level | Verification objective |
|---|---|
| MIR | Control flow, ownership-related transformations and intermediate operations. |
| LLVM IR | Optimization transformations, specialization and generated operations. |
| Assembly | Concrete instructions, calls, branches and memory accesses. |
| Linked executable | Actual deployed code after linking and applicable LTO. |
| Runtime profiling | Execution frequency and empirical hardware costs. |

Select the inspection level according to the investigated property.

Compiler-generated intermediate representations do not necessarily correspond exactly to the final executable.

Use final linked artifacts when establishing properties affected by linking or LTO.

## 4. Compilation Context

Inspect representative production compilation configurations.

Record applicable:

- Rust toolchain and compiler version.
- Package and compilation target.
- Optimization profile.
- Target architecture and CPU features.
- Resolved Cargo features.
- Compiler flags.
- LTO and codegen-unit configuration.
- PGO configuration where applicable.
- Implementation revision.

Do not draw production performance conclusions from unoptimized development builds.

Distinguish diagnostic builds from actual production artifacts.

## 5. Inspection Commands

Parameterized examples using `cargo-show-asm`:

~~~bash
cargo asm -p "$PACKAGE" --bin "$BINARY" --profile "$PROFILE" "$FUNCTION"

cargo asm -p "$PACKAGE" --bin "$BINARY" --profile "$PROFILE" --llvm "$FUNCTION"

cargo asm -p "$PACKAGE" --bin "$BINARY" --profile "$PROFILE" --mir "$FUNCTION"
~~~

Use `--lib`, `--test`, `--bench` or `--example` when inspecting other target types.

Inspect monomorphization volume:

~~~bash
cargo llvm-lines -p "$PACKAGE" --release
~~~

Inspect the linked executable:

~~~bash
objdump -d -C "$EXECUTABLE"

nm -C "$EXECUTABLE"

readelf -SW "$EXECUTABLE"
~~~

Inspect resolved features:

~~~bash
cargo tree -p "$PACKAGE" -e features
~~~

Adapt commands to the actual build profile, target, feature selection and installed tool versions.

Preserve representative compiler configuration.

## 6. Inspection Targets

Investigate applicable execution costs:

| Concern | Inspection objective |
|---|---|
| Dispatch | Identify unnecessary indirect calls and runtime implementation selection. |
| Inlining | Identify consequential remaining call boundaries. |
| Allocation | Identify allocation and reallocation paths. |
| Copying | Identify unnecessary memory movement and representation duplication. |
| Bounds checks | Identify redundant indexing checks. |
| Branching | Identify avoidable runtime decisions and repeated conditions. |
| Synchronization | Identify unnecessary atomic operations, locking and memory barriers. |
| Configuration | Identify repeated configuration access or structural decisions. |
| Numerical operations | Identify expensive conversions, divisions and redundant calculations. |
| Instrumentation | Identify excluded observability functionality remaining in execution paths. |
| Code size | Identify excessive specialization and duplicated machine code. |

Do not treat every occurrence as a defect.

Determine whether the operation is necessary, whether it belongs to the relevant execution path and whether its removal preserves correctness.

## 7. Static Specialization Verification

Verify that resolved component interfaces compile without unnecessary runtime indirection.

Inspect applicable:

- Concrete implementation resolution.
- Direct invocation or successful inlining.
- Compile-time constant propagation.
- Elimination of structurally unreachable branches.
- Absence of component-selection dispatch.
- Elimination of unnecessary interface adapters.
- Absence of runtime metadata and registry access.

Indirect calls unrelated to component dispatch must be evaluated according to their actual purpose.

The absence of an independently identifiable function symbol may result from inlining or symbol elimination. Inspect the containing execution path.

## 8. Instrumentation Exclusion

Verify that disabled optional instrumentation does not introduce:

- Timing operations.
- Logging or formatting.
- Telemetry allocation.
- Synchronization.
- Metrics aggregation.
- Instrumentation-specific runtime branches.
- Unnecessary linked dependencies.

Inspect resolved features, generated code and final executable properties where applicable.

Symbol absence alone does not establish absence of execution overhead.

Preserve mandatory correctness, failure handling and operational safety mechanisms.

## 9. Generic Code Growth

Use `cargo-llvm-lines` to investigate excessive generic instantiation and generated IR volume.

Distinguish:

- Number of generic instantiations.
- Generated LLVM IR volume.
- Final machine-code size.
- Executable section sizes.
- Runtime instruction-cache behaviour.

LLVM IR line counts are diagnostic indicators, not direct measurements of executable size or runtime cost.

Account for the crates in which generic functions are instantiated and the effects of LTO.

Reduce specialization only when the resulting trade-off is justified.

## 10. Comparative Inspection

Where abstraction overhead is a material concern, compare the implementation against a semantically equivalent handwritten or direct-call baseline.

Control:

- Input and output semantics.
- Numerical guarantees.
- State representation.
- Compiler configuration.
- Target architecture.
- Feature selection.
- Workload and initialization conditions.

Ensure the inspected computation cannot be eliminated merely because its result is unused.

Use appropriate benchmark optimization barriers without introducing them into production execution unnecessarily.

Identical machine code is not required. Establish whether observed differences introduce meaningful costs.

## 11. Optimization Safeguards

Do not:

- Remove required validation solely to eliminate instructions.
- Introduce unsafe indexing solely because bounds checks are visible.
- Introduce unchecked arithmetic without established numerical guarantees.
- Force inlining indiscriminately.
- Disable necessary synchronization.
- Alter financial semantics to simplify generated code.
- Infer latency improvements solely from instruction counts.
- Treat compiler hints as guarantees of optimization.
- Optimize cold paths without a justified objective.

Prefer safe, maintainable implementations.

Unsafe optimizations require demonstrated necessity, documented safety invariants and focused verification.

## 12. Verification and Evidence

Record applicable:

- Inspected implementation and execution path.
- Build configuration and artifact identity.
- Inspection commands and relevant output.
- Identified unnecessary operations.
- Implemented changes.
- Before-and-after compiled-code differences.
- Correctness verification.
- Empirical performance measurements.
- Remaining limitations.

Use existing task evidence and reporting mechanisms.

Do not retain extensive assembly or IR dumps unless they provide useful evidence.

Distinguish statically established properties, compiler-output observations and empirically measured performance.

## Core Principle

Source-level abstraction quality does not establish compiled execution efficiency.

Inspect the actual generated code, preserve contractual correctness and validate consequential optimization decisions through representative measurements.
