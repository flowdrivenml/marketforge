"""Finite choices against real depth exports and loopback controls."""

from unittest.mock import AsyncMock, patch

import pytest

from workshop.builder import choice
from workshop.builder.choice import BookRequest, Store, choose, construct
from workshop.builder.compatibility import Limits
from workshop.builder.depth import DepthPair
from workshop.builder.generate_depth import emit_depth
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_depth_pair import Mode, paired, run

TREE = Store(storage="btree", capacity=400)
DENSE = Store(storage="dense-bitmap", capacity=401, grid=(900, 1300, 1))
STORES = (
    TREE,
    DENSE,
    Store(storage="dense-linear", capacity=401, grid=DENSE.grid),
    Store(storage="vec-binary", capacity=400),
    Store(storage="vec-linear", capacity=400),
)


def request(slots: int, mode: Mode = "prefix") -> BookRequest:
    pair = DepthPair(ordinary=paired(mode).ordinary, limits=Limits(book_slots=slots))
    return BookRequest(base=pair, options=(TREE, DENSE))


@pytest.mark.asyncio
async def test_permutation_and_preference() -> None:
    q = BookRequest(base=paired("direct").ordinary, options=STORES)
    ambiguous = await choose(q)
    assert ambiguous.reason == "ambiguous" and ambiguous.plan is None
    assert len(ambiguous.alternatives) == 5 and all(
        not a.plan.rejected for a in ambiguous.alternatives
    )
    assert (
        await choose(q.model_copy(update={"options": STORES[::-1]}), imported=ambiguous.snapshot())
    ) == ambiguous
    with pytest.raises(ValueError, match="ambiguous"):
        await construct(ambiguous)
    assert (await choose(q.model_copy(update={"preference": (DENSE, TREE)}))).selected == DENSE
    assert (await choose(q.model_copy(update={"preference": (TREE, DENSE)}))).selected == TREE


@pytest.mark.asyncio
async def test_pruning_and_proof() -> None:
    q = request(1600)
    selected = await choose(q.model_copy(update={"preference": (DENSE,)}))
    assert selected.reason == "unique" and selected.selected == TREE
    assert [a.plan.rejected for a in selected.alternatives if a.option == DENSE] == [
        ("aggregate book_slots: 1604 exceeds 1600",)
    ]
    pinned = await choose(q.model_copy(update={"options": (DENSE,)}))
    assert pinned.reason == "incompatible"
    assert (await choose(request(1599))).plan is None
    assert (await choose(request(1604))).reason == "ambiguous"
    proof = paired("prefix").ordinary.model_copy(update={"require_verified": ("D13.1",)})
    rejected = await choose(BookRequest(base=DepthPair(ordinary=proof), options=(TREE, DENSE)))
    assert rejected.plan is None
    for option in rejected.alternatives:
        assert all(any(f"{i}.session D13.1" in r for r in option.plan.rejected) for i in range(2))


@pytest.mark.parametrize(
    "bad",
    [
        {"options": ()},
        {"options": (TREE, TREE)},
        {"preference": (STORES[-1],)},
        {"options": (DENSE.model_copy(update={"grid": None}),)},
        {"options": (DENSE.model_copy(update={"grid": (901, 1301, 2)}),)},
        {"options": (TREE.model_copy(update={"capacity": 399}),)},
        {"options": (TREE.model_copy(update={"capacity": True}),)},
    ],
)
@pytest.mark.asyncio
async def test_invalid_requests(bad: dict[str, object]) -> None:
    with pytest.raises(ValueError):
        await choose(request(1600).model_copy(update=bad))


@pytest.mark.asyncio
async def test_freshness(monkeypatch: pytest.MonkeyPatch) -> None:
    q = request(1600)
    choice1 = await choose(q)
    with pytest.raises(ValueError, match="Stale"):
        await choose(request(1601), imported=choice1.snapshot())
    a, b = (item.plan for item in choice1.alternatives)
    drift = b.inputs.model_copy(update={"lock": "changed"})
    for error in (ValueError("inconsistent export"), b.model_copy(update={"inputs": drift})):
        monkeypatch.setattr(choice, "resolve", AsyncMock(side_effect=[a, error]))
        with pytest.raises(ValueError, match="export|changed"):
            await choose(q)
    # A change in the rejected option alone must expire the whole decision.
    assert b.rejected
    losing = Plan.model_validate({**b.model_dump(), "rejected": ("changed",)})
    monkeypatch.setattr(choice, "resolve", AsyncMock(side_effect=[a, losing]))
    with pytest.raises(ValueError, match="Stale"):
        await construct(choice1)


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "q",
    [BookRequest(base=paired("direct").ordinary, options=(TREE, DENSE)), request(1600)],
    ids=("single", "homogeneous"),
)
async def test_conflicting_reports(q: BookRequest) -> None:
    result = await choose(q)
    plans = [a.plan for a in result.alternatives]
    assert plans[0].inputs == plans[1].inputs
    assert plans[0].nodes["0.feed"] == plans[1].nodes["0.feed"]
    with patch.object(choice, "resolve", return_value=plans[1]):
        with pytest.raises(ValueError, match="Unexpected depth specification"):
            await choose(q)
    for index, original in enumerate(plans):
        changed = original.model_copy(deep=True)
        feed = changed.nodes["0.feed"]
        if index == 0:
            feed.candidate.binding.capabilities["extra"] = True
        else:
            key, finding = next(iter(feed.requirements.items()))
            feed.requirements[key] = finding.model_copy(update={"reason": "other observation"})
        inconsistent = Plan.model_validate(changed.model_dump())
        assert inconsistent.identity == original.identity
        assert inconsistent.compatibility.rejected == original.rejected
        alternatives = plans.copy()
        alternatives[index] = inconsistent
        with (
            patch.object(choice, "resolve", side_effect=alternatives),
            patch.object(choice, "select") as ranking,
        ):
            with pytest.raises(ValueError, match="Conflicting depth evidence"):
                await choose(q)
            ranking.assert_not_called()


@pytest.mark.parametrize("mode", ["prefix", "direct"])
@pytest.mark.asyncio
async def test_construct(mode: Mode) -> None:
    q = request(1600, mode)
    selected = await choose(q)
    explicit = await resolve(q.base)
    assert selected.plan is not None and selected.plan == explicit
    assert isinstance(selected.plan.specification, DepthPair)
    assert emit_depth(selected.plan.specification) == emit_depth(q.base)
    built = await construct(selected)
    assert built.plan.identity == explicit.identity
    assert {e.owner for e in built.plan.compatibility.edges} == {0, 1}
    assert run(built, "ordinary-first") == run(built, "rpi-first")
    run(built, "gap")
