"""Fresh D10 catalog adapters and actual generated release applications."""

import asyncio
import json
import subprocess

import pytest

from workshop.builder.artifact import build
from workshop.builder.depth import Depth, Units
from workshop.builder.depth_peers import run_peer
from workshop.builder.inputs import ROOT
from workshop.builder.plan import resolve

FIXED = Units(scale=2)
TICK = Units(scale=2, tick=1)
BASE = Depth(
    venue="bybit",
    market="spot",
    feed="orderbook",
    depth=50,
    interval_ms=20,
    symbol="X",
    revision=7,
    native="base",
    price=FIXED,
    quantity=FIXED,
    storage="btree",
    capacity=50,
)
OBS = BASE.model_copy(update={"depth": 1, "interval_ms": 10, "storage": "none", "capacity": None})
RPI = OBS.model_copy(
    update={
        "venue": "gate",
        "market": "linear",
        "feed": "rpi_order_book",
        "depth": 5,
        "interval_ms": None,
        "native": "contracts",
    }
)
BRIDGE = BASE.model_copy(
    update={
        "venue": "binance",
        "feed": "depth",
        "interval_ms": 100,
        "depth": None,
        "snapshot": 50,
        "weight": 10,
        "changes": True,
        "analytics": "prefix",
        "quote_scale": 2,
    }
)
CASES = {
    "bybit": BASE,
    "bybit-one": OBS,
    "gate": BASE.model_copy(
        update={
            "venue": "gate",
            "feed": "obu",
            "storage": "dense-linear",
            "capacity": 201,
            "grid": (1000, 1200, 1),
            "price": TICK,
        }
    ),
    "gate-sbe": RPI.model_copy(update={"encoding": "sbe"}),
    "gate-observation": RPI,
    "bitget": BASE.model_copy(
        update={"venue": "bitget", "feed": "books50", "storage": "vec-linear", "quantity": TICK}
    ),
    "bitget-sbe": BASE.model_copy(
        update={
            "venue": "bitget",
            "feed": "books50",
            "encoding": "sbe",
            "storage": "vec-binary",
            "price": TICK,
            "quantity": TICK,
        }
    ),
    "okx": BASE.model_copy(
        update={
            "venue": "okx",
            "feed": "books",
            "depth": 400,
            "interval_ms": 100,
            "storage": "dense-bitmap",
            "grid": (900, 1300, 1),
            "capacity": 401,
            "analytics": "direct",
            "quote_scale": 2,
        }
    ),
    "binance": BRIDGE,
}

STORE = ROOT / "target/workshop/depth"


@pytest.mark.parametrize(
    "spec",
    [
        BASE.model_copy(update={"depth": 51}),
        BASE.model_copy(update={"native": "quote"}),
        BASE.model_copy(update={"encoding": "sbe"}),
        BASE.model_copy(update={"snapshot": 50, "weight": 10}),
        BASE.model_copy(update={"storage": "none", "capacity": None}),
        BASE.model_copy(update={"capacity": 49}),
        BASE.model_copy(update={"grid": (1, 50, 1)}),
        BASE.model_copy(update={"storage": "dense-linear", "grid": (1, 100, 2)}),
        OBS.model_copy(update={"changes": True}),
        OBS.model_copy(update={"analytics": "direct", "quote_scale": 2}),
        BRIDGE.model_copy(update={"weight": 4}),
        BRIDGE.model_copy(update={"weight": 0, "snapshot": None}),
        BRIDGE.model_copy(update={"native": "contracts"}),
    ],
)
@pytest.mark.asyncio
async def test_invalid_depth(spec: Depth) -> None:
    with pytest.raises(ValueError):
        await resolve(spec)


@pytest.mark.asyncio
async def test_identity() -> None:
    first = await resolve(BASE)
    assert first.status == "experimental"
    assert first.nodes["session"].candidate.binding.configuration["policy"] == "BybitCross"
    assert (await resolve(BASE, imported=first.snapshot())).identity == first.identity
    revised = await resolve(BASE.model_copy(update={"revision": 8}))
    assert revised.identity != first.identity
    rejected = await resolve(BASE.model_copy(update={"require_verified": ("D13.1",)}))
    assert rejected.status == "incompatible" and rejected.rejected
    with pytest.raises(ValueError, match="Imported"):
        await resolve(BASE, imported=revised.snapshot())
    a, b = await asyncio.gather(build(first, store=STORE), build(first, store=STORE))
    assert (a.reused or b.reused) and a.sha256 == b.sha256


@pytest.mark.asyncio
@pytest.mark.parametrize("case", CASES)
async def test_generated_depth(case: str) -> None:
    spec = CASES[case]
    a = await build(await resolve(spec), store=STORE)
    graph = "\n".join(
        json.loads((a.executable.parent / "manifest.json").read_text())["recipe"]["graph"]
    )
    for dep in ["declarations", "conformance", "trades", "auth", "execution"]:
        assert f"marketforge-{dep} " not in graph
    for dep in ["http", "recovery"]:
        assert (f"marketforge-{dep} " in graph) == bool(spec.snapshot)
    assert ("marketforge-book-analytics " in graph) == (spec.analytics != "none")
    lines = run_peer(a.executable, case)
    first = next(line for line in lines if line.startswith(("published", "observation")))
    assert "price: 1000, quantity: " + ("300" if case == "binance" else "200") in first
    assert "price: 1200, quantity: 400" in first
    assert lines[-1].startswith("invalidated ")
    if spec.storage == "none":
        assert first.startswith("observation ")
        symbols = await asyncio.to_thread(
            subprocess.check_output, ["nm", "-C", a.executable], text=True
        )
        assert "marketforge_integrity::Observer" in symbols
        assert "marketforge_integrity::Stream" not in symbols
        assert "marketforge_books::Book" not in symbols
        if spec is RPI or case == "gate-sbe":
            assert "subscription: 1" in first
    else:
        assert "changes=None" in first and "generation: 1" in first
    if case == "gate":
        run_peer(a.executable, "gate-null")
    if case == "binance":
        assert "before: Some(Level { price: 1000, quantity: 300" in lines[-2]
        assert "after: Some(Level { price: 1000, quantity: 500" in lines[-2]
        run_peer(a.executable, "binance-tail")
        run_peer(a.executable, "binance-identity")
        run_peer(a.executable, "binance-combined")
    if case == "okx":
        run_peer(a.executable, "okx-checksum")
        run_peer(a.executable, "okx-positional")


@pytest.mark.asyncio
@pytest.mark.parametrize("case", ["binance-gap", "okx-reset"])
async def test_query_versions(case: str) -> None:
    spec = CASES[case.split("-")[0]]
    answers: list[list[str]] = []
    for mode in ("direct", "prefix"):
        a = await build(await resolve(spec.model_copy(update={"analytics": mode})), store=STORE)
        lines = run_peer(a.executable, case)
        publications = [line for line in lines if line.startswith("published ")]
        assert len(publications) == 2
        if case == "binance-gap":
            assert [line.split()[0] for line in lines] == [
                "recovering",
                "published",
                "invalidated",
                "recovering",
                "published",
                "invalidated",
            ]
            assert all("changes=None" in line for line in publications)
        else:
            assert "last: Some(3)" in publications[1]
        answers.append([line.split("analytics=")[1] for line in publications])
        for n, line in enumerate(answers[-1], 1):
            assert line.count(f"generation: 1, ordinal: {n} ") == 2
            assert "complete: false" in line and "quote: 4800" in line
        assert ("quote: 3000" if case == "binance-gap" else "quote: 5000") in answers[-1][-1]
    assert answers[0] == answers[1]


@pytest.mark.asyncio
@pytest.mark.parametrize("analytics", ["direct", "prefix"])
async def test_unrepresentable_valuation_rejected_before_build(analytics: str) -> None:
    spec = BASE.model_copy(
        update={
            "price": Units(scale=28),
            "quantity": Units(scale=28),
            "analytics": analytics,
            "quote_scale": 2,
        }
    )
    with pytest.raises(ValueError, match="valuation"):
        await resolve(spec)


@pytest.mark.asyncio
async def test_contract_valuation_with_non_unit_ticks() -> None:
    spec = CASES["okx"].model_copy(
        update={
            "market": "linear",
            "native": "contracts",
            "price": Units(scale=2, tick=25),
            "quantity": Units(scale=1, tick=5),
            "contract": Units(scale=2, tick=25),
            "storage": "btree",
            "grid": None,
        }
    )
    artifact = await build(await resolve(spec), store=STORE)
    lines = run_peer(artifact.executable, "okx")
    # Four contracts at 0.25 base per contract and an ask of 12.
    assert any(
        "quote: 500, quote_scale: 2," in line and "quote: 1200, quote_scale: 2," in line
        for line in lines
    )
