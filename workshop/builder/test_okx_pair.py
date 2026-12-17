"""Finite choices and generated C04 diagnostics for two OKX native trade subscriptions."""

import socket
import subprocess

import pytest

from forge.tui.build_inventory import Key, detail
from workshop.builder.artifact import Artifact
from workshop.builder.inputs import ROOT, file_digest
from workshop.builder.plan import Layout, Limits, Subscription, Trades
from workshop.builder.trade_choice import TradeRequest, choose, construct
from workshop.conformance import trade_driver


def pair() -> Trades:
    return Trades(
        feed="okx",
        market="spot",
        encoding="json",
        frame_limit=2,
        subscriptions=tuple(
            Subscription(
                symbol=symbol,
                revision=7,
                native="base",
                price_scale=scale,
                quantity_scale=scale,
                signed_size=False,
            )
            for scale, symbol in enumerate(("BTC-USDT", "ETH-USDT"), start=1)
        ),
    )


OPTIONS: tuple[Layout, ...] = ("one_connection", "dedicated")


@pytest.mark.asyncio
async def test_admission() -> None:
    base = pair()
    req = TradeRequest(base=base, options=OPTIONS)
    tie = await choose(req)
    assert tie.reason == "ambiguous"
    for alt in tie.alternatives:
        cost = alt.plan.compatibility
        assert (cost.writer_threads, cost.queue_lines) == (1, 4)
        groups = tuple(owner.positions for owner in alt.owners)
        assert groups == (((0,), (1,)) if alt.option == "dedicated" else ((0, 1),))
        assert alt.sockets == len(groups)
    pinned = await choose(req.model_copy(update={"preference": ("one_connection",)}))
    assert pinned.selected == "one_connection" and pinned.reason == "preferred"
    isolated = req.model_copy(update={"require_isolated": (1,)})
    selected = await choose(isolated)
    assert selected.selected == "dedicated" and selected.reason == "unique"
    for constrained, limits in ((isolated, Limits(sockets=1)), (req, Limits(queue_lines=3))):
        refused = await choose(
            constrained.model_copy(update={"base": base.model_copy(update={"limits": limits})})
        )
        assert refused.reason == "incompatible" and all(
            alt.rejected for alt in refused.alternatives
        )
    # Change only losing evidence between discovery and construction.
    losing = next(alt.plan for alt in selected.alternatives if alt.option == "one_connection")
    losing.nodes["requests"].candidate.binding.capabilities["fixed_count"] = 1
    with pytest.raises(ValueError, match="modified"):
        await construct(selected)


@pytest.mark.parametrize(
    "change",
    [
        {"market": "linear"},
        {"encoding": "sbe"},
        {"feed": "okx-all"},
        {"subscriptions": pair().subscriptions[:1] * 2},
        {"subscriptions": (*pair().subscriptions, pair().subscriptions[0])},
        {
            "subscriptions": (
                pair().subscriptions[0],
                pair().subscriptions[1].model_copy(update={"quantity_scale": None}),
            )
        },
        {
            "subscriptions": (
                pair().subscriptions[0],
                pair().subscriptions[1].model_copy(update={"native": "quote"}),
            )
        },
    ],
)
@pytest.mark.asyncio
async def test_refusal(change: dict[str, object]) -> None:
    with pytest.raises(ValueError):
        await choose(TradeRequest(base=pair().model_copy(update=change), options=OPTIONS))


@pytest.mark.asyncio
async def test_releases() -> None:
    artifacts: list[Artifact] = []
    for option in OPTIONS:
        selected = await choose(TradeRequest(base=pair(), options=(option,)))
        artifact = await construct(selected)
        record = detail(ROOT, Key("trades", file_digest(artifact.assessment)))
        spec = artifact.plan.specification
        assert isinstance(spec, Trades) and record.topology and not record.error
        assert record.topology.groups == spec.groups
        assert record.topology.symbols == ("BTC-USDT", "ETH-USDT")
        artifacts.append(artifact)
    run_controls(*artifacts)


def run_controls(shared: Artifact, dedicated: Artifact) -> None:
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.setblocking(False)
        endpoint = f"0.0.0.0:{listener.getsockname()[1]}"
        with pytest.raises(ValueError, match="loopback"):
            dedicated.command(endpoint)
        refused = subprocess.run(
            [dedicated.executable, endpoint, "10000", "1"], env={}, capture_output=True, timeout=5
        )
        assert refused.returncode == 1 and b"loopback" in refused.stderr
        with pytest.raises(BlockingIOError):
            listener.accept()
    case = "generated::pair::okx_pair::allocations"
    result = subprocess.run(
        [trade_driver.driver_path(), case, "--exact", "--ignored"],
        env={
            "MARKETFORGE_GENERATED_TRADES": str(dedicated.executable),
            "C06_SHARED_TRADES": str(shared.executable),
        },
        capture_output=True,
        text=True,
        timeout=90,
    )
    assert result.returncode == 0 and "1 passed; 0 failed" in result.stdout, (
        result.stdout + result.stderr
    )
