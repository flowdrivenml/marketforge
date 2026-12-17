"""Joint admission, discovery freshness and concrete single-book controls."""

from unittest.mock import AsyncMock, patch

import pytest

from workshop.builder import joint
from workshop.builder.artifact import build
from workshop.builder.choice import Store
from workshop.builder.compatibility import Limits
from workshop.builder.compile import sources
from workshop.builder.depth import Depth
from workshop.builder.joint import JointRequest, Pair, choose, construct
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_choice import DENSE, TREE
from workshop.conformance.paired_depth import Trace, paired, run

BASE = paired("prefix").ordinary
INLINE = Pair(store=TREE, placement="inline")
BITMAP = Pair(store=DENSE, placement="inline")
WRITER = Pair(store=TREE, placement="writer")
DENSE_WRITER = Pair(store=DENSE, placement="writer")
UNSUPPORTED = Pair(store=Store(storage="vec-binary", capacity=400), placement="writer")
BOTH = JointRequest(base=BASE, options=(INLINE, BITMAP))
NONWAITING = JointRequest(
    base=BASE,
    options=(BITMAP, WRITER, UNSUPPORTED),
    preference=(BITMAP,),
    nonwaiting=True,
    max_threads=1,
    max_lines=4,
)


@pytest.mark.parametrize("tree,bitmap", [(INLINE, BITMAP), (WRITER, DENSE_WRITER)])
@pytest.mark.asyncio
async def test_limits_and_preference(tree: Pair, bitmap: Pair) -> None:
    request = JointRequest(
        base=BASE.model_copy(update={"limits": Limits(book_slots=802)}), options=(tree, bitmap)
    )
    for slots, reason in ((799, "incompatible"), (800, "unique"), (802, "ambiguous")):
        base = BASE.model_copy(update={"limits": Limits(sockets=1, book_slots=slots)})
        decision = await choose(request.model_copy(update={"base": base}))
        assert decision.reason == reason
        assert decision.selected == (tree if slots == 800 else None)
        reports = {a.option: a.evidence.compatibility for a in decision.alternatives}
        assert reports[tree].book_slots == 800 and reports[bitmap].book_slots == 802
        for report in reports.values():
            assert report.sockets == 1
            assert bool(report.rejected) == (report.book_slots > slots)
    with pytest.raises(ValueError, match="ambiguous"):
        await construct(await choose(request))
    preferred = request.model_copy(update={"preference": (bitmap, tree)})
    winner = await choose(preferred)
    assert winner.reason == "preferred" and winner.selected == bitmap
    reordered = preferred.model_copy(update={"options": request.options[::-1]})
    assert await choose(reordered, imported=winner.snapshot()) == winner
    with pytest.raises(ValueError, match="Stale"):
        await choose(
            preferred.model_copy(update={"preference": (bitmap,)}), imported=winner.snapshot()
        )


@pytest.mark.asyncio
async def test_no_cross_combinations_or_unsupported_fallback() -> None:
    restricted = JointRequest(base=BASE, options=(INLINE, UNSUPPORTED), nonwaiting=True)
    decision = await choose(restricted)
    assert decision.reason == "incompatible" and decision.plan is None
    alternatives = {a.option: a for a in decision.alternatives}
    assert len(alternatives) == 2
    assert "wait" in alternatives[INLINE].rejected[0]
    vector = alternatives[UNSUPPORTED]
    assert "unsupported" in vector.rejected[0]
    assert vector.evidence == await resolve(UNSUPPORTED.store.single(BASE))
    assert (vector.output.threads, vector.output.lines) == (1, 4)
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
        {"objective": ("latency",)},
        {"objective": ("book_slots", "book_slots")},
        {"max_lines": -1},
        {"options": (WRITER.model_copy(update={"placement": "other"}),)},
        *[
            {
                "options": (
                    DENSE_WRITER.model_copy(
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


@pytest.mark.asyncio
async def test_obsolete_writer_refusal() -> None:
    request = JointRequest(base=BASE, options=(WRITER, DENSE_WRITER))
    # Reproduce the earlier BTree-only admission policy on the same inputs.
    with patch.object(Depth, "supports_writer", property(lambda spec: spec.storage == "btree")):
        previous = await choose(request)
        assert previous.selected == WRITER
    with pytest.raises(ValueError, match="Stale"):
        await construct(previous)


@pytest.mark.asyncio
async def test_resource_objective() -> None:
    plain = JointRequest(base=BASE, options=(BITMAP, WRITER, UNSUPPORTED), preference=(BITMAP,))
    legacy = await choose(plain)
    assert '"objective"' not in legacy.snapshot()
    request = plain.model_copy(update={"objective": ("book_slots", "writer_threads")})
    opposite = request.model_copy(update={"objective": ("queue_lines", "book_slots")})
    traces: list[Trace] = []
    for query, winner in ((request, WRITER), (opposite, BITMAP)):
        decision = await choose(query)
        assert decision.selected == winner and decision.reason == "objective"
        assert decision.snapshot() != legacy.snapshot()
        direct = await build(
            await resolve(
                winner.store.single(BASE).model_copy(update={"placement": winner.placement})
            )
        )
        artifact = await construct(decision)
        assert artifact.reused and artifact.assessment == direct.assessment
        traces.append(run(artifact, "single", members=(0,)))
    assert traces[0] == traces[1]
    with pytest.raises(ValueError, match="Stale"):
        await choose(opposite, imported=(await choose(request)).snapshot())
    for change, selected in (
        ({"nonwaiting": True}, WRITER),
        ({"max_threads": 0}, BITMAP),
        ({"base": BASE.model_copy(update={"limits": Limits(book_slots=799)})}, None),
        ({"base": BASE.model_copy(update={"require_verified": ("D13.1",)})}, None),
    ):
        assert (await choose(request.model_copy(update=change))).selected == selected


@pytest.mark.asyncio
async def test_resource_ties() -> None:
    request = JointRequest(base=BASE, options=(BITMAP, INLINE, WRITER), objective=("queue_lines",))
    assert (await choose(request)).reason == "ambiguous"
    decision = await choose(request.model_copy(update={"preference": (WRITER, INLINE)}))
    assert decision.selected == INLINE and decision.reason == "preferred"


@pytest.mark.asyncio
async def test_objective_freshness() -> None:
    q = JointRequest(base=BASE, options=(BITMAP, WRITER), objective=("book_slots",))
    decision = await choose(q)
    assert decision.selected == WRITER
    assert decision.plan
    same = q.model_copy(update={"objective": ("book_slots", "writer_threads")})
    assert (await choose(same)).plan == decision.plan
    with pytest.raises(ValueError, match="Stale"):
        await choose(same, imported=decision.snapshot())

    plans: list[Plan] = []
    for option in decision.alternatives:
        plan = option.evidence.model_copy(deep=True)
        if option.option == BITMAP:
            finding = plan.nodes["session"].requirements["D13.1"]
            plan.nodes["session"].requirements["D13.1"] = finding.model_copy(
                update={"reason": "new diagnostic evidence"}
            )
        plans.append(Plan.model_validate(plan.model_dump()))
    with (
        patch.object(joint, "resolve", AsyncMock(side_effect=plans)),
        patch.object(joint, "build") as build_spy,
        pytest.raises(ValueError, match="Stale"),
    ):
        await construct(decision)
    build_spy.assert_not_called()
