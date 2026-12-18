# Rehearse a Linux release

Use this offline exercise to check target compatibility and recover from failed activation. It runs a known fixture program in a child process on Linux. A private notification socket checks readiness. The process exits after verification and a local file represents the simulated supervisor state. The exercise never contacts the SSH alias or changes a system service.

## Prepare a target

In a private workspace with Forge installed, save the following as `data/.config/targets/demo.toml` under the default data root. The fixture supplies synthetic host facts. The Linux paths describe requirements only.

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

From the workspace root, prepare two independent services in Python.

```python
from forge.deployment.local import create_fixture
from forge.shared.paths import ProjectPaths

paths = ProjectPaths.resolve()
first = create_fixture(paths, "demo", "book")
collector = create_fixture(paths, "demo", "collector")
print(first)
```

Keep the first release ID. Preview its identity and requirements before activation.

```bash
host=workspace/deployments/demo
mf --json deploy demo book --fixture "$host" --plan
mf --json deploy demo collector --fixture "$host"
mf --json deploy demo book --fixture "$host"
mf --json deploy demo book --fixture "$host" --status
```

Check that the reported active release matches the preview. Reapplying a healthy release preserves its selection. Planning and status inspection leave the fixture unchanged.

## Recover a failed candidate

In the same Python session, call `create_fixture(paths, "demo", "book", revision="v2", ready=False)`. Run the book activation again. Expect a nonzero exit even when rollback restores the original release. Check `outcome`, `rollback`, `active` and `ready` together. The collector keeps its own release. An interrupted attempt can leave a pending selection. Inspect status and retry the operation to reconcile it before proceeding.

Prepare a healthy v2 by omitting `ready=False`, activate it, then replace `RELEASE` with the first ID in the following command.

```bash
mf --json deploy demo book --fixture "$host" --rollback RELEASE
```

Keep mutable state and recordings outside the release directories. A rehearsal does not demonstrate host compatibility, systemd recovery or readiness of a generated Live instance. Remote operation remains gated on separate Linux VM verification.

## Use the workspace

In `mf tui`, open **Instances → Releases**. Search by target or instance name. Press **Enter** to preview a local candidate. **F2 → Service status** reads the current selection. **Deploy fixture** asks for confirmation and rechecks the reviewed release under the instance lock. Inspect **Attempt history** for earlier outcomes. **Roll back** lets you select a successful release and confirm its exact identity. A historical receipt describes one attempt. Refresh service status to check the present state.
