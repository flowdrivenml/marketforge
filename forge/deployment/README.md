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
