"""One exact C04 comparison per requested trio case."""

from typing import Literal
from unittest.mock import patch

import pytest

from workshop.builder.plan import Hybrid, Trades, resolve
from workshop.builder.trade_choice import TradeRequest, choose
from workshop.builder.trio_verification import verify
from workshop.conformance import trade_cases, trio_cases
from workshop.conformance.evidence import Outcome
from workshop.conformance.trade_driver import selection


def trio(encoding: Literal["json", "sbe"], fixed: bool) -> Trades:
    return selection(encoding, fixed, 3, isolated=1).model_copy(
        update={"allocation": "dedicated_trio"}
    )


@pytest.mark.parametrize("encoding", ["json", "sbe"])
@pytest.mark.parametrize("fixed", [False, True])
@pytest.mark.asyncio
async def test_exact_trio(encoding: Literal["json", "sbe"], fixed: bool) -> None:
    base = selection(encoding, fixed, 3, isolated=1)
    decision = await choose(
        TradeRequest(
            base=base, options=(Hybrid(isolated=1), "dedicated_trio"), require_isolated=(0, 2)
        )
    )
    direct = await resolve(trio(encoding, fixed))
    assert decision.plan is not None and decision.plan == direct
    session = trio_cases.Session()
    writers = encoding == "json" and not fixed
    names = (
        "Burst",
        "Short",
        "Reject0",
        "Reject2",
        "Expire1",
        "Expire2",
        "ForeignReply",
        "ForeignTrade",
        "BadTail",
    )
    if writers:
        names += ("Closed", "Stalled")
    with patch.object(trade_cases, "observe", wraps=trade_cases.observe) as observe:
        missing = await verify(direct, session, reuse=True)
        assert tuple(r.scope.name for r in missing) == names
        assert all(r.outcome == Outcome.NOT_VERIFIED for r in missing)
        observe.assert_not_called()
        first = await verify(decision.plan, session, reuse=False, cases=("Expire1", "Reject2"))
        lookup = await verify(
            direct, session, reuse=True, cases=("Expire1", "Expire2", "Reject0", "Reject2")
        )
        assert [x.reused for x in lookup] == [True, False, False, True]
        assert observe.call_count == 2
        rest = await verify(
            direct,
            session,
            reuse=False,
            cases=tuple(n for n in names if n not in ("Expire1", "Reject2")),
        )
        for r in (*first, *rest):
            assert r.outcome == Outcome.PASSED and not r.reused, r
            assert r.scope.groups == ((0,), (1,), (2,))
            assert r.scope.ack_ms == (500 if r.scope.name in ("Expire1", "Expire2") else 10000)
            assert r.scope.frame_limit == (None if r.scope.name in ("Closed", "Stalled") else 2)
        assert all(r.reused for r in await verify(direct, session, reuse=True))
        assert observe.call_count == len(names)
        if writers:
            thin = await verify(direct, session, reuse=True, cases=("Short",), profile="thin-lto")
            assert thin[0].outcome == Outcome.NOT_VERIFIED and observe.call_count == len(names)
            ran = await verify(direct, session, reuse=False, cases=("Short",), profile="thin-lto")
            assert ran[0].outcome == Outcome.PASSED and ran[0].scope.profile == "thin-lto"
        else:
            for cases in ((), ("Stalled",), ("Burst", "Burst"), ("Reject1",)):
                with pytest.raises(ValueError, match="supported"):
                    await verify(direct, session, reuse=False, cases=cases)
            assert observe.call_count == len(names)


@pytest.mark.asyncio
async def test_foreign_trio() -> None:
    session = trio_cases.Session()
    base = trio("json", False)
    for spec in (
        selection("json", False, 3, isolated=1),
        selection("sbe", True, 2),
        base.model_copy(update={"ack_ms": 500}),
        base.model_copy(update={"frame_limit": 3}),
    ):
        with pytest.raises(ValueError, match="trio"):
            await verify(await resolve(spec), session, reuse=False)
