"""Linked D13 requirements on the actual committed callback and its revocation."""

from unittest.mock import patch

import pytest

from workshop.builder import depth
from workshop.builder.artifact import build
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_depth import BASE, OBS
from workshop.builder.test_pair_choice import MIXED, request
from workshop.conformance.bybit_reset import fixture


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("spec", "expected"),
    [
        (OBS, ("observation",)),
        (BASE, ("best",)),
        (BASE.model_copy(update={"changes": True}), ("best", "effective_changes")),
        (BASE.model_copy(update={"analytics": "direct", "quote_scale": 2}), ("best", "direct")),
        (fixture("prefix"), ("best", "effective_changes", "prefix")),
    ],
)
async def test_consumer_links(spec: depth.Depth, expected: tuple[str, ...]) -> None:
    plan = await resolve(spec)
    report = plan.compatibility
    callback = [e for e in report.edges if e.consumer == "consumer"]
    assert [(e.kind, tuple(e.uses)) for e in callback] == [
        ("data", expected),
        ("lifecycle", expected),
    ]
    assert callback[0].uses == {
        use: condition
        for use, condition in (
            ("observation", "borrowed_observation"),
            ("best", "committed_book"),
            ("effective_changes", "incremental_update"),
            ("direct", "versioned_totals_with_coverage"),
            ("prefix", "versioned_totals_with_coverage"),
        )
        if use in expected
    }
    assert callback[1].uses == dict.fromkeys(expected, "revocation")
    assert '"uses"' not in plan.snapshot()
    assert report.book_slots == 2 * (spec.capacity or 0)


@pytest.mark.asyncio
async def test_paired_links() -> None:
    pair = MIXED.apply(request(1602).base)
    report = (await resolve(pair)).compatibility
    assert [(e.owner, e.provider, e.consumer, e.kind) for e in report.edges if e.uses] == [
        (i, f"{i}.session", f"{i}.consumer", kind)
        for i in range(2)
        for kind in ("data", "lifecycle")
    ]
    assert report.book_slots == 1602 and report.writer_threads == 1 and report.queue_lines == 4


@pytest.mark.asyncio
async def test_conflicting_session() -> None:
    base = fixture("prefix", 1)
    original = await resolve(base)
    await build(original)
    assert (await build(original)).reused
    rows = {
        role.removeprefix("0."): node.candidate.binding for role, node in original.nodes.items()
    }
    for section, key, value in (
        ("configuration", "analytics", "direct"),
        ("configuration", "weight", True),
        ("configuration", "policy", "BybitCross"),
        ("configuration", "request_weight", True),
        ("configuration", "quantity", {"scale": 3, "tick": None}),
        ("configuration", "quote_scale", 1),
        ("capabilities", "snapshot", False),
        ("capabilities", "analytics", "direct"),
        ("capabilities", "reconstruction", 1),
    ):
        changed = rows["session"].model_copy(deep=True)
        getattr(changed, section)[key] = value
        edited = original.model_copy(deep=True)
        getattr(edited.nodes["session"].candidate.binding, section)[key] = value
        with pytest.raises(ValueError, match=rf"session -> consumer.*{key}"):
            _ = Plan.model_validate(edited.model_dump()).compatibility
        with patch.object(depth, "_select", return_value={**rows, "session": changed}):
            with pytest.raises(ValueError, match=rf"session -> consumer.*{key}"):
                await resolve(base, imported=original.snapshot())
            with patch("workshop.builder.artifact._stage") as stage:
                with pytest.raises(ValueError, match=rf"session -> consumer.*{key}"):
                    await build(original)
                stage.assert_not_called()
