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
