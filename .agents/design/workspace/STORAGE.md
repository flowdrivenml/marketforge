# Workspace Storage and Artifact Ownership

Status: Planned architecture.

## 1. Objective

Establish consistent ownership, persistence, version control and cleanup semantics across Workspace domains.

Preserve user-developed source independently of generated experimental outputs and registered artifacts.

## 2. Storage Classification

| Classification | Examples | Default treatment |
|---|---|---|
| Maintained source | Python, Rust, notebooks | Version-control eligible |
| Maintained configuration | TOML, JSON, pipeline definitions | Version-control eligible |
| Templates | User-defined reusable foundations | Version-control eligible |
| Experimental outputs | Predictions, figures, simulation results | Generated storage |
| Optimizer state | SQLite studies, optimizer checkpoints | Persistent generated storage |
| Model artifacts | Weights, checkpoints, inference exports | Persistent artifact storage |
| Temporary data | Staging files, caches | Reclaimable when unused |
| Credentials | Tokens, private keys, passwords | External credential infrastructure |

Apply existing repository policies and domain-specific requirements.

## 3. Storage Authorities

### Workspace

Owns mutable user development materials, experimental inputs and applicable generated outputs.

### MarketForge Data Storage

Owns managed financial datasets, archives, financial publications and applicable storage metadata.

### PostgreSQL

Owns registered metadata, relationships and provenance according to applicable subsystem contracts.

### Workshop Registry

Owns registered component identities, immutable versions and associated evidence.

### Deployment Storage

Owns installed releases, remote runtime configuration and deployment-specific state.

Preserve each subsystem's authority.

## 4. Financial Dataset References

Prefer referencing existing financial datasets through their established identities and interfaces.

Support applicable:

- Publication identifiers.
- File identifiers.
- Logical stream identities.
- Dataset fingerprints.
- Explicit external paths.
- Financial selection parameters.

Avoid copying complete financial datasets into individual research projects by default.

Permit explicit derivative datasets and experimental transformations.

Preserve the relationship between generated experimental data and original financial inputs.

## 5. Path Resolution

Reuse Forge path resolution infrastructure.

Requirements:

- Resolve managed paths consistently across CLI and Python APIs.
- Support relative paths for portable project configuration.
- Preserve operation when projects are relocated.
- Keep filesystem paths independent of persistent managed identity.
- Validate destination boundaries before filesystem modification.
- Preserve explicitly supported external dataset references.

Allow future configuration of independent storage roots for large experimental artifacts when required.

Avoid hardcoded workstation-specific paths.

## 6. Identity and Provenance

Assign stable identities where artifacts participate in:

- Registration.
- Dependency tracking.
- Experimental result association.
- Versioned reusable configurations.
- Compilation.
- Deployment.

Avoid imposing managed identities on arbitrary user files.

Distinguish mutable development identity from immutable registered version identity.

Record applicable provenance:

- Source identity.
- Source revision.
- Content fingerprint.
- Input dependencies.
- Generation configuration.
- Relevant implementation versions.
- Creation timestamp.

Reuse existing subsystem identity contracts.

## 7. Mutability

User-maintained development files remain editable.

Changes to mutable files must not retroactively alter:

- Registered research results.
- Registered component versions.
- Committed financial publications.
- Published model versions.
- Compiled executable artifacts.
- Installed deployment releases.

Capture immutable snapshots or verified immutable references at the relevant publication boundary.

## 8. Version Control

Maintain in Git where appropriate:

- User-developed source.
- Research notebooks.
- Project descriptors.
- Template definitions.
- Experimental configuration definitions.
- Pipeline specifications.
- Instance definitions.
- Portable deployment profiles.
- Benchmark definitions.

Exclude generated files by default:

- Jupyter checkpoints.
- Python caches.
- Optimizer databases.
- Temporary execution directories.
- Generated experimental datasets.
- Large model checkpoints.
- Compiled release artifacts.
- Machine-specific state.
- Credentials.

Use targeted ignore rules.

Do not exclude the complete Workspace directory indiscriminately.

Preserve existing tracked materials during adoption of new storage conventions.

## 9. Artifact Publication

Where generated artifacts require durable registration:

1. Allocate an isolated staging location.
2. Generate the artifact.
3. Validate its applicable contract.
4. Calculate required integrity evidence.
5. Finalize the artifact.
6. Publish through the owning subsystem.
7. Register applicable metadata.
8. Release temporary resources.

Handle partial completion and retried operations explicitly.

Preserve successfully generated artifacts when registration can be retried safely.

Avoid exposing incomplete generated datasets as committed artifacts.

## 10. Dependency Tracking

Where registration requires dependency tracking, preserve relationships between applicable:

- Research projects.
- Experimental results.
- Financial datasets.
- Components.
- Model artifacts.
- Pipeline definitions.
- Instance configurations.
- Deployment releases.

Integrate with existing storage and registry dependency mechanisms.

Avoid introducing a universal dependency graph before concrete cross-domain requirements exist.

Report unavailable or invalidated dependencies explicitly.

Never silently replace an unavailable immutable dependency with a different version.

## 11. Cleanup

Distinguish:

- Temporary files.
- Reproducible caches.
- Abandoned staging directories.
- Unregistered experimental outputs.
- Registered artifacts.
- User-maintained source.

Cleanup operations must identify the applicable ownership domain before deletion.

Preserve:

- Active optimizer studies.
- Artifacts required by registered results.
- Active development workloads.
- Referenced model versions.
- Required build inputs.
- Active deployment dependencies.
- User-maintained source.

Do not automatically delete unregistered experimental results solely because they lack database registration.

Support future storage inspection and explicit cleanup planning through Forge.

Reuse existing storage infrastructure where compatible.

## 12. Implementation Constraints

Avoid introducing:

- Mandatory external object storage.
- Mandatory cloud synchronization.
- Mandatory database connectivity for local Workspace operations.
- Universal artifact serialization.
- Continuous background filesystem indexing.
- Mandatory Workspace daemons.

Introduce additional infrastructure only when supported by demonstrated development or operational requirements.
