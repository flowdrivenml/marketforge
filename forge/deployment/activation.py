"""Serialize selection and recovery independently for each enrolled instance."""

import fcntl
import os
import re
import stat
import time
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Protocol
from uuid import uuid4

from pydantic import TypeAdapter

from . import Digest, Facts, Profile, Record, Token, canonical_json, compare
from .release import Package, directory, inspect, publish, read, sync, write


class Service(Protocol):
    def running(self) -> str | None:
        """Return the release that signalled readiness, or None when stopped."""

    def stop(self) -> None: ...

    def start(self, release: str) -> None:
        """Wait for application readiness or raise OSError."""


class State(Record):
    healthy: Digest | None
    pending: Digest | None


def enroll(layout: Path, instance: str) -> Path:
    """Prepare a fresh instance or verify its existing durable state, without reset."""
    TypeAdapter(Token).validate_python(instance, strict=True)
    instances = directory(layout) / "instances"
    instances.mkdir(exist_ok=True)
    root = directory(instances) / instance
    root.mkdir(exist_ok=True)
    directory(root)
    for name in ("incoming", "releases", "attempts"):
        child = root / name
        child.mkdir(exist_ok=True)
        directory(child)
    state = root / "deployment.json"
    if not os.path.lexists(state):
        if os.path.lexists(root / "current") or any((root / "releases").iterdir()):
            raise ValueError("Missing state for an existing installation.")
        write(state, canonical_json(State(healthy=None, pending=None)))
    State.model_validate_json(read(state))
    lock = root / "deploy.lock"
    if not os.path.lexists(lock):
        write(lock, b"")
    return root


@dataclass(frozen=True)
class Report:
    target: Token
    instance: Token
    service: str
    candidate: Digest | None
    active: Digest | None
    outcome: str
    rollback: str | None
    ready: bool
    reasons: tuple[str, ...]
    actions: tuple[str, ...]
    ok: bool
    selected: Digest | None
    pending: Digest | None
    build_target: str
    attempt: str | None = None
    recorded_ns: int | None = None

    def __post_init__(self) -> None:
        if (
            self.service != f"marketforge-{self.instance}.service"
            or (
                self.ready and (self.active is None or self.selected != self.active or self.pending)
            )
            or (
                self.outcome in ("activated", "unchanged")
                and (not self.ok or not self.ready or self.active != self.candidate)
            )
        ):
            raise ValueError("Inconsistent deployment status.")


REPORT = TypeAdapter(Report)


@dataclass(frozen=True)
class Activation:
    root: Path
    target: str
    instance: str
    profile: Profile
    probe: Callable[[], Facts]
    service: Service

    def _state(self) -> State:
        return State.model_validate_json(read(self.root / "deployment.json"))

    def _save(self, healthy: str | None, pending: str | None = None) -> None:
        write(
            self.root / "deployment.json", canonical_json(State(healthy=healthy, pending=pending))
        )

    def _selected(self) -> str | None:
        try:
            link = os.readlink(self.root / "current")
        except FileNotFoundError:
            return None
        if not re.fullmatch(r"releases/[a-f0-9]{64}", link):
            raise ValueError("Unexpected release selection.")
        return link.split("/")[1]

    def _installed(self, release: str) -> Package:
        return inspect(directory(self.root / "releases") / release, self.instance, release)

    def _reasons(self, candidate: Package) -> tuple[str, ...]:
        result = compare(self.profile, candidate.manifest.requirements, self.probe())
        return result.missing + result.mismatches

    def _select_and_start(self, release: str | None) -> None:
        current = self.root / "current"
        if release is None:
            current.unlink(missing_ok=True)
        else:
            link = self.root / f".current-{uuid4().hex}"
            link.symlink_to(f"releases/{release}")
            link.replace(current)
        sync(self.root)
        if release is not None:
            self.service.start(release)
        if self.service.running() != release:
            raise OSError("Service readiness mismatch.")
        self._save(release)

    def _restore(self, previous: str | None) -> str:
        try:
            self.service.stop()
            if previous is not None and self._reasons(self._installed(previous)):
                return "failed"
            self._select_and_start(previous)
            return "restored" if previous else "cleared"
        except (OSError, ValueError):
            return "failed"

    def run(
        self,
        package: Package | None,
        *,
        plan: bool = False,
        status: bool = False,
        rollback: str | None = None,
        expected: str | None = None,
        reviewed: Report | None = None,
    ) -> Report:
        if rollback is not None and not re.fullmatch(r"[a-f0-9]{64}", rollback):
            raise ValueError("Invalid release ID.")
        if (status and (plan or rollback is not None)) or (
            package is not None and (status or rollback is not None)
        ):
            raise ValueError("Conflicting deployment actions.")
        release = rollback if package is None else package.release
        if expected is not None and expected != release:
            raise ValueError("Candidate changed since preview.")
        if package is not None:
            package.verify(self.instance, package.release)
        actions: list[str] = []

        def report(
            outcome: str, ok: bool, reasons: tuple[str, ...] = (), recovery: str | None = None
        ) -> Report:
            state = self._state()
            selected = self._selected()
            active = self.service.running()
            ready = (
                active is not None and active == selected == state.healthy and state.pending is None
            )
            recorded = None if plan or status else time.time_ns()
            attempt = f"{recorded:020d}-{uuid4().hex}" if recorded is not None else None
            if outcome in ("activated", "unchanged") and (not ready or active != release):
                outcome, ok = "readiness-lost", False
            result = Report(
                self.target,
                self.instance,
                f"marketforge-{self.instance}.service",
                release,
                active,
                outcome,
                recovery,
                ready,
                reasons,
                tuple(actions),
                ok,
                selected,
                state.pending,
                self.profile.target,
                attempt,
                recorded,
            )
            if attempt:
                attempts = directory(self.root / "attempts")
                write(attempts / f"{attempt}.json", REPORT.dump_json(result), 0o400)
            return result

        fd = os.open(
            directory(self.root) / "deploy.lock", os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
        )
        with os.fdopen(fd, "rb"):
            info = os.fstat(fd)
            if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                raise ValueError("Invalid instance lock.")
            fcntl.flock(fd, (fcntl.LOCK_SH if plan or status else fcntl.LOCK_EX) | fcntl.LOCK_NB)
            state = self._state()
            selected = self._selected()
            running = self.service.running()
            if reviewed is not None and (
                not reviewed.ok
                or reviewed.outcome not in ("planned", "unchanged")
                or (
                    reviewed.target,
                    reviewed.instance,
                    reviewed.candidate,
                    reviewed.active,
                    reviewed.selected,
                    reviewed.pending,
                )
                != (self.target, self.instance, release, running, selected, state.pending)
            ):
                raise ValueError("Deployment selection changed after review.")
            if (
                selected != state.healthy and (not state.pending or selected != state.pending)
            ) or running not in (None, selected):
                return report("inconsistent", False)
            if state.healthy is not None and not state.pending:
                self._installed(state.healthy)
            if status:
                if selected and state.pending:
                    self._installed(selected)
                return report("pending" if state.pending else "status", state.pending is None)
            if not plan:
                directory(self.root / "attempts")
            if state.pending:
                actions.append("recover")
                if not plan:
                    recovery = self._restore(state.healthy)
                    if recovery == "failed":
                        return report("recovery-failed", False, recovery=recovery)
                    running = state.healthy
            if release is None:
                raise ValueError("No release specified.")
            candidate = package if package else self._installed(release)
            reasons = self._reasons(candidate)
            if reasons:
                return report("incompatible", False, reasons)
            if state.healthy == running == release and not (state.pending and plan):
                self._installed(release)
                return report("unchanged", True)
            if package:
                actions.append("stage")
                if not plan:
                    publish(self.root, self.instance, package)
            actions.extend(("validate", "stop", "select", "start", "verify-readiness"))
            if plan:
                return report("planned", True)
            if self._reasons(self._installed(release)):
                return report("incompatible", False, ("capabilities changed",))
            self._save(state.healthy, release)
            try:
                self.service.stop()
                self._select_and_start(release)
            except (OSError, ValueError):
                actions.append("recover")
                return report("activation-failed", False, recovery=self._restore(state.healthy))
            return report("activated", True)
