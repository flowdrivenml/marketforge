"""A resource-refused RPI store still has to support its session's control frames."""

from unittest.mock import patch

import pytest

from workshop.builder import choice, depth, plan
from workshop.builder.artifact import build
from workshop.builder.inputs import Inputs
from workshop.builder.plan import resolve
from workshop.builder.test_pair_choice import BOTH, MIXED, request
from workshop.registry.catalog import Binding


@pytest.mark.asyncio
async def test_losing_depth_control() -> None:
    query = request(1602)
    decision = await choice.choose(query)
    assert decision.selected == MIXED and decision.plan is not None
    loser = next(a.plan for a in decision.alternatives if a.option == BOTH)
    assert loser.rejected and isinstance(loser.specification, depth.DepthPair)
    losing_member = loser.specification.members[1]
    assert isinstance(decision.plan.specification, depth.DepthPair)
    assert losing_member != decision.plan.specification.members[1]

    pinned = await build(decision.plan)
    normal = await choice.construct(decision)
    assert normal.reused and normal.assessment == pinned.assessment
    assert (
        await choice.choose(query, imported=decision.snapshot())
    ).snapshot() == decision.snapshot()

    def crossed(
        spec: depth.Depth | depth.DepthPair,
    ) -> tuple[Inputs, dict[str, Binding]]:
        inputs, rows = depth.inspect_depth(spec)
        if spec == loser.specification:
            feed = rows["1.feed"].model_copy(deep=True)
            feed.capabilities["control"] = {"format": "binary"}
            rows["1.feed"] = feed
        return inputs, rows

    with (
        patch.object(plan, "inspect_depth", crossed),
        patch.object(choice, "build") as publish,
    ):
        for imported in (None, loser.snapshot()):
            with pytest.raises(ValueError, match=r"1\.feed.*1\.session.*control"):
                await resolve(loser.specification, imported=imported)
        for imported in (None, decision.snapshot()):
            with pytest.raises(ValueError, match=r"1\.feed.*1\.session.*control"):
                await choice.choose(query, imported=imported)
        with pytest.raises(ValueError, match=r"1\.feed.*1\.session.*control"):
            await choice.construct(decision)
        publish.assert_not_called()
