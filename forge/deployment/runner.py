"""One private offline trial target. Submission and execution have separate owners."""

import asyncio
import json
import os
import platform
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Any, Literal, Self
from uuid import UUID

from pydantic import Field, field_serializer, model_validator

from forge.features import reports, workloads
from forge.historical.archives.storage.files import disk
from forge.historical.engine import managed
from forge.historical.engine.process import EngineOutcomeUnknown
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import OwnershipConflictError, acquire_file_lock
from forge.shared.paths import ProjectPaths

from . import Digest, Record, canonical_json
from .release import digest, directory, read, read_record, sync, write


class Inputs(Record):
    target: Literal["paper", "spectra"]
    executable: Digest
    workload: Digest


class Host(Record):
    node: str
    kernel: str
    architecture: str
    cpus: tuple[int, ...]

    @classmethod
    def local(cls) -> Self:
        system = platform.uname()
        return cls(
            node=system.node,
            kernel=system.release,
            architecture=system.machine,
            cpus=tuple(sorted(os.sched_getaffinity(0))),
        )


class Trial(Record):
    id: UUID
    inputs: Inputs
    host: Host
    fee_bps: int | None = Field(default=None, ge=0, le=10_000)
    latency_ms: int | None = Field(default=None, ge=0, lt=2**64)
    threshold: int | None = Field(default=None, gt=0, lt=2**64)

    @field_serializer("id")
    def identity(self, value: UUID) -> str:
        return str(value)

    @model_validator(mode="after")
    def compatible(self) -> Self:
        if self.inputs.target == "paper":
            if self.threshold is not None:
                raise ValueError("Sampling thresholds apply to Spectra.")
        elif self.fee_bps is not None or self.latency_ms is not None:
            raise ValueError("Order terms apply to paper workloads.")
        return self


class Attempt(Record):
    id: UUID
    trial: Trial
    deadline_seconds: int = Field(default=30, gt=0, le=300)

    @field_serializer("id")
    def identity(self, value: UUID) -> str:
        return str(value)

    @property
    def pin(self) -> str:
        return digest(canonical_json(self))


type Phase = Literal["queued", "running", "completed", "cancelled", "interrupted", "failed"]
type Failure = Literal[
    "configuration", "timeout", "engine", "infrastructure", "unconfirmed", "correctness", "resource"
]

_FAILURES: dict[workloads.Cause, Failure] = {
    "invalid-input": "configuration",
    "executable": "configuration",
    "process-exit": "engine",
    "invalid-report": "correctness",
    "report-limit": "resource",
    "deadline": "timeout",
}


class Status(Record):
    attempt: Digest
    input_sha256: Digest
    state: Phase
    failure: Failure | None = None
    result_sha256: Digest | None = None
    # Keep prior canonical records byte-identical where no diagnostics exist.
    cause: workloads.Cause | None = Field(default=None, exclude_if=lambda value: value is None)
    returncode: int | None = Field(
        default=None, ge=-64, le=255, exclude_if=lambda value: value is None
    )

    @model_validator(mode="after")
    def consistent(self) -> Self:
        if (self.state == "completed") != (self.result_sha256 is not None) or (
            self.state == "failed"
        ) != (self.failure is not None):
            raise ValueError("Inconsistent trial outcome.")
        if (self.cause is not None and _FAILURES[self.cause] != self.failure) or (
            self.cause is None and self.failure in ("correctness", "resource")
        ):
            raise ValueError("Inconsistent trial failure cause.")
        match self.cause:
            case "process-exit":
                valid = bool(self.returncode)
            case "invalid-report" | "report-limit":
                valid = self.returncode == 0
            case "deadline":
                valid = True
            case None if self.state in ("cancelled", "interrupted"):
                valid = True
            case _:
                valid = self.returncode is None
        if not valid:
            raise ValueError("Inconsistent trial return code.")
        return self


class Receipt(Record):
    schema_version: Literal[1]
    target: Literal["paper", "spectra"]
    executable_sha256: Digest
    input_sha256: Digest
    report: reports.Paper | reports.Spectra

    def check(self, trial: Trial, expected: str) -> None:
        if (
            self.target != trial.inputs.target
            or self.executable_sha256 != trial.inputs.executable
            or self.input_sha256 != expected
            or (self.target == "paper") != isinstance(self.report, reports.Paper)
        ):
            raise ValueError("Trial receipt does not match the reviewed inputs.")


class Limits(Record):
    version: int = Field(default=1, ge=1, le=1)
    artifacts: int = Field(default=16, ge=2, le=1024)
    attempts: int = Field(default=32, ge=1, le=4096)


def initialize(path: Path, limits: Limits | None = None) -> None:
    """Create a fresh, separate target. Never adopt an existing deployment directory."""
    limits = Limits.model_validate(limits) if limits is not None else Limits()
    directory(path.parent)
    path.mkdir(mode=0o700)
    for name in ("artifacts", "attempts", "trials"):
        (path / name).mkdir()
    write(path / "limits.json", canonical_json(limits))
    sync(path.parent)


def _limits(root: Path) -> Limits:
    return read_record(directory(root) / "limits.json", Limits)


def _slot(root: Path, group: str, key: str) -> Path:
    return directory(directory(root) / group) / key


def _capacity(folder: Path, limit: int) -> None:
    for count, _ in enumerate(folder.iterdir(), 1):
        if count >= limit:
            raise ValueError(f"Trial target {folder.name} capacity exhausted.")


def _engine(root: Path, inputs: Inputs) -> ProjectPaths:
    # Execution changes cwd to the staged project after checking its pins.
    location = _slot(root, "artifacts", f"{inputs.target}-{inputs.executable}").absolute()
    return ProjectPaths(location, location / "data")


def _workload(root: Path, inputs: Inputs) -> Path:
    return _slot(root, "artifacts", f"{inputs.workload}.json")


def _manifest(inputs: Inputs) -> bytes:
    return json.dumps(
        {"schema_version": 1, "targets": {inputs.target: {"sha256": inputs.executable}}}
    ).encode()


def _verify(paths: ProjectPaths, inputs: Inputs) -> None:
    directory(paths.bin_dir)
    binary = managed.RESEARCH_TARGETS[inputs.target].installed_filename
    if (
        {item.name for item in paths.bin_dir.iterdir()} != {binary, "manifest.json"}
        or any(
            item.name not in (".bin", ".marketforge-engine.lock") for item in paths.root.iterdir()
        )
        or read(paths.bin_dir / "manifest.json", 0o400) != _manifest(inputs)
        or (paths.bin_dir / binary).lstat().st_size > 64 * 1024**2
    ):
        raise ValueError("Unexpected engine cache contents.")
    lock = paths.root / ".marketforge-engine.lock"
    if os.path.lexists(lock):
        read(lock, 0o600, limit=0)
    _, actual = workloads.verified(paths, inputs.target)
    if actual != inputs.executable:
        raise ValueError("Staged executable does not match the expected digest.")


class _InvalidInput(ValueError):
    """The workload bytes no longer match their reviewed identity."""


def _read_input(path: Path, inputs: Inputs) -> dict[str, Any]:
    data = read(path, 0o400, limit=8 * 1024**2)
    if digest(data) != inputs.workload:
        raise _InvalidInput("Workload digest mismatch.")
    return workloads.decode(inputs.target, data)


type Artifact = Literal["executable", "workload"]


def cached(root: Path, inputs: Inputs) -> frozenset[Artifact]:
    """Inspect disposable target artifacts without touching the workstation."""
    inputs = Inputs.model_validate(inputs)
    _limits(root)
    engines = _engine(root, inputs)
    workload = _workload(root, inputs)
    present: set[Artifact] = set()
    if os.path.lexists(engines.root):
        _verify(engines, inputs)
        present.add("executable")
    if os.path.lexists(workload):
        _read_input(workload, inputs)
        present.add("workload")
    return frozenset(present)


def evict(root: Path, inputs: Inputs, artifact: Artifact) -> None:
    """Explicitly remove one verified cache entry after checking pending references."""
    inputs = Inputs.model_validate(inputs)
    limits = _limits(root)
    with acquire_file_lock(root / "owner.lock"):
        if artifact not in ("executable", "workload") or artifact not in cached(root, inputs):
            raise ValueError("No matching verified artifact.")
        for index, folder in enumerate(directory(root / "attempts").iterdir()):
            if index >= limits.attempts:
                raise ValueError("Invalid target inventory.")
            spec = read_record(directory(folder) / "request.json", Attempt)
            if folder.name != str(spec.id):
                raise ValueError("Invalid attempt location.")
            pins = spec.trial.inputs
            used = (
                pins.workload == inputs.workload
                if artifact == "workload"
                else pins.target == inputs.target and pins.executable == inputs.executable
            )
            if used and status(root, spec).state in ("queued", "running"):
                raise ValueError("Artifact still needed by a pending attempt.")
        if artifact == "workload":
            path = _workload(root, inputs)
            path.unlink()
        else:
            paths = _engine(root, inputs)
            path = paths.root
            # Detach the complete cache entry before reclaiming its storage.
            with TemporaryDirectory(dir=path.parent) as tmp:
                path.rename(Path(tmp) / "retired")
        sync(path.parent)


def stage(root: Path, source: ProjectPaths, workload: Path, *, inputs: Inputs) -> None:
    """Copy missing managed objects only. Never accept a command or a binary path."""
    inputs = Inputs.model_validate(inputs)
    limits = _limits(root)
    with acquire_file_lock(root / "owner.lock"):
        paths = _engine(root, inputs)
        available = cached(root, inputs)
        if "executable" not in available:
            _capacity(paths.root.parent, limits.artifacts)
            with acquire_file_lock(source.root / ".marketforge-engine.lock"):
                binary, actual = managed.verified(source, inputs.target)
                raw = read(binary, limit=64 * 1024**2)
            if actual != inputs.executable or digest(raw) != inputs.executable:
                raise ValueError("Executable digest mismatch.")
            with TemporaryDirectory(dir=paths.root.parent) as temp:
                staging = ProjectPaths(Path(temp), Path(temp) / "data")
                staging.bin_dir.mkdir()
                write(staging.bin_dir / binary.name, raw, 0o500)
                write(staging.bin_dir / "manifest.json", _manifest(inputs), 0o400)
                _verify(staging, inputs)
                sync(staging.root)
                staging.root.rename(paths.root)
                sync(paths.root.parent)
        destination = _workload(root, inputs)
        if "workload" not in available:
            _capacity(destination.parent, limits.artifacts)
            raw = read(workload, limit=8 * 1024**2)
            if digest(raw) != inputs.workload:
                raise _InvalidInput("Workload digest mismatch.")
            workloads.decode(inputs.target, raw)
            write(destination, raw, 0o400)
            _read_input(destination, inputs)


def _prepare(root: Path, spec: Attempt) -> tuple[ProjectPaths, dict[str, Any], str]:
    trial = spec.trial
    if Host.local() != trial.host:
        raise ValueError("Target host or effective placement changed.")
    paths = _engine(root, trial.inputs)
    _verify(paths, trial.inputs)
    request = _read_input(_workload(root, trial.inputs), trial.inputs)
    for key in ("fee_bps", "latency_ms", "threshold"):
        value = getattr(trial, key)
        if value is not None:
            request[key] = value
    pin = digest(workloads.encode(trial.inputs.target, request))
    return paths, request, pin


def _folder(root: Path, spec: Attempt) -> Path:
    return _slot(root, "attempts", str(spec.id))


def status(root: Path, spec: Attempt) -> Status:
    spec = Attempt.model_validate(spec)
    folder = directory(_folder(root, spec))
    state = read_record(folder / "status.json", Status)
    if (
        state.attempt != spec.pin
        or read(folder / "request.json", 0o400) != canonical_json(spec)
        or read(_slot(root, "trials", str(spec.trial.id)), 0o400) != canonical_json(spec.trial)
    ):
        raise ValueError("Attempt identity or request changed.")
    return state


def submit(root: Path, spec: Attempt) -> Status:
    """Commit a reviewed request. An identical submission never starts another execution."""
    spec = Attempt.model_validate(spec)
    limits = _limits(root)
    with acquire_file_lock(root / "owner.lock"):
        folder = _folder(root, spec)
        if os.path.lexists(folder):
            return status(root, spec)
        _capacity(folder.parent, limits.attempts)
        if len(canonical_json(spec)) > 65536:
            raise ValueError("Oversized trial request.")
        _, _, pin = _prepare(root, spec)
        trial = _slot(root, "trials", str(spec.trial.id))
        if os.path.lexists(trial):
            if read(trial) != canonical_json(spec.trial):
                raise ValueError("Retry changed the trial definition.")
        else:
            _capacity(trial.parent, limits.attempts)
            write(trial, canonical_json(spec.trial), 0o400)
        state = Status(attempt=spec.pin, input_sha256=pin, state="queued")
        with TemporaryDirectory(dir=folder.parent) as tmp:
            write(Path(tmp) / "request.json", canonical_json(spec), 0o400)
            write(Path(tmp) / "status.json", canonical_json(state))
            Path(tmp).rename(folder)
            sync(folder.parent)
        return state


def _commit(
    folder: Path,
    current: Status,
    state: Phase,
    *,
    failure: Failure | None = None,
    result: Digest | None = None,
    cause: workloads.Cause | None = None,
    returncode: int | None = None,
) -> Status:
    updated = Status(
        attempt=current.attempt,
        input_sha256=current.input_sha256,
        state=state,
        failure=failure,
        result_sha256=result,
        cause=cause,
        returncode=returncode,
    )
    write(folder / "status.json", canonical_json(updated))
    return updated


def _requested(folder: Path, spec: Attempt) -> bool:
    try:
        if read(folder / "cancel", limit=64) != spec.pin.encode():
            raise ValueError("Cancellation request does not match the attempt.")
    except FileNotFoundError:
        return False
    return True


def reconcile(root: Path, spec: Attempt) -> Status:
    """Seal an abandoned claim only when neither its owner nor its engine holds it."""
    spec = Attempt.model_validate(spec)
    _limits(root)
    with acquire_file_lock(root / "owner.lock"):
        state = status(root, spec)
        folder = _folder(root, spec)
        if state.state == "running":
            return _commit(folder, state, "interrupted")
        if state.state == "queued" and _requested(folder, spec):
            return _commit(folder, state, "cancelled")
        return state


def cancel(root: Path, spec: Attempt) -> Status:
    """Request cancellation. A completed attempt always wins a late request."""
    state = status(root, spec)
    if state.state in ("queued", "running"):
        write(_folder(root, spec) / "cancel", spec.pin.encode())
        try:
            return reconcile(root, spec)
        except OwnershipConflictError:
            return status(root, spec)
    return state


async def execute(root: Path, spec: Attempt) -> Status:
    """Run one submitted request from an independently owned target event loop."""
    spec = Attempt.model_validate(spec)
    _limits(root)
    with acquire_file_lock(root / "owner.lock") as owner:
        state = status(root, spec)
        folder = _folder(root, spec)
        if state.state != "queued":
            return state
        if _requested(folder, spec):
            return _commit(folder, state, "cancelled")
        state = _commit(folder, state, "running")
        stopped: int | None = None
        try:
            paths, request, pin = await disk(_prepare, root, spec)
            if pin != state.input_sha256:
                raise _InvalidInput("Input changed since submission.")
            if _requested(folder, spec):
                return _commit(folder, state, "cancelled")
            task = asyncio.create_task(
                workloads.run(
                    paths,
                    spec.trial.inputs.target,
                    request,
                    deadline_seconds=300,
                    owner_fd=owner.fileno(),
                    expected_executable=spec.trial.inputs.executable,
                )
            )
            receipt: Receipt | None = None
            try:
                async with asyncio.timeout(spec.deadline_seconds):
                    while not task.done():
                        await asyncio.wait({task}, timeout=0.05)
                        if not task.done() and _requested(folder, spec):
                            break
                    else:
                        output = task.result()
                        try:
                            receipt = Receipt.model_validate(output)
                            receipt.check(spec.trial, pin)
                        except ValueError:
                            raise workloads.ReplayError(
                                "invalid-report", "Invalid engine receipt.", 0
                            ) from None
            finally:
                if not task.done():
                    task.cancel()
                    try:
                        await task
                    except workloads.Interrupted as exc:
                        stopped = exc.returncode
                    except asyncio.CancelledError:
                        pass
            if receipt is None:
                return _commit(folder, state, "cancelled", returncode=stopped)
            if Host.local() != spec.trial.host:
                raise ValueError("Target placement changed.")
            data = canonical_json(receipt)
            await disk(write, folder / "result.json", data, 0o400)
        except asyncio.CancelledError:
            _commit(folder, state, "interrupted", returncode=stopped)
            raise
        except TimeoutError:
            return _commit(
                folder, state, "failed", failure="timeout", cause="deadline", returncode=stopped
            )
        except EngineOutcomeUnknown:
            return _commit(folder, state, "failed", failure="unconfirmed")
        except workloads.ReplayError as exc:
            return _commit(
                folder,
                state,
                "failed",
                failure=_FAILURES[exc.cause],
                cause=exc.cause,
                returncode=exc.returncode,
            )
        except _InvalidInput:
            return _commit(folder, state, "failed", failure="configuration", cause="invalid-input")
        except ValueError:
            return _commit(folder, state, "failed", failure="configuration")
        except (MarketForgeError, OSError):
            return _commit(folder, state, "failed", failure="infrastructure")
        return _commit(folder, state, "completed", result=digest(data))


def result(root: Path, spec: Attempt, *, expected: str | None = None) -> Receipt:
    """Validate persisted results independently of the disposable executable cache."""
    state = status(root, spec)
    if state.state != "completed":
        raise ValueError("No committed result for this attempt.")
    if expected is not None and state.result_sha256 != expected:
        raise ValueError("Trial result pin mismatch.")
    raw = read(_folder(root, spec) / "result.json", 0o400, limit=17 * 1024**2)
    receipt = Receipt.model_validate_json(raw)
    if digest(raw) != state.result_sha256 or raw != canonical_json(receipt):
        raise ValueError("Invalid trial result.")
    receipt.check(spec.trial, state.input_sha256)
    return receipt
