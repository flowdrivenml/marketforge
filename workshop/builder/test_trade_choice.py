"""Finite trade layout decisions using the C05 exporter and real C06 controls."""

from typing import Literal
from unittest.mock import AsyncMock

import pytest

from workshop.builder import trade_choice
from workshop.builder.artifact import build
from workshop.builder.generate import emit
from workshop.builder.plan import Hybrid, Limits, Plan, Trades, resolve
from workshop.builder.test_artifact import inspect, peer, selection
from workshop.builder.trade_choice import TradeRequest, choose, construct

SHARED = "one_connection"
PAIR = "dedicated"
BOTH = (SHARED, PAIR)
HYBRIDS = tuple(Hybrid(isolated=i) for i in range(3))
BASE = selection("json", True, 2)
TRIO = selection("sbe", True, 3, isolated=1)


@pytest.mark.parametrize("encoding", ["json", "sbe"])
@pytest.mark.asyncio
async def test_selected_release(encoding: Literal["json", "sbe"]) -> None:
    base = selection(encoding, True, 2)
    request = TradeRequest(base=base, options=BOTH, require_isolated=(1,))
    selected = await choose(request)
    explicit = base.model_copy(update={"allocation": PAIR})
    assert selected.selected == PAIR and selected.reason == "unique"
    plan = selected.plan
    assert plan is not None and plan == await resolve(explicit)
    assert isinstance(plan.specification, Trades) and emit(plan.specification) == emit(explicit)
    assert {e.owner for e in plan.compatibility.edges} == {0, 1}
    artifact = await construct(selected)
    again = await build(await resolve(explicit))
    assert again.reused and again.assessment == artifact.assessment
    shared = await build(await resolve(base))
    assert shared.assessment != artifact.assessment
    # The Rust burst control compares a shared cap of two with independent caps.
    peer(artifact, "fixed2", shared=shared)


@pytest.mark.asyncio
async def test_budget_and_isolation() -> None:
    base = BASE.model_copy(update={"limits": Limits(sockets=1)})
    request = TradeRequest(base=base, options=BOTH, preference=(PAIR,))
    shared = await choose(request)
    assert shared.selected == SHARED and shared.reason == "unique"
    dedicated, multiplexed = shared.alternatives
    assert dedicated.sockets == 2 and dedicated.isolated == (0, 1)
    assert dedicated.rejected == ("aggregate sockets: 2 exceeds 1",)
    assert multiplexed.sockets == 1 and not multiplexed.isolated
    assert [(o.positions, o.frame_limit, o.ack_ms) for o in multiplexed.owners] == [
        ((0, 1), 2, 10000)
    ]
    assert [(o.positions, o.frame_limit, o.ack_ms) for o in dedicated.owners] == [
        ((0,), 2, 10000),
        ((1,), 2, 10000),
    ]
    impossible = await choose(request.model_copy(update={"require_isolated": (0,)}))
    assert impossible.reason == "incompatible" and impossible.plan is None
    assert impossible.alternatives[1].rejected == ("subscription 0: requires an isolated socket",)
    with pytest.raises(ValueError, match="incompatible"):
        await construct(impossible)


@pytest.mark.asyncio
async def test_explicit_choices() -> None:
    base = BASE.model_copy(update={"limits": Limits(sockets=2)})
    request = TradeRequest(base=base, options=BOTH)
    tie = await choose(request)
    assert tie.reason == "ambiguous" and tie.plan is None
    assert (
        await choose(request.model_copy(update={"options": BOTH[::-1]}), imported=tie.snapshot())
        == tie
    )
    pin = await choose(TradeRequest(base=base, options=(PAIR,)))
    assert pin.selected == PAIR and len(pin.alternatives) == 1
    preferred = await choose(TradeRequest(base=base, options=BOTH, preference=(PAIR, SHARED)))
    assert preferred.reason == "preferred" and preferred.plan == pin.plan
    assert (await resolve(base)).specification == base
    mandatory = base.model_copy(update={"require_verified": ("B03.1",)})
    blocked = await choose(TradeRequest(base=mandatory, options=BOTH))
    assert blocked.plan is None
    assert all(any("B03.1" in r for r in a.rejected) for a in blocked.alternatives)


@pytest.mark.asyncio
async def test_hybrid_membership() -> None:
    request = TradeRequest(base=TRIO, options=HYBRIDS, require_isolated=(2,))
    decision = await choose(request)
    assert decision.selected == HYBRIDS[2]
    assert [tuple(o.positions for o in a.owners) for a in decision.alternatives] == [
        ((1, 2), (0,)),
        ((0, 2), (1,)),
        ((0, 1), (2,)),
    ]
    assert [a.isolated for a in decision.alternatives] == [(0,), (1,), (2,)]
    for update in ({"options": HYBRIDS[:2]}, {"require_isolated": (0, 2)}):
        refusal = await choose(request.model_copy(update=update))
        assert refusal.plan is None and all(a.rejected for a in refusal.alternatives)


@pytest.mark.parametrize(
    "change",
    [
        {"options": ()},
        {"options": (PAIR, PAIR)},
        {"options": HYBRIDS},
        {"options": ("dedicated_trio",)},
        {"base": TRIO, "options": ("dedicated_trio", PAIR)},
        {"base": TRIO, "options": HYBRIDS, "preference": ("dedicated_trio",)},
        {"base": TRIO},
        {"preference": (PAIR, PAIR)},
        {"preference": HYBRIDS},
        {"require_isolated": (True,)},
        {"require_isolated": (0, 0)},
        {"require_isolated": (-1,)},
        {"require_isolated": (2,)},
        {"base": TRIO, "options": (HYBRIDS[0].model_copy(update={"isolated": False}),)},
        {"base": BASE.model_copy(update={"subscriptions": BASE.subscriptions[:1] * 2})},
        {
            "base": BASE.model_copy(
                update={
                    "subscriptions": (
                        BASE.subscriptions[0],
                        selection("json", False, 2).subscriptions[1],
                    )
                }
            )
        },
        {"base": BASE.model_copy(update={"feed": "bybit"})},
    ],
)
@pytest.mark.asyncio
async def test_invalid_requests(change: dict[str, object]) -> None:
    request = TradeRequest(base=BASE, options=BOTH)
    with pytest.raises(ValueError):
        await choose(request.model_copy(update=change))


@pytest.mark.asyncio
async def test_stale_and_conflicting_evidence(monkeypatch: pytest.MonkeyPatch) -> None:
    request = TradeRequest(base=BASE, options=BOTH, require_isolated=(0,))
    decision = await choose(request)
    with pytest.raises(ValueError, match="Stale"):
        await choose(
            request.model_copy(update={"preference": (PAIR,)}), imported=decision.snapshot()
        )
    a, b = (alt.plan for alt in decision.alternatives)
    changed = Plan.model_validate({**b.model_dump(), "rejected": ("changed",)})
    monkeypatch.setattr(trade_choice, "resolve", AsyncMock(side_effect=[a, changed]))
    with pytest.raises(ValueError, match="Stale"):
        await construct(decision)
    drift = b.inputs.model_copy(update={"lock": "changed"})
    inconsistent = b.model_copy(deep=True)
    inconsistent.nodes["socket"].candidate.binding.capabilities["changed"] = True
    for error in [
        ValueError("inconsistent export"),
        b.model_copy(update={"inputs": drift}),
        inconsistent,
    ]:
        monkeypatch.setattr(trade_choice, "resolve", AsyncMock(side_effect=[a, error]))
        with pytest.raises(ValueError, match="export|changed|Conflicting"):
            await choose(request)
    b.nodes["socket"].candidate.binding.capabilities["changed"] = True
    with pytest.raises(ValueError, match="modified"):
        await construct(decision)


@pytest.mark.parametrize("encoding", ["json", "sbe"])
@pytest.mark.parametrize("fixed", [False, True])
@pytest.mark.asyncio
async def test_trio_release(encoding: Literal["json", "sbe"], fixed: bool) -> None:
    base = selection(encoding, fixed, 3, isolated=1)
    request = TradeRequest(
        base=base, options=(HYBRIDS[1], "dedicated_trio"), require_isolated=(0, 2)
    )
    selected = await choose(request)
    assert selected.selected == "dedicated_trio" and selected.reason == "unique"
    explicit = base.model_copy(update={"allocation": "dedicated_trio"})
    assert selected.plan == await resolve(explicit)
    artifact = await construct(selected)
    inspect(artifact)
    direct = await build(await resolve(explicit))
    assert direct.reused and direct.assessment == artifact.assessment
    hybrid = await build(await resolve(base))
    assert hybrid.build != artifact.build and hybrid.assessment != artifact.assessment
    assert (await build(await resolve(base))).reused
    peer(artifact, "fixed3" if fixed else "decimal3")


@pytest.mark.asyncio
async def test_trio_budget_and_freshness() -> None:
    base = TRIO.model_copy(update={"limits": Limits(sockets=3)})
    request = TradeRequest(base=base, options=(*HYBRIDS, "dedicated_trio"), require_isolated=(1, 2))
    tight = base.model_copy(update={"limits": Limits(sockets=2)})
    refused = await choose(request.model_copy(update={"base": tight}))
    assert refused.reason == "incompatible"
    assert refused.alternatives[-1].rejected == ("aggregate sockets: 3 exceeds 2",)
    absent = await choose(request.model_copy(update={"options": HYBRIDS}))
    assert absent.reason == "incompatible"
    decision = await choose(request)
    assert decision.selected == "dedicated_trio" and decision.reason == "unique"
    winner = decision.alternatives[-1]
    assert winner.sockets == 3 and winner.isolated == (0, 1, 2)
    assert [(o.positions, o.frame_limit, o.ack_ms) for o in winner.owners] == [
        ((0,), 2, 10000),
        ((1,), 2, 10000),
        ((2,), 2, 10000),
    ]
    first, *others = decision.alternatives
    stale = first.model_copy(update={"rejected": ()})
    with pytest.raises(ValueError, match="Stale"):
        await construct(decision.model_copy(update={"alternatives": (stale, *others)}))


@pytest.mark.asyncio
async def test_trio_tie_and_proof() -> None:
    request = TradeRequest(base=TRIO, options=("dedicated_trio", HYBRIDS[1]), require_isolated=(1,))
    assert (await choose(request)).reason == "ambiguous"
    preferred = await choose(request.model_copy(update={"preference": ("dedicated_trio",)}))
    assert preferred.reason == "preferred" and preferred.selected == "dedicated_trio"
    mandatory = TRIO.model_copy(update={"require_verified": ("B03.1",)})
    blocked = await choose(request.model_copy(update={"base": mandatory}))
    assert blocked.reason == "incompatible"
    assert all(any("B03.1" in r for r in a.rejected) for a in blocked.alternatives)
