"""Paired OKX discovery through both real D13 declarations."""

import json
from collections.abc import Iterator
from pathlib import Path
from uuid import UUID

import pytest

from workshop.builder import depth, plan
from workshop.builder.artifact import build
from workshop.builder.depth import DepthPair, Units
from workshop.builder.inputs import Inputs
from workshop.builder.plan import Finding, Plan, resolve
from workshop.builder.test_depth import CASES
from workshop.builder.test_proof import verified
from workshop.conformance.evidence import Outcome, Scope
from workshop.registry.catalog import Binding, Candidate, Inventory
from workshop.registry.store import Connection

PAIR = DepthPair(ordinary=CASES["okx"].model_copy(update={"ack_ms": 1234, "frame_limit": 2}))


@pytest.mark.asyncio
async def test_two_native_exports() -> None:
    result = await resolve(PAIR)
    assert result.status == "experimental" and not result.rejected
    assert result.entry == "live_depth::run" and "generation 1" in result.execution
    assert result.inputs == depth.current("live-depth-ws", analytics=True)
    assert set(result.nodes) == {
        f"{i}.{role}" for i in range(2) for role in ("feed", "socket", "session")
    }
    assert {(wire.provider, wire.consumer) for wire in result.wiring} == {
        (f"{i}.{src}", f"{i}.{dst}")
        for i in range(2)
        for src, dst in (("feed", "session"), ("socket", "session"), ("session", "consumer"))
    }
    for i, channel in enumerate(("books", "books-rpi")):
        single = await resolve(PAIR.members[i])
        assert single.identity != result.identity
        assert set(single.nodes) == {"0.feed", "socket", "session"}
        for role in ("feed", "socket", "session"):
            assert result.nodes[f"{i}.{role}"] == single.nodes["0.feed" if role == "feed" else role]
        session = result.nodes[f"{i}.session"].candidate.binding
        assert session.declaration.representation == "exact_i64"
        assert session.capabilities["reconstruction"] is True
        assert session.capabilities["snapshot"] is False
        config = session.configuration
        assert config["ack_ms"] == 1234 and config["policy"] == "OkxChain"
        assert config["price"] == config["quantity"] == {"scale": 2, "tick": None}
        assert config["capacity"] == 401 and config["grid"] == [900, 1300, 1]
        assert config["analytics"] == "direct" and config["revision"] == 7
        assert config["feed"] == channel
        catalog = result.nodes[f"{i}.feed"].candidate.binding.configuration
        assert config["catalog"] == catalog
        assert catalog["exchange"] == "okx" and catalog["market"] == "spot"
        assert catalog["name"] == channel and catalog["endpoint"] == "public"
        assert catalog["depth"] == 400 and catalog["interval_ms"] == 100
        assert catalog["data"] == {"format": "json"}
        request = config["request_at_epoch"]
        assert isinstance(request, str)
        assert json.loads(request) == {
            "args": [{"channel": channel, "instId": "X"}],
            "id": "1",
            "op": "subscribe",
        }


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "change",
    [
        {"feed": "books-rpi"},
        {"venue": "bitget"},
        {"market": "linear"},
        {"encoding": "sbe"},
        {"native": "contracts"},
        {"depth": 399},
        {"interval_ms": 10},
        {"grid": (901, 1300, 1)},
        {"capacity": 399},
        {
            "capacity": None,
            "grid": None,
            "storage": "none",
            "analytics": "none",
            "quote_scale": None,
        },
        {"snapshot": 400, "weight": 1},
        {"ack_ms": 0},
        {"frame_limit": 2**64},
        {"revision": False},
        {"price": Units(scale=1).model_copy(update={"scale": True})},
    ],
)
async def test_revalidate_nested_inputs(change: dict[str, object]) -> None:
    ordinary = PAIR.ordinary.model_copy(update=change)
    with pytest.raises(ValueError):
        await resolve(PAIR.model_copy(update={"ordinary": ordinary}))


@pytest.mark.asyncio
async def test_pair_valuation() -> None:
    terms = PAIR.ordinary.model_copy(update={"price": Units(scale=28), "quantity": Units(scale=28)})
    with pytest.raises(ValueError, match="depth stream 0: .*valuation"):
        await resolve(DepthPair(ordinary=terms))


@pytest.mark.asyncio
async def test_pair_import(monkeypatch: pytest.MonkeyPatch) -> None:
    original = await resolve(PAIR)
    snapshot = original.snapshot()
    assert Plan.model_validate_json(snapshot).specification == PAIR
    rows = Inventory.__iter__

    def reverse(inventory: Inventory) -> Iterator[Binding]:
        return reversed(list(rows(inventory)))

    monkeypatch.setattr(Inventory, "__iter__", reverse)
    assert (await resolve(PAIR, imported=snapshot)).snapshot() == snapshot
    changed = DepthPair(ordinary=PAIR.ordinary.model_copy(update={"revision": 8}))
    assert (await resolve(changed)).identity != original.identity
    with pytest.raises(ValueError, match="Imported"):
        await resolve(changed, imported=snapshot)
    swapped = original.wiring[0].model_copy(update={"consumer": "1.session"})
    edited = original.model_copy(update={"wiring": (swapped, *original.wiring[1:])})
    with pytest.raises(ValueError, match="Imported"):
        await resolve(PAIR, imported=Plan.model_validate_json(edited.model_dump_json()).snapshot())


@pytest.mark.asyncio
@pytest.mark.parametrize("fault", ["absent", "duplicate", "changed"])
async def test_inconsistent_second_session(monkeypatch: pytest.MonkeyPatch, fault: str) -> None:
    rows = Inventory.__iter__

    def altered(inventory: Inventory) -> Iterator[Binding]:
        for binding in rows(inventory):
            if (
                binding.declaration.contract == "depth.session"
                and binding.configuration["feed"] == "books-rpi"
            ):
                if fault == "absent":
                    continue
                if fault == "duplicate":
                    yield binding
                if fault == "changed":
                    binding.configuration["symbol"] = "Y"
            yield binding

    monkeypatch.setattr(Inventory, "__iter__", altered)
    with pytest.raises(ValueError, match="depth stream 1"):
        await resolve(PAIR)


@pytest.mark.asyncio
async def test_common_inputs(monkeypatch: pytest.MonkeyPatch) -> None:
    before = depth.current("live-depth-ws", analytics=True)
    checks = iter((before, before, before.model_copy(update={"source": "changed"})))

    def current(features: str, *, analytics: bool) -> Inputs:
        assert features == "live-depth-ws" and analytics
        return next(checks)

    monkeypatch.setattr(depth, "current", current)
    with pytest.raises(ValueError, match="depth stream 1: D10 inputs changed"):
        await resolve(PAIR)


@pytest.mark.asyncio
@pytest.mark.parametrize("stream", [0, 1])
async def test_pair_veto(monkeypatch: pytest.MonkeyPatch, tmp_path: Path, stream: int) -> None:
    spec = DepthPair(ordinary=PAIR.ordinary.model_copy(update={"require_verified": ("D13.1",)}))
    missing = await resolve(spec)
    assert len(missing.rejected) == 2
    assert all(reason.startswith(f"{i}.session D13.1") for i, reason in enumerate(missing.rejected))
    failed = missing.nodes[f"{stream}.session"].identity

    async def findings(
        candidate: Candidate, db: Connection | None, cases: tuple[Scope, ...]
    ) -> dict[str, Finding]:
        requirements = candidate.binding.declaration.requirements
        if candidate.identity == failed:
            result = Finding(
                status="incompatible",
                reason="failed current case",
                evidence={UUID(int=1): ("case", Outcome.FAILED)},
            )
            return dict.fromkeys(requirements, result)
        return {key: verified(candidate, key) for key in requirements}

    monkeypatch.setattr(plan, "_findings", findings)
    rejected = await resolve(PAIR)
    assert rejected.rejected == (f"{stream}.session D13.1: failed current case",)
    with pytest.raises(ValueError, match="unsatisfied"):
        await build(rejected, store=tmp_path)
