"""Outbound subscribe ceilings apply independently to the native texts of each owner."""

import json
from collections.abc import Sequence
from unittest.mock import AsyncMock

import pytest

from workshop.builder import trade_choice
from workshop.builder.artifact import build
from workshop.builder.plan import Hybrid, Limits, Plan, Trades, resolve
from workshop.builder.test_okx_pair import OPTIONS, pair
from workshop.builder.test_trade_choice import TRIO
from workshop.builder.trade_choice import TradeRequest, choose, construct


@pytest.mark.asyncio
async def test_okx_boundaries() -> None:
    base = pair()
    request = TradeRequest(base=base, options=OPTIONS)
    legacy = await choose(request)
    assert "max_request_bytes" not in legacy.snapshot()
    sizes: dict[str, int] = {}
    for alt in legacy.alternatives:
        spec = alt.plan.specification
        assert isinstance(spec, Trades) and isinstance(alt.option, str)
        for owner, group in enumerate(spec.groups):
            role = spec.connection_role(owner, "requests")
            texts = alt.plan.nodes[role].candidate.binding.configuration["requests_at_epoch"]
            assert isinstance(texts, list) and len(texts) == 1 and isinstance(texts[0], str)
            envelope = dict(
                op="subscribe",
                args=[dict(channel="trades", instId=spec.subscriptions[i].symbol) for i in group],
                id="1",
            )
            assert json.loads(texts[0]) == envelope
            actual = len(texts[0].encode())
            assert actual == len(json.dumps(envelope, separators=(",", ":")).encode())
            sizes[alt.option] = max(sizes.get(alt.option, 0), actual)
    low, high = sizes["dedicated"], sizes["one_connection"]
    assert low < high
    for ceiling, expected in (
        (0, None),
        (low - 1, None),
        (low, "dedicated"),
        (high - 1, "dedicated"),
        (high, "one_connection"),
    ):
        selected = await choose(
            TradeRequest(
                base=base,
                options=OPTIONS,
                max_request_bytes=ceiling,
                preference=("one_connection",),
            )
        )
        assert selected.selected == expected
        if ceiling == 0:
            assert selected.alternatives[0].rejected == tuple(
                f"owner {i}: subscribe payload {low} bytes exceeds 0" for i in range(2)
            )
    for limits in (Limits(sockets=1), Limits(queue_lines=3)):
        refused = await choose(
            TradeRequest(
                base=base.model_copy(update={"limits": limits}),
                options=OPTIONS,
                max_request_bytes=low,
                require_isolated=(1,),
            )
        )
        assert refused.selected is None
    loose = await choose(
        TradeRequest(base=base, options=("one_connection",), max_request_bytes=high + 1)
    )
    direct = await build(await resolve(base))
    actual = await construct(loose)
    assert actual.reused and actual.assessment == direct.assessment and actual.build == direct.build


@pytest.mark.asyncio
async def test_bitget_groups() -> None:
    hybrid = Hybrid(isolated=1)
    options = (hybrid, "shared_trio")
    sizes: list[int] = []
    for option in (hybrid, "shared_trio"):
        decision = await choose(TradeRequest(base=TRIO, options=(option,)))
        assert decision.plan is not None
        spec = decision.plan.specification
        assert isinstance(spec, Trades)
        lengths: list[int] = []
        for owner in range(len(spec.groups)):
            texts = decision.plan.nodes[
                spec.connection_role(owner, "requests")
            ].candidate.binding.configuration["requests_at_epoch"]
            assert isinstance(texts, list) and all(isinstance(t, str) for t in texts)
            lengths.extend(len(t.encode()) for t in texts if isinstance(t, str))
        sizes.append(max(lengths))
    assert sizes[0] < sizes[1]
    result = await choose(TradeRequest(base=TRIO, options=options, max_request_bytes=sizes[0]))
    assert result.selected == hybrid


@pytest.mark.asyncio
async def test_native_payloads(monkeypatch: pytest.MonkeyPatch) -> None:
    base = pair()
    req = TradeRequest(base=base, options=("one_connection",), max_request_bytes=2)
    original = await resolve(base)

    def substitute(texts: Sequence[str | int] | None) -> Plan:
        plan = original.model_copy(deep=True)
        for role in ("requests", "ack"):
            config = plan.nodes[role].candidate.binding.configuration
            if texts is None:
                del config["requests_at_epoch"]
            else:
                config["requests_at_epoch"] = [t for t in texts]
            node = plan.nodes[role]
            plan.nodes[role] = node.model_copy(update={"identity": node.candidate.identity})
        return Plan.model_validate(plan.model_dump())

    for invalid in (None, [], [True], ["x", 2]):
        monkeypatch.setattr(trade_choice, "resolve", AsyncMock(return_value=substitute(invalid)))
        with pytest.raises(ValueError, match="requests"):
            await choose(req)
    monkeypatch.setattr(trade_choice, "resolve", AsyncMock(return_value=substitute(["é", "é"])))
    assert (await choose(req)).selected == "one_connection"
    assert (await choose(req.model_copy(update={"max_request_bytes": 1}))).selected is None


@pytest.mark.parametrize("bad", [True, -1])
def test_invalid_ceiling(bad: int) -> None:
    with pytest.raises(ValueError):
        TradeRequest(base=pair(), options=OPTIONS, max_request_bytes=bad)


@pytest.mark.asyncio
async def test_losing_payload_drift(monkeypatch: pytest.MonkeyPatch) -> None:
    base = pair()
    selected = await choose(TradeRequest(base=base, options=OPTIONS, max_request_bytes=77))
    assert selected.selected == "dedicated"
    losing = selected.alternatives[1].plan.model_copy(deep=True)
    for role in ("requests", "ack"):
        configuration = losing.nodes[role].candidate.binding.configuration
        texts = configuration["requests_at_epoch"]
        assert isinstance(texts, list) and isinstance(texts[0], str)
        configuration["requests_at_epoch"] = [texts[0] + " "]
        node = losing.nodes[role]
        losing.nodes[role] = node.model_copy(update={"identity": node.candidate.identity})
    changed = Plan.model_validate(losing.model_dump())
    monkeypatch.setattr(trade_choice, "resolve", AsyncMock(side_effect=[selected.plan, changed]))
    cached = AsyncMock()
    monkeypatch.setattr(trade_choice, "build", cached)
    with pytest.raises(ValueError, match="Stale"):
        await construct(selected)
    cached.assert_not_called()
