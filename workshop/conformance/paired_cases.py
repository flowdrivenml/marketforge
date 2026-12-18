"""Process-local observations for exact paired depth cases."""

import asyncio
import platform
import sys
import time
from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from threading import Event

from workshop.builder import artifact, depth_peers
from workshop.builder.artifact import Artifact
from workshop.builder.inputs import file_digest
from workshop.conformance import observations, paired_depth
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Ledger, Observation, Subject
from workshop.registry.catalog import digest

SUCCESS = ("ordinary-first", "rpi-first")
CASES = SUCCESS + ("wrong-ack", "gap", "checksum")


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


Result = Observation[Case]


def _cases(
    pair: Artifact,
    controls: tuple[Artifact, ...],
    profile: str,
    names: tuple[str, ...],
    driver: str,
) -> tuple[Case, ...]:
    if not names or len(set(names)) != len(names) or not set(names) <= set(CASES):
        raise ValueError("Expected distinct paired cases")
    subject = observations.subject(pair)
    singles = tuple(observations.subject(c) for c in controls)
    if any(n in SUCCESS for n in names) and len(singles) != 2:
        raise ValueError("Both single controls required")
    orchestration = digest(
        tuple(
            file_digest(path)
            for path in (driver, __file__, observations.__file__, artifact.__file__)
        )
    )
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


def _observe(
    case: Case, pair: Artifact, controls: tuple[Artifact, ...], cancelled: Event
) -> Result:
    try:
        actual = paired_depth.run(pair, case.name)
        if case.controls:
            reference: paired_depth.Trace = {}
            for owner, control in enumerate(controls):
                if cancelled.is_set():
                    raise asyncio.CancelledError
                reference.update(paired_depth.run(control, "single", members=(owner,)))
            if actual != reference:
                raise AssertionError("Paired trace differs from controls")
    except AssertionError as exc:
        return Result(case, Outcome.FAILED, str(exc)[:512] or "Oracle mismatch", time.time_ns())
    except Exception as exc:
        return Result(case, Outcome.EXECUTION_ERROR, type(exc).__name__, time.time_ns())
    return Result(case, Outcome.PASSED, "Expected trace and termination", time.time_ns())


class Session(Ledger[Case]):
    async def evaluate(
        self,
        pair: Artifact,
        controls: tuple[Artifact, ...],
        profile: str,
        names: tuple[str, ...],
        driver: str,
        *,
        reuse: bool,
        fill: bool = False,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Result, ...]:
        if not __debug__:
            raise RuntimeError("The paired oracle requires assertions")

        def scopes() -> tuple[Case, ...]:
            return _cases(pair, controls, profile, names, driver)

        return await self._check(
            scopes,
            lambda case, cancelled: _observe(case, pair, controls, cancelled),
            reuse=reuse,
            fill=fill,
            recheck=recheck,
        )
