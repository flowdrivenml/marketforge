"""Cross a fixed SSH request and notify service boundary without external operations."""

import subprocess
import sys
from pathlib import Path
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

    def observe(self, path: Path) -> Facts:
        assert path == self.enrollment.root.parents[1]
        return Facts(
            os_name="linux",
            architecture="x86_64",
            target="x86_64-unknown-linux-gnu",
            libc="glibc",
            libc_version="2.32",
            online=(0,),
            processors={0: ("sse2",)},
            layout=str(path),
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
            state = "active" if self.active else "inactive"
            return (
                "LoadState=loaded\nType=notify\nUser=book\n"
                f"ActiveState={state}\nStatusText={self.active}\n"
            ).encode()
        if action == "stop":
            self.active = ""
        else:
            assert action == "start"
            current = (self.enrollment.root / "current").resolve(strict=True)
            if not Config.model_validate_json((current / "instance.json").read_bytes()).ready:
                raise TimeoutError
            self.active = current.name
        return b""

    def ssh(self, argv: tuple[str, ...], data: bytes, timeout: int) -> bytes:
        assert argv[-3:] == ("--", "lab-vm", "/usr/local/libexec/marketforge-deploy")
        assert argv[0] == "/usr/bin/ssh" and "-oStrictHostKeyChecking=yes" in argv
        assert timeout in {30, 120}
        return handle(data, self.enrollment, observe=self.observe, execute=self.control)


@pytest.fixture
def host(paths: ProjectPaths) -> Host:
    fields = load_profile(paths, "demo").model_dump()
    fields["layout"] = str(paths.root)
    enrollment = Enrollment(
        target="demo", instance="book", profile=Profile.model_validate(fields), account="book"
    )
    assert enroll(paths.root, "book") == enrollment.root
    return Host(enrollment)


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
    assert enroll(info.root.parents[1], "book") == info.root
    assert exchange(activate, host.ssh).outcome == "unchanged"
    assert host.operations.count("start") == 1
    bad = package(Config(instance="book", revision="v2", ready=False))
    result = exchange(activate.model_copy(update={"upload": bad, "release": bad.release}), host.ssh)
    assert not result.ok and result.rollback == "restored" and result.active == artifact.release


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


def test_probe_reads_kernel_and_filesystem_evidence(tmp_path: Path) -> None:
    from io import StringIO
    from types import SimpleNamespace

    from forge.deployment.linux import probe

    def open_inventory(file: Path) -> StringIO:
        assert file == Path("/proc/cpuinfo")
        return StringIO("processor: 0\nflags: sse2\n\nprocessor: 2\nflags: sse2 popcnt\n")

    with (
        patch.object(Path, "read_text", side_effect=["0,2", "0,2", "0,2", "0"]),
        patch.object(Path, "open", new=open_inventory),
        patch("os.confstr", return_value="glibc 2.37"),
        patch("os.uname", return_value=SimpleNamespace(sysname="Linux", machine="x86_64")),
        patch("os.access", return_value=True),
        patch("os.statvfs", return_value=SimpleNamespace(f_bavail=4, f_frsize=4096, f_flag=0)),
    ):
        facts = probe(tmp_path)
        assert facts.online == (0, 2)
        assert facts.processors[2] == ("sse2", "popcnt")
        assert facts.writable and facts.writable_bytes == 16384
        assert facts.libc_version == "2.37"
        with pytest.raises(ValueError, match="Indeterminate"):
            probe(tmp_path)
