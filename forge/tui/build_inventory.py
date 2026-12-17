"""Read historical Builder metadata without importing or invoking Workshop."""

import hashlib
import json
import os
import re
import stat
from collections.abc import Generator
from contextlib import contextmanager
from dataclasses import dataclass
from itertools import islice
from pathlib import Path
from typing import cast

_KINDS = ("depth", "trades")
_DIGEST = r"[0-9a-f]{64}"
_RECEIPT = re.compile(rf"assessment-({_DIGEST})\.json")
_MAX_ENTRIES = 4096
_MAX_RECORDS = 512
_MAX_BYTES = 256 * 1024


@dataclass(frozen=True, order=True)
class Key:
    kind: str
    digest: str


@dataclass(frozen=True)
class Build:
    key: Key
    error: str = ""
    selection: str = ""
    build: str = ""
    executable: str = ""
    status: str = ""
    composition: str = ""
    roles: tuple[str, ...] = ()
    limits: str = ""
    profile: str = ""
    target: str = ""
    gaps: tuple[str, ...] = ()

    def matches(self, query: str) -> bool:
        fields = (
            self.key.kind,
            self.key.digest,
            self.selection,
            self.build,
            self.executable,
            self.status,
            self.composition,
            self.profile,
            self.target,
            self.error,
            *self.roles,
        )
        return any(query in field.casefold() for field in fields)


@dataclass(frozen=True)
class Page:
    rows: tuple[Build, ...]
    total: int
    issues: tuple[str, ...]


@contextmanager
def _directory(name: str | Path, parent: int | None = None) -> Generator[int]:
    fd = os.open(name, os.O_DIRECTORY | os.O_NOFOLLOW | os.O_RDONLY, dir_fd=parent)
    try:
        yield fd
    finally:
        os.close(fd)


@contextmanager
def _store(root: Path, kind: str) -> Generator[int]:
    with (
        _directory(root) as project,
        _directory("target", project) as target,
        _directory("workshop", target) as workshop,
        _directory(kind, workshop) as store,
    ):
        yield store


type Document = dict[str, object]


def _unique(items: list[tuple[str, object]]) -> Document:
    obj = dict(items)
    if len(obj) != len(items):
        raise ValueError("Duplicate field")
    return obj


def _object(value: object) -> Document:
    if not isinstance(value, dict):
        raise ValueError("Expected object")
    return cast(Document, value)


def _token(value: object, pattern: str = r"[a-zA-Z0-9_.-]{1,96}") -> str:
    if not isinstance(value, str) or not re.fullmatch(pattern, value):
        raise ValueError("Invalid metadata field")
    return value


def _read(parent: int, name: str) -> Document:
    fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=parent)
    with os.fdopen(fd, "rb") as stream:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise ValueError("Invalid file")
        data = stream.read(_MAX_BYTES + 1)
    if len(data) > _MAX_BYTES:
        raise ValueError("Oversized metadata")
    return _object(json.loads(data.decode("utf-8"), object_pairs_hook=_unique))


def _digest(obj: Document) -> str:
    # Match workshop.conformance.evidence.canonical, including ASCII escaping.
    canonical = json.dumps(obj, sort_keys=True, allow_nan=False, separators=(",", ":"))
    return hashlib.sha256(canonical.encode()).hexdigest()


def _limits(spec: Document) -> str:
    if "limits" not in spec:
        return ""
    fields: list[str] = []
    for name, count in sorted(_object(spec["limits"]).items()):
        if name not in ("sockets", "book_slots"):
            raise ValueError("Unknown limit")
        if count is not None:
            if type(count) is not int or count < 0:
                raise ValueError("Invalid limit")
            fields.append(f"{name}={count}")
    return ", ".join(fields)


def _roles(nodes: Document) -> tuple[tuple[str, ...], tuple[str, ...]]:
    if not 1 <= len(nodes) <= 128:
        raise ValueError("Invalid role inventory")
    gaps: list[str] = []
    for role, value in sorted(nodes.items()):
        _token(role)
        node = _object(value)
        _token(node["identity"], _DIGEST)
        statuses = {
            _token(_object(finding)["status"]) for finding in _object(node["requirements"]).values()
        }
        if not statuses <= {"verified", "declared", "unresolved", "incompatible"}:
            raise ValueError("Invalid finding")
        gaps.extend(f"{role} {status}" for status in sorted(statuses - {"verified"}))
    return tuple(sorted(nodes)), tuple(gaps)


def _load(store: int, key: Key) -> Build:
    try:
        receipt = _read(store, f"assessment-{key.digest}.json")
        if _digest(receipt) != key.digest:
            return Build(key, "Assessment digest mismatch")
        plan = _object(receipt["plan"])
        selection = _token(receipt["selection"], _DIGEST)
        composition = _token(receipt["composition"])
        if receipt["compiled"] is not True or composition != plan["composition"]:
            return Build(key, "Inconsistent assessment")
        roles, gaps = _roles(_object(plan["nodes"]))
        limits = _limits(_object(plan["specification"]))
        status = _token(plan["status"])
        artifact = _token(receipt["artifact"], rf"{_DIGEST}-{_DIGEST}")
        build, executable = artifact.split("-")
        with _directory(artifact, store) as folder:
            manifest = _read(folder, "manifest.json")
        recipe = _object(manifest["recipe"])
        if (
            manifest["build"] != build
            or manifest["executable"] != executable
            or _digest(recipe) != build
        ):
            return Build(key, "Manifest mismatch")
        compiler = _object(recipe["compiler"])
        return Build(
            key,
            selection=selection,
            build=build,
            executable=executable,
            status=status,
            composition=composition,
            roles=roles,
            limits=limits,
            gaps=gaps,
            profile=_token(compiler["profile"]),
            target=_token(compiler["target"]),
        )
    except OSError:
        return Build(key, "Metadata unavailable")
    except (ValueError, KeyError, RecursionError, OverflowError):
        return Build(key, "Invalid metadata")


def detail(root: Path, key: Key) -> Build:
    """Read both records again, including on a refresh of the same key."""
    if key.kind not in _KINDS or not re.fullmatch(_DIGEST, key.digest):
        raise ValueError("Invalid assessment key")
    try:
        with _store(root, key.kind) as store:
            return _load(store, key)
    except OSError:
        return Build(key, "Store unavailable")


def scan(root: Path, *, query: str = "", page: int = 0, size: int = 25) -> Page:
    """Filter the bounded inventory, then return a zero-based page in key order."""
    if page < 0 or not 1 <= size <= 100:
        raise ValueError("Invalid page")
    rows: list[Build] = []
    issues: list[str] = []
    needle = query.strip().casefold()
    for kind in _KINDS:
        try:
            with _store(root, kind) as store, os.scandir(store) as entries:
                names = [entry.name for entry in islice(entries, _MAX_ENTRIES + 1)]
                keys = sorted(
                    Key(kind, match[1])
                    for name in names[:_MAX_ENTRIES]
                    if (match := _RECEIPT.fullmatch(name))
                )
                if len(names) > _MAX_ENTRIES or len(keys) > _MAX_RECORDS:
                    issues.append(f"{kind} scan incomplete")
                for key in keys[:_MAX_RECORDS]:
                    row = _load(store, key)
                    if row.matches(needle):
                        rows.append(row)
        except FileNotFoundError:
            continue
        except OSError:
            issues.append(f"{kind} store unavailable")
    start = page * size
    return Page(tuple(rows[start : start + size]), len(rows), tuple(issues))
