"""Plan-derived completion of exact diagnostic obligations."""

import asyncio
from pathlib import Path
from threading import Event
from typing import Literal
from unittest.mock import Mock, patch

import pytest

from workshop.builder import (
    hybrid_verification,
    recovery_verification,
    trade_verification,
    trio_verification,
    verification,
)
from workshop.builder.artifact import Artifact
from workshop.builder.choice import choose
from workshop.builder.plan import resolve
from workshop.builder.test_pair_choice import request as mixed
from workshop.builder.test_verification import request as uniform
from workshop.conformance import (
    hybrid_cases,
    observations,
    paired_cases,
    paired_depth,
    recovery_cases,
    recovery_peer,
    trade_cases,
    trio_cases,
)
from workshop.conformance.evidence import Outcome
from workshop.conformance.recovery_cases import bybit_fixture, fixture
from workshop.conformance.test_retirement import Gate
from workshop.conformance.trade_driver import selection


@pytest.mark.asyncio
async def test_real_partial_reset() -> None:
    plans = await resolve(bybit_fixture("direct", 2)), await resolve(bybit_fixture("prefix", 2))
    names = ("reset", "stale_reset", "mismatched_delta")
    session = recovery_cases.Session()
    with patch.object(recovery_peer, "run", wraps=recovery_peer.run) as peer:
        await recovery_verification.verify(*plans, session, reuse=False, cases=names[:2])
        assert peer.call_count == 4
        report = await recovery_verification.complete(*plans, session)
        assert report.complete and report.passed == report.required == 3
        assert tuple(r.scope.name for r in report.results) == names
        assert [r.reused for r in report.results] == [True, True, False]
        assert [c.args[1] for c in peer.call_args_list[4:]] == [names[2]] * 2
        warm = await recovery_verification.complete(*plans, session)
        assert warm.complete and all(r.reused for r in warm.results)
        assert peer.call_count == 6

    other = recovery_cases.Session()
    await recovery_verification.verify(*plans, other, reuse=False, cases=names[:2])
    started, release, retired = Event(), Event(), Event()
    run = recovery_peer.run

    def hold(item: Artifact, name: str) -> tuple[str, ...]:
        result = run(item, name)
        started.set()
        try:
            assert release.wait(5)
            return result
        finally:
            retired.set()

    with patch.object(recovery_peer, "run", side_effect=hold) as peer:
        task = asyncio.create_task(recovery_verification.complete(*plans, other))
        try:
            assert await asyncio.to_thread(started.wait, 30)
            task.cancel()
            await asyncio.sleep(0)
            assert not task.done()
        finally:
            release.set()
        with pytest.raises(asyncio.CancelledError):
            await task
        assert retired.is_set()
        lookup = await recovery_verification.verify(*plans, other, reuse=True)
        assert [r.reused for r in lookup] == [True, True, False]
        assert lookup[-1].outcome == Outcome.NOT_VERIFIED
        peer.assert_called_once()


@pytest.mark.asyncio
async def test_paired_scope() -> None:
    session = paired_cases.Session()
    selected = await choose(uniform(1600))
    pair, first, second = (Mock(reused=True) for _ in range(3))
    with (
        patch.object(verification, "build", side_effect=[pair, first, second] * 12) as build,
        patch.object(observations, "subject", side_effect=id),
        patch.object(paired_depth, "run", return_value={}) as run,
    ):
        with pytest.raises(ValueError, match="prefix pair"):
            await verification.complete(await choose(mixed(1602)), session)
        build.assert_not_called()
        report = await verification.complete(selected, session)
        assert tuple(r.scope.name for r in report.results) == paired_cases.CASES
        assert report.complete and report.required == 5 and run.call_count == 9
        # A different control invalidates just the two successes.
        build.side_effect = [pair, first, Mock(reused=True), pair, first, second]
        with pytest.raises(ValueError, match="changed"):
            await verification.complete(selected, session)
        assert run.call_count == 15
        replacement = Mock(reused=True)
        build.side_effect = [pair, first, replacement] * 4
        changed = await verification.complete(selected, session)
        assert [r.reused for r in changed.results] == [False, False, True, True, True]
        assert run.call_count == 21
        build.side_effect = [pair, first, replacement, pair, first, second]
        with pytest.raises(ValueError, match="changed"):
            await verification.complete(selected, session)
        assert run.call_count == 21


@pytest.mark.asyncio
@pytest.mark.parametrize("layout", ["hybrid", "trio"])
@pytest.mark.parametrize(("encoding", "fixed"), [("json", False), ("json", True), ("sbe", False)])
async def test_trade_obligations(
    layout: str, encoding: Literal["json", "sbe"], fixed: bool
) -> None:
    base = selection(encoding, fixed, 3, isolated=1)
    if layout == "hybrid":
        spec, session, adapter = base, hybrid_cases.Session(), hybrid_verification
        expected = tuple(hybrid_cases.EXPECTED)
    else:
        spec = base.model_copy(update={"allocation": "dedicated_trio"})
        session, adapter = trio_cases.Session(), trio_verification
        expected = tuple(trio_cases.EXPECTED)
    if encoding == "json" and not fixed:
        expected += ("Closed", "Stalled")
    plan = Mock(specification=spec)
    item = Mock(reused=True, plan=plan)

    def observe(case: trade_cases.Case, *_: object) -> trade_cases.Result:
        return trade_cases.Result(case, Outcome.PASSED, "ok")

    with (
        patch.object(trade_verification, "build", return_value=item) as build,
        patch.object(trade_verification, "driver_path", return_value=Path(__file__)),
        patch.object(observations, "subject", return_value="same"),
        patch.object(trade_cases, "observe", side_effect=observe) as run,
    ):
        with pytest.raises(ValueError):
            await adapter.complete(
                Mock(specification=base.model_copy(update={"allocation": "shared_trio"})), session
            )
        build.assert_not_called()
        report = await adapter.complete(plan, session)
        assert report.complete and tuple(r.scope.name for r in report.results) == expected
        assert run.call_count == len(expected)
        warm = await adapter.complete(plan, session)
        assert all(r.reused for r in warm.results) and run.call_count == len(expected)
        with patch.object(trade_cases.platform, "uname", return_value=("different",)):
            changed = await adapter.complete(plan, session)
            assert all(not r.reused for r in changed.results)
            assert run.call_count == len(expected) * 2


@pytest.mark.asyncio
async def test_adverse_and_error() -> None:
    direct = Mock(specification=fixture("direct"))
    prefix = Mock(specification=fixture("prefix"))
    session = recovery_cases.Session()
    a, b = Mock(plan=direct, reused=True), Mock(plan=prefix, reused=True)
    with (
        patch.object(recovery_verification, "build", side_effect=[a, b] * 16) as build,
        patch.object(observations, "subject", side_effect=id),
        patch.object(recovery_peer, "run", side_effect=[AssertionError(), TimeoutError()]) as run,
    ):
        with pytest.raises(ValueError):
            await recovery_verification.complete(direct, direct, session)
        build.assert_not_called()
        cases = ("fresh", "stale")
        await recovery_verification.verify(direct, prefix, session, cases=cases, reuse=False)
        run.side_effect = None
        report = await recovery_verification.complete(direct, prefix, session)
        assert not report.complete and report.passed == 2 and report.required == 4
        assert [r.outcome for r in report.results[:2]] == [Outcome.FAILED, Outcome.EXECUTION_ERROR]
        assert run.call_count == 6
        await recovery_verification.verify(direct, prefix, session, cases=cases, reuse=False)
        retry = await recovery_verification.complete(direct, prefix, session)
        assert retry.passed == 3 and retry.results[0].outcome == Outcome.FAILED
        assert all(r.reused for r in retry.results[1:])
        assert run.call_count == 10


@pytest.mark.asyncio
@pytest.mark.parametrize(("reuse", "fill"), [(True, True), (1, False), (False, 1)])
async def test_invalid_modes(reuse: bool, fill: bool) -> None:
    session = hybrid_cases.Session()
    with patch.object(trade_verification, "build") as build:
        with pytest.raises(ValueError, match="boolean"):
            await trade_verification.check(
                Mock(), session, hybrid_cases.SUITE, __file__, reuse=reuse, fill=fill
            )
        build.assert_not_called()
    with patch.object(trade_cases.Suite, "scopes") as scopes:
        with pytest.raises(ValueError, match="boolean"):
            await session.evaluate(
                Mock(),
                "release",
                ("Burst",),
                Path(__file__),
                __file__,
                reuse=reuse,
                fill=fill,
                recheck=Mock(),
            )
        scopes.assert_not_called()


@pytest.mark.asyncio
async def test_cancel_after_staging() -> None:
    direct = Mock(specification=fixture("direct"))
    prefix = Mock(specification=fixture("prefix"))
    session = recovery_cases.Session()
    a, b = Mock(plan=direct, reused=True), Mock(plan=prefix, reused=True)
    started = asyncio.Event()
    calls = 0

    async def hold(plan: object, **_: object) -> Artifact:
        nonlocal calls
        calls += 1
        if calls == 3:
            started.set()
            await asyncio.Future[None]()
        return a if plan is direct else b

    with (
        patch.object(recovery_verification, "build", side_effect=[a, b] * 4),
        patch.object(observations, "subject", side_effect=id),
        patch.object(recovery_peer, "run", return_value=()) as run,
    ):
        await recovery_verification.verify(direct, prefix, session, cases=("fresh",), reuse=False)
        with patch.object(recovery_verification, "build", side_effect=hold):
            task = asyncio.create_task(recovery_verification.complete(direct, prefix, session))
            await asyncio.wait_for(started.wait(), 5)
            task.cancel()
            with pytest.raises(asyncio.CancelledError):
                await task
        results = await recovery_verification.verify(direct, prefix, session, reuse=True)
        assert results[0].reused and all(r.outcome == Outcome.NOT_VERIFIED for r in results[1:])
        assert run.call_count == 8


@pytest.mark.asyncio
@pytest.mark.parametrize("blocked_call", [1, 2])
async def test_retire_trade_driver_build(blocked_call: int) -> None:
    plan = Mock(specification=selection("json", True, 3, isolated=1))
    session = hybrid_cases.Session(recording=True)
    artifact = Mock(reused=True, plan=plan)
    gate = Gate()
    calls = 0

    def driver() -> Path:
        nonlocal calls
        calls += 1
        if calls == blocked_call:
            gate.hold()
        return Path(__file__)

    def observe(case: trade_cases.Case, *_: object) -> trade_cases.Result:
        return trade_cases.Result(case, Outcome.PASSED, "ok", 1)

    with (
        patch.object(trade_verification, "build", return_value=artifact),
        patch.object(trade_verification, "driver_path", side_effect=driver),
        patch.object(observations, "subject", return_value="same"),
        patch.object(trade_cases, "observe", side_effect=observe) as run,
    ):
        await gate.cancel(
            asyncio.create_task(
                hybrid_verification.verify(plan, session, cases=("Burst",), reuse=False)
            )
        )
        assert calls == blocked_call and run.call_count == blocked_call - 1
        (miss,) = await hybrid_verification.verify(plan, session, cases=("Burst",), reuse=True)
        assert miss.outcome == Outcome.NOT_VERIFIED
        assert not await session.archive_next(Mock())
