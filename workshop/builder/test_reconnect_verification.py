"""One real release exercises the three exact v2 scripts and same-session coverage."""

import asyncio
from unittest.mock import patch

import pytest

from workshop.builder import choice, verification
from workshop.builder import reconnect_verification as verifier
from workshop.builder.plan import resolve
from workshop.conformance import history, paired_cases, reconnect_cases
from workshop.conformance.evidence import Outcome
from workshop.conformance.paired_depth import paired
from workshop.conformance.test_history import Store
from workshop.conformance.test_retirement import Gate


@pytest.mark.asyncio
async def test_exact_reconnect() -> None:
    base = paired("prefix")
    selection = base.model_copy(update={"reconnect": "native-v2"})
    plan = await resolve(selection)
    ranked = await choice.choose(
        choice.BookRequest(base=selection, options=(choice.Store(storage="btree", capacity=400),))
    )
    with pytest.raises(ValueError, match="selected OKX prefix pair"):
        await verification.verify(ranked, paired_cases.Session(), reuse=True)
    session = reconnect_cases.Session(recording=True)
    with pytest.raises(ValueError, match="native-v2"):
        await verifier.verify(await resolve(base), session, reuse=True)
    with patch.object(reconnect_cases, "run", wraps=reconnect_cases.run) as peer:
        first = await verifier.verify(plan, session, cases=("continuity",), reuse=False)
        assert first[0].outcome == Outcome.PASSED, first
        report = await verifier.complete(plan, session)
        assert report.complete, [(r.scope.name, r.outcome, r.detail) for r in report.results]
        assert [r.reused for r in report.results] == [True, False, False]
        assert peer.call_count == 3
        assert all(r.reused for r in (await verifier.complete(plan, session)).results)
        assert all(
            r.outcome == Outcome.NOT_VERIFIED
            for r in await verifier.verify(plan, reconnect_cases.Session(), reuse=True)
        )
        assert peer.call_count == 3
    store = Store()
    receipts = (
        *await session.archive_next(store.connection),
        *await session.archive_next(store.connection),
    )
    assert len(receipts) == 3
    rows = [await history.read_attempt(store.connection, r) for r in receipts]
    assert [r.scope for r in rows] == [r.scope for r in report.results]
    assert all(r.outcome == Outcome.PASSED for r in rows)


@pytest.mark.asyncio
async def test_reconnect_cancellation() -> None:
    plan = await resolve(paired("prefix").model_copy(update={"reconnect": "native-v2"}))
    session = reconnect_cases.Session(recording=True)
    gate = Gate()
    with patch.object(reconnect_cases, "run", side_effect=gate.hold) as run:
        await gate.cancel(asyncio.create_task(verifier.complete(plan, session)))
        run.assert_called_once()
        assert all(
            r.outcome == Outcome.NOT_VERIFIED
            for r in await verifier.verify(plan, session, reuse=True)
        )
        assert not await session.archive_next(Store().connection)
