"""Process-local observations for exact paired depth cases."""

import asyncio
import platform
import sys
import time
from collections.abc import Awaitable, Callable
from dataclasses import dataclass, replace

from workshop.builder import depth_peers
from workshop.builder.artifact import Artifact
from workshop.builder.inputs import file_digest
from workshop.conformance import paired_depth
from workshop.conformance.evidence import Outcome
from workshop.registry.catalog import digest

SUCCESS = ("ordinary-first", "rpi-first")
CASES = SUCCESS + ("wrong-ack", "gap", "checksum")


@dataclass(frozen=True)
class Subject:
    selection: str
    assessment: str
    build: str
    executable: str


def _subject(item: Artifact) -> Subject:
    # The fresh C06 assessment already binds every role, finding and setting.
    expected = digest(
        {
            "selection": item.plan.identity,
            "plan": item.plan.model_dump(mode="json"),
            "artifact": f"{item.build}-{item.sha256}",
            "compiled": True,
            "composition": item.plan.composition,
        }
    )
    if (
        item.assessment.is_symlink()
        or item.executable.is_symlink()
        or file_digest(item.assessment) != expected
        or file_digest(item.executable) != item.sha256
    ):
        raise ValueError("Artifact or assessment changed")
    return Subject(item.plan.identity, expected, item.build, item.sha256)


@dataclass(frozen=True)
class Case:
    name: str
    expected: tuple[int, str] | None
    pair: Subject
    controls: tuple[Subject, ...]
    profile: str
    driver: str
    oracle: str
    framing: str
    environment: str


@dataclass(frozen=True)
class Result:
    scope: Case
    outcome: Outcome
    detail: str
    observed_ns: int | None = None
    reused: bool = False


def _cases(
    pair: Artifact,
    controls: tuple[Artifact, ...],
    profile: str,
    names: tuple[str, ...],
    driver: str,
) -> tuple[Case, ...]:
    subject = _subject(pair)
    singles = tuple(_subject(c) for c in controls)
    if any(n in SUCCESS for n in names) and len(singles) != 2:
        raise ValueError("Both single controls required")
    orchestration = digest((file_digest(driver), file_digest(__file__)))
    oracle = file_digest(paired_depth.__file__)
    framing = file_digest(depth_peers.__file__)
    environment = digest((platform.uname(), sys.version, paired_depth.WAIT, paired_depth.ACK_MS))
    return tuple(
        Case(
            n,
            paired_depth.FAILURES.get(n),
            subject,
            singles if n in SUCCESS else (),
            profile,
            orchestration,
            oracle,
            framing,
            environment,
        )
        for n in names
    )


def _observe(case: Case, pair: Artifact, controls: tuple[Artifact, ...]) -> Result:
    try:
        actual = paired_depth.run(pair, case.name)
        if case.controls:
            reference: paired_depth.Trace = {}
            for owner, control in enumerate(controls):
                reference.update(paired_depth.run(control, "single", members=(owner,)))
            if actual != reference:
                raise AssertionError("Paired trace differs from controls")
    except AssertionError as exc:
        return Result(case, Outcome.FAILED, str(exc)[:512] or "Oracle mismatch", time.time_ns())
    except Exception as exc:
        return Result(case, Outcome.EXECUTION_ERROR, type(exc).__name__, time.time_ns())
    return Result(case, Outcome.PASSED, "Expected trace and termination", time.time_ns())


class Session:
    """Only completed, rechecked observations in this session can supply a pass."""

    def __init__(self) -> None:
        self._history: dict[Case, list[Result]] = {}

    def _lookup(self, case: Case, *, reuse: bool) -> Result:
        history = self._history.get(case, [])
        for result in history:
            if result.outcome == Outcome.FAILED:
                return replace(result, detail=f"Adverse observation: {result.detail}")
        if history:
            return replace(history[-1], reused=reuse and history[-1].outcome == Outcome.PASSED)
        return Result(case, Outcome.NOT_VERIFIED, "No observation for this exact scope")

    async def evaluate(
        self,
        pair: Artifact,
        controls: tuple[Artifact, ...],
        profile: str,
        names: tuple[str, ...],
        driver: str,
        *,
        reuse: bool,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Result, ...]:
        if not __debug__:
            raise RuntimeError("The paired oracle requires assertions")

        def scopes() -> tuple[Case, ...]:
            return _cases(pair, controls, profile, names, driver)

        before = await asyncio.to_thread(scopes)
        pending: list[Result] = []
        if not reuse:
            for case in before:
                pending.append(await asyncio.to_thread(_observe, case, pair, controls))
            if before != await asyncio.to_thread(scopes):
                raise ValueError("Verification scope changed")
        await recheck()
        if before != await asyncio.to_thread(scopes):
            raise ValueError("Verification scope changed")
        for item in pending:
            self._history.setdefault(item.scope, []).append(item)
        return tuple(self._lookup(case, reuse=reuse) for case in before)
