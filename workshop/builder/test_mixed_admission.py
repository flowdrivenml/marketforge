"""Preserve each OKX singleton's channel and instrument across owner projections."""

import json
from typing import Literal

import pytest

from workshop.builder.plan import Plan, Trades, resolve
from workshop.builder.test_okx_pair import pair


@pytest.mark.asyncio
@pytest.mark.parametrize(("first", "second"), [("okx", "okx-all"), ("okx-all", "okx")])
async def test_mixed_owners(
    first: Literal["okx", "okx-all"], second: Literal["okx", "okx-all"]
) -> None:
    base = pair()
    assert "second_feed" not in base.model_dump()
    spec = base.model_copy(update={"allocation": "dedicated", "feed": first, "second_feed": second})
    plan = await resolve(spec)
    assert plan.compatibility.sockets == 2 and not plan.rejected
    assert (await resolve(spec, imported=plan.snapshot())).snapshot() == plan.snapshot()
    for owner, feed in enumerate((first, second)):
        channel, endpoint = ("trades", "public") if feed == "okx" else ("trades-all", "business")
        local = json.loads(spec.export(owner))
        assert local["feed"] == feed and "second_feed" not in local
        assert local["subscriptions"] == [spec.subscriptions[owner].model_dump()]
        request = plan.nodes[f"{owner}.requests"].candidate.binding.configuration
        assert request["endpoint"] == f"wss://ws.okx.com/ws/v5/{endpoint}"
        texts = request["requests_at_epoch"]
        assert isinstance(texts, list) and len(texts) == 1 and isinstance(texts[0], str)
        assert json.loads(texts[0]) == {
            "id": "1",
            "op": "subscribe",
            "args": [{"channel": channel, "instId": spec.subscriptions[owner].symbol}],
        }
    crossed = Plan.model_validate_json(plan.snapshot())
    crossed.nodes["1.feed"] = crossed.nodes["0.feed"]
    with pytest.raises(ValueError, match=r"1.feed.*configuration"):
        _ = Plan.model_validate(crossed.model_dump()).compatibility


def test_reject_unsupported_second_feed() -> None:
    base = pair().model_copy(update={"allocation": "dedicated", "second_feed": "okx-all"})
    for change in (
        {"allocation": "one_connection"},
        {"feed": "bitget"},
        {"feed": "okx-all"},
        {"market": "linear"},
        {"encoding": "sbe"},
        {"subscriptions": base.subscriptions[:1]},
        {"subscriptions": base.subscriptions[:1] * 2},
    ):
        with pytest.raises(ValueError, match="Mixed feeds|duplicate"):
            Trades.model_validate(base.model_copy(update=change), strict=True)
