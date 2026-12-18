# Remote Linux Deployment — Implementation Plan

Implement workstation-driven deployment to an enrolled Linux host. Forge orchestrates the deployment, Workshop supplies the compiled instance when its build interface is available, and systemd owns the remote service lifecycle. Follow `AGENTS.md` and applicable `.agents/standards/`.

The [local implementation](../../../forge/deployment/README.md)
provides Linux profile checks, enrollment planning, fixture packaging,
an SSH probe and service adapters with injected command execution,
notify readiness, interruption recovery and rollback. The [Forge workflow](../../../docs/content/workflows/rehearsal.md)
requires an explicit local fixture. Sections 1–5 also describe future
remote behavior. VM acceptance, enrollment on a host and generated
service readiness have not been established. A generated executable
can be staged inertly without conferring activation authority.

## 1. CLI and target profile

Register the `deploy` command through `forge/cli/main.py` using the existing argparse command and service-handler conventions. Keep deployment orchestration outside the CLI handler. Run this command independently of historical storage and database initialization.

```text
mf deploy <target> <instance>
mf deploy <target> <instance> --plan
mf deploy <target> <instance> --rollback <release-id>
```

- Default: resolve, probe, build, stage, validate, and activate.
- `--plan`: resolve configuration and probe the host read-only. Report the build target, service, compatibility checks, and proposed actions. Perform no build, upload, or remote mutation.
- `--rollback`: select a compatible, already installed release and activate it through the same transaction. Mutually exclusive with `--plan` in the first implementation.
- Support Forge's global `--json` convention. Return the target, instance, candidate release, active release, outcome, and rollback result. A failed candidate returns nonzero even when rollback restores service.

Use versioned TOML target profiles under Forge's existing configuration root. Define the SSH host alias, remote layout root, expected architecture, Rust target triple, libc/ABI baseline, required CPU features, and minimum writable disk space. Resolve the service identity and artifact from the selected instance. Use the profile to declare requirements and the probe to verify them. Keep credentials and arbitrary shell commands out of profiles.

### 1.1 Offline target requirements and supplied facts

**Implemented L01.1.** The [offline example](../../../forge/deployment/README.md)
uses the local Python service. Separate configuration from observation before
adding transport. Read a named v1 TOML profile from `targets/<name>.toml`
under [Forge configuration](../../../forge/shared/paths.py). Use a
single validated identifier and bounded regular-file reads without
following directory or file links. Reject unknown keys, duplicate or
ill-typed values and unsupported versions. Keep the SSH alias inert.
Allow only an alias token and a normalized absolute non-root Linux
layout path. Reject command fragments, credentials and option-like names.
Report invalid fields without echoing sensitive values.

Limit this fixture to Linux x86_64, `x86_64-unknown-linux-gnu` and
glibc. Declare a minimum major.minor ABI, a set of Linux CPU flags and
minimum writable bytes at the layout. Under [deployment ownership](remote-deployment.md#target-profile-and-build)
a deployment needs service identity. For this stage follow §1 and take
instance identity and artifact requirements separately. Defer association
with enrolled services to the actual deployment interface.

Compare explicit synthetic observations against both profile and artifact
requirements. Match architecture, OS and ABI family exactly. Compare
version components numerically, enforce both minima and require all
required flags on every online processor with complete coverage. Use
[Linux flag names](../workshop/builder/compiler-tuning.md#2-explicit-local-cpu-requirements).
Require a writable matching layout and sufficient space. Give stable
field-level reasons for missing and contradictory facts. Only complete
agreement permits a conclusion of compatibility with the supplied facts.

Keep volatile observations separate from canonical requirements.
Do not infer remote capabilities from the workstation or treat supplied
data as a probe, release authorization or a reusable readiness result.
The actual CLI plan in §1 still requires a read-only probe.

### 1.2 Requirements from a pinned local build

**Implemented L01.2.** Bind §1.1 to bounded canonical Builder
manifest bytes and independently retained build and executable SHA-256
values. Check the exact envelope, recomputed recipe identity and both
pins before using compiler fields. The manifest cannot supply its own
trust anchors or establish that a binary still exists.

Accept only supported Linux target and profile combinations. Portable
release and Thin LTO carry no specialization record. For `x86-64-v2`
require exact agreement of compiler flag, Rust features and Linux flags
with an independently supplied trusted Builder CPU declaration. Keep
Workshop imports and the feature table out of Forge. Reject unsupported,
incomplete or contradictory records without falling back to portable.

Require explicit instance, minimum glibc and writable space inputs.
Neither ABI floor nor installed size follows from the target triple.
Feed the resulting artifact requirements into the existing comparison.
This adapter reads no paths and grants no execution or deployment authority.

## 2. Build and release

Start with one Linux architecture and one pinned build environment matching the VM's userspace baseline. Build on the workstation with the locked Rust toolchain and dependency resolution. If Workshop cannot yet resolve a deployable graph, use an explicit build and artifact mapping for the VM fixture. Switch to the actual Builder interface when available.

Package the executable and non-secret release configuration. Write a versioned manifest recording the instance, source revision or source snapshot, build toolchain and target, required host capabilities, configuration revision, and payload digests. Derive a stable release ID from the manifest and payload digests. Preserve immutable release contents after installation.

## 3. SSH transport and layout

Use the workstation's OpenSSH configuration and established host trust. Invoke a fixed remote deployment entry point with validated identifiers. Pass structured inputs as data. Apply bounded timeouts to probe, upload, activation, and readiness.

```text
<root>/instances/<instance>/
  incoming/<attempt-id>/      temporary upload
  releases/<release-id>/      immutable manifest and payload
  current                     symlink to selected release
  deployment.json             last healthy release and pending activation
  deploy.lock                 per-instance activation lock
```

Keep mutable instance state, credentials, and collector recordings outside release directories. Upload into `incoming/`. Validate manifest version, expected files, digests, permissions, executable compatibility, and configuration on the target. Publish by same-filesystem rename into `releases/` after validation. Reject a release ID collision with different contents.

Provide an idempotent enrollment step to install the remote entry point and systemd units, create service accounts and directories, and grant the deploy identity permission to manage the designated instances. Routine deployment must require no interactive remote configuration.

## 4. systemd, activation, and rollback

Use one templated systemd unit or one generated unit per instance. Run under the assigned service account and start the executable through the instance's `current` path. Inject host-local settings through provisioned files. Use `Type=notify` for the VM fixture so startup succeeds only after an explicit readiness signal. Live must signal readiness through a supported runtime interface once required connectivity and initialization are valid. Keep Collector and Live lifecycle operations independent.

Under the per-instance lock:

1. Reconcile any pending activation from an earlier interrupted attempt. Verify the selected release and service status before making changes.
2. If the candidate is already active and healthy, return success without restarting it.
3. Recheck candidate compatibility. Persist an activation record with the candidate and previous healthy release before stopping the old service.
4. Stop the instance, replace `current` atomically, and start the candidate. Wait for bounded application readiness. On success, record the candidate as healthy and clear the pending activation.
5. On failure, stop the candidate and restore the previous release if its configuration and persistent state remain compatible. Restart it and verify readiness. If no compatible release exists or restoration fails, report the actual selection and service state. Preserve enough transaction state for an operator or retry to recover.

Use atomic deployment-state updates. On interruption, a retry with a pending activation must restore the recorded previous healthy release before starting a new activation. For an interrupted first install, stop the candidate and clear its selection before retry. Keep irreversible state migrations outside this workflow.

## 5. First Linux VM milestone

Use one clean Linux VM with SSH and real systemd. Build a deterministic fixture on the workstation. The fixture stays running, records its release identity for assertions, and can either report readiness or fail before reporting it. Test through the same CLI and remote workflow intended for Live.

Acceptance criteria:

- Enrollment is repeatable. Deployment works without the repository, Forge, or a compiler installed on the VM.
- `--plan` reports incompatibilities without changing remote state.
- Initial deployment reaches readiness. Identical redeployment retains the running process.
- Truncated uploads, bad digests, incompatible targets, and invalid configuration fail before stopping the healthy service.
- A candidate readiness failure restores the previous release and reports the deployment failure with the rollback outcome.
- Interruption after selection, before readiness, and during rollback is recoverable on retry. Concurrent attempts serialize per instance.
- Deployment and rollback preserve persistent files and leave a separately running collector fixture untouched.
- The explicit rollback command selects the requested installed release and verifies readiness.

Cover profile parsing, release identity, and transaction transitions with focused Forge tests. Run the VM acceptance flow over real SSH and systemd. Report fixture deployment and testnet Live deployment as separate verification results. Defer native target builds, training, model deployment, and Bootstrap implementation.
