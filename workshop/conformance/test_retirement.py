"""Scheduling controls for bounded verification peers."""

import asyncio
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from threading import Event
from unittest.mock import Mock, patch

import pytest

from workshop.builder.artifact import Artifact
from workshop.conformance import (
    hybrid_cases,
    observations,
    paired_cases,
    paired_depth,
    reconnect_cases,
    recovery_cases,
    recovery_peer,
    trade_cases,
    trio_cases,
)
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Ledger, Observation, run_peer


async def unchanged() -> None:
    pass


def passed(name: str, _: Event) -> Observation[str]:
    return Observation(name, Outcome.PASSED, "done")


class Probe(Ledger[str]):
    check = Ledger[str]._check


class Gate:
    def __init__(self) -> None:
        self.started = Event()
        self.release = Event()
        self.retired = Event()

    def hold(self, *_: object) -> None:
        self.started.set()
        try:
            assert self.release.wait(10)
        finally:
            self.retired.set()

    async def cancel[T](self, task: asyncio.Task[T]) -> None:
        try:
            assert await asyncio.to_thread(self.started.wait, 5)
            for _ in range(2):
                task.cancel()
                await asyncio.sleep(0)  # let the cancellation reach the shield
                assert not task.done()
            independent = await Probe().check(
                lambda: ("other",), passed, reuse=False, recheck=unchanged
            )
            assert independent[0].outcome == Outcome.PASSED
        finally:
            self.release.set()
        with pytest.raises(asyncio.CancelledError):
            await task
        assert self.retired.is_set()


@pytest.mark.asyncio
async def test_pair_controls() -> None:
    session = paired_cases.Session()
    gate = Gate()
    pair = Mock(spec=Artifact)
    case = Mock(name="pair")
    case.controls = (1, 2)
    args = pair, (pair, pair), "release", ("ordinary-first",), __file__
    with (
        patch.object(paired_cases, "_cases", return_value=(case,)),
        patch.object(paired_depth, "run", side_effect=gate.hold) as run,
    ):
        await gate.cancel(
            asyncio.create_task(session.evaluate(*args, reuse=False, recheck=unchanged))
        )
        run.assert_called_once()
        (result,) = await session.evaluate(*args, reuse=True, recheck=unchanged)
        assert result.outcome == Outcome.NOT_VERIFIED


@pytest.mark.asyncio
async def test_recovery_prefix() -> None:
    session = recovery_cases.Session()
    gate = Gate()
    direct = Mock(spec=Artifact, plan=None)
    args = direct, direct, ("fresh",), __file__
    with (
        patch.object(recovery_cases, "select"),
        patch.object(recovery_cases.observations, "subject", return_value=None),
        patch.object(recovery_peer, "run", side_effect=gate.hold) as run,
    ):
        await gate.cancel(
            asyncio.create_task(session.evaluate(*args, reuse=False, recheck=unchanged))
        )
        run.assert_called_once()
        (result,) = await session.evaluate(*args, reuse=True, recheck=unchanged)
        assert result.outcome == Outcome.NOT_VERIFIED


@pytest.mark.asyncio
@pytest.mark.parametrize("kind", [hybrid_cases.Session, trio_cases.Session])
async def test_driver(kind: type[trade_cases.Session]) -> None:
    session = kind()
    gate = Gate()
    artifact = Mock(spec=Artifact, executable=Path("binary"))
    names = tuple(session.suite.expected)[:3]
    args = artifact, "release", names, Path("driver"), __file__

    def observe(case: trade_cases.Case, *_: object) -> trade_cases.Result:
        if case.name == names[1] and not gate.retired.is_set():
            gate.hold()
            raise ValueError("late driver error")
        return trade_cases.Result(case, Outcome.PASSED, "first")

    cases = tuple(Mock() for _ in names)
    for case, name in zip(cases, names, strict=True):
        case.name = name
    with (
        patch.object(trade_cases.Suite, "scopes", return_value=cases),
        patch.object(trade_cases, "observe", side_effect=observe) as run,
    ):
        await gate.cancel(
            asyncio.create_task(session.evaluate(*args, reuse=False, recheck=unchanged))
        )
        assert run.call_count == 2
        results = await session.evaluate(*args, reuse=True, recheck=unchanged)
        assert all(r.outcome == Outcome.NOT_VERIFIED for r in results)
        results = await session.evaluate(*args, reuse=False, recheck=unchanged)
        assert all(r.outcome == Outcome.PASSED for r in results)


@pytest.mark.asyncio
async def test_queued_worker() -> None:
    loop = asyncio.get_running_loop()
    queued = asyncio.Event()
    gate = Gate()
    observe = Mock()
    original = loop.run_in_executor
    with ThreadPoolExecutor(1) as pool:
        blocker = pool.submit(gate.hold)

        def schedule[T](executor: None, function: Callable[[], T]) -> asyncio.Future[T]:
            future = original(pool, function)
            queued.set()
            return future

        with patch.object(loop, "run_in_executor", schedule):
            task = asyncio.create_task(run_peer(observe, "queued"))
            await asyncio.wait_for(queued.wait(), 2)
        await gate.cancel(task)
        blocker.result()
        observe.assert_not_called()


@pytest.mark.asyncio
async def test_recheck_cancel() -> None:
    session = Probe()
    started = asyncio.Event()

    async def recheck() -> None:
        started.set()
        await asyncio.Future[None]()

    task = asyncio.create_task(session.check(lambda: ("a",), passed, reuse=False, recheck=recheck))
    await asyncio.wait_for(started.wait(), 2)
    task.cancel()
    with pytest.raises(asyncio.CancelledError):
        await task
    (result,) = await session.check(lambda: ("a",), passed, reuse=True, recheck=unchanged)
    assert result.outcome == Outcome.NOT_VERIFIED


def test_runner_shutdown() -> None:
    started = Event()
    order: list[str] = []

    def observe(_: str, cancelled: Event) -> Observation[str]:
        started.set()
        assert cancelled.wait(5)
        order.append("retired")
        raise RuntimeError("late failure")

    async def caller() -> None:
        try:
            await run_peer(observe, "active")
        except asyncio.CancelledError:
            order.append("cancelled")
            raise

    async def start() -> asyncio.Task[None]:
        task = asyncio.create_task(caller())
        assert await asyncio.to_thread(started.wait, 5)
        return task

    task = asyncio.run(start())
    assert task.cancelled()
    assert order == ["retired", "cancelled"]


@pytest.mark.asyncio
async def test_reconnect_timeout_provenance() -> None:
    session = reconnect_cases.Session()
    spec = paired_depth.paired("prefix").model_copy(update={"reconnect": "native-v2"})
    item = Mock(spec=Artifact, plan=Mock(specification=spec))
    subject = observations.Subject("plan", "receipt", "build", "executable")

    async def evaluate(reuse: bool) -> Observation[reconnect_cases.Case]:
        (result,) = await session.evaluate(
            item, ("terminal",), __file__, reuse=reuse, fill=False, recheck=unchanged
        )
        return result

    with (
        patch.object(observations, "subject", return_value=subject),
        patch.object(reconnect_cases, "run") as run,
    ):
        assert (await evaluate(False)).outcome == Outcome.PASSED
        with patch.object(paired_depth, "WAIT", paired_depth.WAIT + 1):
            assert (await evaluate(True)).outcome == Outcome.NOT_VERIFIED
        assert (await evaluate(True)).reused
        item.plan.specification = paired_depth.paired("prefix")
        with pytest.raises(ValueError, match="native-v2"):
            await evaluate(False)
        run.assert_called_once()
