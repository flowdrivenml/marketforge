# Executable Packaging and Distribution

Status: Planned architecture.

## 1. Objective

Prepare independently deployable MarketForge artifacts for transfer between development and execution environments.

Support reproducible, versioned and verifiable releases.

## 2. Artifact Categories

| Artifact | Contents |
|---|---|
| Research environment | Python dependencies, Forge, optional native extensions |
| Native wheel | Python-accessible Rust implementation |
| Benchmark bundle | Executables, workload references and benchmark configuration |
| Deployment release | Executable, configuration, selected runtime artifacts |
| Runner package | Target-side execution and supervision utility |

Keep development tooling independently installable.

## 3. Deployment Release Layout

Illustrative layout:

```text
release/
├── manifest.json
├── checksums.sha256
├── bin/
│   └── marketforge-instance
├── config/
│   ├── instance.toml
│   └── host.toml
├── models/
└── lib/
```

Include optional directories only when required.

Use `tar.zst` as an initial candidate for compressed release transfer.

Validate tool availability and packaging requirements during implementation.

## 4. Release Manifest

Record applicable:

- Schema version.
- Release identity.
- Instance identity.
- Source revision.
- Participating source fingerprints.
- Resolved computational graph.
- Component identities and versions.
- Dependency lock fingerprint.
- Compiler and linker identities.
- Compilation target.
- Compilation flags.
- CPU instruction requirements.
- Required system libraries.
- Runtime configuration revision.
- Execution-profile identity.
- PGO profile identity.
- Model identities.
- Artifact digests.
- Applicable verification references.

Derive stable content identity independently of transient packaging timestamps.

Define canonical hashing boundaries without recursive manifest or checksum dependencies.

## 5. Build Strategies

### Portable Workstation Build

Use pinned build environments and declared CPU compatibility requirements.

### Target-Specialized Build

Select compatible CPU features and architecture-specific compilation settings.

Validate actual target support.

### Remote Native Build

Permit compilation on an authorized compatible remote environment where required.

Keep compilation workloads isolated from latency-sensitive production execution.

### Profile-Guided Build

Support applicable PGO stages:

1. Generate instrumented executable.
2. Execute representative workloads.
3. Collect compatible profile data.
4. Merge profile data.
5. Recompile using the generated profile.
6. Validate correctness.
7. Benchmark independently.
8. Package the selected artifact.

Keep training and validation workloads independently identifiable.

## 6. Dependency Packaging

Distinguish static computational composition from static system-library linking.

Inspect actual executable dependencies.

Prefer independently executable releases with minimal declared runtime requirements.

Bundle compatible libraries where necessary and permitted.

Validate:

- Dynamic loader compatibility.
- Required library versions.
- CPU instruction support.
- Runtime file availability.
- Model runtime compatibility.

Do not assume static Rust composition eliminates operating-system dependencies.

## 7. Python-Dependent Releases

For explicitly selected Python runtime components, support:

- Locked Python dependency definitions.
- Compatible native extension wheels.
- Target-compatible wheelhouse.
- Reproducible environment construction.
- Python interpreter requirements.

Construct the environment using compatible target paths.

Avoid transferring workstation virtual environments as portable runtime artifacts.

Ordinary static Rust instances remain independent of Python packaging.

## 8. Transfer

Use existing SSH deployment infrastructure.

Support:

- Artifact identity comparison.
- Missing-artifact transfer.
- Staged upload.
- Integrity verification.
- Interrupted transfer recovery.
- Atomic installation.
- Previous release preservation.

Avoid retransferring unchanged large workloads and model artifacts.

Keep host-local credentials, recordings and persistent state outside release archives.

## 9. Verification

Verify:

- Clean target installation.
- Invocation without repository checkout.
- Missing dependency rejection.
- Incompatible architecture rejection.
- Corrupted archive detection.
- Repeated deployment.
- Interrupted transfer.
- Release rollback.
- Runtime configuration compatibility.
- Independent collector and Live lifecycle behavior.

See [Remote Deployment Implementation](remote-deployment-implementation.md).
