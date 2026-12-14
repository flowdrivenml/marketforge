# Reproducible Build Environments

Status: Planned architecture.

## 1. Objective

Provide reproducible and transferable build environments for Rust executables, Python extensions and deployment artifacts.

Support workstation-based compilation for compatible remote Linux targets.

Minimize dependency on manually configured development machines.

## 2. Build Backends

| Backend | Application |
|---|---|
| Native | Existing workstation development and compilation |
| Docker | Controlled and reproducible build environments |
| Cross-compilation | Compatible alternative architectures |
| Remote | Target-specific or hardware-dependent compilation |

Select build backends independently of deployment backends.

A Docker-built executable must remain eligible for ordinary native deployment when its dependencies and target requirements are satisfied.

## 3. Build Environment Definition

Maintain versioned build environment specifications.

Record applicable:

- Base operating system.
- Base image digest.
- Rust toolchain.
- Cargo version.
- LLVM version.
- Linker.
- Python version.
- Native dependency versions.
- System-library baseline.
- Compilation target.
- CPU feature requirements.
- Compiler and linker flags.
- Dependency lockfiles.

Reuse established repository dependency management.

Avoid uncontrolled dependency resolution during release builds.

## 4. Rust Build Environment

Support compilation of applicable:

- Engine executables.
- Static Live instances.
- Recording collectors.
- Deployment Runner.
- Workshop components.
- Benchmark executables.
- Native Python extensions.

Resolve target-specific dependencies before compilation.

Use locked dependency resolution and explicit compilation profiles.

Preserve the distinction between compilation environment and executable runtime requirements.

## 5. Build Pipeline

```text
Instance specification
        ↓
Builder resolution
        ↓
Target capability validation
        ↓
Build environment selection
        ↓
Dependency preparation
        ↓
Compilation
        ↓
Artifact validation
        ↓
Packaging
        ↓
Deployment
```

Resolve build requirements before allocating expensive compilation resources.

## 6. CPU Specialization

Support:

- Portable architecture baselines.
- Explicit CPU models.
- Explicit instruction-set requirements.
- Compatible host-native compilation.
- Target-specific compilation profiles.

Do not assume Docker automatically reproduces the remote CPU architecture or instruction-set capabilities.

A containerized compiler may observe the workstation's CPU.

Validate actual generated executable requirements against the deployment target.

Avoid implicit workstation-native CPU specialization for transferable builds.

## 7. Linux Compatibility

Account for:

- Rust target triple.
- libc implementation and baseline.
- Dynamic loader.
- Native shared libraries.
- Kernel-dependent functionality.
- TLS dependencies.
- Required runtime certificates.
- CPU instruction support.

Inspect actual executable dependencies before packaging.

Support alternative libc targets when compatible with the complete dependency graph and verified behavior.

Avoid requiring fully static system-library linking for every executable.

## 8. Cross-Compilation

Support future compilation for:

- x86_64 Linux.
- AArch64 Linux.

Resolve applicable:

- Target toolchain.
- Linker.
- Sysroot.
- Native libraries.
- Build scripts.
- Architecture-specific dependencies.

Use appropriate cross-compilation environments.

Permit architecture emulation for functional verification.

Require representative hardware for final performance evaluation.

## 9. Python Build Environment

Support reproducible compilation of:

- Native Rust extensions.
- PyO3 bindings.
- Python wheels.
- Compatible research dependencies.

Use existing Python dependency management.

Evaluate maturin for native extension generation.

Record:

- Python interpreter compatibility.
- Platform tags.
- ABI compatibility.
- Native library dependencies.
- Target architecture.
- Required CPU features.

Support target-compatible wheelhouses for environments requiring offline installation.

## 10. Compilation Caching

Reuse compatible compilation artifacts.

Potential cache categories:

- Cargo registry downloads.
- Git dependencies.
- Compiled dependencies.
- Build intermediates.
- Generated source.
- Completed executable artifacts.
- Python wheels.
- Docker build layers.

Evaluate:

- Docker BuildKit caching.
- Cargo incremental compilation for development.
- `sccache` where justified.
- Existing Workshop Builder artifact caching.

Preserve isolation between incompatible:

- Toolchains.
- Compilation targets.
- Profiles.
- Feature selections.
- CPU specializations.
- PGO configurations.

Do not reuse incompatible compilation outputs.

## 11. Multi-Stage Builds

Support independent build stages for:

1. Dependency preparation.
2. Source compilation.
3. Testing and verification.
4. Artifact extraction.
5. Optional runtime image generation.

Permit direct extraction of executable artifacts for native deployment.

Avoid repeated compilation when native releases and container images use the same compatible executable.

## 12. Profile-Guided Optimization

Support containerized PGO preparation where compatible.

1. Compile the instrumented executable.
2. Execute representative workloads.
3. Collect profile data.
4. Validate profile compatibility.
5. Merge profiles.
6. Compile the optimized executable.
7. Execute independent validation.
8. Package the selected executable.

Account for differences between profiling and deployment environments.

Preserve profile identities within executable build fingerprints.

Reuse applicable compiler optimization specifications under `../workshop/builder/`.

## 13. Build Context

Restrict build contexts to required files.

Exclude applicable:

- Financial datasets.
- Experimental artifacts.
- Credentials.
- Local environment files.
- Previous build outputs.
- Optimizer databases.
- Model checkpoints unrelated to the selected build.
- Temporary files.

Use explicit build inputs.

Prevent credentials and private configuration from entering retained image layers.

## 14. Reproducibility

Distinguish:

- Reproducible dependency selection.
- Reproducible build configuration.
- Functionally equivalent executables.
- Bit-for-bit reproducible binaries.

Establish the required level of reproducibility for each workload.

Do not claim bit-for-bit reproducibility without verification.

## 15. Forge Integration

Illustrative CLI:

```text
mf build <instance>
mf build <instance> --backend native
mf build <instance> --backend docker
mf build <instance> --target <target>
mf build <instance> --plan
```

Integrate with existing Builder and Engine compilation workflows.

Avoid introducing competing compilation authorities.

Support machine-readable build plans and artifact reports.

## 16. Acceptance Criteria

Verify:

- Compilation on a clean environment.
- Locked dependency resolution.
- Build cache reuse.
- Build cache invalidation.
- Native execution of Docker-built artifacts.
- Executable dependency inspection.
- Target compatibility rejection.
- Container runtime image generation.
- Preservation of existing native build workflows.
- Independent installation of compatible Python wheels.
