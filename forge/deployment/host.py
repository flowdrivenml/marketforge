"""Plan reversible Linux settings and rehearse a trial on a private file-backed target."""

import asyncio
import os
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path
from typing import Annotated, Literal, Self, TextIO

from pydantic import Field, TypeAdapter, model_validator

from forge.shared.ownership import acquire_file_lock

from . import (
    ArtifactRequirements,
    Count,
    Digest,
    Facts,
    Profile,
    Record,
    Token,
    canonical_json,
    compare,
)
from .release import digest, directory, read, read_record, sync, write

type Nice = Annotated[int, Field(ge=-20, le=19)]
type Mask = Annotated[tuple[Count, ...], Field(min_length=1)]
type Microseconds = Annotated[int, Field(ge=0, lt=2**32)]


class Interface(Record):
    """One named receive path, with fixed values supplied by the driver."""

    name: Token
    driver: Token
    fixed_rx_usecs: tuple[Microseconds, ...]
    dedicated: bool
    writable: bool
    adaptive: bool


class Capabilities(Record):
    """Explicit observations and grants. An allowed CPU need not be reserved."""

    node: Token
    kernel: Token
    facts: Facts
    allowed: Mask
    cores: tuple[Mask, ...]
    reserved: Mask
    affinity_writable: bool
    reversible_nice: tuple[Nice, ...]
    interface: Interface | None = None

    @model_validator(mode="after")
    def topology(self) -> Self:
        online = set(self.facts.online or ())
        threads = [cpu for core in self.cores for cpu in core]
        if (
            len(threads) != len(online)
            or set(threads) != online
            or not set(self.allowed) <= online
            or not set(self.reserved) < online
            or any(
                tuple(sorted(set(group))) != group
                for group in (self.allowed, self.reserved, self.reversible_nice, *self.cores)
            )
            or tuple(sorted(self.cores)) != self.cores
        ):
            raise ValueError("Invalid CPU topology, permissions or housekeeping reservation.")
        if (
            self.interface
            and tuple(sorted(set(self.interface.fixed_rx_usecs))) != self.interface.fixed_rx_usecs
        ):
            raise ValueError("Expected distinct ascending moderation values.")
        return self


class Settings(Record):
    affinity: Mask
    nice: Nice
    rx_usecs: Microseconds | None = None

    @model_validator(mode="after")
    def distinct(self) -> Self:
        if tuple(sorted(set(self.affinity))) != self.affinity:
            raise ValueError("Expected distinct ascending processors.")
        return self


class Plan(Record):
    """Bind the reviewed settings to one observed environment and workload."""

    target: Profile
    requirements: ArtifactRequirements
    workload: Digest
    capabilities: Digest
    original: Settings
    requested: Settings


def plan(
    target: Profile,
    requirements: ArtifactRequirements,
    observed: Capabilities,
    original: Settings,
    requested: Settings,
    *,
    workload: str,
) -> Plan:
    """Check a candidate and the return path without modifying the target."""
    observed = Capabilities.model_validate(observed)
    original = Settings.model_validate(original)
    requested = Settings.model_validate(requested)
    compatibility = compare(target, requirements, observed.facts)
    if compatibility.outcome != "compatible":
        raise ValueError(f"Ineligible target: {compatibility.missing + compatibility.mismatches}")
    selected = set(requested.affinity)
    if not selected.union(original.affinity).issubset(observed.allowed):
        raise ValueError("Affinity exceeds the effective CPU allocation.")
    if original.affinity != requested.affinity and not observed.affinity_writable:
        raise ValueError("Affinity changes unavailable.")
    for core in observed.cores:
        occupants = selected.intersection(core)
        if occupants and (len(occupants) > 1 or not set(core).issubset(observed.reserved)):
            raise ValueError("Select one thread per fully reserved physical core.")
    if original.nice != requested.nice and not {original.nice, requested.nice}.issubset(
        observed.reversible_nice
    ):
        raise ValueError("Scheduling change is unsupported or irreversible.")
    nic = observed.interface
    if original.rx_usecs is not None and not nic:
        raise ValueError("Missing interface identity for fixed receive moderation.")
    if original.rx_usecs != requested.rx_usecs:
        if (
            not nic
            or not nic.dedicated
            or not nic.writable
            or nic.adaptive
            or original.rx_usecs not in nic.fixed_rx_usecs
            or requested.rx_usecs not in nic.fixed_rx_usecs
        ):
            raise ValueError("Fixed receive moderation is unavailable or irreversible.")
    return Plan(
        target=target,
        requirements=requirements,
        workload=workload,
        capabilities=digest(canonical_json(observed)),
        original=original,
        requested=requested,
    )


type Outcome = Literal[
    "pending", "completed", "apply-failed", "workload-failed", "cancelled", "drift", "interrupted"
]


class Attempt(Record):
    attempt: Token
    plan: Plan
    outcome: Outcome
    effective: Settings | None = None

    @model_validator(mode="after")
    def evidence(self) -> Self:
        observed = self.outcome in ("completed", "workload-failed", "cancelled", "drift")
        if self.effective != (self.plan.requested if observed else None):
            raise ValueError("Inconsistent effective settings for host attempt.")
        return self


def _encode(record: Record) -> bytes:
    data = canonical_json(record)
    if len(data) > 65536:
        raise ValueError("Host record exceeds 64 KiB.")
    return data


def _save(path: Path, record: Record) -> None:
    write(path, _encode(record))


class Fixture:
    """One private directory per simulated resource domain. No system configuration I/O."""

    def __init__(self, root: Path) -> None:
        self.root = directory(root)
        self.pending = self.root / "pending.json"
        self.attempts = directory(self.root / "attempts")

    @classmethod
    def create(cls, root: Path, capabilities: Capabilities, original: Settings) -> Self:
        capabilities = Capabilities.model_validate(capabilities)
        original = Settings.model_validate(original)
        if not set(original.affinity).issubset(capabilities.allowed):
            raise ValueError("Original affinity exceeds the effective CPU allocation.")
        directory(root.parent)
        root.mkdir(mode=0o700)
        (root / "attempts").mkdir(mode=0o700)
        _save(root / "capabilities.json", capabilities)
        _save(root / "effective.json", original)
        write(root / "host.lock", b"")
        return cls(root)

    def discover(self) -> Capabilities:
        return read_record(self.root / "capabilities.json", Capabilities)

    def effective(self) -> Settings:
        return read_record(self.root / "effective.json", Settings)

    def _lock(self) -> TextIO:
        # A nonblocking inspection rejects pipes and aliases before opening for writing.
        path = directory(self.root) / "host.lock"
        if read(path, mode=0o600):
            raise ValueError("Invalid host lock.")
        return acquire_file_lock(path)

    def _set(self, settings: Settings) -> None:
        _save(self.root / "effective.json", settings)

    def _check(self, expected: Plan, settings: Settings) -> Settings:
        current = self.effective()
        if current != settings or digest(canonical_json(self.discover())) != expected.capabilities:
            raise ValueError("Effective settings or host capabilities changed.")
        return current

    def _path(self, attempt: str) -> Path:
        name = TypeAdapter(Token).validate_python(attempt, strict=True)
        return directory(self.attempts) / f"{name}.json"

    def history(self, attempt: str) -> Attempt:
        saved = read_record(self._path(attempt), Attempt)
        if saved.attempt != attempt or saved.outcome == "pending":
            raise ValueError("Invalid host attempt history.")
        return saved

    def _restore(self, record: Attempt) -> Attempt:
        expected = record.plan
        if digest(canonical_json(self.discover())) != expected.capabilities:
            raise ValueError("Host changed. Restoration pending.")
        current = self.effective()
        for field in Settings.model_fields:
            original = getattr(expected.original, field)
            if (
                original == getattr(expected.requested, field)
                and getattr(current, field) != original
            ):
                raise ValueError("Unowned settings changed. Restoration pending.")
        if current != expected.original:
            self._set(expected.original)
        self._check(expected, expected.original)
        path = self._path(record.attempt)
        if os.path.lexists(path):
            previous = self.history(record.attempt)
            if previous.plan != expected:
                raise ValueError("Conflicting host attempt history.")
            record = previous
        else:
            _save(path, record)
        self.pending.unlink()
        sync(self.root)
        return record

    @contextmanager
    def trial(self, reviewed: Plan, *, attempt: str) -> Generator[Settings, None, None]:
        """Run exclusively. Only successful readback and restoration permit completion."""
        reviewed = Plan.model_validate(reviewed)
        with self._lock():
            if os.path.lexists(self.pending):
                raise ValueError("Restore the pending host trial first.")
            if os.path.lexists(self._path(attempt)):
                raise ValueError("Use a fresh attempt identity.")
            fresh = plan(
                reviewed.target,
                reviewed.requirements,
                self.discover(),
                self.effective(),
                reviewed.requested,
                workload=reviewed.workload,
            )
            if fresh != reviewed:
                raise ValueError("Host trial plan is stale.")
            record = Attempt(attempt=attempt, plan=reviewed, outcome="pending")
            # A pending record must leave room for every terminal outcome, including
            # the longest status and a complete copy of the effective settings.
            _encode(
                Attempt(
                    attempt=attempt,
                    plan=reviewed,
                    outcome="workload-failed",
                    effective=reviewed.requested,
                )
            )
            _save(self.pending, record)
            outcome: Outcome = "apply-failed"
            current = None
            try:
                if reviewed.requested != reviewed.original:
                    self._set(reviewed.requested)
                current = self._check(reviewed, reviewed.requested)
                outcome = "workload-failed"
                try:
                    yield current
                except (KeyboardInterrupt, asyncio.CancelledError):
                    outcome = "cancelled"
                    raise
                outcome = "drift"
                self._check(reviewed, reviewed.requested)
                outcome = "completed"
            finally:
                self._restore(record.model_copy(update={"outcome": outcome, "effective": current}))

    def recover(self, reviewed: Plan, *, attempt: str) -> Attempt:
        """Explicitly reconcile an interrupted attempt under its original reviewed pin."""
        reviewed = Plan.model_validate(reviewed)
        with self._lock():
            expected = Attempt(attempt=attempt, plan=reviewed, outcome="pending")
            if read_record(self.pending, Attempt) != expected:
                raise ValueError("Pending attempt differs from the reviewed plan.")
            return self._restore(expected.model_copy(update={"outcome": "interrupted"}))
