"""Cross a fixed SSH request and notify service boundary without external operations."""

import socket
import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import pytest

from forge.deployment import Facts, Profile, canonical_json, load_profile
from forge.deployment.activation import enroll
from forge.deployment.linux import (
    Enrollment,
    Request,
    command,
    exchange,
    handle,
    helper,
    processors,
)
from forge.deployment.release import Config, package
from forge.shared.paths import ProjectPaths
from forge.tests.unit.test_deployment import paths as paths


class Host:
    def __init__(self, enrollment: Enrollment):
        self.enrollment = enrollment
        self.active = ""
        self.operations: list[str] = []
        self.space = 1 << 20
        self.child: subprocess.Popen[bytes] | None = None

    def stop(self) -> None:
        if self.child is not None:
            self.child.kill()
            self.child.wait(timeout=3)
            self.child = None
        self.active = ""

    def observe(self, path: Path) -> Facts:
        assert path == self.enrollment.root
        return Facts(
            os_name="linux",
            architecture="x86_64",
            target="x86_64-unknown-linux-gnu",
            libc="glibc",
            libc_version="2.32",
            online=(0,),
            processors={0: ("sse2",)},
            layout=self.enrollment.profile.layout,
            writable=True,
            writable_bytes=self.space,
        )

    def control(self, argv: tuple[str, ...], data: bytes, timeout: int) -> bytes:
        assert not data and timeout == 15
        assert argv[:3] == ("/usr/bin/systemctl", "--no-ask-password", "--no-pager")
        assert argv[-1] == "marketforge-book.service"
        action = argv[3]
        self.operations.append(action)
        if action == "show":
            if self.active:
                assert self.child is not None and self.child.poll() is None
            state = "active" if self.active else "inactive"
            binary = self.enrollment.root / "current" / "instance"
            pid = self.child.pid if self.child is not None else 0
            substate = "running" if self.active else "dead"
            return (
                f"NotifyAccess=main\nMainPID={pid}\nSubState={substate}\n"
                f"ExecStart={{ path={binary} ; argv[]={binary} ; ignore_errors=no ; pid=0 }}\n"
                "LoadState=loaded\nType=notify\nUser=book\n"
                f"ActiveState={state}\nStatusText={self.active}\n"
            ).encode()
        if action == "stop":
            self.stop()
        else:
            assert action == "start" and self.child is None
            with (
                TemporaryDirectory() as temp,
                socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as sock,
            ):
                address = str(Path(temp) / "notify")
                sock.bind(address)
                sock.settimeout(1)
                # Run just the installed, validated fixture through the current symlink.
                # This test owns the child's complete lifetime across requests.
                self.child = subprocess.Popen(
                    [sys.executable, "-IS", self.enrollment.root / "current" / "instance"],
                    env={"NOTIFY_SOCKET": address},
                    cwd=self.enrollment.root,
                    stdin=subprocess.DEVNULL,
                )
                status, ready = sock.recv(256).decode().splitlines()
                assert ready == "READY=1" and status.startswith("STATUS=")
                self.active = status.removeprefix("STATUS=")
        return b""

    def ssh(self, argv: tuple[str, ...], data: bytes, timeout: int) -> bytes:
        assert argv[-3:] == ("--", "lab-vm", "/usr/local/libexec/marketforge-deploy")
        assert argv[0] == "/usr/bin/ssh" and "-oStrictHostKeyChecking=yes" in argv
        assert timeout in {30, 120}
        return handle(data, self.enrollment, observe=self.observe, execute=self.control)


@pytest.fixture
def host(paths: ProjectPaths) -> Iterator[Host]:
    fields = load_profile(paths, "demo").model_dump()
    fields["layout"] = str(paths.root)
    enrollment = Enrollment(
        target="demo", instance="book", profile=Profile.model_validate(fields), account="book"
    )
    assert enroll(paths.root, "book") == enrollment.root
    fixture = Host(enrollment)
    try:
        yield fixture
    finally:
        fixture.stop()


def test_entry_point(host: Host, tmp_path: Path) -> None:
    assert b"Type=notify" in host.enrollment.unit_file()
    assert b"User=book" in host.enrollment.unit_file()
    binary = tmp_path / "entry"
    binary.write_bytes(helper())
    assert helper() == binary.read_bytes()
    # With no project on sys.path, malformed input must still reach the parser.
    result = subprocess.run(
        [sys.executable, "-I", binary],
        cwd=tmp_path,
        env={},
        input=b"{}",
        capture_output=True,
        timeout=5,
    )
    assert result.returncode == 1 and not result.stdout and not result.stderr
    with pytest.raises(ValueError):
        Enrollment.model_validate({**host.enrollment.model_dump(), "account": "root"})


def test_transport(host: Host) -> None:
    config = Config(instance="book", revision="v1", ready=True)
    artifact = package(config)
    info = host.enrollment
    preview = Request(
        action="plan",
        target=info.target,
        instance=info.instance,
        profile=info.profile,
        preview=config,
        release=artifact.release,
    )
    assert b'"executable":' not in canonical_json(preview)
    assert exchange(preview, host.ssh).outcome == "planned"
    assert set(host.operations) == {"show"}
    activate = Request(
        action="activate",
        target=info.target,
        instance=info.instance,
        profile=info.profile,
        upload=artifact,
        release=artifact.release,
    )
    host.space = 0
    assert exchange(activate, host.ssh).reasons == ("writable_bytes",)
    assert "stop" not in host.operations
    host.space = 1 << 20
    assert exchange(activate, host.ssh).ready
    first = host.child
    assert first is not None and first.poll() is None
    assert enroll(info.root.parents[1], "book") == info.root
    assert exchange(activate, host.ssh).outcome == "unchanged"
    assert host.operations.count("start") == 1 and host.child is first
    bad = package(Config(instance="book", revision="v2", ready=False))
    result = exchange(activate.model_copy(update={"upload": bad, "release": bad.release}), host.ssh)
    assert not result.ok and result.rollback == "restored" and result.active == artifact.release
    assert first.poll() is not None
    assert host.child is not None and host.child is not first and host.child.poll() is None


def test_reject_bad_envelope(host: Host) -> None:
    info = host.enrollment
    artifact = package(Config(instance="book", revision="v1", ready=True))
    request = Request(
        action="activate",
        target=info.target,
        instance=info.instance,
        profile=info.profile,
        upload=artifact,
        release=artifact.release,
    )
    data = canonical_json(request)
    for malformed in (
        data[:-1],
        data + b" ",
        data.replace(b'"demo"', b'"other"'),
        data.replace(b"python3 -IS", b"python3 -ES"),
        data.replace(artifact.release.encode(), b"f" * 64),
    ):
        with pytest.raises(ValueError):
            handle(malformed, info, observe=host.observe, execute=host.control)
    assert not host.operations
    with patch.object(subprocess, "run", side_effect=subprocess.TimeoutExpired("ssh", 5)):
        with pytest.raises(OSError, match="timed out"):
            exchange(request, command)


def test_processor_evidence() -> None:
    online, flags = processors("0-1,4\n", "processor: 0\nflags: ssse3 sse2\n\nprocessor: 4\n")
    assert online == (0, 1, 4)
    assert flags == {0: ("ssse3", "sse2"), 4: None}
    for invalid in ("0-3,1", "5-3", "-1", "0-999999"):
        with pytest.raises(ValueError):
            processors(invalid, "")


@pytest.mark.parametrize(
    ("allowed", "blocks", "readonly"),
    [(True, 4, False), (False, 4, False), (True, 0, False), (True, 4, True)],
)
def test_probe_reads_kernel_and_filesystem_evidence(
    host: Host, allowed: bool, blocks: int, readonly: bool
) -> None:
    import os
    from io import StringIO
    from types import SimpleNamespace

    from forge.deployment.linux import probe

    root = host.enrollment.root

    def access(path: str | Path, mode: int) -> bool:
        if path == "/usr/bin/python3":
            return True
        assert mode == os.W_OK | os.X_OK
        return allowed if path == root else not allowed

    def space(path: Path) -> SimpleNamespace:
        if path != root:
            return SimpleNamespace(f_bavail=0 if blocks else 4, f_frsize=4096, f_flag=0)
        return SimpleNamespace(
            f_bavail=blocks, f_frsize=4096, f_flag=os.ST_RDONLY if readonly else 0
        )

    def open_inventory(file: Path) -> StringIO:
        assert file == Path("/proc/cpuinfo")
        return StringIO("processor: 0\nflags: sse2\n\nprocessor: 2\nflags: sse2 popcnt\n")

    with (
        patch.object(Path, "read_text", side_effect=["0,2", "0,2", "0,2", "0"]),
        patch.object(Path, "open", new=open_inventory),
        patch("os.confstr", return_value="glibc 2.37"),
        patch("os.uname", return_value=SimpleNamespace(sysname="Linux", machine="x86_64")),
        patch("os.access", side_effect=access),
        patch("os.statvfs", side_effect=space),
    ):
        facts = probe(root)
        assert facts.online == (0, 2)
        assert facts.processors[2] == ("sse2", "popcnt")
        assert facts.layout == host.enrollment.profile.layout
        assert facts.writable == (allowed and not readonly)
        assert facts.writable_bytes == blocks * 4096
        assert facts.libc_version == "2.37"
        with pytest.raises(ValueError, match="Indeterminate"):
            probe(root)


def test_enrollment_plan_and_effective_service(host: Host) -> None:
    from forge.deployment.linux import Systemd, enrollment_plan
    from forge.deployment.release import digest

    info = host.enrollment
    plan = enrollment_plan(info, deploy_account="ship")
    assert plan == enrollment_plan(info, deploy_account="ship")
    assert plan.allowed_verbs == ("show", "start", "stop")
    assert plan.manage_unit == "marketforge-book.service"
    assert plan.root_owned_files[f"/etc/systemd/system/{info.unit}"] == (
        0o644,
        digest(info.unit_file()),
    )
    assert plan.root_owned_files["/usr/local/libexec/marketforge-deploy"] == (
        0o755,
        digest(helper()),
    )
    assert plan.writable_root == str(info.root)
    assert not host.operations
    for invalid in ("root", "book", "../x"):
        with pytest.raises(ValueError):
            enrollment_plan(info, deploy_account=invalid)

    for original, changed in (
        (b"argv[]=", b"argv[]=other "),
        (b"path=", b"path=/usr/bin/other"),
        (b"NotifyAccess=main", b"NotifyAccess=all"),
        (b"User=book", b"User=other"),
    ):

        def altered(
            argv: tuple[str, ...],
            data: bytes,
            timeout: int,
            old: bytes = original,
            new: bytes = changed,
        ) -> bytes:
            return host.control(argv, data, timeout).replace(old, new)

        with pytest.raises(OSError, match="enrollment"):
            Systemd(info, altered).running()
    assert set(host.operations) == {"show"}


def test_inconsistent_activation_replies_and_history(host: Host) -> None:
    import json

    from forge.deployment.activation import REPORT
    from forge.deployment.local import history
    from forge.shared.paths import ProjectPaths
    from forge.tests.unit.test_deployment import TOML

    info = host.enrollment
    artifact = package(Config(instance="book", revision="v1", ready=True))
    request = Request(
        action="activate",
        target=info.target,
        instance=info.instance,
        profile=info.profile,
        upload=artifact,
        release=artifact.release,
    )
    report = exchange(request, host.ssh)
    attempts = info.root / "attempts"
    retained = attempts / f"{report.attempt}.json"
    original = REPORT.dump_json(report)
    assert retained.read_bytes() == original
    layout = info.root.parents[1]
    (layout / "fixture").write_text(info.target)
    paths = ProjectPaths(layout, layout / "data")
    (paths.config_dir / "targets").mkdir(exist_ok=True, parents=True)
    (paths.config_dir / "targets/demo.toml").write_text(TOML)
    mutations: tuple[dict[str, object], ...] = (
        {"outcome": "activation-failed", "rollback": "failed", "attempt": None},
        {"rollback": "restored"},
        {"outcome": "undocumented"},
        {"pending": artifact.release},
        {"attempt": None, "recorded_ns": None},
        {"recorded_ns": 1},
        {"actions": []},
        {"action": "rollback"},
        {"ready": False},
        {"ok": False},
        {"outcome": "planned"},
    )
    for mutation in mutations:
        raw = json.dumps({**json.loads(original), **mutation}, separators=(",", ":")).encode()
        with pytest.raises(ValueError):
            exchange(request, lambda _argv, _data, _timeout, response=raw: response)
        retained.unlink()
        retained.write_bytes(raw)
        retained.chmod(0o400)
        with pytest.raises(ValueError):
            history(paths, "demo", "book", layout)


@pytest.mark.parametrize(
    ("substate", "pid"), [("running", "0"), ("running", ""), ("exited", "123"), ("dead", "0")]
)
def test_stale_notify_does_not_authorize_activation(host: Host, substate: str, pid: str) -> None:
    from forge.deployment.linux import Systemd

    def stale(argv: tuple[str, ...], data: bytes, timeout: int) -> bytes:
        return (
            host.control(argv, data, timeout)
            .replace(b"MainPID=0", f"MainPID={pid}".encode())
            .replace(b"SubState=dead", f"SubState={substate}".encode())
            .replace(b"ActiveState=inactive", b"ActiveState=active")
            .replace(b"StatusText=", b"StatusText=" + b"a" * 64)
        )

    with pytest.raises(OSError, match="readiness"):
        Systemd(host.enrollment, stale).running()


def test_many_cpu_rejections_survive_exchange(host: Host) -> None:
    flags = tuple(f"missing_{index}" for index in range(20))
    profile = Profile.model_validate({**host.enrollment.profile.model_dump(), "cpu_flags": flags})
    host.enrollment = host.enrollment.model_copy(update={"profile": profile})
    artifact = package(Config(instance="book", revision="v1", ready=True))
    request = Request(
        action="activate",
        target="demo",
        instance="book",
        profile=profile,
        upload=artifact,
        release=artifact.release,
    )
    cpus = tuple(range(128))
    facts = host.observe(host.enrollment.root).model_copy(
        update={"online": cpus, "processors": {cpu: ("sse2",) for cpu in cpus}}
    )
    with patch.object(host, "observe", return_value=facts):
        result = exchange(request, host.ssh)
    assert result.outcome == "incompatible" and result.attempt
    assert set(host.operations) == {"show"}
    omitted = len(flags) * len(cpus) - len(result.reasons) + 1
    assert omitted > 0 and result.reasons[-1] == f"{omitted} missing processor flags omitted"
