"""Read one producer-owned local report without discovering or controlling processes."""

import json
from decimal import Decimal
from pathlib import Path
from time import time_ns
from typing import Annotated, Literal

from pydantic import BaseModel, ConfigDict, Field

from forge.features.reports import U32, U64, Bar
from forge.orchestration.log_files import open_log
from forge.shared.errors import MarketForgeError

_LIMIT = 64 * 1024
Positive = Annotated[U64, Field(gt=0)]


class _Report(BaseModel):
    model_config = ConfigDict(strict=True, extra="forbid", hide_input_in_errors=True)


class _Health(_Report):
    version: Annotated[int, Field(ge=1, le=1)]
    component: Literal["trades"]
    pid: Annotated[U32, Field(gt=0)]
    interval_ns: Annotated[int, Field(ge=10**6, le=86400 * 10**9)]
    elapsed_ns: U64
    unix_ms: U64 | None
    running: bool
    connected: bool
    live: bool
    valid: bool
    ready: bool
    degraded: bool
    frames: U64
    rows: U64
    early_rows: U64
    lost_events: U64

    def summary(self) -> dict[str, object]:
        if (
            (not self.frames and (self.valid or self.rows))
            or (self.connected and not self.running)
            or ((self.live or self.valid) and not self.connected)
            or self.ready != (self.live and self.valid and not self.degraded)
            or (isinstance(self, _Shutdown) and self.running)
        ):
            raise ValueError("Inconsistent health observation.")
        result: dict[str, object] = {
            "kind": "shutdown" if isinstance(self, _Shutdown) else "health",
            "recorded_running": self.running,
            "recorded_ready": self.ready,
            "sample_age_ms": None if self.unix_ms is None else time_ns() // 10**6 - self.unix_ms,
        }
        flags = {"running", "ready", "connected", "live", "valid", "degraded"}
        for name, value in self.model_dump().items():
            result[f"recorded_{name}" if name in flags else name] = value
        return result


class _Shutdown(_Health):
    reporting_error: bool


class _Collector(_Report):
    operation: Literal["record-fixture"]
    source: Literal["loopback"]
    accepted: Positive
    committed: Positive
    confirmed: bool
    writer: Literal["finished"]
    depth_segments: Positive
    native_coverage: Literal["unknown"]
    durable: bool

    def summary(self) -> dict[str, object]:
        if self.accepted != self.committed or not self.confirmed or self.durable:
            raise ValueError("Inconsistent collector completion.")
        return {"kind": "collector", **self.model_dump()}


class _Timing(_Report):
    startup_ns: U64
    drain_ns: U64


class _Bootstrap(_Report):
    operation: Literal["bootstrap-fixture"]
    source: Literal["loopback"]
    activated: bool
    connected: bool
    generation: Positive
    history: Positive
    recorder_first_id: U64
    recorder_epochs: Positive
    cut: U64
    boundary: Positive
    duplicates: Positive
    buffer_events: Positive
    buffer_bytes: Positive
    catch_up_events: U64
    timing: _Timing
    applied: list[U64] = Field(min_length=1)
    bars: list[Bar] = Field(min_length=1)
    buy_count: U64
    high: str = Field(pattern=r"^[0-9]+(\.[0-9]+)?$", max_length=32)
    price_scale: Annotated[int, Field(ge=0, le=18)]
    base_scale: Annotated[int, Field(ge=0, le=18)]
    depth_sequence: Positive
    depth_fingerprint: str = Field(pattern="^sha256:[0-9a-f]{64}$")

    def summary(self) -> dict[str, object]:
        count = len(self.applied)
        # Compare native units exactly, independent of the caller's decimal context.
        numerator, denominator = Decimal(self.high).as_integer_ratio()
        if (
            not self.activated
            or self.connected
            or self.history > count
            or self.buy_count > count
            or self.recorder_first_id not in self.applied
            or self.cut not in self.applied
            or len(set(self.applied)) != count
            or self.boundary > self.buffer_events
            or self.duplicates + self.catch_up_events != self.buffer_events
            or self.timing.drain_ns > self.timing.startup_ns
            or any(bar.available_ns is None for bar in self.bars)
            or sum(bar.ticks for bar in self.bars) != count
            or numerator * 10**self.price_scale != max(bar.high for bar in self.bars) * denominator
        ):
            raise ValueError("Inconsistent bootstrap completion.")
        return {
            "kind": "bootstrap",
            **self.model_dump(exclude={"applied", "bars", "timing"}),
            "applied_count": count,
            "bar_count": len(self.bars),
            **self.timing.model_dump(),
        }


def _unique(items: list[tuple[str, object]]) -> dict[str, object]:
    result = dict(items)
    if len(result) != len(items):
        raise ValueError("Duplicate report field.")
    return result


def read(path: Path) -> dict[str, object]:
    """Project one explicit file. Sample age is signed and cannot attest to liveness."""
    try:
        with open_log(path.absolute()) as stream:
            raw = stream.read(_LIMIT + 1)
    except (OSError, ValueError, MarketForgeError):
        raise MarketForgeError("Select an accessible regular report without symlinks.") from None
    if len(raw) > _LIMIT:
        raise MarketForgeError("Operational report exceeds 64 KiB.")
    try:
        data = json.loads(raw.decode("utf-8"), object_pairs_hook=_unique)
        match path.name:
            case "health.json":
                return _Health.model_validate(data).summary()
            case "shutdown.json":
                return _Shutdown.model_validate(data).summary()
            case "complete-v1":
                return _Collector.model_validate(data).summary()
            case _:
                return _Bootstrap.model_validate(data).summary()
    except (ValueError, RecursionError):
        raise MarketForgeError("Invalid or unsupported operational report.") from None
