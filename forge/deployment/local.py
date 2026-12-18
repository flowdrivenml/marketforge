"""Offline deployment rehearsal using isolated target storage and notify sockets."""

import heapq
import os
import re
import socket
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from pydantic import TypeAdapter

from forge.shared.paths import ProjectPaths

from . import Digest, Facts, Token, canonical_json, load_profile
from .activation import REPORT, Activation, Report, enroll
from .release import PROGRAM, Config, directory, package, read, read_record, write


class FixtureService:
    """Observe an actual startup signal and model the persistent supervisor state."""

    def __init__(self, root: Path):
        self.root = root
        self.record = root / "supervisor.json"

    def running(self) -> str | None:
        data = read(self.record)
        return None if data == b"null" else TypeAdapter(Digest).validate_json(data)

    def stop(self) -> None:
        write(self.record, b"null")

    def start(self, release: str) -> None:
        with TemporaryDirectory() as temp, socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as sock:
            address = str(Path(temp) / "notify")
            sock.bind(address)
            # Never execute bytes from the target. Only our known program can
            # signal readiness. The trusted release root supplies its config.
            entry = (self.root / "current" / "instance").resolve(strict=True)
            with subprocess.Popen(
                [
                    sys.executable,
                    "-IS",
                    "-c",
                    "__file__ = " + repr(str(entry)) + "\n" + PROGRAM.decode(),
                ],
                env={"NOTIFY_SOCKET": address},
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            ) as child:
                try:
                    sock.settimeout(1)
                    if (
                        sock.recv(256) != f"STATUS={release}\nREADY=1".encode()
                        or child.poll() is not None
                    ):
                        raise OSError("Startup refused.")
                finally:
                    child.kill()
            write(self.record, f'"{release}"'.encode())


def create_fixture(
    paths: ProjectPaths,
    target: str,
    instance: str,
    fixture: Path | None = None,
    *,
    revision: str = "v1",
    ready: bool = True,
    facts: Facts | None = None,
) -> str:
    """Enroll an isolated fixture and prepare an explicit workstation candidate."""
    profile = load_profile(paths, target)
    config = Config(instance=instance, revision=revision, ready=ready)
    if fixture is None:
        parent = paths.root
        for part in ("workspace", "deployments"):
            child = parent / part
            child.mkdir(mode=0o700, exist_ok=True)
            parent = directory(child)
        fixture = parent / target
    if not fixture.exists():
        fixture.mkdir(mode=0o700)
    fixture = directory(fixture)
    marker = fixture / "fixture"
    if not os.path.lexists(marker) and not any(fixture.iterdir()):
        write(marker, target.encode())
    if read(marker) != target.encode():
        raise ValueError("Fixture target mismatch.")
    root = enroll(fixture, instance)
    if not os.path.lexists(root / "supervisor.json"):
        FixtureService(root).stop()
    if facts is not None or not os.path.lexists(fixture / "facts.json"):
        supplied = facts or Facts(
            os_name="linux",
            architecture="x86_64",
            target="x86_64-unknown-linux-gnu",
            libc="glibc",
            libc_version="2.36",
            online=(0,),
            processors={0: ("sse2",)},
            layout=profile.layout,
            writable=True,
            writable_bytes=1024**3,
        )
        write(fixture / "facts.json", canonical_json(supplied))
    write(root / "candidate.json", canonical_json(config))
    return package(config).release


def run(
    paths: ProjectPaths,
    target: str,
    instance: str,
    fixture: Path,
    *,
    plan: bool = False,
    status: bool = False,
    rollback: str | None = None,
    expected: str | None = None,
    reviewed: Report | None = None,
) -> Report:
    """Run one offline action. No host paths or aliases in the profile are used for I/O."""
    profile = load_profile(paths, target)
    instance = TypeAdapter(Token).validate_python(instance, strict=True)
    if read(directory(fixture) / "fixture") != target.encode():
        raise ValueError("Fixture target mismatch.")
    root = directory(directory(fixture / "instances") / instance)
    candidate = (
        None
        if status or rollback is not None
        else package(read_record(root / "candidate.json", Config))
    )
    transaction = Activation(
        root,
        target,
        instance,
        profile,
        lambda: read_record(fixture / "facts.json", Facts),
        FixtureService(root),
    )
    return transaction.run(
        candidate, plan=plan, status=status, rollback=rollback, expected=expected, reviewed=reviewed
    )


def inventory(
    paths: ProjectPaths, *, limit: int = 4096
) -> tuple[tuple[tuple[str, str, Path], ...], tuple[str, ...]]:
    """List enrolled local instances without contacting a target or starting a child."""
    base = paths.root / "workspace" / "deployments"
    if not base.exists():
        return (), ()

    def partial() -> tuple[tuple[tuple[str, str, Path], ...], tuple[str, ...]]:
        return tuple(sorted(entries)), ("Partial release inventory · scan limit reached.",)

    invalid = 0
    entries: list[tuple[str, str, Path]] = []
    with os.scandir(directory(base)) as hosts:
        for entry in hosts:
            if limit <= 0:
                return partial()
            limit -= 1
            host = Path(entry.path)
            try:
                load_profile(paths, host.name)
                if read(directory(host) / "fixture") != host.name.encode():
                    invalid += 1
                    continue
                with os.scandir(directory(host / "instances")) as instances:
                    for item in instances:
                        if limit <= 0:
                            return partial()
                        limit -= 1
                        instance = Path(item.path)
                        if instance.is_symlink() or not instance.is_dir():
                            invalid += 1
                            continue
                        try:
                            TypeAdapter(Token).validate_python(instance.name)
                        except ValueError:
                            invalid += 1
                            continue
                        entries.append((host.name, instance.name, host))
            except (ValueError, OSError):
                invalid += 1
    issues = (
        (f"Partial release inventory · {invalid} invalid or unavailable entries.",)
        if invalid
        else ()
    )
    return tuple(sorted(entries)), issues


def discover(paths: ProjectPaths) -> tuple[tuple[str, str, Path], ...]:
    return inventory(paths)[0]


_ATTEMPT = re.compile(r"[0-9]{20}-[0-9a-f]{32}")


def history(
    paths: ProjectPaths,
    target: str,
    instance: str,
    fixture: Path,
    *,
    before: str | None = None,
    limit: int = 20,
) -> tuple[Report, ...]:
    """Page the immutable local action reports, newest first."""
    if (
        type(limit) is not int
        or not 1 <= limit <= 100
        or (before is not None and not _ATTEMPT.fullmatch(before))
    ):
        raise ValueError("Invalid history cursor or page size.")
    load_profile(paths, target)
    TypeAdapter(Token).validate_python(instance, strict=True)
    if read(directory(fixture) / "fixture") != target.encode():
        raise ValueError("Fixture target mismatch.")
    log = directory(fixture / "instances" / instance / "attempts")
    with os.scandir(log) as listing:
        names = heapq.nlargest(
            limit,
            (
                entry.name[:-5]
                for entry in listing
                if entry.name.endswith(".json")
                and _ATTEMPT.fullmatch(entry.name[:-5])
                and (before is None or entry.name[:-5] < before)
            ),
        )
    return tuple(_report(log, target, instance, attempt) for attempt in names)


def _report(log: Path, target: str, instance: str, attempt: str) -> Report:
    data = read(log / f"{attempt}.json", 0o400)
    report = REPORT.validate_json(data, strict=True)
    if (
        report.attempt != attempt
        or report.recorded_ns != int(attempt[:20])
        or report.target != target
        or report.instance != instance
        or REPORT.dump_json(report) != data
    ):
        raise ValueError("Inconsistent deployment report.")
    return report


def recorded(paths: ProjectPaths, target: str, instance: str, attempt: str) -> Report:
    """Open one immutable local attempt by identity without scanning the history."""
    TypeAdapter(Token).validate_python(target, strict=True)
    TypeAdapter(Token).validate_python(instance, strict=True)
    if not _ATTEMPT.fullmatch(attempt):
        raise ValueError("Invalid attempt identity.")
    fixture = directory(paths.root / "workspace" / "deployments" / target)
    if read(fixture / "fixture") != target.encode():
        raise ValueError("Fixture target mismatch.")
    return _report(
        directory(fixture / "instances" / instance / "attempts"), target, instance, attempt
    )
