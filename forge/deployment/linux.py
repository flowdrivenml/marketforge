"""Linux notify-fixture adapters. Real VM operation is gated outside the fixture CLI."""

import os
import re
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass
from io import BytesIO
from pathlib import Path
from typing import Literal
from zipfile import ZipFile, ZipInfo

from pydantic import Field, model_validator

from . import Digest, Facts, Profile, Record, Token, canonical_json
from .activation import REPORT, Activation, Report
from .release import Config, Package, digest, directory, package, read

type Command = Callable[[tuple[str, ...], bytes, int], bytes]


def command(argv: tuple[str, ...], data: bytes, timeout: int) -> bytes:
    """Only invoked with fixed OpenSSH or systemctl argument vectors."""
    try:
        completed = subprocess.run(
            argv, input=data, capture_output=True, timeout=timeout, check=True
        )
    except subprocess.SubprocessError as exc:
        raise OSError("Deployment command failed or timed out.") from exc
    if len(completed.stdout) > 65536:
        raise OSError("Oversized deployment response.")
    return completed.stdout


class Enrollment(Record):
    target: Token
    instance: Token
    profile: Profile
    account: str = Field(pattern=r"^[a-z_][a-z0-9_-]{0,30}$")

    @model_validator(mode="after")
    def check_account(self) -> "Enrollment":
        if self.account == "root":
            raise ValueError("A separate fixture account is required.")
        return self

    @property
    def unit(self) -> str:
        return f"marketforge-{self.instance}.service"

    @property
    def root(self) -> Path:
        return Path(self.profile.layout) / "instances" / self.instance

    def unit_file(self) -> bytes:
        return (
            "[Unit]\nDescription=MarketForge deployment fixture\n"
            "[Service]\nType=notify\nNotifyAccess=main\n"
            f"User={self.account}\nExecStart={self.root}/current/instance\n"
            "TimeoutStartSec=10\nTimeoutStopSec=10\nRestart=no\n"
            "NoNewPrivileges=yes\nProtectSystem=strict\nPrivateTmp=yes\n"
        ).encode()


class EnrollmentPlan(Record):
    """Desired state only. The caller retains all provisioning authority."""

    deploy_account: str = Field(pattern=r"^[a-z_][a-z0-9_-]{0,30}$")
    service_account: Token
    writable_root: str
    service_read_only: tuple[str, ...]
    manage_unit: Token
    allowed_verbs: tuple[str, ...]
    root_owned_files: dict[str, tuple[int, Digest]]


def enrollment_plan(enrollment: Enrollment, *, deploy_account: str) -> EnrollmentPlan:
    """Bind the install inputs, service account and per-unit policy without applying them."""
    enrolled = Enrollment.model_validate(enrollment)
    if deploy_account in ("root", enrolled.account):
        raise ValueError("A separate deploy account is required.")
    return EnrollmentPlan(
        deploy_account=deploy_account,
        service_account=enrolled.account,
        writable_root=str(enrolled.root),
        service_read_only=(str(enrolled.root / "current"), str(enrolled.root / "releases")),
        manage_unit=enrolled.unit,
        allowed_verbs=("show", "start", "stop"),
        root_owned_files={
            "/usr/local/libexec/marketforge-deploy": (0o755, digest(helper())),
            f"/etc/marketforge/instances/{enrolled.instance}.json": (
                0o644,
                digest(canonical_json(enrolled)),
            ),
            f"/etc/systemd/system/{enrolled.unit}": (0o644, digest(enrolled.unit_file())),
        },
    )


@dataclass(frozen=True)
class Systemd:
    enrollment: Enrollment
    execute: Command

    def _call(self, verb: str, *args: str) -> bytes:
        return self.execute(
            (
                "/usr/bin/systemctl",
                "--no-ask-password",
                "--no-pager",
                verb,
                *args,
                self.enrollment.unit,
            ),
            b"",
            15,
        )

    def running(self) -> str | None:
        raw = self._call(
            "show",
            "--property=LoadState,Type,ActiveState,SubState,MainPID,StatusText,User,ExecStart,NotifyAccess",
        )
        rows = raw.decode().splitlines()
        fields = dict(line.split("=", 1) for line in rows)
        executable = re.escape(str(self.enrollment.root / "current" / "instance"))
        expected = (
            rf"\{{ path={executable} ; argv\[\]={executable} ; ignore_errors=no ; [^{{}}]*\}}"
        )
        if (
            len(fields) != len(rows)
            or not re.fullmatch(expected, fields.get("ExecStart", ""))
            or fields.get("NotifyAccess") != "main"
            or fields.get("LoadState") != "loaded"
            or fields.get("Type") != "notify"
            or fields.get("User") != self.enrollment.account
        ):
            raise OSError("Notify service enrollment mismatch.")
        pid = fields.get("MainPID", "")
        if fields.get("ActiveState") in {"inactive", "failed"} and pid == "0":
            return None
        release = fields.get("StatusText", "")
        if (
            fields.get("ActiveState") != "active"
            or fields.get("SubState") != "running"
            or not re.fullmatch(r"[1-9][0-9]{0,9}", pid)
            or not re.fullmatch(r"[a-f0-9]{64}", release)
        ):
            raise OSError("Service readiness is unknown.")
        return release

    def stop(self) -> None:
        self._call("stop")
        if self.running() is not None:
            raise OSError("Service still active.")

    def start(self, release: str) -> None:
        self._call("start")
        if self.running() != release:
            raise OSError("Selected release did not signal readiness.")


def processors(
    online: str, cpuinfo: str
) -> tuple[tuple[int, ...], dict[int, tuple[str, ...] | None]]:
    """Cross-check kernel online membership separately from per-CPU evidence."""
    indices: set[int] = set()
    for part in online.strip().split(","):
        if not re.fullmatch(r"[0-9]{1,6}(-[0-9]{1,6})?", part):
            raise ValueError("Malformed online CPU set.")
        start, _, stop = part.partition("-")
        low, high = int(start), int(stop or start)
        if high < low or high >= 65536:
            raise ValueError("Invalid online CPU range.")
        for cpu in range(low, high + 1):
            if cpu in indices:
                raise ValueError("Repeated online CPU.")
            indices.add(cpu)
    result: dict[int, tuple[str, ...] | None] = {}
    for block in cpuinfo.strip().split("\n\n"):
        fields = {
            k.strip(): v.strip() for k, _, v in (line.partition(":") for line in block.splitlines())
        }
        cpu = int(fields["processor"])
        if cpu in result:
            raise ValueError("Repeated processor.")
        result[cpu] = tuple(fields["flags"].split()) if "flags" in fields else None
    return tuple(sorted(indices)), result


def probe(root: Path) -> Facts:
    """Check storage on the enrolled instance mount, retaining the shared layout identity."""
    directory(root)
    if root.parent.name != "instances":
        raise ValueError("Expected an enrolled instance directory.")
    layout = root.parent.parent
    online = Path("/sys/devices/system/cpu/online")
    membership = online.read_text()
    with Path("/proc/cpuinfo").open() as source:
        cpuinfo = source.read(16 * 1024**2)
    if len(cpuinfo) == 16 * 1024**2 or membership != online.read_text():
        raise ValueError("Indeterminate processor inventory.")
    cpus, flags = processors(membership, cpuinfo)
    uname = os.uname()
    libc = os.confstr("CS_GNU_LIBC_VERSION")
    if not libc or not os.access("/usr/bin/python3", os.X_OK):
        raise ValueError("Required Linux fixture runtime unavailable.")
    family, version = libc.split()
    space = os.statvfs(root)
    return Facts(
        os_name=uname.sysname.lower(),
        architecture=uname.machine,
        target=f"{uname.machine}-unknown-linux-gnu",
        libc=family,
        libc_version=version,
        online=cpus,
        processors=flags,
        layout=str(layout),
        writable=os.access(root, os.W_OK | os.X_OK) and not bool(space.f_flag & os.ST_RDONLY),
        writable_bytes=space.f_bavail * space.f_frsize,
    )


class Request(Record):
    version: int = Field(default=1, ge=1, le=1)
    target: Token
    instance: Token
    profile: Profile
    action: Literal["plan", "status", "activate", "rollback"]
    preview: Config | None = None
    upload: Package | None = None
    release: Digest | None = None

    @model_validator(mode="after")
    def check_fields(self) -> "Request":
        if (self.preview is not None, self.upload is not None, self.release is not None) != (
            self.action == "plan",
            self.action == "activate",
            self.action != "status",
        ):
            raise ValueError("Invalid deployment request.")
        return self


def exchange(request: Request, execute: Command) -> Report:
    """Use existing OpenSSH trust. No shell substitution or remote arguments."""
    request = Request.model_validate(request)
    raw = execute(
        (
            "/usr/bin/ssh",
            "-T",
            "-oBatchMode=yes",
            "-oStrictHostKeyChecking=yes",
            "-oConnectTimeout=5",
            "-oClearAllForwardings=yes",
            "--",
            request.profile.ssh_alias,
            "/usr/local/libexec/marketforge-deploy",
        ),
        canonical_json(request),
        30 if request.action in ("plan", "status") else 120,
    )
    report = REPORT.validate_json(raw, strict=True)
    if (
        REPORT.dump_json(report) != raw
        or report.profile_sha256 != digest(canonical_json(request.profile))
        or report.preview != (request.action == "plan")
        or report.action != ("activate" if request.action == "plan" else request.action)
        or report.instance != request.instance
        or report.target != request.target
        or report.candidate != request.release
        or report.service != f"marketforge-{request.instance}.service"
        or report.build_target != request.profile.target
        or (
            report.ok
            and request.action in ("activate", "rollback")
            and (
                not report.ready
                or report.active != request.release
                or report.active != report.selected
                or report.pending is not None
            )
        )
    ):
        raise ValueError("Unexpected deployment response.")
    return report


def handle(
    data: bytes,
    enrolled: Enrollment,
    *,
    observe: Callable[[Path], Facts],
    execute: Command,
) -> bytes:
    """Single request for a trusted, locally enrolled identity and fixed service."""
    if len(data) > 65536:
        raise ValueError("Oversized deployment request.")
    req = Request.model_validate_json(data)
    if (
        canonical_json(req) != data
        or req.instance != enrolled.instance
        or req.target != enrolled.target
        or req.profile != enrolled.profile
    ):
        raise ValueError("Request does not match enrollment.")
    candidate = package(req.preview) if req.preview is not None else req.upload
    transaction = Activation(
        directory(enrolled.root),
        enrolled.target,
        enrolled.instance,
        enrolled.profile,
        lambda: observe(enrolled.root),
        Systemd(enrolled, execute),
    )
    result = transaction.run(
        candidate,
        plan=req.action == "plan",
        status=req.action == "status",
        rollback=req.release if req.action == "rollback" else None,
        expected=req.release,
    )
    return REPORT.dump_json(result)


def entry_point() -> int:
    """Read a single bounded request. Enrollment is administered outside SSH requests."""
    try:
        data = sys.stdin.buffer.read(65537)
        if len(data) > 65536:
            return 2
        identity = Request.model_validate_json(data).instance
        enrollment = Enrollment.model_validate_json(
            read(Path("/etc/marketforge/instances") / f"{identity}.json")
        )
        sys.stdout.buffer.write(handle(data, enrollment, observe=probe, execute=command))
    except (ValueError, OSError, KeyError):
        return 1
    return 0


def helper() -> bytes:
    """Reproducible zipapp for an enrolled Python 3.12+ target with Pydantic installed."""
    out = BytesIO()
    out.write(b"#!/usr/bin/python3 -I\n")
    with ZipFile(out, mode="a") as archive:
        archive.writestr(
            ZipInfo("__main__.py"),
            b"from runner.linux import entry_point\nraise SystemExit(entry_point())\n",
        )
        for name in ("__init__", "release", "activation", "linux"):
            archive.writestr(
                ZipInfo(f"runner/{name}.py"), Path(__file__).with_name(f"{name}.py").read_bytes()
            )
    return out.getvalue()
