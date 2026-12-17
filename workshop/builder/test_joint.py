"""Joint admission, discovery freshness and concrete single-book controls."""

from unittest.mock import AsyncMock

import pytest

from workshop.builder import joint
from workshop.builder.artifact import build
from workshop.builder.compatibility import Limits
from workshop.builder.compile import sources
from workshop.builder.depth import Depth
from workshop.builder.joint import JointRequest, Pair, choose, construct
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_choice import DENSE, TREE
from workshop.conformance.paired_depth import paired, run

BASE = paired("prefix").ordinary
INLINE = Pair(store=TREE, placement="inline")
BITMAP = Pair(store=DENSE, placement="inline")
WRITER = Pair(store=TREE, placement="writer")
UNSUPPORTED = Pair(store=DENSE, placement="writer")
BOTH = JointRequest(base=BASE, options=(INLINE, BITMAP))
NONWAITING = JointRequest(
    base=BASE,
    options=(BITMAP, WRITER, UNSUPPORTED),
    preference=(BITMAP,),
    nonwaiting=True,
    max_threads=1,
    max_lines=4,
)


@pytest.mark.asyncio
async def test_limits_and_preference() -> None:
    for slots, reason in ((799, "incompatible"), (800, "unique"), (802, "ambiguous")):
        base = BASE.model_copy(update={"limits": Limits(sockets=1, book_slots=slots)})
        decision = await choose(BOTH.model_copy(update={"base": base}))
        assert decision.reason == reason
        assert decision.selected == (INLINE if slots == 800 else None)
        reports = {a.option: a.evidence.compatibility for a in decision.alternatives}
        assert reports[INLINE].book_slots == 800 and reports[BITMAP].book_slots == 802
        for report in reports.values():
            assert report.sockets == 1
            assert bool(report.rejected) == (report.book_slots > slots)
    with pytest.raises(ValueError, match="ambiguous"):
        await construct(await choose(BOTH))
    preferred = BOTH.model_copy(update={"preference": (BITMAP, INLINE)})
    winner = await choose(preferred)
    assert winner.reason == "preferred" and winner.selected == BITMAP
    reordered = preferred.model_copy(update={"options": BOTH.options[::-1]})
    assert await choose(reordered, imported=winner.snapshot()) == winner
    with pytest.raises(ValueError, match="Stale"):
        await choose(
            preferred.model_copy(update={"preference": (BITMAP,)}), imported=winner.snapshot()
        )


@pytest.mark.asyncio
async def test_no_cross_combinations_or_unsupported_fallback() -> None:
    restricted = JointRequest(base=BASE, options=(INLINE, UNSUPPORTED), nonwaiting=True)
    decision = await choose(restricted)
    assert decision.reason == "incompatible" and decision.plan is None
    alternatives = {a.option: a for a in decision.alternatives}
    assert len(alternatives) == 2
    assert "wait" in alternatives[INLINE].rejected[0]
    dense = alternatives[UNSUPPORTED]
    assert "unsupported" in dense.rejected[0]
    assert dense.evidence == await resolve(DENSE.single(BASE))
    assert (dense.output.threads, dense.output.lines) == (1, 4)
    pinned = await choose(JointRequest(base=BASE, options=(UNSUPPORTED,)))
    assert pinned.plan is None
    zero = BASE.model_copy(update={"limits": Limits(sockets=0)})
    denied = await choose(NONWAITING.model_copy(update={"base": zero}))
    assert denied.plan is None
    assert all("sockets" in a.rejected[0] for a in denied.alternatives)
    proof = BASE.model_copy(update={"require_verified": ("D13.1",)})
    unverified = await choose(NONWAITING.model_copy(update={"base": proof}))
    assert unverified.plan is None
    assert all(any("session D13.1" in r for r in a.rejected) for a in unverified.alternatives)


@pytest.mark.parametrize(
    "bad",
    [
        {"options": ()},
        {"options": (BITMAP, BITMAP)},
        {"preference": (WRITER,)},
        {"preference": (INLINE, INLINE)},
        {"base": paired("prefix")},
        {"base": paired("direct").ordinary},
        {"base": BASE.model_copy(update={"placement": "writer"})},
        {"nonwaiting": 1},
        {"max_threads": True},
        {"max_lines": -1},
        {"options": (WRITER.model_copy(update={"placement": "other"}),)},
        *[
            {
                "options": (
                    UNSUPPORTED.model_copy(
                        update={"store": DENSE.model_copy(update={"grid": grid})}
                    ),
                )
            }
            for grid in (None, (901, 1301, 2), (900, 1299, 1), (900, 1300, True))
        ],
    ],
)
@pytest.mark.asyncio
async def test_invalid_requests(bad: dict[str, object]) -> None:
    with pytest.raises(ValueError):
        await choose(BOTH.model_copy(update=bad))


@pytest.mark.asyncio
async def test_discovery_and_losing_evidence(monkeypatch: pytest.MonkeyPatch) -> None:
    request = BOTH.model_copy(update={"preference": (INLINE,)})
    decision = await choose(request)
    first, second = (a.evidence for a in decision.alternatives)
    assert decision.selected == INLINE
    for failure in (
        ValueError("interrupted"),
        first,
        second.model_copy(update={"inputs": second.inputs.model_copy(update={"lock": "drift"})}),
    ):
        monkeypatch.setattr(joint, "resolve", AsyncMock(side_effect=[first, failure]))
        with pytest.raises(ValueError, match="interrupted|inputs changed|Unexpected depth"):
            await construct(decision)
    for role, message in (("socket", "Conflicting"), ("session", "Stale")):
        changed = second.model_copy(deep=True)
        changed.nodes[role].requirements.clear()
        losing = Plan.model_validate(changed.model_dump())
        assert losing.snapshot() != second.snapshot()
        monkeypatch.setattr(joint, "resolve", AsyncMock(side_effect=[first, losing]))
        with pytest.raises(ValueError, match=message):
            await construct(decision)
    second.nodes["session"].requirements.clear()
    with pytest.raises(ValueError, match="modified"):
        await construct(decision)


@pytest.mark.parametrize("option", [INLINE, BITMAP, WRITER])
@pytest.mark.asyncio
async def test_direct_equivalence_and_cache(option: Pair) -> None:
    request = NONWAITING if option == WRITER else BOTH.model_copy(update={"preference": (option,)})
    decision = await choose(request)
    assert decision.selected == option and decision.plan is not None
    spec = BASE.model_copy(
        update={
            "storage": option.store.storage,
            "capacity": option.store.capacity,
            "grid": option.store.grid,
            "placement": option.placement,
        }
    )
    explicit = await resolve(spec)
    assert decision.plan == explicit
    assert isinstance(decision.plan.specification, Depth)
    assert sources(decision.plan.specification) == sources(spec)
    direct = await build(explicit)
    selected = await construct(decision)
    assert selected.reused and selected.assessment == direct.assessment
    assert run(selected, "single", members=(0,)) == run(direct, "single", members=(0,))
    if option == WRITER:
        assert decision.reason == "unique"
        for update in ({"max_threads": 0}, {"max_lines": 3}):
            denied = await choose(request.model_copy(update=update))
            assert all(a.rejected for a in denied.alternatives)
            with pytest.raises(ValueError, match="incompatible"):
                await construct(denied)
