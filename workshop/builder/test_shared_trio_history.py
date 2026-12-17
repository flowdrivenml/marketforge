"""Supplied attempts remain independent of current verification authority."""

import asyncio
from dataclasses import replace
from unittest.mock import Mock, patch
from uuid import uuid4

import pytest

from forge.shared.database.testing import testing_connection as guarded_connection
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.builder import shared_trio_history as inspection
from workshop.builder import shared_trio_verification as shared
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_shared_trio import trio
from workshop.conformance import history, shared_trio_cases, trade_cases
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Observation
from workshop.conformance.test_history import TRADE, Session, Store
from workshop.registry.store import Connection


@pytest.mark.asyncio
async def test_history_boundaries() -> None:
    plan, store = Mock(spec=Plan), Store()
    case = replace(TRADE, test=shared_trio_cases.TEST, groups=((0, 1, 2),))
    current = (Observation(case, Outcome.NOT_VERIFIED, "missing"),)
    session = Session(recording=True)
    receipts: list[history.Receipt] = []
    for result in (Outcome.FAILED, Outcome.PASSED, Outcome.EXECUTION_ERROR):
        await session.issue((case,), result)
        receipts.extend(await session.archive_next(store.connection))
    foreign = (
        TRADE,
        replace(case, profile="thin-lto"),
        replace(case, driver="new"),
        replace(case, ack_ms=1),
    )
    await session.issue(foreign, Outcome.PASSED)
    outside = await session.archive_next(store.connection)
    inputs = (*receipts, *outside)
    with patch.object(shared, "verify", return_value=current) as lookup:
        for bad in (
            (inputs[0], replace(inputs[0], sha256="other")),
            tuple(replace(inputs[0], id=uuid4()) for _ in range(257)),
        ):
            with pytest.raises(ValueError, match="distinct"):
                await inspection.inspect(plan, store.connection, bad)
        lookup.assert_not_called()
        report = await inspection.inspect(plan, store.connection, inputs)
        assert report.outside == outside
        assert [a.observation.outcome for a in report.obligations[0].attempts] == [
            Outcome.FAILED,
            Outcome.PASSED,
            Outcome.EXECUTION_ERROR,
        ]
        assert [a.receipt for a in report.obligations[0].attempts] == receipts
        with pytest.raises(ValueError, match="receipt"):
            await inspection.inspect(plan, store.connection, (replace(inputs[0], sha256="wrong"),))
        with pytest.raises(LookupError):
            await inspection.inspect(plan, store.connection, (replace(inputs[0], id=uuid4()),))
        lookup.side_effect = [
            current,
            (replace(current[0], scope=replace(case, harness="changed")),),
        ]
        with pytest.raises(ValueError, match="changed during"):
            await inspection.inspect(plan, store.connection, inputs)
        lookup.side_effect = None
        with patch.object(history, "read_attempt", side_effect=asyncio.CancelledError):
            with pytest.raises(asyncio.CancelledError):
                await inspection.inspect(plan, store.connection, inputs)


async def round_trip(connection: Connection) -> history.Receipt:
    plan = await resolve(trio("sbe", True))
    session = shared_trio_cases.Session(recording=True)
    (first,) = await shared.verify(plan, session, cases=("Exhausted",), reuse=False)
    assert first.outcome == Outcome.PASSED
    receipts = await session.archive_next(connection)
    assert len(receipts) == 1
    assert (await shared.complete(plan, session)).complete
    rest = await session.archive_next(connection)
    assert len(rest) == 5
    with (
        patch.object(trade_cases, "observe") as peer,
        patch.object(history.evidence, "record") as write,
    ):
        partial = await inspection.inspect(plan, connection, receipts)
        assert [o.case.name for o in partial.obligations if o.attempts] == ["Exhausted"]
        full = await inspection.inspect(plan, connection, receipts + rest)
        assert not full.outside
        assert tuple(o.case.name for o in full.obligations) == tuple(shared_trio_cases.EXPECTED)
        for obligation in full.obligations:
            (attempt,) = obligation.attempts
            assert attempt.observation.scope == obligation.case
            assert attempt.observation.observed_ns and attempt.observation.outcome == Outcome.PASSED
        fresh = await shared.verify(plan, shared_trio_cases.Session(), reuse=True)
        assert all(r.outcome == Outcome.NOT_VERIFIED for r in fresh)
        peer.assert_not_called()
        write.assert_not_called()
    return receipts[0]


@pytest.mark.asyncio
async def test_exact_history() -> None:
    await round_trip(Store().connection)


@pytest.mark.database
@pytest.mark.asyncio
async def test_guarded_history_inspection() -> None:
    async with guarded_connection(guarded_dsn()) as connection:
        cursor = await connection.execute(
            "SELECT to_regclass('workshop_conformance.results') IS NOT NULL"
        )
        if await cursor.fetchone() != (True,):
            pytest.skip("B09 Conformance results migration unavailable")
        async with connection.transaction(force_rollback=True):
            receipt = await round_trip(connection)
        with pytest.raises(LookupError):
            await history.read_attempt(connection, receipt)
