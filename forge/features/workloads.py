"""One bounded research invocation of a checksum-verified local Rust engine."""

import asyncio
import hashlib
import json
import os
import stat
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Any, Literal, Never, cast

from forge.features import reports
from forge.historical.archives.storage.files import disk
from forge.historical.engine import managed
from forge.historical.engine.process import supervise
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import acquire_file_lock
from forge.shared.paths import ProjectPaths

_LIMITS = {"spectra": 8 * 1024**2, "paper": 1024**2}
_REPORT_LIMIT = 16 * 1024**2


type Cause = Literal[
    "invalid-input", "executable", "process-exit", "invalid-report", "report-limit", "deadline"
]


class ReplayError(MarketForgeError):
    """Keep the CLI diagnostic separate from fields safe for durable trial status."""

    def __init__(self, cause: Cause, message: str, returncode: int | None = None):
        super().__init__(message)
        self.cause: Cause = cause
        self.returncode = returncode


class Interrupted(asyncio.CancelledError):
    """The supervisor joined the cancelled engine and observed its exit."""

    def __init__(self, returncode: int):
        super().__init__()
        self.returncode = returncode


def verified(paths: ProjectPaths, target: str) -> tuple[Path, str]:
    try:
        return managed.verified(paths, target)
    except MarketForgeError as exc:
        raise ReplayError("executable", str(exc)) from exc


def _integer_only(_: str) -> Never:
    raise ValueError("Expected integer financial units.")


def _unique(items: list[tuple[str, Any]]) -> dict[str, Any]:
    value = dict(items)
    if len(value) != len(items):
        raise ValueError("Duplicate JSON field.")
    return value


def _decode(data: bytes, kind: Literal["engine report", "workload"]) -> dict[str, Any]:
    try:
        value = json.loads(
            data.decode("utf-8"),
            object_pairs_hook=_unique,
            parse_float=_integer_only,
            parse_constant=_integer_only,
        )
        if isinstance(value, dict):
            document = cast(dict[str, Any], value)
            if type(document.get("version")) is int and document["version"] == 1:
                return document
    except (ValueError, RecursionError):
        pass
    message = f"Expected a single {kind} object with integer units and version 1."
    if kind == "engine report":
        raise ReplayError("invalid-report", message, 0)
    raise ReplayError("invalid-input", message)


def read(target: str, path: Path) -> dict[str, Any]:
    """Accept only a bounded, ordinary JSON file. Never wait for a pipe writer."""
    if target not in _LIMITS:
        raise MarketForgeError("Unknown research engine.")
    fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW)
    with os.fdopen(fd, "rb") as stream:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise MarketForgeError("Expected a regular workload file.")
        data = stream.read(_LIMITS[target] + 1)
    return decode(target, data)


def decode(target: str, data: bytes) -> dict[str, Any]:
    """Decode bounded workload bytes after their source identity has been verified."""
    if target not in _LIMITS:
        raise MarketForgeError("Unknown research engine.")
    if len(data) > _LIMITS[target]:
        raise ReplayError("invalid-input", "Workload exceeds the engine input limit.")
    return _decode(data, "workload")


def encode(target: str, request: dict[str, Any]) -> bytes:
    """Bound and canonicalize a request for execution or identity verification."""
    if target not in _LIMITS:
        raise MarketForgeError("Unknown research engine.")
    try:
        data = json.dumps(request, allow_nan=False, sort_keys=True, separators=(",", ":")).encode()
    except (TypeError, ValueError, RecursionError) as exc:
        raise ReplayError("invalid-input", "Expected a finite JSON workload.") from exc
    if len(data) > _LIMITS[target]:
        raise ReplayError("invalid-input", "Workload exceeds the engine input limit.")
    return data


def _output(directory: Path, target: str, request: dict[str, Any], status: int) -> dict[str, Any]:
    if status:
        with (directory / "engine-stderr.log").open("rb") as log:
            reason = log.read(512).decode(errors="replace").strip()
        raise ReplayError("process-exit", f"{target} failed (exit {status}). {reason!r}", status)
    data = (directory / "engine-stdout.log").read_bytes()
    # The shared supervisor drains both streams but retains at most 16 MiB per log.
    if len(data) >= _REPORT_LIMIT:
        raise ReplayError(
            "report-limit", "Research report reached the capture limit. Narrow the request.", status
        )
    report = _decode(data, "engine report")
    try:
        if target == "spectra":
            keys = ("stream", "price_scale", "quantity_scale", "sampling", "threshold")
            reports.Spectra.model_validate(report).verify(request)
        else:
            keys = ("mode",)
            reports.Paper.model_validate(report).verify(request)
    except (ValueError, KeyError, TypeError, IndexError):
        raise ReplayError(
            "invalid-report", "The engine report does not match the v1 contract.", status
        ) from None
    if any(
        key not in request
        or type(report.get(key)) is not type(request[key])
        or report.get(key) != request[key]
        for key in keys
    ):
        raise ReplayError(
            "invalid-report", "The engine report does not match the requested workload.", status
        )
    return report


async def run(
    paths: ProjectPaths,
    target: str,
    request: dict[str, Any],
    *,
    deadline_seconds: float = 30,
    owner_fd: int | None = None,
    expected_executable: str | None = None,
) -> dict[str, Any]:
    """Replay a JSON workload and return the exact input and executable identities."""
    if target not in _LIMITS or not 0 < deadline_seconds <= 300:
        raise MarketForgeError("Expected a research target and a deadline of up to 300 seconds.")
    data = encode(target, request)
    expected = _decode(data, "workload")
    with TemporaryDirectory(prefix="mf-replay-") as tmp:
        directory = Path(tmp)
        source = directory / "request.json"
        await disk(source.write_bytes, data)
        # Exclude an engine replacement between verification and execution.
        with (
            acquire_file_lock(paths.root / ".marketforge-engine.lock"),
            source.open("rb") as stream,
        ):
            binary, digest = await disk(verified, paths, target)
            if expected_executable is not None and digest != expected_executable:
                raise ReplayError("executable", "Managed executable pin mismatch.")
            async with asyncio.timeout(deadline_seconds) as timer:
                code, interrupted = await supervise(
                    [str(binary)],
                    paths.root,
                    directory,
                    input_fd=stream.fileno(),
                    grace=1,
                    signal_is_interruption=False,
                    owner_fd=owner_fd,
                )
            if timer.expired():
                raise ReplayError("deadline", "Research workload timed out.", code)
            if interrupted:
                raise Interrupted(code)
            result = await disk(_output, directory, target, expected, code)
        return {
            "schema_version": 1,
            "target": target,
            "executable_sha256": digest,
            "input_sha256": hashlib.sha256(data).hexdigest(),
            "report": result,
        }
