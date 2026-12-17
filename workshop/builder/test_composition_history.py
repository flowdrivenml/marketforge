"""Cross-family read-only applicability and session-local verdicts."""

from unittest.mock import Mock, patch

import pytest

from workshop.builder import (
    composition_history,
    hybrid_verification,
    recovery_verification,
    trio_verification,
    verification,
)
from workshop.builder.choice import Decision
from workshop.builder.plan import Plan, resolve
from workshop.conformance import (
    hybrid_cases,
    paired_cases,
    recovery_cases,
    recovery_peer,
    trio_cases,
)
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Observation
from workshop.conformance.test_history import SUCCESS, TRADE, TRIO, Session, Store


@pytest.mark.asyncio
async def test_suite_inspection() -> None:
    store, writer = Store(), Session(recording=True)
    await writer.issue((SUCCESS, TRADE, TRIO), Outcome.PASSED)
    receipts = await writer.archive_next(store.connection)
    for index, (case, subject, module, inspect, session_type) in enumerate(
        (
            (
                SUCCESS,
                Mock(spec=Decision),
                verification,
                composition_history.inspect_paired,
                paired_cases.Session,
            ),
            (
                TRADE,
                Mock(spec=Plan),
                hybrid_verification,
                composition_history.inspect_hybrid,
                hybrid_cases.Session,
            ),
            (
                TRIO,
                Mock(spec=Plan),
                trio_verification,
                composition_history.inspect_trio,
                trio_cases.Session,
            ),
        )
    ):
        with patch.object(
            module, "verify", return_value=(Observation(case, Outcome.NOT_VERIFIED, "missing"),)
        ) as lookup:
            report = await inspect(subject, store.connection, receipts, profile="release")
            assert lookup.await_count == 2
            sessions: list[object] = []
            for call in lookup.await_args_list:
                assert call.args[0] is subject and type(call.args[1]) is session_type
                assert call.kwargs["reuse"] and call.kwargs["profile"] == "release"
                sessions.append(call.args[1])
            assert sessions[0] is not sessions[1]
            assert report.outside == receipts[:index] + receipts[index + 1 :]
            (obligation,) = report.obligations
            assert obligation.case == case and obligation.attempts[0].receipt == receipts[index]


@pytest.mark.asyncio
async def test_depth_authority() -> None:
    store = Store()
    plans = (
        await resolve(recovery_cases.bybit_fixture("direct", 1)),
        await resolve(recovery_cases.bybit_fixture("prefix", 1)),
    )
    producer = recovery_cases.Session(recording=True)
    fresh = recovery_cases.Session()
    with patch.object(recovery_peer, "run", wraps=recovery_peer.run) as peer:
        assert (await recovery_verification.complete(*plans, producer)).complete
        receipts = await producer.archive_next(store.connection)
        assert len(receipts) == 1 and peer.call_count == 2
        before = store.rows.copy()
        match = await composition_history.inspect_recovery(*plans, store.connection, receipts)
        (obligation,) = match.obligations
        assert (
            obligation.case.name == "reset_refused"
            and obligation.attempts[0].receipt == receipts[0]
        )
        assert not match.outside and before == store.rows
        look = await recovery_verification.verify(*plans, fresh, reuse=True)
        assert look[0].outcome == Outcome.NOT_VERIFIED and peer.call_count == 2
        assert (await recovery_verification.complete(*plans, fresh)).complete
        assert peer.call_count == 4
        warm = await recovery_verification.complete(*plans, fresh)
        assert warm.complete and all(r.reused for r in warm.results) and peer.call_count == 4
