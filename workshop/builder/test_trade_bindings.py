"""Fresh and imported trade plans must agree with their owner-local providers."""

from collections.abc import Iterator
from unittest.mock import patch

import pytest

from workshop.builder.artifact import build
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_okx_pair import pair
from workshop.conformance.trade_driver import selection
from workshop.registry.catalog import Binding, Inventory


@pytest.mark.asyncio
async def test_crossed_okx_provider() -> None:
    plan = await resolve(pair().model_copy(update={"allocation": "dedicated"}))
    for role, field in (("price", "configuration"), ("ack", "configuration")):
        crossed = plan.model_copy(deep=True)
        crossed.nodes[f"1.{role}"] = crossed.nodes[f"0.{role}"]
        imported = Plan.model_validate(crossed.model_dump())
        with pytest.raises(ValueError, match=rf"connection 1 .*{role}.*{field}"):
            _ = imported.compatibility


@pytest.mark.asyncio
async def test_exact_singleton() -> None:
    base = selection("sbe", True, 1)
    spec = base.model_copy(
        update={"subscriptions": (base.subscriptions[0].model_copy(update={"revision": 1}),)}
    )
    plan = await resolve(spec)
    artifact = await build(plan)
    assert (await build(plan)).assessment == artifact.assessment
    for role, key in (
        ("requests", "fixed_count"),
        ("projection", "borrowed"),
        ("projection", "atomic_frame"),
    ):
        imported = plan.model_copy(deep=True)
        binding = imported.nodes[role].candidate.binding
        binding.capabilities[key] = True if key == "fixed_count" else 1
        with pytest.raises(ValueError, match=f"{role}.*{key}"):
            _ = Plan.model_validate(imported.model_dump()).compatibility

    iterate = Inventory.__iter__

    def changed(source: Inventory) -> Iterator[Binding]:
        for row in iterate(source):
            if row.declaration.contract == "trades.fused":
                instruments = row.configuration["instruments"]
                assert isinstance(instruments, list) and isinstance(instruments[0], dict)
                instruments[0]["revision"] = True
            yield row

    with (
        patch.object(Inventory, "__iter__", changed),
        patch("workshop.builder.artifact._stage") as stage,
    ):
        with pytest.raises(ValueError, match="revision"):
            await resolve(spec, imported=plan.snapshot())
        with pytest.raises(ValueError, match="revision"):
            await build(plan)
        stage.assert_not_called()


@pytest.mark.asyncio
async def test_transport_and_probe_claims() -> None:
    base = selection("json", True, 1)
    original = await resolve(base)
    socket = original.nodes["socket"].candidate.binding
    frame = socket.configuration["max_frame_bytes"]
    message = socket.configuration["max_message_bytes"]
    assert isinstance(frame, int) and isinstance(message, int)
    limit = min(frame, message)
    exact = base.model_copy(update={"frame_bytes": limit})
    excessive = base.model_copy(update={"frame_bytes": limit + 1})
    admitted = await resolve(exact)
    pinned = await build(admitted)
    assert (await build(admitted)).reused
    with pytest.raises(ValueError, match="socket frame requirement"):
        await resolve(excessive)

    iterate = Inventory.__iter__

    def overstated(source: Inventory) -> Iterator[Binding]:
        for row in iterate(source):
            if row.declaration.contract == "websocket.transport":
                row.capabilities["single_frame_payload_limit"] = limit + 1
            yield row

    reason = "socket.*single_frame_payload_limit"
    with (
        patch.object(Inventory, "__iter__", overstated),
        patch("workshop.builder.artifact._stage") as stage,
    ):
        with pytest.raises(ValueError, match=reason):
            await resolve(excessive)
        with pytest.raises(ValueError, match=reason):
            await resolve(exact, imported=admitted.snapshot())
        with pytest.raises(ValueError, match=reason):
            await build(admitted)
        stage.assert_not_called()

    for role, section, field, value in (
        ("socket", "configuration", "max_message_bytes", frame - 1),
        ("socket", "capabilities", "single_frame_payload_limit", True),
        ("heartbeat", "capabilities", "application_probes", False),
    ):
        altered = admitted.model_copy(deep=True)
        binding = altered.nodes[role].candidate.binding
        getattr(binding, section)[field] = value
        with pytest.raises(ValueError, match=f"{role}.*{field}"):
            _ = Plan.model_validate(altered.model_dump()).compatibility
    assert (await build(admitted)).assessment == pinned.assessment
