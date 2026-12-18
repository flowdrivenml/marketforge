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
from .release import Package, digest, directory, inspect, publish, read_record, sync, write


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
    read_record(state, State)
    lock = root / "deploy.lock"
    if not os.path.lexists(lock):
        write(lock, b"")
    return root


_STEPS = ("validate", "stop", "select", "start", "verify-readiness")


class ReadinessLost(OSError):
    """The selected service disappeared before final acceptance."""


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
    profile_sha256: Digest
    healthy: Digest | None
    action: str
    preview: bool
    attempt: str | None = None
    recorded_ns: int | None = None

    def __post_init__(self) -> None:
        status = self.action == "status"
        mutation = not status and not self.preview
        if (
            self.action not in {"status", "activate", "rollback"}
            or self.service != f"marketforge-{self.instance}.service"
            or self.build_target != "x86_64-unknown-linux-gnu"
            or status != (self.candidate is None)
            or (status and self.preview)
            or self.ok != (self.outcome in {"activated", "planned", "unchanged", "status"})
            or bool(self.reasons) != (self.outcome == "incompatible")
            or self.ready
            != (
                self.active is not None
                and self.active == self.selected == self.healthy
                and self.pending is None
            )
        ):
            raise ValueError("Inconsistent deployment status.")
        if mutation:
            if (
                not self.attempt
                or not self.recorded_ns
                or not re.fullmatch(r"[0-9]{20}-[0-9a-f]{32}", self.attempt)
                or int(self.attempt[:20]) != self.recorded_ns
            ):
                raise ValueError("Invalid deployment attempt.")
        elif self.attempt is not None or self.recorded_ns is not None:
            raise ValueError("Unexpected deployment attempt.")
        if self.outcome != "inconsistent" and (
            self.active not in (None, self.selected)
            or (
                self.selected != self.healthy
                and (self.pending is None or self.selected != self.pending)
            )
        ):
            raise ValueError("Inconsistent service selection.")
        if not self._valid_outcome():
            raise ValueError("Inconsistent deployment outcome.")

    def _valid_outcome(self) -> bool:
        if self.outcome == "inconsistent":
            return not self.actions and self.rollback is None and not self.ready
        if self.action == "status":
            return (
                self.outcome == ("pending" if self.pending else "status")
                and not self.actions
                and self.rollback is None
            )
        if self.outcome == "recovery-failed":
            return (
                not self.preview
                and self.rollback == "failed"
                and self.pending is not None
                and self.actions == ("recover",)
            )
        steps = (("stage",) if self.action == "activate" else ()) + _STEPS
        actions = self.actions
        if actions[:1] == ("recover",):
            actions = actions[1:]
        if self.rollback is not None:
            if (
                self.preview
                or self.outcome not in {"activation-failed", "readiness-lost"}
                or actions != (*steps, "recover")
            ):
                return False
            if self.rollback == "failed":
                return self.pending == self.candidate
            if self.rollback == "cleared":
                return self.pending is None and self.healthy is None and self.selected is None
            return self.rollback == "restored" and self.ready
        if self.pending and not self.preview:
            return False
        match self.outcome:
            case "incompatible":
                return not actions or (not self.preview and actions == steps)
            case "planned":
                return (
                    self.preview
                    and actions == steps
                    and bool(self.pending) == (self.actions[:1] == ("recover",))
                )
            case "unchanged":
                return not actions and self.ready and self.active == self.candidate
            case "activated":
                return (
                    not self.preview
                    and actions == steps
                    and self.ready
                    and self.active == self.candidate
                )
            case "readiness-lost":
                return not actions and not self.ready and self.selected == self.candidate
            case _:
                return False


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
        return read_record(self.root / "deployment.json", State)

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
        # Sample the final acceptance state while the original recovery record
        # is durable. A report uses this snapshot, never a post-commit poll.
        if self._selected() != release or (
            release is not None and self.service.running() != release
        ):
            raise ReadinessLost("Service lost before final acceptance.")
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
        action = "status" if status else "rollback" if rollback is not None else "activate"
        profile_sha = digest(canonical_json(self.profile))
        actions: list[str] = []

        def report(
            outcome: str, ok: bool, reasons: tuple[str, ...] = (), recovery: str | None = None
        ) -> Report:
            state = self._state()
            selected = self._selected()
            accepted = outcome == "activated" or recovery in ("restored", "cleared")
            active = state.healthy if accepted else self.service.running()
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
                profile_sha,
                state.healthy,
                action,
                plan,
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
                or not reviewed.preview
                or reviewed.action != action
                or reviewed.profile_sha256 != profile_sha
                or reviewed.healthy != state.healthy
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
            actions.extend(_STEPS)
            if plan:
                return report("planned", True)
            if self._reasons(self._installed(release)):
                return report("incompatible", False, ("capabilities changed",))
            self._save(state.healthy, release)
            try:
                self.service.stop()
                self._select_and_start(release)
            except (OSError, ValueError) as error:
                actions.append("recover")
                outcome = (
                    "readiness-lost" if isinstance(error, ReadinessLost) else "activation-failed"
                )
                return report(outcome, False, recovery=self._restore(state.healthy))
            return report("activated", True)
