"""Offline target declarations and comparisons against explicitly supplied facts."""

from __future__ import annotations

import hashlib
import json
import os
import re
import stat
import tomllib
from contextlib import ExitStack
from dataclasses import dataclass
from typing import TYPE_CHECKING, Annotated, Literal

from pydantic import BaseModel, ConfigDict, Field, ValidationError, ValidationInfo, field_validator

if TYPE_CHECKING:
    from forge.shared.paths import ProjectPaths

_NAME = r"[A-Za-z0-9][A-Za-z0-9_.-]{0,127}"
_LIMIT = 64 * 1024
type Token = Annotated[str, Field(pattern=f"^{_NAME}$")]
type Version = Annotated[str, Field(pattern=r"^(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})$")]
type Count = Annotated[int, Field(ge=0)]
type Flags = tuple[Annotated[str, Field(pattern=r"^[a-z0-9_]+$")], ...]


class Record(BaseModel):
    model_config = ConfigDict(
        extra="forbid",
        strict=True,
        frozen=True,
        hide_input_in_errors=True,
        revalidate_instances="always",
    )


class _Requirements(Record):
    os_name: Token
    architecture: Token
    target: Token
    libc: Token
    min_glibc: Version
    cpu_flags: Flags
    min_writable_bytes: Count

    @field_validator("cpu_flags")
    @classmethod
    def canonical(cls, flags: Flags) -> Flags:
        if len(set(flags)) != len(flags):
            raise ValueError("Duplicate CPU flag.")
        return tuple(sorted(flags))


class Profile(_Requirements):
    version: int = Field(ge=1, le=1)
    ssh_alias: Token
    layout: str = Field(pattern=r"^(/[A-Za-z0-9_][A-Za-z0-9._-]*)+$")

    @field_validator("os_name", "architecture", "target", "libc")
    @classmethod
    def supported(cls, value: str, info: ValidationInfo) -> str:
        platform = {
            "os_name": "linux",
            "architecture": "x86_64",
            "target": "x86_64-unknown-linux-gnu",
            "libc": "glibc",
        }
        if not info.field_name or value != platform[info.field_name]:
            raise ValueError("Unsupported target platform.")
        return value


class ArtifactRequirements(_Requirements):
    instance: Token


type Digest = Annotated[str, Field(pattern=r"^[a-f0-9]{64}$")]
type _Text = Annotated[str, Field(min_length=1, max_length=8192)]
type _Feature = Annotated[str, Field(pattern=r"^[a-z0-9_.-]{1,128}$")]


class _Cpu(Record):
    flag: Literal["-Ctarget-cpu=x86-64-v2"]
    rust_features: list[_Feature] = Field(min_length=1, max_length=256)
    linux_flags: list[_Feature] = Field(min_length=1, max_length=256)

    @field_validator("rust_features", "linux_flags")
    @classmethod
    def ordered(cls, names: list[str]) -> list[str]:
        if sorted(set(names)) != names:
            raise ValueError("Invalid feature list.")
        return names


class _Compiler(Record):
    rustc: _Text
    cargo: _Text
    target: Literal["x86_64-unknown-linux-gnu"]
    tools: dict[_Text, Digest] = Field(min_length=1, max_length=128)
    environment: Digest
    profile: Literal["release", "thin-lto", "x86-64-v2"]
    cpu: _Cpu | None = Field(default=None, exclude_if=lambda value: value is None)


class _Recipe(Record):
    compiler: _Compiler
    files: dict[_Text, Digest] = Field(min_length=1, max_length=4096)
    graph: list[_Text] = Field(min_length=1, max_length=4096)


class _Manifest(Record):
    recipe: _Recipe
    build: Digest
    executable: Digest


def canonical_json(record: Record) -> bytes:
    return json.dumps(record.model_dump(), sort_keys=True, separators=(",", ":")).encode()


def from_manifest(
    raw: bytes,
    *,
    build: str,
    executable: str,
    instance: str,
    min_glibc: str,
    min_writable_bytes: int,
    trusted_cpu: dict[str, object] | None = None,
) -> ArtifactRequirements:
    """Check a canonical receipt against independent pins and explicit deployment floors."""
    try:
        if type(raw) is not bytes or len(raw) > 256 * 1024:
            raise ValueError
        manifest = _Manifest.model_validate_json(raw)
        # Exact byte equality also rejects duplicate keys, explicit null CPU and padding.
        if (
            type(build) is not str
            or type(executable) is not str
            or manifest.build != build
            or manifest.executable != executable
            or canonical_json(manifest) != raw
            or hashlib.sha256(canonical_json(manifest.recipe)).hexdigest() != build
        ):
            raise ValueError
        compiler = manifest.recipe.compiler
        hosts = [line[6:] for line in compiler.rustc.splitlines() if line.startswith("host: ")]
        if hosts != [compiler.target]:
            raise ValueError
        if compiler.profile == "x86-64-v2":
            if compiler.cpu is None or compiler.cpu != _Cpu.model_validate(trusted_cpu):
                raise ValueError
            flags = tuple(compiler.cpu.linux_flags)
        else:
            if compiler.cpu is not None:
                raise ValueError
            flags = ()
        return ArtifactRequirements(
            instance=instance,
            os_name="linux",
            architecture="x86_64",
            target=compiler.target,
            libc="glibc",
            min_glibc=min_glibc,
            cpu_flags=flags,
            min_writable_bytes=min_writable_bytes,
        )
    except ValueError:
        raise ValueError("Invalid pinned build or deployment requirements.") from None


class Facts(Record):
    """Synthetic observations. None means unknown, including for individual CPU flag sets."""

    os_name: Token | None = None
    architecture: Token | None = None
    target: Token | None = None
    libc: Token | None = None
    libc_version: Version | None = None
    online: tuple[Count, ...] | None = None
    processors: dict[Count, Flags | None] = Field(default_factory=dict[int, Flags | None])
    layout: str | None = None
    writable: bool | None = None
    writable_bytes: Count | None = None


@dataclass(frozen=True)
class Comparison:
    missing: tuple[str, ...]
    mismatches: tuple[str, ...]

    @property
    def outcome(self) -> Literal["incompatible", "incomplete", "compatible"]:
        if self.mismatches:
            return "incompatible"
        return "incomplete" if self.missing else "compatible"


def _read(paths: ProjectPaths, name: str) -> bytes:
    directory = paths.config_dir / "targets"
    if not directory.is_absolute() or ".." in directory.parts:
        raise ValueError("Invalid configuration directory.")
    with ExitStack() as stack:
        flags = os.O_DIRECTORY | os.O_RDONLY | os.O_NOFOLLOW
        parent = os.open(directory.anchor, flags)
        stack.callback(os.close, parent)
        for part in directory.parts[1:]:
            parent = os.open(part, flags, dir_fd=parent)
            stack.callback(os.close, parent)
        filename = f"{name}.toml"
        fd = os.open(filename, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=parent)
        with os.fdopen(fd, "rb") as stream:
            info = os.fstat(fd)
            if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                raise ValueError("Expected an unaliased regular target profile.")
            raw = stream.read(_LIMIT + 1)
            if len(raw) > _LIMIT:
                raise ValueError("Oversized target profile.")
            after = os.stat(filename, dir_fd=parent, follow_symlinks=False)
            if not os.path.samestat(info, after) or info.st_ctime_ns != after.st_ctime_ns:
                raise ValueError("Target profile changed during inspection.")
            return raw


def load_profile(paths: ProjectPaths, name: str) -> Profile:
    """Load a single local v1 profile. Never include untrusted configuration in errors."""
    if type(name) is not str or not re.fullmatch(_NAME, name):
        raise ValueError("Invalid target name.")
    try:
        raw = _read(paths, name)
    except OSError:
        raise ValueError("Target profile unavailable.") from None
    try:
        fields = tomllib.loads(raw.decode("utf-8"))
    except (ValueError, RecursionError):
        raise ValueError("Invalid target TOML.") from None
    if isinstance(fields.get("cpu_flags"), list):
        fields["cpu_flags"] = tuple(fields["cpu_flags"])
    try:
        return Profile.model_validate(fields)
    except ValidationError as error:
        invalid = {
            str(item["loc"][0])
            for item in error.errors(include_input=False)
            if item["loc"] and item["loc"][0] in Profile.model_fields
        }
        label = ", ".join(sorted(invalid)) or "unknown field"
        raise ValueError(f"Invalid target profile ({label}).") from None


def _version(value: str) -> tuple[int, int]:
    major, minor = value.split(".")
    return int(major), int(minor)


def compare(
    profile: Profile, artifact: ArtifactRequirements, facts: Facts, *, bounded: bool = False
) -> Comparison:
    """Check all requirements. Bound expanded CPU diagnostics only for deployment receipts."""
    profile = Profile.model_validate(profile)
    artifact = ArtifactRequirements.model_validate(artifact)
    facts = Facts.model_validate(facts)
    missing: list[str] = []
    mismatches: list[str] = []
    for field in ("os_name", "architecture", "target", "libc"):
        expected = getattr(profile, field)
        if getattr(artifact, field) != expected:
            mismatches.append(f"artifact.{field}")
        actual = getattr(facts, field)
        if actual is None:
            missing.append(field)
        elif actual != expected:
            mismatches.append(field)

    if facts.libc_version is None:
        missing.append("libc_version")
    elif _version(facts.libc_version) < max(
        _version(profile.min_glibc), _version(artifact.min_glibc)
    ):
        mismatches.append("libc_version")

    required = set(profile.cpu_flags).union(artifact.cpu_flags)
    if not facts.online:
        missing.append("online")
    else:
        online = set(facts.online)
        if len(online) != len(facts.online) or facts.processors.keys() - online:
            mismatches.append("online")
        # Processor names and flags are ASCII without JSON escapes. Reserve room in
        # the 64 KiB receipt for the fixed fields and both omission counts.
        remaining = 48 * 1024
        unknown = absent = 0
        for cpu in sorted(online):
            flags = facts.processors.get(cpu)
            prefix = f"processors.{cpu}"
            if flags is None:
                if bounded and remaining < len(prefix) + 3:
                    unknown += 1
                else:
                    missing.append(prefix)
                    remaining -= len(prefix) + 3
                continue
            absent_flags = required.difference(flags)
            if absent:
                absent += len(absent_flags)
                continue
            for index, flag in enumerate(sorted(absent_flags)):
                cost = len(prefix) + len(flag) + 4
                if bounded and remaining < cost:
                    absent += len(absent_flags) - index
                    break
                mismatches.append(f"{prefix}.{flag}")
                remaining -= cost
        if unknown:
            missing.append(f"{unknown} unknown processors omitted")
        if absent:
            mismatches.append(f"{absent} missing processor flags omitted")

    if facts.layout is None:
        missing.append("layout")
    elif facts.layout != profile.layout:
        mismatches.append("layout")
    if facts.writable is None:
        missing.append("writable")
    elif not facts.writable:
        mismatches.append("writable")
    if facts.writable_bytes is None:
        missing.append("writable_bytes")
    elif facts.writable_bytes < max(profile.min_writable_bytes, artifact.min_writable_bytes):
        mismatches.append("writable_bytes")
    return Comparison(tuple(missing), tuple(mismatches))
