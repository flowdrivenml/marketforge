"""Session-local coverage for paired generated Binance and Bybit recovery runs."""

import asyncio
import platform
import sys
import time
from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from threading import Event
from typing import Literal

from workshop.builder import artifact, depth_peers
from workshop.builder.artifact import Artifact
from workshop.builder.depth import Depth, Units
from workshop.builder.inputs import file_digest
from workshop.builder.plan import Plan
from workshop.conformance import bybit_reset, observations, recovery_peer
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Ledger, Observation, Subject
from workshop.registry.catalog import digest


def fixture(mode: Literal["direct", "prefix"], weight: int = 10) -> Depth:
    return Depth(
        venue="binance",
        market="spot",
        feed="depth",
        interval_ms=100,
        symbol="X",
        revision=7,
        native="base",
        price=Units(scale=2),
        quantity=Units(scale=2),
        storage="btree",
        capacity=50,
        snapshot=50,
        weight=weight,
        changes=True,
        analytics=mode,
        quote_scale=2,
        ack_ms=3000,
        frame_limit=2,
    )


bybit_fixture = bybit_reset.fixture


def initial_fixture(mode: Literal["direct", "prefix"]) -> Depth:
    """One HTTP acquisition and one publication, with the same acknowledgment deadline."""
    return fixture(mode, 5).model_copy(update={"frame_limit": 1})


def select(
    direct: Plan, prefix: Plan, cases: tuple[str, ...] | None, *, queued: bool = False
) -> tuple[str, ...]:
    spec = direct.specification
    if type(queued) is not bool:
        raise ValueError("Expected an explicit queued comparison choice")
    if isinstance(spec, Depth) and spec.venue == "bybit":
        supported = bybit_reset.supported(direct, prefix, spec.weight, queued=queued)
    elif queued:
        raise ValueError("Queued comparison requires Bybit full recovery")
    else:
        supported = _binance(direct, prefix)
    names = supported if cases is None else cases
    if not names or len(set(names)) != len(names) or not set(names) <= set(supported):
        raise ValueError("Expected distinct supported recovery cases")
    return names


def _binance(direct: Plan, prefix: Plan) -> tuple[str, ...]:
    spec = direct.specification
    if not isinstance(spec, Depth) or spec.weight not in (5, 10):
        raise ValueError("Expected recovery weight 5 or 10")
    initial = spec.frame_limit == 1
    for plan, expected in (
        (direct, initial_fixture("direct") if initial else fixture("direct", spec.weight)),
        (prefix, initial_fixture("prefix") if initial else fixture("prefix", spec.weight)),
    ):
        actual = plan.specification
        if not isinstance(actual, Depth) or actual != expected.model_copy(
            update={"limits": actual.limits, "require_verified": actual.require_verified}
        ):
            raise ValueError("Expected matching direct and prefix recovery fixtures")
    return (
        tuple(recovery_peer.INITIAL)
        if initial
        else tuple(
            n for n, s in recovery_peer.SCRIPTS.items() if (s.image is None) == (spec.weight == 5)
        )
    )


@dataclass(frozen=True)
class Case:
    name: str
    script: recovery_peer.Scenario
    direct: Subject
    prefix: Subject
    harness: str
    environment: str


Result = Observation[Case]


def _observe(case: Case, direct: Artifact, prefix: Artifact, cancelled: Event) -> Result:
    try:
        first = recovery_peer.run(direct, case.name)
        if cancelled.is_set():
            raise asyncio.CancelledError
        if first != recovery_peer.run(prefix, case.name):
            raise AssertionError("Recovered publications differ")
    except AssertionError as exc:
        return Result(case, Outcome.FAILED, str(exc)[:512] or "Recovery mismatch", time.time_ns())
    except Exception as exc:
        return Result(case, Outcome.EXECUTION_ERROR, type(exc).__name__, time.time_ns())
    return Result(case, Outcome.PASSED, "Expected recovery trace and termination", time.time_ns())


class Session(Ledger[Case]):
    async def evaluate(
        self,
        direct: Artifact,
        prefix: Artifact,
        names: tuple[str, ...],
        adapter: str,
        *,
        reuse: bool,
        queued: bool = False,
        fill: bool = False,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Result, ...]:
        if not __debug__:
            raise RuntimeError("Recovery verification requires assertions")

        def scopes() -> tuple[Case, ...]:
            select(direct.plan, prefix.plan, names, queued=queued)
            subjects = observations.subject(direct), observations.subject(prefix)
            harness = digest(
                tuple(
                    file_digest(path)
                    for path in (
                        adapter,
                        __file__,
                        observations.__file__,
                        artifact.__file__,
                        recovery_peer.__file__,
                        bybit_reset.__file__,
                        depth_peers.__file__,
                    )
                )
            )
            environment = digest(
                (
                    "release",
                    platform.uname(),
                    sys.version,
                    recovery_peer.WAIT,
                    recovery_peer.SCRIPT_TIMEOUT,
                )
            )
            return tuple(
                Case(name, recovery_peer.script(name), *subjects, harness, environment)
                for name in names
            )

        return await self._check(
            scopes,
            lambda case, cancelled: _observe(case, direct, prefix, cancelled),
            reuse=reuse,
            fill=fill,
            recheck=recheck,
        )
