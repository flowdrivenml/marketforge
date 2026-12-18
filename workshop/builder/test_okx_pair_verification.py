"""Bind per-case OKX trade evidence to the exact endpoint layout and overrides."""

from unittest.mock import Mock, patch

import pytest

from workshop.builder import composition_history, okx_pair_verification, trade_verification
from workshop.builder.plan import resolve
from workshop.conformance import okx_pair_cases, trade_cases
from workshop.conformance.evidence import Outcome
from workshop.conformance.test_history import Store


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("binding", "names"),
    [
        ("okx_shared", ("Accepted", "Exhausted")),
        ("okx_dedicated", ("Accepted", "WrongId", "Sibling", "Rejected", "Tail")),
        ("okx_mixed", ("Accepted", "Sibling", "Rejected", "Expired", "GroupedRow")),
        ("okx_mixed_reversed", ("Accepted", "Sibling", "Rejected", "Expired", "Tail")),
    ],
)
async def test_pair_history(binding: str, names: tuple[str, ...]) -> None:
    base = okx_pair_cases.pair()
    if binding != "okx_shared":
        base = base.model_copy(update={"allocation": "dedicated"})
    if binding == "okx_mixed":
        base = base.model_copy(update={"second_feed": "okx-all"})
    elif binding == "okx_mixed_reversed":
        base = base.model_copy(update={"feed": "okx-all", "second_feed": "okx"})
    plan = await resolve(base)
    session = okx_pair_cases.Session(recording=True)
    store = Store()
    with patch.object(trade_cases, "observe", wraps=trade_cases.observe) as peer:
        (accepted,) = await okx_pair_verification.verify(
            plan, session, cases=("Accepted",), reuse=False
        )
        assert accepted.outcome == Outcome.PASSED, accepted
        report = await okx_pair_verification.complete(plan, session)
        assert report.complete and tuple(r.scope.name for r in report.results) == names, report
        assert report.results[0].reused and all(not r.reused for r in report.results[1:])
        for result in report.results:
            case = result.scope
            assert case.binding == binding and case.groups == base.groups
            assert case.ack_ms == (500 if case.name == "Expired" else 10000)
            assert case.frame_limit == (
                2 if binding == "okx_shared" and case.name == "Accepted" else 1
            )
        assert peer.call_count == len(names)

    with patch.object(
        trade_cases, "observe", side_effect=AssertionError("unexpected peer")
    ) as peer:
        receipts = (
            *await session.archive_next(store.connection),
            *await session.archive_next(store.connection),
        )
        assert len(receipts) == len(names)
        saved = store.rows.copy()
        inspection = await composition_history.inspect_okx_pair(plan, store.connection, receipts)
        assert not inspection.outside and store.rows == saved
        for item, result, receipt in zip(
            inspection.obligations, report.results, receipts, strict=True
        ):
            (attempt,) = item.attempts
            assert attempt.receipt == receipt and item.case == result.scope
            assert attempt.observation.outcome == Outcome.PASSED
        cold = await okx_pair_verification.verify(plan, okx_pair_cases.Session(), reuse=True)
        assert all(r.outcome == Outcome.NOT_VERIFIED for r in cold)
        warm = await okx_pair_verification.complete(plan, session)
        assert warm.complete and all(r.reused for r in warm.results)
        peer.assert_not_called()


@pytest.mark.asyncio
async def test_pair_boundaries() -> None:
    shared = okx_pair_cases.pair()
    dedicated = shared.model_copy(update={"allocation": "dedicated"})
    mixed = dedicated.model_copy(update={"second_feed": "okx-all"})
    session = okx_pair_cases.Session()
    with patch.object(trade_verification, "build") as build:
        for spec, names in (
            (shared, ("Expired",)),
            (dedicated, ("GroupedRow",)),
            (mixed, ("Exhausted",)),
            (mixed, ("Accepted", "Accepted")),
            (mixed.model_copy(update={"subscriptions": mixed.subscriptions[::-1]}), ("Accepted",)),
            (mixed.model_copy(update={"frame_limit": 1}), ("Accepted",)),
            (mixed.model_copy(update={"ack_ms": 500}), ("Accepted",)),
        ):
            with pytest.raises(ValueError):
                await okx_pair_verification.verify(
                    Mock(specification=spec), session, reuse=False, cases=names
                )
        build.assert_not_called()
