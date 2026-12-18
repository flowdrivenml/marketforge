"""Explicit, unregistered snapshots. No database or notebook execution."""

import hashlib
import json
import math
import os
import re
import time
from collections.abc import Mapping, Sequence
from contextlib import ExitStack
from dataclasses import dataclass
from decimal import Decimal, InvalidOperation
from itertools import islice
from pathlib import Path
from typing import Any, Literal, Self
from uuid import UUID

from pydantic import BaseModel, ConfigDict, Field, model_validator

from forge.lab import RegisteredSource, Research, ResearchRows, StreamRequest, projects
from forge.lab.tracking import files

type Scalar = str | int | float | Decimal | bool
_LIMIT = 4 * 1024 * 1024


class _Record(BaseModel):
    model_config = ConfigDict(strict=True, extra="forbid")


class _Tag(_Record):
    type: Literal["bool", "str", "int", "float", "Decimal"]
    value: str

    @model_validator(mode="after")
    def canonical(self) -> Self:
        value = self.value
        decoded: Scalar
        match self.type:
            case "str":
                return self
            case "bool":
                decoded = value == "True"
            case "int":
                decoded = int(value)
            case "float":
                decoded = float(value)
            case "Decimal":
                try:
                    decoded = Decimal(value)
                except InvalidOperation as exc:
                    raise ValueError("Invalid Decimal.") from exc
        if _number(decoded)["value"] != value:
            raise ValueError("Noncanonical scalar.")
        return self


class _SavedMetric(_Record):
    value: _Tag
    meaning: str = Field(min_length=1)
    unit: str = Field(min_length=1)

    @model_validator(mode="after")
    def numeric(self) -> Self:
        if self.value.type in ("bool", "str"):
            raise ValueError("Expected a numeric metric.")
        return self


class _Membership(_Record):
    stream_id: str
    data_type: Literal["trades", "depth"]
    fingerprint: str | None
    observed_start_ns: int | None
    observed_end_ns: int | None
    membership_evidence: Literal[
        "registry file summary",
        "normalized manifest / footer",
        "merge manifest + footer rank statistics",
        "merge manifest + physical provenance",
        "merge manifest + physical provenance + registry file summary",
    ]
    matching_rows: int | None = Field(ge=0)
    reconstruction_rows: int | None = Field(default=None, ge=0)
    stream_rank: int | None = Field(default=None, ge=0, lt=2**32)
    instrument_id: int | None = None
    instrument_namespace: str | None = None
    exchange: str | None = None
    symbol: str | None = None
    instrument_type: str | None = None
    market_category: str | None = None
    base_asset: str | None = None
    quote_asset: str | None = None

    @model_validator(mode="after")
    def check(self) -> Self:
        first, last = self.observed_start_ns, self.observed_end_ns
        if (first, last) != (None, None) and not (
            first is not None and last is not None and -(2**63) <= first <= last < 2**63
        ):
            raise ValueError("Invalid observed timestamp envelope.")
        if self.reconstruction_rows is not None and (
            self.matching_rows is None
            or self.reconstruction_rows > self.matching_rows
            or (self.data_type == "trades" and self.reconstruction_rows)
        ):
            raise ValueError("Invalid reconstruction count.")
        # Discovery omits unknown identity fields, unlike nullable observations.
        for key in self.model_fields_set:
            if not _Membership.model_fields[key].is_required() and getattr(self, key) is None:
                raise ValueError("Unexpected null stream identity.")
        return self


class _Input(_Record):
    request: StreamRequest
    membership: _Membership
    registered: RegisteredSource | None = None
    local: str | None = None

    @model_validator(mode="after")
    def check(self) -> Self:
        r, m = self.request, self.membership
        if self.local is not None and "registered" not in self.model_fields_set:
            _location(self.local, ("root", "data"))
        elif self.registered is not None and "local" not in self.model_fields_set:
            if self.registered.model_fields_set != RegisteredSource.model_fields.keys():
                raise ValueError("Incomplete registered source.")
        else:
            raise ValueError("Expected one input source.")
        if (
            r.model_fields_set != StreamRequest.model_fields.keys()
            or r.stream_id != m.stream_id
            or r.kind != m.data_type
            or r.instrument_id is not None
            and r.instrument_id != m.instrument_id
            or r.fingerprint is not None
            and r.fingerprint != m.fingerprint
            or r.instrument_namespace is not None
            and m.instrument_namespace is not None
            and r.instrument_namespace != m.instrument_namespace
        ):
            raise ValueError("Inconsistent stream membership.")
        return self


def _location(key: str, roots: tuple[str, ...]) -> None:
    label, _, name = key.partition("/")
    if label not in roots or any(
        part in ("", ".", "..") or "\x00" in part for part in name.split("/")
    ):
        raise ValueError("Invalid evidence location.")


class _Result(_Record):
    version: Literal[1]
    project_id: UUID
    run_id: UUID
    parameters: dict[str, _Tag]
    metrics: dict[str, _SavedMetric]
    inputs: list[_Input]
    evidence_at_preparation: dict[str, str]
    artifacts: dict[str, str]

    @model_validator(mode="after")
    def validate_files(self) -> Self:
        for field in (self.artifacts, self.metrics, self.parameters):
            _names(tuple(field))
        evidence = self.evidence_at_preparation
        if "project/project.toml" not in evidence:
            raise ValueError("Missing project configuration fingerprint.")
        for key in evidence:
            _location(key, ("root", "data", "project"))
        for group in (self.artifacts, evidence):
            if any(
                not re.fullmatch(r"sha256:[0-9a-f]{64}:(0|[1-9][0-9]*)", v) for v in group.values()
            ):
                raise ValueError("Invalid file digest.")
        return self


class _Manifest(_Record):
    status: Literal["unregistered"]
    created_ns: int
    result: _Result
    sha256: str


class Metric(BaseModel):
    model_config = ConfigDict(strict=True, frozen=True, allow_inf_nan=False)
    value: int | Decimal | float
    meaning: str = Field(min_length=1)
    unit: str = Field(min_length=1)


@dataclass(frozen=True)
class Prepared:
    """Immutable serialized evidence and explicit copy sources."""

    payload: bytes
    sources: tuple[tuple[str, Path], ...]


@dataclass(frozen=True)
class Snapshot:
    directory: Path
    manifest: dict[str, Any]
    changes: tuple[str, ...]
    status: Literal["unregistered"] = "unregistered"


def _encode(item: object) -> bytes:
    return json.dumps(item, sort_keys=True, allow_nan=False, separators=(",", ":")).encode()


def _number(value: Scalar) -> dict[str, str]:
    if type(value) not in (int, float, str, bool, Decimal):
        raise ValueError("Expected a scalar.")
    if (
        isinstance(value, Decimal)
        and not value.is_finite()
        or isinstance(value, float)
        and not math.isfinite(value)
    ):
        raise ValueError("Expected a finite value.")
    return {"type": type(value).__name__, "value": str(value)}


def _names(names: Sequence[str]) -> None:
    if len(set(name.casefold() for name in names)) != len(names) or any(
        not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.-]{0,127}", name) or name.endswith(".")
        for name in names
    ):
        raise ValueError("Invalid or ambiguous name.")


def _path(project: Research, path: Path) -> str:
    for label, base in (("data", project.paths.data_root), ("root", project.paths.root)):
        if path.is_relative_to(base) and ".." not in path.parts:
            return f"{label}/{path.relative_to(base)}"
    raise ValueError("Select a local input within the checkout or configured data root.")


def _input(project: Research, rows: ResearchRows, evidence: dict[str, str]) -> dict[str, object]:
    request = rows.request
    source = rows.source
    record: dict[str, object] = {
        "request": request.model_dump(mode="json"),
        "membership": rows.membership,
    }
    if isinstance(source, RegisteredSource):
        record["registered"] = source.model_dump(mode="json")
        return record
    record["local"] = _path(project, source)
    dataset = project.market.open(source, strict=True)
    stream = dataset.select(
        stream_id=request.stream_id,
        kind=request.kind,
        instrument_id=request.instrument_id,
        fingerprint=request.fingerprint,
    )
    if stream.membership() != rows.membership or dataset.publication_path is None:
        raise ValueError("Selected input changed before preparation.")
    for path in (dataset.publication_path / "manifest.json", *stream.files):
        key = _path(project, path)
        if key not in evidence:
            evidence[key] = files.fingerprint(path)
    return record


def _current(project: Research) -> projects.Project:
    return projects.resolve(project.paths, project.project.id)


def prepare(
    project: Research,
    run_id: UUID,
    *,
    metrics: Mapping[str, Metric],
    parameters: Mapping[str, Scalar] | None = None,
    inputs: Sequence[ResearchRows] = (),
    artifacts: Mapping[str, Path] | None = None,
    source_files: Sequence[str] = (),
) -> Prepared:
    """Fingerprint current evidence, optionally including project-relative src/ files."""
    current = _current(project)
    if current != project.project or projects.configuration(current) != project.configuration:
        raise ValueError("Reopen the changed project before preparing a result.")
    if type(run_id) is not UUID:
        raise ValueError("Supply a stable run UUID.")
    parameters = parameters or {}
    artifacts = artifacts or {}
    for group in (metrics, parameters, artifacts):
        _names(tuple(group))
    evidence = {"project/project.toml": files.fingerprint(current.directory / "project.toml")}
    if project.notebook:
        if project.notebook.parent != current.directory / "notebooks":
            raise ValueError("Invalid notebook location.")
        evidence[f"project/notebooks/{project.notebook.name}"] = files.fingerprint(project.notebook)
    if isinstance(source_files, str):
        raise ValueError("Supply a sequence of project source paths.")
    for name in source_files:
        # Validate the original spelling before Path can normalize it.
        if type(name) is not str or "\\" in name:
            raise ValueError("Invalid project source path.")
        _location(name, ("src",))
        key = f"project/{name}"
        if key in evidence:
            raise ValueError("Duplicate project source path.")
        evidence[key] = files.fingerprint(current.directory / name)
    sources = tuple((name, path.absolute()) for name, path in sorted(artifacts.items()))
    payload = _encode(
        {
            "version": 1,
            "project_id": current.id,
            "run_id": str(run_id),
            "parameters": {k: _number(v) for k, v in parameters.items()},
            "metrics": {
                k: {"value": _number(v.value), "meaning": v.meaning, "unit": v.unit}
                for k, v in metrics.items()
            },
            "inputs": [_input(project, r, evidence) for r in inputs],
            "evidence_at_preparation": evidence,
            "artifacts": {name: files.fingerprint(path) for name, path in sources},
        }
    )
    _validate_payload(payload)
    return Prepared(payload, sources)


def _validate_payload(payload: bytes) -> _Result:
    if len(payload) > _LIMIT:
        raise ValueError("Oversized result.")
    result = _Result.model_validate_json(payload)
    if payload != _encode(result.model_dump(mode="json", exclude_unset=True)):
        raise ValueError("Noncanonical result.")
    return result


def _manifest(payload: bytes, created_ns: int) -> bytes:
    body = {"result": json.loads(payload), "created_ns": created_ns, "status": "unregistered"}
    encoded = _encode({**body, "sha256": hashlib.sha256(_encode(body)).hexdigest()})
    if len(encoded) > _LIMIT:
        raise ValueError("Manifest exceeds 4 MiB.")
    return encoded


def verify_snapshot(result: dict[str, Any], created_ns: int, digest: str) -> None:
    """Verify a detached registration against the original local manifest contract."""
    payload = _encode(result)
    _validate_payload(payload)
    if json.loads(_manifest(payload, created_ns))["sha256"] != digest:
        raise ValueError("Invalid snapshot digest.")


def _read_manifest(folder: int, project_id: str, run_id: UUID) -> dict[str, Any]:
    with os.scandir(folder) as entries:
        if {entry.name for entry in islice(entries, 3)} != {"manifest.json", "artifacts"}:
            raise ValueError("Incomplete or unexpected run contents.")
    with files.regular(folder, "manifest.json") as stream:
        raw = stream.read(_LIMIT + 1)
    if len(raw) > _LIMIT:
        raise ValueError("Oversized manifest.")
    model = _Manifest.model_validate_json(raw)
    doc = model.model_dump(mode="json", exclude_unset=True)
    result = doc["result"]
    if (
        type(result["version"]) is not int
        or result["project_id"] != project_id
        or result["run_id"] != str(run_id)
        or raw != _manifest(_encode(result), doc["created_ns"])
    ):
        raise ValueError("Invalid snapshot identity or digest.")
    return doc


def _verify(folder: int, project_id: str, run_id: UUID) -> dict[str, Any]:
    doc = _read_manifest(folder, project_id, run_id)
    expected: dict[str, str] = doc["result"]["artifacts"]
    with files.directory(folder, "artifacts") as artifacts:
        with os.scandir(artifacts) as entries:
            if {entry.name for entry in islice(entries, len(expected) + 1)} != set(expected):
                raise ValueError("Missing or unexpected artifacts.")
        for name, identity in expected.items():
            with files.regular(artifacts, name) as stream:
                if files.digest(stream) != identity:
                    raise ValueError(f"Corrupt artifact: {name}")
    return doc


@dataclass(frozen=True)
class Summary:
    run_id: UUID
    created_ns: int
    digest: str
    metrics: int
    artifacts: int
    status: Literal["unregistered"] = "unregistered"


@dataclass(frozen=True)
class Issue:
    entry: str
    reason: str


@dataclass(frozen=True)
class Inventory:
    project_id: str
    summaries: tuple[Summary, ...]
    issues: tuple[Issue, ...]
    next_offset: int | None
    truncated: bool


_SCAN_LIMIT = 4096


def discover(project: Research, *, offset: int = 0, limit: int = 25) -> Inventory:
    """Page through manifest summaries. Only inspect() verifies the saved files."""
    if type(offset) is not int or offset < 0 or type(limit) is not int or not 1 <= limit <= 100:
        raise ValueError("Expected a nonnegative offset and a limit from 1 to 100.")
    current = _current(project)
    summaries: list[Summary] = []
    issues: list[Issue] = []
    with ExitStack() as stack:
        try:
            root = projects.open_directory(stack, project.experiments / "runs")
        except FileNotFoundError:
            return Inventory(current.id, (), (), None, False)
        with os.scandir(root) as entries:
            names = [entry.name for entry in islice(entries, _SCAN_LIMIT)]
            truncated = next(entries, None) is not None
        candidates = sorted(n for n in names if not re.fullmatch(r"\.[0-9a-f-]{36}\.tmp", n))
        end = offset + limit
        for name in candidates[offset:end]:
            try:
                run = UUID(name)
                if str(run) != name:
                    raise ValueError
            except ValueError:
                issues.append(Issue(name, "Invalid run UUID"))
                continue
            try:
                with files.directory(root, name) as folder:
                    with files.directory(folder, "artifacts"):
                        doc = _read_manifest(folder, current.id, run)
            except OSError:
                issues.append(Issue(name, "Missing, unsafe or unreadable snapshot"))
                continue
            except ValueError:
                issues.append(Issue(name, "Invalid snapshot manifest"))
                continue
            result = doc["result"]
            summaries.append(
                Summary(
                    run,
                    doc["created_ns"],
                    doc["sha256"],
                    len(result["metrics"]),
                    len(result["artifacts"]),
                )
            )
    return Inventory(
        current.id,
        tuple(summaries),
        tuple(issues),
        end if end < len(candidates) else None,
        truncated,
    )


def inspect(project: Research, run_id: UUID) -> Snapshot:
    """Verify local integrity, reporting external evidence changes separately."""
    if type(run_id) is not UUID:
        raise ValueError("Expected a run UUID.")
    current = _current(project)
    path = project.experiments / "runs" / str(run_id)
    with ExitStack() as stack:
        folder = projects.open_directory(stack, path)
        doc = _verify(folder, current.id, run_id)
    changes: list[str] = []
    bases = {
        "root": project.paths.root,
        "data": project.paths.data_root,
        "project": current.directory,
    }
    for key, expected in doc["result"]["evidence_at_preparation"].items():
        label, _, name = key.partition("/")
        try:
            actual = files.fingerprint(bases[label] / name)
        except FileNotFoundError:
            changes.append(f"missing: {key}")
        except (OSError, ValueError):
            changes.append(f"unavailable: {key}")
        else:
            if actual != expected:
                changes.append(f"changed: {key}")
    for i, item in enumerate(doc["result"]["inputs"]):
        if "registered" in item:
            changes.append(f"registry not rechecked: input {i}")
    return Snapshot(path, doc, tuple(changes))


def publish(project: Research, prepared: Prepared) -> Snapshot:
    """Publish a complete run exclusively or verify an identical retry."""
    current = _current(project)
    checked = _validate_payload(prepared.payload)
    run_id = checked.run_id
    if current.id != str(checked.project_id):
        raise ValueError("Project mismatch.")
    name = str(run_id)
    manifest = _manifest(prepared.payload, time.time_ns())
    if tuple(key for key, _ in prepared.sources) != tuple(sorted(checked.artifacts)):
        raise ValueError("Artifact sources disagree with result.")
    with ExitStack() as stack:
        parent = projects.open_directory(stack, project.experiments / "runs", create=True)
        for directory in (
            project.experiments,
            project.experiments.parent,
            project.paths.root / "workspace",
        ):
            os.fsync(projects.open_directory(stack, directory))
        if not files.occupied(parent, name):
            with files.stage(parent) as (stage, folder):
                os.mkdir("artifacts", 0o700, dir_fd=folder)
                with files.directory(folder, "artifacts") as dest:
                    for key, path in prepared.sources:
                        with files.create(dest, key) as stream:
                            if files.fingerprint(path, copy_to=stream) != checked.artifacts[key]:
                                raise ValueError("Artifact changed after preparation.")
                    os.fsync(dest)
                with files.create(folder, "manifest.json") as stream:
                    stream.write(manifest)
                os.fsync(folder)
                _verify(folder, current.id, run_id)
                latest = projects.open_directory(stack, project.experiments / "runs")
                if not os.path.samestat(os.fstat(parent), os.fstat(latest)):
                    raise ValueError("Runs directory changed.")
                if _current(project) != current or not os.path.samestat(
                    os.fstat(folder), os.stat(stage, dir_fd=parent, follow_symlinks=False)
                ):
                    raise ValueError("Publication destination changed.")
                try:
                    files.commit(parent, stage, name)
                except FileExistsError:
                    pass
        os.fsync(parent)
        snapshot = inspect(project, run_id)
        if _encode(snapshot.manifest["result"]) != prepared.payload:
            raise ValueError("Conflicting immutable run.")
        return snapshot
