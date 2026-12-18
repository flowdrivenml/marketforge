# Rust Compiler Optimization

Builder supports portable release, portable Thin LTO and an opt-in
local x86-64-v2 release. Sections 1–5 define the supported boundaries.
The broader profile matrix and empirical optimization remain proposed.
Timing and representative PGO training require separate authorization.

## Objective

Maximize generated machine-code performance through Rust/LLVM
configuration without introducing runtime abstraction overhead
or weakening component contracts.

## Optimization Parameters

| Parameter | Mechanism | Difficulty |
|---|---|---:|
| `opt-level=3` | Aggressive optimization; release default | 1/10 |
| `lto="thin"` | Cross-crate optimization with lower build cost | 2/10 |
| `lto="fat"` | Comprehensive cross-crate optimization | 2/10 |
| `codegen-units=1` | Reduce compilation partitions | 2/10 |
| `target-cpu=native` | Build-host CPU specialization | 2/10 |
| Explicit `target-cpu` | Deployment-target specialization | 3/10 |
| `panic="abort"` | Eliminate panic unwinding where compatible | 3/10 |
| PGO | Profile-guided machine-code optimization | 5/10 |

PGO is addressed separately.

## Candidate Compiler Profile

Workspace-root `Cargo.toml`:

~~~toml
[profile.live-optimized]
inherits = "release"
opt-level = 3
lto = "fat"
codegen-units = 1
incremental = false
~~~

Build:

~~~bash
set -o pipefail
cargo build --profile live-optimized 2>&1 | cpout
~~~

Local CPU specialization:

~~~bash
RUSTFLAGS="-C target-cpu=native" \
    cargo build --profile live-optimized 2>&1 | cpout
~~~

Remote deployment requires an explicit compatible CPU target.
`target-cpu=native` specializes for the build host, not the
deployment host.

This profile is a benchmark candidate, not an empirically
established optimum.

## Constraints

### Compilation

- Fat LTO may increase linking time and peak compilation memory.
- Single codegen units reduce compilation parallelism.
- Compiler configuration changes may invalidate build caches.
- Aggressive optimization may increase binary size or worsen
  instruction-cache behavior.

### Compatibility

- Establish deployment CPU architecture and instruction-set support.
- Generate separate artifacts for incompatible targets.
- Validate executable compatibility before deployment.

### Correctness

- Preserve financial semantics, numerical guarantees, and invariants.
- Verify optimized executables independently.
- Evaluate floating-point reproducibility where applicable.
- Do not disable overflow checks or introduce unsafe arithmetic
  solely for performance.
- Permit panic abortion only when compatible with recovery and
  shutdown contracts.

## Benchmark Matrix

| Profile | LTO | Codegen Units | CPU |
|---|---|---:|---|
| Baseline | Cargo release default | 16 | Generic |
| Thin LTO | Thin | 16 | Generic |
| Fat LTO | Fat | 1 | Generic |
| CPU optimized | Fat | 1 | Deployment target |
| Experimental | Optimizer-selected | Variable | Deployment target |

Verify actual resolved Cargo profile settings.

Measure:

- Processing latency: p50, p99, p99.9.
- Event throughput.
- CPU cycles and instructions per event.
- Cache misses.
- Binary size.
- Compilation duration and peak memory.

Use identical replay workloads, repeated measurements,
controlled CPU conditions, and equivalent correctness guarantees.

Do not assume fat LTO or CPU specialization outperforms alternatives.

## Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| SDK | Statically dispatched component interfaces |
| Builder | Concrete composition, compiler profiles, target selection, compilation, artifact caching |
| Optimizer | Parameter search, benchmark orchestration, empirical profile selection |
| Runner | Deployment-host capability and binary compatibility validation |

Keep compiler optimization outside the Live execution path.

## Build Provenance

Record:

- Source revisions and dependency lock.
- Selected component implementations.
- Rust toolchain and LLVM versions.
- Compiler flags and feature configuration.
- Target architecture and CPU.
- Optimization profile fingerprint.

Cache artifacts using complete build-configuration identities.

## Optimizer Integration

Expose compiler settings as compile-time search parameters.

Each trial selects a valid configuration, resolves or builds
the corresponding executable, executes a controlled benchmark,
and records performance and correctness results.

Reuse identical builds. Validate promising configurations through
repeated independent measurements before selecting a preferred profile.

Compile-time trials are more expensive than runtime tuning;
allocate trial budgets accordingly.

## Implementation Sequence

1. Establish release-build baseline.
2. Compare Thin and Fat LTO.
3. Evaluate codegen-unit configurations.
4. Evaluate deployment-specific CPU specialization.
5. Compare runtime performance against build cost.
6. Integrate verified profiles into Builder.
7. Expose parameters to Optimizer.
8. Investigate PGO separately.

## References

- [Cargo Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Rust Codegen Options](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [Target CPU](https://doc.rust-lang.org/rustc/codegen-options/index.html#target-cpu)
- [Link-Time Optimization](https://doc.rust-lang.org/rustc/codegen-options/index.html#lto)
- [Profile-Guided Optimization](https://doc.rust-lang.org/rustc/profile-guided-optimization.html)

## 1. Portable candidate evaluation

**Implemented H06.1.** The current [C06 compiler](../../../../workshop/builder/compile.py)
uses an isolated release workspace and a restricted environment.
Compare that exact baseline with one explicit portable Thin LTO candidate.
The benchmark matrix above illustrates possible settings. Verify actual
settings before describing a comparison. The first experiment changes
LTO alone. Keep the existing target, generic CPU, release semantics,
codegen policy, panic strategy and overflow behavior.

### 1.1 Build boundary

Select a closed profile at construction. Materialize its Cargo settings
only in the private generated workspace. Retain the default release
projection and existing caller signatures. Reject arbitrary flags,
unrecognized profiles and conflicting settings. A requested profile
must match what Cargo actually builds. Capture the effective target
compilation in a fresh build, including the final binary crate. A
manifest alone cannot establish that the intended flags reached rustc.

Bind the effective profile to compiler and recipe identity, intermediate
cache, artifact lookup and the final precommit check. Keep baseline
receipt interpretation intact. One C05 plan can have multiple builds.
Two recipes can even produce identical executable bytes. Reuse requires
the matching recipe and fresh assessment under [Builder §§10.2–10.8](DESIGN.md#102-identity-model).
A candidate failure must never fall back to another profile.

### 1.2 Evidence boundary

Hold the selection, lock, input, host target, peer script and correctness
oracle fixed. Exercise the exact executable from each receipt. Preserve
the assessment and case identities for each result. A recorded file size
describes those bytes only. Equivalence, build success and file size
cannot select a faster profile. CPU-specific eligibility, controlled
timing, optimizer integration and promotion need separate evidence.

## 2. Explicit local CPU requirements

**Implemented H06.2.** Add one opt-in local specialization for the Linux
GNU x86-64 host target. Use an explicit `x86-64-v2` requirement with
the release baseline. Keep §1's portable choices unchanged. This bounds
the comparison to one variable. Exclude native CPU inference, free-form
flags, cross compilation and combinations with Thin LTO.

Require positive evidence for the entire requested feature set on the
execution host. Obtain requirements from the selected compiler and
check usable features with a portable probe, including every processor
on which the process can run. Model unavailable detection, incomplete
coverage, mismatched triples and restricted or changed affinity as
explicit outcomes. A model name or the union of flags across cores is
insufficient. Refuse an unsupported or unproven request before building
or reusing it. Repeat the check before returning an executable command.
Keep any probe independent of the specialized binary.

Record the explicit CPU contract and effective target flags in the
specialized recipe. Scope flags to target crates, including dependencies.
Host build scripts and procedural macros keep host settings. Verify
actual target invocations and separate intermediates. Recheck inputs
at commitment. Preserve the CPU requirement on cache hits and distinguish
recorded requirements from live compatibility in any diagnostic output.
An [Artifact command](../../../../workshop/builder/artifact.py) is a
local preflight. It cannot authorize execution after migration, guarantee
future affinity or establish compatibility for a deployment target.

## 3. Shared-trio portable controls

The [comparison](../../../../workshop/builder/profile_comparison.py)
accepts the fixed SBE shared-trio plan, one local session for each profile
and an explicit reuse choice. With `reuse=False`, it exercises Accepted
and Exhausted on both executables through the ordinary shared adapter.
With `reuse=True`, it inspects the exact observations available in those
sessions. Missing or adverse cases retain their respective outcomes.

Each arm reports the validated manifest recipe, executable length and
both observations with subject, arguments, driver, environment and
harness pins. Only the portable release profile varies between the arms.
An expected shared allowance refusal passes its own behavioral control.
Each scope must survive a fresh lookup. After both builds complete, check
the two sets against their current session verdicts together without
yielding. The observations must still agree, including their verdicts
and observation times. A warm lookup can change the reuse indicator.
File lengths describe the exact bytes under comparison.
Timing and default-profile decisions require separate evidence.

## 4. Compilation input checks

Materialize the requested sources into a dedicated workspace. A previous
projection can be rewritten there only if every existing file belongs to
the new projection. Require regular files with a single link before any
write so another projection cannot change through a hard link. Cargo can
discover an extra build script without a manifest change. Keep Cargo
intermediates outside the source tree.

Before starting a release build, check the exact file set and contents
including the pruned lock, active compiler and native tools, selected
profile and locked dependency graph against the prepared recipe.
The [compiler](../../../../workshop/builder/compile.py) applies these checks
to portable, CPU-specific and explicitly projected verification recipes.
Use one Cargo job for generated builds. The private store still validates
the assembled artifact and refreshes the plan before commitment or reuse.

The compiler driver runs in its own process group. On a timeout,
terminate the group so compiler and linker children cannot continue
writing after the staging worker releases its workspace. Cancellation
of a pending worker skips compilation. Final input checks and assessment
preparation also run in an owned worker. Cancellation during those checks
leaves both the staged binary and assessment unpublished. A started
worker retires before the store lock is released. The final renames
run together without an asynchronous suspension point.

## 5. Private intermediate retention

The default C06 policy retains compiled artifacts, assessments, historical
case records and the Cargo target directory for each compiler identity.
The equivalent absolute and relative source workspace paths produce the
same normalized dependency graph.

To release reproducible Cargo intermediates, call
`await discard_intermediates(item)` from
[artifact.py](../../../../workshop/builder/artifact.py) with a committed
artifact. This applies to every recipe sharing its store and compiler
identity, including profile and CPU requirements. The operation validates
the committed subject, requires an owned, tagged Cargo cache under the
private store, and detaches that cache under the store writer lock.
It returns false when no such cache exists. Cache removal leaves
executables, assessments and case records available for ordinary
validation and reuse. Removing committed artifacts would also require
authoritative deployment and retained-experiment references under
[Builder §10.10](DESIGN.md#1010-artifact-retention).

## 6. Optional experimental controls

The [local procedure](../../../../workshop/builder/README.md#check-llvm-profile-generation-and-use-locally)
keeps LLVM generation and consumption in separate target directories.
Each fresh experimental build records actual Cargo and rustc arguments.
The verifier reconciles the locked graph, Cargo artifact inventory and
external library paths for host tools, target crates and the final link.
Cache identity includes the verifier version and the command digest.
Only target units receive the selected generation or merged-profile
flag. Neither experimental binary
receives a deployable C06 receipt. The approved release recipe stays
independent. Archived comparisons have no authority over a new check.

[Paired evaluation](../../../../workshop/benchmarking/composition/compiler_study.py)
reuses the E08 sink, integer oracle, burst schedule and three-pair rule
for release and Thin LTO. It pins the designated node, release compiler
and declared host conditions. Each control and sample must allow time
after the preceding final commit for connection setup, the 2 ms
scheduling delay and warmup. Audit rechecks retained sources,
lock, compiler and commands against the reconstructed recipes. A separate
processing-counter protocol for the shared-trio PGO diagnostic requires
independent control and manifest digests. These protocols answer
different questions. Neither establishes improvement without authorized
execution and independent review of the retained evidence.
