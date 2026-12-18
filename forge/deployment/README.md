# Check a Linux target offline

Use this Python service to compare an instance's declared requirements
with synthetic host facts. It performs no discovery or deployment.
The result describes only the supplied observations.

In a temporary Forge workspace, save this complete v1 fixture in
`data/.config/targets/demo.toml` relative to the workspace root.

```toml
version = 1
ssh_alias = "lab-vm"
layout = "/srv/marketforge"
os_name = "linux"
architecture = "x86_64"
target = "x86_64-unknown-linux-gnu"
libc = "glibc"
min_glibc = "2.9"
cpu_flags = ["sse2"]
min_writable_bytes = 1024
```

All keys are required. The file must be regular, unlinked to other
names and at most 64 KiB. Use a single identifier for the target name
and SSH alias. Both start with an ASCII letter or digit and permit
letters, digits, dots, underscores and hyphens up to 128 characters.
The alias is inert. Keep credentials and commands out of the file.
Use an absolute non-root layout with simple directory names.

From that workspace, with Forge installed, supply the artifact contract
separately. Each online CPU needs its own Linux flags.

```python
from forge.deployment import ArtifactRequirements, Facts, compare, load_profile
from forge.shared.paths import ProjectPaths

profile = load_profile(ProjectPaths.resolve(), "demo")
artifact = ArtifactRequirements(
    instance="book",
    os_name="linux",
    architecture="x86_64",
    target="x86_64-unknown-linux-gnu",
    libc="glibc",
    min_glibc="2.10",
    cpu_flags=("popcnt",),
    min_writable_bytes=2048,
)
facts = Facts(
    os_name="linux",
    architecture="x86_64",
    target="x86_64-unknown-linux-gnu",
    libc="glibc",
    libc_version="2.10",
    online=(0, 2),
    processors={0: ("popcnt", "sse2"), 2: ("sse2", "popcnt")},
    layout="/srv/marketforge",
    writable=True,
    writable_bytes=2048,
)
report = compare(profile, artifact, facts)
assert report.outcome == "compatible"
```

`Comparison.missing` and `Comparison.mismatches` are ordered tuples of
field identifiers. Any contradiction yields `incompatible`, even alongside
missing facts. Otherwise an unknown requirement yields `incomplete`.
Only complete agreement yields `compatible`. Pass ABI versions as
major.minor strings and capacities as nonnegative integer bytes.
Omit unknown observations or use `None`. Refresh the observations for
each comparison. A successful fixture cannot establish remote readiness.

Offline `compare` returns the complete differences by default. Deployment
previews and attempts check every processor but limit expanded processor
diagnostics to 48 KiB to fit the 64 KiB history and transport records.
Counts show omitted unknown processors and missing processor flags.
Omitted differences still block activation.

## Use a pinned Builder receipt

When a caller already retains a Builder artifact, supply the canonical
manifest bytes (at most 256 KiB) and independently retained build and
executable SHA-256 values. Keep both pins separate from the manifest.
Use the same profile and facts from the example above. For an
`x86-64-v2` build pass the trusted Builder declaration
`Cpu().model_dump(mode="json")` from the calling application as
`cpu_contract`. The adapter checks both feature lists and the compiler
flag before deriving Linux flags. For portable release or Thin LTO
omit `trusted_cpu`. The profile's own flags still apply.

```python
from forge.deployment import compare, from_manifest

pinned = from_manifest(
    manifest_bytes,
    build=retained_build,
    executable=retained_executable,
    trusted_cpu=cpu_contract,
    instance="book",
    min_glibc="2.10",
    min_writable_bytes=2048,
)
result = compare(profile, pinned, facts)
```

The example's synthetic facts lack several real v2 requirements.
Inspect `result.mismatches` to see which flags each CPU lacks. Supply
ABI and space requirements independently for every build. Invalid
receipts raise `ValueError`. This check never reads the executable or
confirms its availability.

## Rehearse a release on Linux

The CLI requires an explicit local fixture. No command in this procedure
contacts the SSH alias, changes systemd or runs a Builder executable.
Use a private empty directory owned by the operator. Keep the demo profile
above and initialize two independent instances from the workspace root.

~~~python
from pathlib import Path
from forge.deployment.local import create_fixture
from forge.shared.paths import ProjectPaths

paths = ProjectPaths.resolve()
host = Path("demo-host")
print(create_fixture(paths, "demo", "book", host))
print(create_fixture(paths, "demo", "collector", host))
~~~

Save the first printed SHA-256 as the initial release ID. Run the following
commands from the same directory.

~~~sh
mf --json deploy demo book --fixture demo-host --plan
mf --json deploy demo collector --fixture demo-host
mf --json deploy demo book --fixture demo-host
mf --json deploy demo book --fixture demo-host --status
~~~

The plan reads synthetic observations and previews the release without
writing files. To supply different observations, pass a validated
`Facts` object as `facts=` when preparing the fixture. The CLI refuses
incomplete or incompatible observations. Configured layout paths remain
inert. All rehearsal files live under the fixture.

Activation checks the known fixture program, configuration, file modes
and manifest in staging, publishes by rename and persists the previous
healthy selection before switching. A child runs the fixed program and
must send the selected release ID and readiness on a private Unix socket.
The rehearsal reaps the child and models continued service operation
in `supervisor.json`. Its status describes this simulation only.

Reapplying the same healthy release leaves the simulated service alone.
Prepare a failed startup with
`create_fixture(paths, "demo", "book", host, revision="v2", ready=False)`.
Rerun the activation command. Expect a nonzero exit, `activation-failed`,
`rollback` equal to `restored` and the initial release still active.
Prepare a healthy v2 by omitting `ready=False`, activate it, then use
`mf --json deploy demo book --fixture demo-host --rollback RELEASE`
with the initial release ID. The collector retains its own selection.

A competing operation may encounter a busy instance. Retry after the
current attempt finishes. After interruption, inspect `pending` with
`--status`. Retry activation to restore the previous healthy release
first, or clear the selection for an interrupted first install.
If restoration fails, inspect the reported selection, active release
and readiness. Recover missing capabilities or damaged release files
before retrying. Keep recordings and mutable application state outside
the immutable release directories.

To make the fixture discoverable in the workspace, omit the fourth
argument to `create_fixture`. The target then lives at
`workspace/deployments/demo`. Use that path with `--fixture`.
A completed mutation records its report under
`instances/<instance>/attempts/<attempt>.json` including release,
selection, readiness, result and recovery. Each attempt ID combines
the local Unix time in nanoseconds and an independent UUID. Plans,
inspection and preflight exceptions do not create receipts.
Use `forge.deployment.local.history(paths, target, instance, fixture)`
to read the latest 20 records and pass the last row's `attempt` as
`before=` to read older records. These observations describe past
actions. Refresh status to check the current selection.

## Linux adapter boundary

The local CLI never invokes the remote adapter. For adapter tests
`forge.deployment.linux.exchange` takes an explicit command runner.
It constructs a fixed OpenSSH request with strict host-key checking,
batch mode, connection and operation deadlines, disabled forwarding
and a canonical JSON body. A preview sends only the configuration
and expected identity. Activation transfers the known notify fixture
and its manifest. The receiver rederives the complete package before
installation. Unknown programs are refused, including generated Live
artifacts that lack their own readiness contract.

The Linux helper and unit are experimental. A future authorized VM
exercise requires the following separately administered resources.

- A Linux x86-64 glibc guest with a trusted SSH alias, a dedicated
  deploy identity, a non-root service account per instance, and a
  locked Python 3.12+ installation with the Forge-compatible Pydantic
  release available to isolated `/usr/bin/python3`.
- A private instance root at `<layout>/instances/<instance>` writable
  by the deploy identity. Grant traversal only on the shared parent
  directories. Application accounts need traversal and read access to selected releases only.
  `activation.enroll(layout, instance)` prepares per-instance storage
  idempotently and refuses to replace missing state for an existing
  release. Provision access independently of routine requests.
- The reproducible `linux.helper()` zipapp at
  `/usr/local/libexec/marketforge-deploy`, a root-managed canonical
  `linux.Enrollment` record at `/etc/marketforge/instances/<instance>.json`
  and the corresponding `Enrollment.unit_file()` under its exact
  `Enrollment.unit` name. Only the assigned deploy identity should
  have permission to start and stop that instance. Keep the helper,
  records and units outside its write authority.

The helper observes kernel CPU membership, Linux flags and libc.
It keeps the profile layout as the target identity while testing access,
read-only mount flags and available bytes at the instance root. The
shared parent can be on a different filesystem. It checks systemd unit
type and account and requires active state, running substate, a positive
main process ID and the release identity in the readiness status.
Failures or a lost transport require fresh status inspection.
The test transport substitutes both SSH and systemd. VM provisioning,
installed-unit verification, real service persistence, remote acceptance
and generated Live deployment remain unverified. No fixture result
authorizes activation of a trading instance.

For interactive approvals, pass the successful plan as `reviewed=` to
`local.run`. The service checks the candidate and the reviewed instance
selection again while holding the activation lock. To preview an
installed release through the Python service, combine `plan=True`
with `rollback=release_id`. The CLI keeps those switches exclusive.
A readiness loss detected at report time is a failure even when an
earlier readiness check succeeded.

## Inspect a rehearsal in Forge

Open **Instances → Releases** for fixtures prepared under
`workspace/deployments`. Filter by target or instance. Enter previews
the selected release. F2 offers simulated status, deployment, rollback
and paged attempt history. Pick a recorded successful release to
review its full identity before rollback. Back leaves the selection
unchanged. Confirmation rechecks the approved candidate and service
selection under the deployment lock. Once deployment or rollback starts,
**Stop** waits for activation and any recovery to finish. Runs shows the
actual outcome and links to the recorded attempt.

Inspect an owned operation in Runs or use Ctrl+O. Deployment may fail
even when the previous service was restored successfully. Inspect
the recovery result and refresh status before retrying. Persistent
attempt history remains available from Releases across sessions.

The workspace scans at most 4,096 target and instance entries per
refresh. A partial inventory warning marks omitted or invalid records.
Inspect the affected profile and private fixture files before retrying.
Keep generated JSON in its original canonical form. Duplicate keys
and noncanonical encodings invalidate private records.

From **Runs → Owned**, open the completed deployment and press F2.
**Inspect release attempt** compares the retained record against the
owned result. **Refresh fixture status** separately checks current
selection and readiness. Neither action reactivates a release.

## Stage a generated diagnostic offline

Use a previously reviewed Builder artifact and separate trusted
SHA-256 values for the recipe, executable and assessment. Keep the
output directory private and separate from any activation layout.
The workstation needs GNU `readelf` at `/usr/bin/readelf`.

~~~python
from pathlib import Path
from forge.deployment.generated import Pins, stage

pins = Pins(build=build_sha, executable=executable_sha, assessment=assessment_sha)
bundle = stage(
    Path("target/workshop/trades"),
    private_output_directory,
    instance="book",
    pins=pins,
    min_glibc="2.38",
    min_writable_bytes=10_000_000,
)
print(bundle.release, bundle.runtime)
~~~

The example ABI and space values are explicit inputs for a selected
Linux build. Set them independently for each artifact. Supply
`trusted_cpu=` as above for specialized builds. The service rechecks
canonical manifest and assessment bytes, artifact linkage, executable
hash, entry family, source and lock fingerprints, size, loader, dynamic
library declarations and imported symbol versions. A lower glibc
major.minor floor than the observed imports is refused. Keep exact
symbol versions for target-side verification. Counts of file bytes
exclude filesystem allocation overhead.

The resulting directory contains `manifest.json`, `build.json`,
`assessment.json` and an inert copy of the binary. Staging never runs
the binary. Repeating the operation verifies existing contents against
the same reviewed inputs. The package retains its historical
`unverified` composition, even if a separate Conformance session
previously checked an invocation. No selection, upload or systemd
activation accepts this package. The diagnostic commands currently
require explicit invocation settings and do not signal initialized
Live readiness. A separately verified runtime contract and real Linux VM
acceptance remain prerequisites for activation.

The Linux adapter integration test substitutes transport and supervision
while starting the installed fixture through its selected symlink.
It keeps the child alive across requests, checks process identity on
redeployment and observes replacement after a failed candidate. All
children are reaped. This control is separate from the CLI rehearsal,
which persists a simulated supervisor state.

## Review and recovery guarantees

A preview identifies the action, target, validated profile fingerprint,
candidate, previously healthy release and any pending selection.
Confirmation checks those values again under the instance lock. Review
a new preview after an intervening profile change or recovery. A
rollback preview cannot authorize a fresh upload.

The previous healthy release remains in the pending record through
the final readiness and selection check. A late loss during initial
installation clears the selection. During replacement it attempts
restoration. A failed restoration leaves the pending state available
for the next recovery. The successful report records the acceptance
observation. Use a fresh status query for subsequent service health.
Incoming responses and saved reports reject contradictory actions,
outcomes, recovery states, release identities and attempt timestamps.
Earlier experimental receipts without these fields cannot certify an
action under this contract.

To review enrollment without installing anything, use
`linux.enrollment_plan(enrollment, deploy_account="ship")`.
Compare the explicit service and deployment accounts, writable
instance root, read-only service paths, exact unit operations and
root-controlled file modes and SHA-256 values with the proposed
host configuration. The deploy account must differ from the service
account. Privileged installation and permission grants remain
separate. The runtime adapter checks the loaded notify unit, main
notification source, account and effective executable and arguments
before accepting service evidence. The checks use isolated responses
in the test suite. Real systemd output and actual account permissions
still require the authorized VM exercise.
