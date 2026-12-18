"""Preserve public grouped and business individual OKX trade intent through construction."""

from unittest.mock import patch

import pytest

from forge.tui.build_inventory import Key, detail
from workshop.builder.artifact import build
from workshop.builder.generate import emit
from workshop.builder.inputs import ROOT, file_digest
from workshop.builder.plan import Limits, resolve
from workshop.builder.test_okx_pair import OPTIONS, pair
from workshop.builder.trade_choice import TradeRequest, choose, construct


def mixed_request() -> TradeRequest:
    base = pair().model_copy(update={"allocation": "dedicated", "second_feed": "okx-all"})
    return TradeRequest(base=base, options=OPTIONS, preference=("one_connection",))


@pytest.mark.asyncio
async def test_endpoint_exclusion() -> None:
    request = mixed_request()
    decision = await choose(request)
    assert decision.selected == "dedicated" and decision.reason == "unique"
    refused = decision.shared_refusal
    assert refused is not None
    assert refused.endpoints == (
        "wss://ws.okx.com/ws/v5/public",
        "wss://ws.okx.com/ws/v5/business",
    )
    (dedicated,) = decision.alternatives
    assert dedicated.sockets == 2 and dedicated.isolated == (0, 1)
    assert [o.positions for o in dedicated.owners] == [(0,), (1,)]
    shuffled = request.model_copy(update={"options": OPTIONS[::-1]})
    assert await choose(shuffled, imported=decision.snapshot()) == decision
    restricted = await choose(request.model_copy(update={"options": ("one_connection",)}))
    assert restricted.shared_refusal == refused
    assert restricted.alternatives == () and restricted.plan is None
    with pytest.raises(ValueError, match="incompatible"):
        await construct(restricted)
    for change in (
        {"same_owner": ((0, 1),)},
        {"base": request.base.model_copy(update={"limits": Limits(sockets=1)})},
        {"base": request.base.model_copy(update={"require_verified": ("B03.1",)})},
        {"max_request_bytes": 77},
    ):
        result = await choose(request.model_copy(update=change))
        assert result.plan is None and result.alternatives[0].rejected
    with patch("workshop.builder.trade_choice.resolve", side_effect=ValueError("drift")):
        with pytest.raises(ValueError, match="drift"):
            await choose(request)
    ordinary = await choose(TradeRequest(base=pair(), options=OPTIONS))
    assert "second_feed" not in ordinary.snapshot() and "shared_refusal" not in ordinary.snapshot()


@pytest.mark.asyncio
async def test_mixed_release() -> None:
    request = mixed_request()
    decision = await choose(request)
    forward = emit(request.base)
    reverse = emit(request.base.model_copy(update={"feed": "okx-all", "second_feed": "okx"}))
    assert forward.index("Feed::OkxTrades") < forward.index("Feed::OkxAll")
    assert reverse.index("Feed::OkxAll") < reverse.index("Feed::OkxTrades")
    artifact = await construct(decision)
    pinned = await build(await resolve(request.base))
    assert pinned.reused and pinned.assessment == artifact.assessment
    record = detail(ROOT, Key("trades", file_digest(artifact.assessment)))
    assert not record.error and record.topology
    assert record.topology.groups == ((0,), (1,))
    assert record.topology.feeds == ("okx", "okx-all")
    changed = decision.model_copy(update={"shared_refusal": None})
    with pytest.raises(ValueError, match="Stale trade decision"):
        await construct(changed)
