# Remote Linux Deployment

Status — [Offline profile evaluation](remote-deployment-implementation.md#11-offline-target-requirements-and-supplied-facts) is implemented. Remote deployment remains proposed.

## Objective

Deploy a compiled MarketForge instance from the workstation to an enrolled Linux host with one command.

Proposed CLI: `mf deploy <target> <instance>`. Provide `--plan` to probe compatibility and report the intended build and activation without changing remote state.

## Ownership

- Forge resolves the target and instance, invokes Workshop, packages the release, and orchestrates deployment over SSH.
- Workshop resolves the graph and compiles the instance for the declared target.
- The remote host runs the compiled instance under systemd. The deployed runtime depends only on the release artifacts, host configuration, and declared runtime libraries.
- Collector and Live instances have separate service identities and lifecycles. Replacing a Live release leaves the collector and its recordings available.

Reuse applicable setup logic from [the installer](../../../install.sh). Keep one-time host enrollment separate from release deployment. Enrollment establishes SSH trust and access, service accounts and units, writable directories, and the permissions required to manage assigned services. Verify these prerequisites during deployment. Routine deploys run without interactive configuration or privileged package installation.

## Target profile and build

A versioned target profile defines:

| Field group | Contents |
|---|---|
| Connection | SSH alias, service identity, and release root. |
| Build compatibility | Linux architecture, Rust target, libc and runtime-library baseline, and required CPU instruction sets. |
| Runtime placement | Effective CPU allocation and affinity, memory and disk requirements, and applicable NUMA or GPU constraints. |

Probe the host before building. Use observed capabilities to validate the profile and report differences explicitly. Build on the workstation with a pinned toolchain and compatible Linux build environment, locked dependencies, and a declared CPU baseline. Keep workstation-native CPU flags out of portable builds. Validate the artifact requirements again before remote activation.

Support target-native builds only when required by native dependencies or justified by measured target-specific tuning. Use a compatible build host or isolate compilation from the running instance's CPU allocation.

## Release and activation

1. Resolve the instance, target profile, and exact source revision or source snapshot.
2. Build an immutable release containing the executable, configuration artifacts, and selected model artifacts if applicable. Record the source identity, resolved graph, build toolchain and target, required host capabilities, configuration revision, and artifact digests in the manifest.
3. Upload to a release-specific staging directory. Verify digests, configuration, permissions, and compatibility before making the release eligible for activation. A partial upload remains staging data.
4. Serialize activation per instance. Publish the verified release, record the previous release, atomically select the new release, and restart the assigned service. Ensure only one execution process owns the instance during replacement.
5. Wait for bounded application readiness. Live readiness includes required connectivity and initialized state where configured. Keep strategy effects gated until the instance satisfies its activation contract.
6. On startup or readiness failure, restore the previous release if its configuration and persistent state remain compatible, then verify its readiness. If rollback is unavailable or fails, report the resulting service state and the failure. Preserve the staged evidence needed to diagnose it.

Keep host-local secrets, recordings, and persistent state outside versioned release directories. Reapplying an already active, healthy release should succeed without restarting the service. After interruption, the next run must determine which release is selected and which service is running before resuming activation or recovery.

## Local verification and ML

Use a pinned Linux build environment to verify compilation and runtime compatibility. Exercise the same SSH and systemd deployment path against a local Linux VM. Validate CPU placement, latency, throughput, and hardware-specific inference on the actual target or equivalent hardware.

Train models independently of deployment. Select an immutable model version together with its preprocessing, feature schema, and inference runtime requirements. Include any target-specific inference artifact in the release manifest. Deploying a new runtime reuses the selected model unless the deployment selects a different version.

## First implementation milestone

Deploy one Linux testnet instance to a local VM using a workstation-built artifact. Verify:

- First deployment reaches application readiness.
- Repeating the same deployment leaves the healthy service running.
- Incompatible targets, invalid configuration, and incomplete uploads fail before activation.
- A forced readiness failure restores the previous compatible release.
- Interrupted activation can be rerun safely, and concurrent activation attempts are serialized.
- Deploying Live leaves a separately running collector and its data available.

Defer target-native builds and model deployment until this path is verified.

See [Repository Architecture](../platform/repository-structure.md) for runtime boundaries and [Recording and State Initialization](../live/infrastructure/recording-bootstrap.md) for collector ownership.
