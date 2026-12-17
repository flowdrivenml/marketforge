"""One ordered group across three Bitget spot symbols."""

import socket
import subprocess
from typing import Literal

import pytest

from workshop.builder.artifact import Artifact, build
from workshop.builder.plan import Hybrid, Limits, Trades, resolve
from workshop.builder.test_artifact import inspect, peer, selection
from workshop.builder.trade_choice import TradeRequest, choose, construct
from workshop.registry.catalog import Inventory


def trio(encoding: Literal["json", "sbe"], fixed: bool) -> Trades:
    return selection(encoding, fixed, 3, isolated=1).model_copy(
        update={"allocation": "shared_trio", "frame_limit": 3}
    )


@pytest.mark.asyncio
@pytest.mark.parametrize("encoding", ["json", "sbe"])
@pytest.mark.parametrize("fixed", [False, True])
async def test_shared_trio(encoding: Literal["json", "sbe"], fixed: bool) -> None:
    base = trio(encoding, fixed)
    decision = await choose(TradeRequest(base=base, options=("shared_trio",)))
    direct = await resolve(base)
    assert decision.plan == direct
    assert base.groups == ((0, 1, 2),)
    assert direct.compatibility.sockets == 1
    assert direct.nodes["requests"].candidate.binding.capabilities["fixed_count"] == 3
    assert {e.owner for e in direct.compatibility.edges} == {0}
    assert "three indexed" in direct.dispatch and "one loopback" in direct.execution
    assert any("local 2 to logical 2" in w.value for w in direct.wiring)
    artifact = await construct(decision)
    inspect(artifact)
    again = await build(direct)
    assert again.reused and again.assessment == artifact.assessment
    peer(artifact, "fixed3" if fixed else "decimal3")


@pytest.mark.asyncio
async def test_shared_admission() -> None:
    base = trio("json", True)
    lone = base.model_copy(update={"limits": Limits(sockets=1)})
    options = (Hybrid(isolated=1), "dedicated_trio", "shared_trio")
    limited = TradeRequest(base=lone, options=options)
    decision = await choose(limited)
    assert decision.selected == "shared_trio" and decision.reason == "unique"
    selected = next(a for a in decision.alternatives if a.option == "shared_trio")
    assert not selected.isolated
    assert [(o.positions, o.frame_limit, o.ack_ms) for o in selected.owners] == [
        ((0, 1, 2), 3, 10000)
    ]
    assert (await choose(TradeRequest(base=lone, options=options[:2]))).plan is None
    for i in range(3):
        refusal = await choose(TradeRequest(base=lone, options=options, require_isolated=(i,)))
        assert refusal.reason == "incompatible"
    request = TradeRequest(base=base, options=options)
    assert (await choose(request)).reason == "ambiguous"
    preferred = request.model_copy(update={"preference": ("shared_trio",)})
    assert (await choose(preferred)).selected == "shared_trio"
    snapshot = decision.snapshot()
    losing = decision.alternatives[0].plan
    losing.nodes["0.requests"].candidate.binding.capabilities["fixed_count"] = 3
    with pytest.raises(ValueError, match="modified"):
        await construct(decision)
    with pytest.raises(ValueError, match="Stale"):
        await choose(preferred, imported=snapshot)


@pytest.mark.parametrize("market,feed", [("linear", "bitget"), ("spot", "bitget-usdc")])
def test_registry_trio_scope(market: str, feed: str) -> None:
    raw = trio("json", True).model_copy(update={"market": market, "feed": feed}).export(0)
    with pytest.raises(subprocess.CalledProcessError) as error:
        Inventory(trades=raw)
    assert "expected one or two symbols" in error.value.stderr


@pytest.mark.parametrize(
    "change",
    [
        {"allocation": "one_connection"},
        {"feed": "bitget-usdc"},
        {"market": "linear"},
        {"subscriptions": trio("json", True).subscriptions[:2]},
        {"subscriptions": trio("json", True).subscriptions[:1] * 3},
        {
            "subscriptions": (
                *trio("json", True).subscriptions[:2],
                trio("json", False).subscriptions[2],
            )
        },
        {
            "subscriptions": (
                *trio("json", True).subscriptions[:2],
                trio("json", True).subscriptions[2].model_copy(update={"native": "quote"}),
            )
        },
    ],
)
def test_invalid_shared_trio(change: dict[str, object]) -> None:
    with pytest.raises(ValueError):
        Trades.model_validate(trio("json", True).model_copy(update=change), strict=True)


@pytest.mark.asyncio
async def test_shared_loopback() -> None:
    artifact = await build(await resolve(trio("json", False)))
    check_listener(artifact)


def check_listener(artifact: Artifact) -> None:
    assert artifact.command("[::1]:123")[1:] == ("[::1]:123", "10000", "3")
    # An unspecified IPv4 address reaches only the local listener on Linux.
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.setblocking(False)
        endpoint = f"0.0.0.0:{listener.getsockname()[1]}"
        with pytest.raises(ValueError, match="loopback"):
            artifact.command(endpoint)
        result = subprocess.run(
            [artifact.executable, endpoint, "10000", "3"],
            cwd="/",
            env={},
            capture_output=True,
            timeout=5,
        )
        assert result.returncode == 1 and not result.stdout and b"loopback" in result.stderr
        with pytest.raises(BlockingIOError):
            listener.accept()
