"""One bounded research invocation of a checksum-verified local Rust engine."""

import asyncio
import hashlib
import json
import os
import stat
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Any, Never, cast

from forge.features import reports
from forge.historical.archives.storage.files import disk
from forge.historical.engine import managed
from forge.historical.engine.process import supervise
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import acquire_file_lock
from forge.shared.paths import ProjectPaths

_LIMITS = {"spectra": 8 * 1024**2, "paper": 1024**2}


def _integer_only(_: str) -> Never:
    raise ValueError("Expected integer financial units.")


def _unique(items: list[tuple[str, Any]]) -> dict[str, Any]:
    value = dict(items)
    if len(value) != len(items):
        raise ValueError("Duplicate JSON field.")
    return value


def _decode(data: bytes, kind: str) -> dict[str, Any]:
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
    raise MarketForgeError(f"Expected a single {kind} object with integer units and version 1.")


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
        raise MarketForgeError("Workload exceeds the engine input limit.")
    return _decode(data, "workload")


def encode(target: str, request: dict[str, Any]) -> bytes:
    """Bound and canonicalize a request for execution or identity verification."""
    if target not in _LIMITS:
        raise MarketForgeError("Unknown research engine.")
    try:
        data = json.dumps(request, allow_nan=False, sort_keys=True, separators=(",", ":")).encode()
    except (TypeError, ValueError, RecursionError) as exc:
        raise MarketForgeError("Expected a finite JSON workload.") from exc
    if len(data) > _LIMITS[target]:
        raise MarketForgeError("Workload exceeds the engine input limit.")
    return data


def _output(directory: Path, target: str, request: dict[str, Any], status: int) -> dict[str, Any]:
    if status:
        with (directory / "engine-stderr.log").open("rb") as log:
            reason = log.read(512).decode(errors="replace").strip()
        raise MarketForgeError(f"{target} failed (exit {status}). {reason!r}")
    data = (directory / "engine-stdout.log").read_bytes()
    # The shared supervisor drains both streams but retains at most 16 MiB per log.
    if len(data) >= 16 * 1024**2:
        raise MarketForgeError("Research report reached the capture limit. Narrow the request.")
    report = _decode(data, "engine report")
    try:
        if target == "spectra":
            keys = ("stream", "price_scale", "quantity_scale", "sampling", "threshold")
            reports.Spectra.model_validate(report).verify(request)
        else:
            keys = ("mode",)
            reports.Paper.model_validate(report).verify(request)
    except (ValueError, KeyError, TypeError, IndexError):
        raise MarketForgeError("The engine report does not match the v1 contract.") from None
    if any(
        key not in request
        or type(report.get(key)) is not type(request[key])
        or report.get(key) != request[key]
        for key in keys
    ):
        raise MarketForgeError("The engine report does not match the requested workload.")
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
            binary, digest = await disk(managed.verified, paths, target)
            if expected_executable is not None and digest != expected_executable:
                raise MarketForgeError("Managed executable pin mismatch.")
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
                raise MarketForgeError("Research workload timed out.")
            if interrupted:
                raise asyncio.CancelledError
            result = await disk(_output, directory, target, expected, code)
        return {
            "schema_version": 1,
            "target": target,
            "executable_sha256": digest,
            "input_sha256": hashlib.sha256(data).hexdigest(),
            "report": result,
        }
