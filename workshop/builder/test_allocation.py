"""C05 allocation over real declaration exports with no network or Registry access."""

import json
from collections.abc import Iterator
from pathlib import Path
from typing import Literal
from uuid import UUID

import pytest

from workshop.builder import plan
from workshop.builder.artifact import build
from workshop.builder.inputs import Inputs
from workshop.builder.plan import Finding, Hybrid, Subscription, Trades, resolve
from workshop.builder.test_proof import verified
from workshop.conformance.evidence import Outcome, Scope
from workshop.registry.catalog import Binding, Candidate, Inventory
from workshop.registry.store import Connection

BTC = Subscription(symbol="BTCUSDT", revision=7, native="base", price_scale=2, quantity_scale=3)
ETH = Subscription(
    symbol="ETHUSDT", revision=8, native="base", price_scale=4, quantity_scale=5, signed_size=False
)
PAIR = Trades(
    feed="bitget",
    market="spot",
    encoding="json",
    subscriptions=(BTC, ETH),
    allocation="dedicated",
    ack_ms=1234,
)


SOL = Subscription(symbol="SOLUSDT", revision=9, native="base", price_scale=6, quantity_scale=7)
TRIO = Trades(
    feed="bitget",
    market="spot",
    encoding="json",
    subscriptions=(BTC, ETH, SOL),
    allocation=Hybrid(isolated=1),
    ack_ms=1234,
)


def subscribe(*symbols: str) -> list[str]:
    return [
        json.dumps(
            {
                "op": "subscribe",
                "args": [
                    {"symbol": symbol, "topic": "publicTrade", "instType": "spot"}
                    for symbol in symbols
                ],
            },
            sort_keys=True,
            separators=(",", ":"),
        )
    ]


@pytest.mark.asyncio
@pytest.mark.parametrize("encoding", ["json", "sbe"])
async def test_two_owners(encoding: Literal["json", "sbe"]) -> None:
    spec = PAIR.model_copy(update={"encoding": encoding})
    pair = await resolve(spec)
    shared = await resolve(spec.model_copy(update={"allocation": "one_connection"}))
    assert spec.groups == ((0,), (1,))
    assert isinstance(shared.specification, Trades) and shared.specification.groups == ((0, 1),)
    assert pair.identity != shared.identity
    assert pair.status == "experimental" and not pair.rejected
    assert shared.nodes["requests"].candidate.binding.configuration[
        "requests_at_epoch"
    ] == subscribe("BTCUSDT", "ETHUSDT")
    assert pair.nodes["0.socket"].identity == pair.nodes["1.socket"].identity
    assert pair.nodes["0.requests"].identity != pair.nodes["1.requests"].identity
    for i, sub in enumerate((BTC, ETH)):
        prefix = f"{i}."
        request = pair.nodes[prefix + "requests"].candidate.binding
        assert request.capabilities["fixed_count"] == 1
        assert request.configuration["requests_at_epoch"] == subscribe(sub.symbol)
        assert request.configuration["ack_timeout"] == {"secs": 1, "nanos": 234000000}
        endpoint = "wss://ws.bitget.com/v3/ws/public" + ("/sbe" if encoding == "sbe" else "")
        assert request.configuration["endpoint"] == endpoint
        assert pair.nodes[prefix + "ack"].candidate.binding.configuration == request.configuration
        heart = pair.nodes[prefix + "heartbeat"].candidate.binding.configuration
        assert heart["endpoint"] == endpoint
        assert heart["application_interval_and_timeout"] == [
            {"secs": 30, "nanos": 0},
            {"secs": 5, "nanos": 0},
        ]
        assert (prefix + "classifier" in pair.nodes) == (encoding == "sbe")
        assert pair.nodes[prefix + "price"].candidate.binding.configuration == {
            "domain": "non_negative",
            "scale": sub.price_scale,
        }
        assert pair.nodes[prefix + "quantity"].candidate.binding.configuration == {
            "domain": "signed" if i == 0 else "non_negative",
            "scale": sub.quantity_scale,
        }
        assert any(
            w.provider == prefix + "projection"
            and w.consumer == "consumer"
            and f"logical {i}" in w.value
            for w in pair.wiring
        )
    assert all(
        w.provider in pair.nodes
        and (
            w.consumer == "consumer" or w.consumer in pair.nodes and w.consumer[0] == w.provider[0]
        )
        for w in pair.wiring
    )
    swapped = await resolve(spec.model_copy(update={"subscriptions": (ETH, BTC)}))
    assert swapped.identity != pair.identity
    assert swapped.nodes["1.projection"].identity == pair.nodes["0.projection"].identity
    assert swapped.nodes["0.projection"].identity == pair.nodes["1.projection"].identity


@pytest.mark.asyncio
async def test_import_only_fresh_pair(monkeypatch: pytest.MonkeyPatch) -> None:
    pair = await resolve(PAIR)
    snapshot = pair.snapshot()
    original = Inventory.__iter__

    def reversed_rows(inventory: Inventory) -> Iterator[Binding]:
        return reversed(list(original(inventory)))

    monkeypatch.setattr(Inventory, "__iter__", reversed_rows)
    assert (await resolve(PAIR, imported=snapshot)).snapshot() == snapshot
    for changed in (
        PAIR.model_copy(update={"allocation": "one_connection"}),
        PAIR.model_copy(update={"ack_ms": 2000}),
    ):
        with pytest.raises(ValueError, match="Imported"):
            await resolve(changed, imported=snapshot)
    with pytest.raises(ValueError, match="Imported"):
        await resolve(PAIR, imported=snapshot.replace('"revision":8', '"revision":9'))
    pair.nodes["1.requests"].candidate.binding.configuration.clear()
    with pytest.raises(ValueError, match="modified"):
        pair.snapshot()


@pytest.mark.parametrize(
    ("changes", "reason"),
    [
        ({"allocation": "hybrid"}, "allocation"),
        ({"subscriptions": (BTC,)}, "two Bitget"),
        ({"feed": "bybit"}, "two Bitget"),
        ({"market": "linear"}, "two Bitget"),
        ({"subscriptions": (BTC, ETH.model_copy(update={"native": "quote"}))}, "base"),
        ({"subscriptions": (BTC, ETH.model_copy(update={"symbol": "BTCUSDT"}))}, "duplicate"),
        ({"subscriptions": (BTC, ETH.model_copy(update={"price_scale": None}))}, "specializations"),
        (
            {"subscriptions": (BTC, ETH.model_copy(update={"quantity_scale": None}))},
            "specializations",
        ),
        (
            {"subscriptions": (BTC, ETH.model_copy(update={"quantity_scale": 29}))},
            "connection 1.*scale",
        ),
    ],
)
@pytest.mark.asyncio
async def test_invalid_pair(changes: dict[str, object], reason: str) -> None:
    with pytest.raises(ValueError, match=reason):
        await resolve(PAIR.model_copy(update=changes))


@pytest.mark.parametrize(
    ("position", "groups"),
    [(0, ((1, 2), (0,))), (1, ((0, 2), (1,))), (2, ((0, 1), (2,)))],
)
@pytest.mark.parametrize("encoding", ["json", "sbe"])
@pytest.mark.asyncio
async def test_hybrid_bindings(
    position: int, groups: tuple[tuple[int, ...], ...], encoding: Literal["json", "sbe"]
) -> None:
    spec = TRIO.model_copy(update={"allocation": Hybrid(isolated=position), "encoding": encoding})
    resolved = await resolve(spec)
    assert spec.groups == groups
    assert resolved.status == "experimental" and not resolved.rejected
    assert json.loads(resolved.snapshot())["specification"]["allocation"] == {"isolated": position}
    endpoint = "wss://ws.bitget.com/v3/ws/public" + ("/sbe" if encoding == "sbe" else "")
    links = {(wire.provider, wire.consumer) for wire in resolved.wiring}
    for owner, group in enumerate(groups):
        prefix = f"{owner}."
        request = resolved.nodes[prefix + "requests"].candidate.binding
        local = [spec.subscriptions[i] for i in group]
        assert request.capabilities["fixed_count"] == len(group)
        assert request.configuration["requests_at_epoch"] == subscribe(*(s.symbol for s in local))
        assert request.configuration["endpoint"] == endpoint
        assert request.configuration["ack_timeout"] == {"secs": 1, "nanos": 234000000}
        assert (
            resolved.nodes[prefix + "ack"].candidate.binding.configuration == request.configuration
        )
        heart = resolved.nodes[prefix + "heartbeat"].candidate.binding.configuration
        assert heart["endpoint"] == endpoint
        assert heart["application_interval_and_timeout"] == [
            {"secs": 30, "nanos": 0},
            {"secs": 5, "nanos": 0},
        ]
        assert (prefix + "classifier" in resolved.nodes) == (encoding == "sbe")
        projection = prefix + "projection"
        (mapping,) = (
            w.value
            for w in resolved.wiring
            if w.provider == projection and w.consumer == "consumer"
        )
        for index, logical in enumerate(group):
            assert f"local {index} to logical {logical}" in mapping
            sub = spec.subscriptions[logical]
            assert resolved.nodes[f"{logical}.price"].candidate.binding.configuration == {
                "domain": "non_negative",
                "scale": sub.price_scale,
            }
            assert resolved.nodes[f"{logical}.quantity"].candidate.binding.configuration == {
                "domain": "signed" if sub.signed_size else "non_negative",
                "scale": sub.quantity_scale,
            }
            assert {dst for src, dst in links if src == f"{logical}.feed"} == {
                prefix + "requests",
                projection,
            }
            for field in ("price", "quantity"):
                assert {dst for src, dst in links if src == f"{logical}.{field}"} == {projection}


@pytest.mark.asyncio
async def test_hybrid_import(monkeypatch: pytest.MonkeyPatch) -> None:
    resolved = await resolve(TRIO)
    original = Inventory.__iter__

    def reversed_rows(inventory: Inventory) -> Iterator[Binding]:
        return reversed(list(original(inventory)))

    monkeypatch.setattr(Inventory, "__iter__", reversed_rows)
    snapshot = resolved.snapshot()
    assert (await resolve(TRIO, imported=snapshot)).snapshot() == snapshot
    for changed in (
        TRIO.model_copy(update={"allocation": Hybrid(isolated=0)}),
        TRIO.model_copy(update={"subscriptions": (SOL, ETH, BTC)}),
    ):
        assert (await resolve(changed)).identity != resolved.identity
        with pytest.raises(ValueError, match="Imported"):
            await resolve(changed, imported=snapshot)
    with pytest.raises(ValueError, match="Imported"):
        await resolve(TRIO, imported=snapshot.replace('"isolated":1', '"isolated":0'))
    with pytest.raises(ValueError, match="Imported"):
        await resolve(TRIO.model_copy(update={"ack_ms": 2000}), imported=snapshot)


@pytest.mark.parametrize("value", [True, False, 1.0, 1.5, "1", -1, 3])
@pytest.mark.asyncio
async def test_invalid_isolated_position(value: object) -> None:
    with pytest.raises(ValueError, match="isolated"):
        Hybrid.model_validate({"isolated": value})
    edited = Hybrid(isolated=1).model_copy(update={"isolated": value})
    with pytest.raises(ValueError, match="isolated"):
        await resolve(TRIO.model_copy(update={"allocation": edited}))


@pytest.mark.parametrize(
    ("changes", "reason"),
    [
        ({"allocation": {}}, "isolated"),
        ({"allocation": "one_connection"}, "at most two"),
        ({"allocation": "dedicated"}, "two Bitget"),
        ({"subscriptions": (BTC, ETH)}, "three Bitget"),
        ({"feed": "bitget-usdc"}, "three Bitget"),
        ({"market": "linear"}, "three Bitget"),
        ({"subscriptions": (BTC, ETH, SOL.model_copy(update={"native": "quote"}))}, "base"),
        ({"subscriptions": (BTC, ETH, SOL.model_copy(update={"symbol": "BTCUSDT"}))}, "duplicate"),
        ({"subscriptions": (BTC, ETH, SOL.model_copy(update={"symbol": "ETHUSDT"}))}, "duplicate"),
        (
            {"subscriptions": (BTC, ETH.model_copy(update={"price_scale": None}), SOL)},
            "specializations",
        ),
        (
            {"subscriptions": (BTC, ETH, SOL.model_copy(update={"quantity_scale": None}))},
            "specializations",
        ),
        (
            {"subscriptions": (BTC, ETH, SOL.model_copy(update={"price_scale": 29}))},
            "connection 0.*scale",
        ),
        (
            {"subscriptions": (BTC, ETH.model_copy(update={"price_scale": 29}), SOL)},
            "connection 1.*scale",
        ),
    ],
)
@pytest.mark.asyncio
async def test_invalid_hybrid(changes: dict[str, object], reason: str) -> None:
    with pytest.raises(ValueError, match=reason):
        await resolve(TRIO.model_copy(update=changes))


@pytest.mark.parametrize("count", [0, 2])
@pytest.mark.asyncio
@pytest.mark.parametrize("spec", [PAIR, TRIO], ids=["dedicated", "hybrid"])
async def test_second_export_requires_unique_heartbeat(
    spec: Trades, monkeypatch: pytest.MonkeyPatch, count: int
) -> None:
    original = Inventory.__iter__
    first = True

    def rows(inventory: Inventory) -> Iterator[Binding]:
        nonlocal first
        for binding in original(inventory):
            if not first and binding.declaration.contract == "heartbeat":
                yield from [binding] * count
            else:
                yield binding
        first = False

    monkeypatch.setattr(Inventory, "__iter__", rows)
    with pytest.raises(
        ValueError, match=f"connection 1: heartbeat requires one exact binding, found {count}"
    ):
        await resolve(spec)


@pytest.mark.asyncio
@pytest.mark.parametrize("spec", [PAIR, TRIO], ids=["dedicated", "hybrid"])
async def test_conflicting_capabilities(spec: Trades, monkeypatch: pytest.MonkeyPatch) -> None:
    original = Inventory.__iter__
    first = True

    def rows(inventory: Inventory) -> Iterator[Binding]:
        nonlocal first
        for binding in original(inventory):
            if not first and binding.declaration.contract == "websocket.transport":
                binding.capabilities["single_frame_payload_limit"] = 1024
            yield binding
        first = False

    monkeypatch.setattr(Inventory, "__iter__", rows)
    with pytest.raises(ValueError, match="1.socket: conflicting capabilities"):
        await resolve(spec)


@pytest.mark.asyncio
@pytest.mark.parametrize("spec", [PAIR, TRIO], ids=["dedicated", "hybrid"])
async def test_common_inputs(spec: Trades, monkeypatch: pytest.MonkeyPatch) -> None:
    before = plan.current()
    checks = iter((before, before, before.model_copy(update={"source": "changed"})))

    def current() -> Inputs:
        return next(checks)

    monkeypatch.setattr(plan, "current", current)
    with pytest.raises(ValueError, match="inputs changed"):
        await resolve(spec)


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("spec", "owner"),
    [
        (PAIR, 0),
        (PAIR, 1),
        (TRIO, 0),
        (TRIO, 1),
        (TRIO.model_copy(update={"allocation": "dedicated_trio"}), 2),
    ],
    ids=["dedicated-0", "dedicated-1", "hybrid-0", "hybrid-1", "trio-2"],
)
async def test_evidence_veto(
    spec: Trades, monkeypatch: pytest.MonkeyPatch, tmp_path: Path, owner: int
) -> None:
    required = spec.model_copy(update={"require_verified": ("B04.1",)})
    missing = await resolve(required)
    assert len(missing.rejected) == len(spec.groups)
    assert all(
        reason.startswith(f"{i}.requests B04.1") for i, reason in enumerate(missing.rejected)
    )
    failed_id = missing.nodes[f"{owner}.requests"].identity

    # Inject a current verdict at the evidence boundary. No Registry transaction.
    async def findings(
        candidate: Candidate, db: Connection | None, cases: tuple[Scope, ...]
    ) -> dict[str, Finding]:
        requirements = candidate.binding.declaration.requirements
        if candidate.identity == failed_id:
            result = Finding(
                status="incompatible",
                reason="failed current case",
                evidence={UUID(int=1): ("case", Outcome.FAILED)},
            )
            return dict.fromkeys(requirements, result)
        return {key: verified(candidate, key) for key in requirements}

    monkeypatch.setattr(plan, "_findings", findings)
    rejected = await resolve(spec)
    assert rejected.rejected == (f"{owner}.requests B04.1: failed current case",)
    with pytest.raises(ValueError, match="unsatisfied"):
        await build(rejected, store=tmp_path)


@pytest.mark.asyncio
@pytest.mark.parametrize("encoding", ["json", "sbe"])
async def test_trio_owners(encoding: Literal["json", "sbe"]) -> None:
    spec = TRIO.model_copy(update={"allocation": "dedicated_trio", "encoding": encoding})
    assert spec.groups == ((0,), (1,), (2,))
    resolved = await resolve(spec)
    assert resolved.execution.startswith("three loopback")
    assert resolved.dispatch.endswith("three dedicated subscriptions")
    graph = resolved.compatibility
    assert [(c.role, c.sockets) for c in graph.contributions] == [
        ("0.socket", 1),
        ("1.socket", 1),
        ("2.socket", 1),
    ]
    assert [(e.owner, e.logical) for e in graph.edges if e.logical] == [
        (0, (0,)),
        (1, (1,)),
        (2, (2,)),
    ]
    for i, sub in enumerate((BTC, ETH, SOL)):
        assert json.loads(spec.export(i))["subscriptions"] == [sub.model_dump()]
        request = resolved.nodes[f"{i}.requests"].candidate.binding
        assert request.capabilities["fixed_count"] == 1
        assert request.configuration["requests_at_epoch"] == subscribe(sub.symbol)
        for role in (
            "socket",
            "requests",
            "heartbeat",
            "projection",
            "ack",
            "feed",
            "quantity",
            "price",
        ):
            assert graph.occurrences[f"{i}.{role}"].owner == i
        if encoding == "sbe":
            assert graph.occurrences[f"{i}.classifier"].owner == i
            assert (
                resolved.nodes[f"{i}.classifier"].candidate.binding.configuration
                == request.configuration
            )


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("changes", "reason"),
    [
        ({"subscriptions": (BTC, ETH)}, "three Bitget"),
        ({"feed": "bybit"}, "three Bitget"),
        ({"subscriptions": (BTC, ETH, BTC)}, "duplicate"),
        (
            {"subscriptions": (BTC, ETH, SOL.model_copy(update={"quantity_scale": None}))},
            "specializations",
        ),
        ({"subscriptions": (BTC, ETH, SOL.model_copy(update={"revision": True}))}, "revision"),
        (
            {"subscriptions": (BTC, ETH, SOL.model_copy(update={"price_scale": 29}))},
            "connection 2.*scale",
        ),
    ],
)
async def test_invalid_trio(changes: dict[str, object], reason: str) -> None:
    with pytest.raises(ValueError, match=reason):
        await resolve(TRIO.model_copy(update={"allocation": "dedicated_trio", **changes}))
