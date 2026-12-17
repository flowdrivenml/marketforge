"""Owner constraints address original positions on the physical socket partition."""

from unittest.mock import patch

import pytest

from workshop.builder.artifact import build
from workshop.builder.plan import Limits, resolve
from workshop.builder.test_okx_pair import OPTIONS, pair
from workshop.builder.test_trade_choice import HYBRIDS, TRIO
from workshop.builder.trade_choice import TradeRequest, choose, construct


@pytest.mark.parametrize(
    "change",
    [
        {"same_owner": ((False, 1),)},
        {"different_owner": ((0, -1),)},
        {"same_owner": ((0, 3),)},
        {"different_owner": ((1, 1),)},
        {"same_owner": ((0, 2), (2, 0))},
        {"different_owner": ((0, 1),), "same_owner": ((1, 0),)},
    ],
)
def test_invalid_pairs(change: dict[str, object]) -> None:
    with pytest.raises(ValueError):
        TradeRequest.model_validate({"base": TRIO, "options": HYBRIDS, **change})


@pytest.mark.asyncio
async def test_bitget_relations() -> None:
    request = TradeRequest(
        base=TRIO, options=(*HYBRIDS, "shared_trio", "dedicated_trio"), different_owner=((1, 0),)
    )
    separated = await choose(request)
    assert separated.reason == "ambiguous"
    assert [a.option for a in separated.alternatives if not a.rejected] == [
        HYBRIDS[0],
        HYBRIDS[1],
        "dedicated_trio",
    ]
    together = request.model_copy(update={"same_owner": ((2, 0),)})
    selected = await choose(together)
    assert selected.selected == HYBRIDS[1]
    assert selected.request.same_owner == ((0, 2),)
    assert selected.request.different_owner == ((0, 1),)
    assert (await choose(together.model_copy(update={"require_isolated": (0,)}))).plan is None
    reordered = request.model_copy(update={"different_owner": ((1, 2), (1, 0))})
    assert (await choose(reordered)).request.different_owner == ((0, 1), (1, 2))


@pytest.mark.asyncio
async def test_okx_relations() -> None:
    base = pair()
    seed = TradeRequest(base=base, options=OPTIONS, max_request_bytes=77)
    legacy = await choose(seed)
    assert "same_owner" not in legacy.snapshot() and "different_owner" not in legacy.snapshot()
    colocated = seed.model_copy(update={"same_owner": ((0, 1),)})
    refused = await choose(colocated)
    assert refused.reason == "incompatible"
    assert "subscriptions 0, 1: require the same owner" in refused.alternatives[0].rejected
    assert (await choose(colocated.model_copy(update={"max_request_bytes": 118}))).selected == (
        "one_connection"
    )
    apart = seed.model_copy(update={"different_owner": ((1, 0),)})
    chosen = await choose(apart)
    assert chosen.selected == "dedicated"
    for limits in (Limits(sockets=1), Limits(queue_lines=3)):
        assert (
            await choose(
                apart.model_copy(update={"base": base.model_copy(update={"limits": limits})})
            )
        ).plan is None
    actual = await construct(chosen)
    pinned = await build(await resolve(base.model_copy(update={"allocation": "dedicated"})))
    assert pinned.reused and actual.assessment == pinned.assessment
    with pytest.raises(ValueError, match="Stale"):
        await choose(seed, imported=chosen.snapshot())
    with patch("workshop.builder.trade_choice.build") as cached:
        with pytest.raises(ValueError, match="Stale"):
            await construct(chosen.model_copy(update={"request": seed}))
        cached.assert_not_called()
