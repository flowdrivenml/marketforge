"""Bounded, content-addressed Linux fixture releases and durable target files."""

import hashlib
import os
import stat
from pathlib import Path
from tempfile import TemporaryDirectory
from uuid import uuid4

from pydantic import Field

from . import ArtifactRequirements, Digest, Record, Token, canonical_json

# The only executable accepted by the fixture service. Run it from a release
# directory so readiness describes the bytes selected, even after a later switch.
PROGRAM = b"""#!/usr/bin/python3 -IS
import json, os, signal, socket
from pathlib import Path
root = Path(__file__).resolve().parent
config = json.loads((root / "instance.json").read_bytes())
if not config["ready"]:
    raise SystemExit(1)
address = os.environ["NOTIFY_SOCKET"]
if address.startswith("@"):
    address = "\\0" + address[1:]
with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as notify:
    notify.sendto(("STATUS=" + root.name + "\\nREADY=1").encode(), address)
signal.pause()
"""


class Config(Record):
    instance: Token
    revision: Token
    ready: bool


class Manifest(Record):
    version: int = Field(ge=1, le=1, default=1)
    source: Digest
    runtime: Token = "python3"
    requirements: ArtifactRequirements
    configuration: Digest
    executable: Digest


def digest(raw: bytes) -> str:
    return hashlib.sha256(raw).hexdigest()


class Package(Record):
    """The wire envelope is separate from the canonical release identity."""

    manifest: Manifest
    configuration: Config
    executable: str = Field(max_length=65536)

    @property
    def release(self) -> str:
        return digest(canonical_json(self.manifest))

    def verify(self, instance: str, expected: str) -> None:
        if (
            self.configuration.instance != instance
            or self.executable.encode() != PROGRAM
            or self != package(self.configuration)
            or self.release != expected
        ):
            raise ValueError("Invalid fixture release.")

    def files(self) -> dict[str, tuple[bytes, int]]:
        return {
            "manifest.json": (canonical_json(self.manifest), 0o444),
            "instance.json": (canonical_json(self.configuration), 0o444),
            "instance": (self.executable.encode(), 0o555),
        }


def package(config: Config) -> Package:
    """Map the known notify fixture to explicit Linux runtime requirements."""
    config = Config.model_validate(config)
    return Package(
        manifest=Manifest(
            source=digest(PROGRAM),
            requirements=ArtifactRequirements(
                instance=config.instance,
                os_name="linux",
                architecture="x86_64",
                target="x86_64-unknown-linux-gnu",
                libc="glibc",
                min_glibc="2.9",
                cpu_flags=("sse2",),
                min_writable_bytes=16384,
            ),
            configuration=digest(canonical_json(config)),
            executable=digest(PROGRAM),
        ),
        configuration=config,
        executable=PROGRAM.decode(),
    )


def directory(path: Path) -> Path:
    if path.resolve(strict=True) != path.absolute() or not path.is_dir():
        raise ValueError("Unsafe deployment directory.")
    return path


def read(path: Path, mode: int | None = None, *, limit: int = 65536) -> bytes:
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as stream:
        info = os.fstat(fd)
        if (
            not stat.S_ISREG(info.st_mode)
            or info.st_nlink != 1
            or (mode is not None and stat.S_IMODE(info.st_mode) != mode)
        ):
            raise ValueError("Invalid deployment file or permissions.")
        data = stream.read(limit + 1)
        if len(data) > limit:
            raise ValueError("Oversized deployment file.")
        return data


def read_record[T: Record](path: Path, model: type[T]) -> T:
    """Reject duplicate keys and noncanonical values in private persisted state."""
    raw = read(path)
    value = model.model_validate_json(raw)
    if canonical_json(value) != raw:
        raise ValueError("Malformed deployment record.")
    return value


def sync(path: Path) -> None:
    fd = os.open(path, os.O_DIRECTORY | os.O_RDONLY | os.O_NOFOLLOW)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def write(path: Path, data: bytes, mode: int = 0o600) -> None:
    temp = path.with_name(f".{uuid4().hex}")
    with temp.open("xb") as stream:
        os.fchmod(stream.fileno(), mode)
        stream.write(data)
        stream.flush()
        os.fsync(stream.fileno())
    temp.replace(path)
    sync(path.parent)


def inspect(path: Path, instance: str, release: str) -> Package:
    directory(path)
    config = read_record(path / "instance.json", Config)
    candidate = package(config)
    candidate.verify(instance, release)
    files = candidate.files()
    if {entry.name for entry in path.iterdir()} != files.keys() or any(
        read(path / name, mode) != data for name, (data, mode) in files.items()
    ):
        raise ValueError("Corrupt or unexpected release contents.")
    return candidate


def publish(root: Path, instance: str, candidate: Package) -> None:
    release = candidate.release
    candidate.verify(instance, release)
    final = directory(root / "releases") / release
    if not os.path.lexists(final):
        with TemporaryDirectory(dir=directory(root / "incoming")) as attempt:
            stage = Path(attempt)
            for name, (data, mode) in candidate.files().items():
                write(stage / name, data, mode)
            inspect(stage, instance, release)
            stage.chmod(0o755)
            stage.rename(final)
            sync(final.parent)
    inspect(final, instance, release)
