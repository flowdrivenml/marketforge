# Rehearse Linux placement and receive moderation

The [file-backed host](host.py) exercises configuration ownership and restoration
on supplied observations. It runs no Linux configuration commands and opens no
network connections. Use one fresh directory per simulated resource domain.
The [ordinary target comparison](README.md) still owns platform, CPU feature,
libc and storage compatibility.

## Select a supported candidate

Use the `profile`, `artifact` and `facts` objects from the first example in
the [target guide](README.md). This example supplies a simulated Linux kernel,
three physical cores and explicit grants. CPU 0 remains available for system
work. The trial reserves both threads on the other cores but selects one
thread on each. A dedicated interface exposes two fixed receive interrupt
moderation settings in microseconds. The workload digest identifies this
example's input bytes.

```python
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory

from forge.deployment import host

observed = host.Capabilities(
    node="fixture",
    kernel="6.8.0",
    facts=facts.model_copy(update={
        "online": (0, 1, 2, 3, 4),
        "processors": {i: ("popcnt", "sse2") for i in range(5)},
    }),
    allowed=(1, 2, 3, 4),
    cores=((0,), (1, 3), (2, 4)),
    reserved=(1, 2, 3, 4),
    affinity_writable=True,
    reversible_nice=(0, 5),
    interface=host.Interface(
        name="fixture0", driver="synthetic", dedicated=True,
        writable=True, adaptive=False, fixed_rx_usecs=(0, 16),
    ),
)
original = host.Settings(affinity=(1, 2, 3, 4), nice=0, rx_usecs=16)
candidate = host.Settings(affinity=(1, 2), nice=5, rx_usecs=0)
workload = sha256(b"example").hexdigest()
reviewed = host.plan(profile, artifact, observed, original, candidate, workload=workload)
with TemporaryDirectory() as temporary:
    fixture = host.Fixture.create(Path(temporary) / "host", observed, original)
    with fixture.trial(reviewed, attempt="first") as effective:
        assert effective == candidate
    assert fixture.effective() == original
    assert fixture.history("first").outcome == "completed"
```

The caller supplies ascending CPU groups, masks and supported values.
`allowed` describes effective allocation. `reserved` identifies CPUs under
exclusive trial ownership and must leave room for housekeeping. Every online
thread belongs to exactly one physical core. A selected core requires a full
reservation, including siblings outside the chosen mask. A normal scheduling
priority change requires permission in both directions. Receive moderation
changes require a dedicated writable interface, disabled adaptive moderation
and support for both values. Omit the interface and both moderation values for
a CPU-only rehearsal. Unsupported inputs raise `ValueError` before execution.

## Verify and restore

Review the complete plan before starting a trial. Keep an independent copy of
that plan and its attempt name outside the fixture if you need recovery.
Host-only changes preserve the compiled artifact. The capability fingerprint
binds each plan to its observed environment, including the kernel, driver,
effective allocation and permissions. Refresh the plan on any change.

The fixture obtains an exclusive lock and persists the reviewed restoration
state before applying any settings. Admission checks that even the largest
terminal record fits the 64 KiB history limit. It checks readback before yielding and
again after the workload. On failure or cancellation, it restores the prior
settings and verifies them before recording the outcome. Reuse requires a
fresh attempt name. A completed record describes the file-backed rehearsal
only. It conveys no performance result, workload correctness or deployment
authority.

If a process exits abruptly or restoration cannot be verified, `pending.json`
blocks later trials. Reopen with `host.Fixture(root)` and call
`fixture.recover(reviewed, attempt="first")` with the original plan and
attempt name. If the machine or settings outside the requested change have
drifted, reconcile that discrepancy before retrying recovery. Never remove
the pending record to bypass a failed restoration.

Real privileges, effective thread placement, network activation, kernel
tuning, provisioning and performance claims require separate target-specific
verification. In particular, changing a moderation value cannot establish
effective busy polling or lower latency.
