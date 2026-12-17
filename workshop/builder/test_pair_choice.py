"""Ordered OKX store choices against real bindings and generated owners."""

import json
import select
from unittest.mock import patch

import pytest

from workshop.builder import choice
from workshop.builder.artifact import Artifact, build
from workshop.builder.choice import BookRequest, PairRequest, StorePair, choose, construct
from workshop.builder.compatibility import Limits
from workshop.builder.depth import DepthPair
from workshop.builder.depth_peers import frame
from workshop.builder.generate_depth import emit_depth
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_choice import DENSE, STORES, TREE
from workshop.builder.verification import verify
from workshop.conformance.paired_cases import Session
from workshop.conformance.paired_depth import (
    WAIT,
    ack,
    arg,
    data,
    paired,
    process,
    run,
    writer_failure,
)

MIXED = StorePair(ordinary=DENSE, rpi=TREE)
SWAPPED = StorePair(ordinary=TREE, rpi=DENSE)
BOTH = StorePair(ordinary=DENSE, rpi=DENSE)


def request(slots: int, sockets: int = 2) -> PairRequest:
    return PairRequest(
        base=DepthPair(
            ordinary=paired("prefix").ordinary, limits=Limits(book_slots=slots, sockets=sockets)
        ),
        options=(MIXED, BOTH),
    )


@pytest.mark.asyncio
async def test_ordered_choice() -> None:
    q = request(1602)
    selected = await choose(q)
    assert selected.reason == "unique" and selected.selected == MIXED
    direct = DepthPair(ordinary=DENSE.single(q.base.ordinary), rpi_store=TREE, limits=q.base.limits)
    plan = await resolve(direct)
    assert selected.plan == plan
    assert isinstance(plan.specification, DepthPair)
    assert emit_depth(plan.specification) == emit_depth(direct)
    assert plan.compatibility.book_slots == 1602 and plan.compatibility.sockets == 2
    assert "books dense-bitmap 401 grid (900, 1300, 1) and books-rpi btree 400" in plan.dispatch
    assert {e.owner for e in plan.compatibility.edges} == {0, 1}
    pair = await construct(selected)
    pinned = await build(plan)
    assert pinned.reused and pinned.assessment == pair.assessment
    # The warm winner cannot excuse contradictory evidence on the rejected pair.
    winner, loser = (a.plan for a in selected.alternatives)
    assert winner == plan and loser.rejected
    altered = loser.model_copy(deep=True)
    altered.nodes["0.session"].candidate.binding.capabilities["extra"] = True
    inconsistent = Plan.model_validate(altered.model_dump())
    assert inconsistent.identity == loser.identity
    assert inconsistent.compatibility.rejected == loser.rejected
    with (
        patch.object(choice, "resolve", side_effect=[winner, inconsistent] * 2),
        patch.object(choice, "build") as construction,
    ):
        with pytest.raises(ValueError, match="Conflicting depth evidence"):
            await choose(q, imported=selected.snapshot())
        with pytest.raises(ValueError, match="Conflicting depth evidence"):
            await construct(selected)
        construction.assert_not_called()
    expected: dict[int, list[str]] = {}
    for i, member in enumerate(direct.members):
        single = await resolve(member)
        assert plan.nodes[f"{i}.session"] == single.nodes["session"]
        expected.update(run(await build(single), "single", members=(i,)))
    assert run(pair, "ordinary-first") == run(pair, "rpi-first") == expected
    for refused in (request(1601), request(1602, 1)):
        with pytest.raises(ValueError, match="incompatible"):
            await construct(await choose(refused))


def test_permissions() -> None:
    base = paired("prefix")
    uniform = StorePair(ordinary=TREE, rpi=TREE).apply(base)
    assert uniform == base and "rpi_store" not in uniform.model_dump()
    assert emit_depth(uniform) == emit_depth(base)
    with pytest.raises(ValueError, match="Uniform"):
        BookRequest(base=MIXED.apply(base), options=(TREE,))
    with pytest.raises(ValueError, match="Duplicate"):
        PairRequest(base=base, options=(MIXED, MIXED))
    with pytest.raises(ValueError, match="Preferences"):
        PairRequest(base=base, options=(MIXED,), preference=(SWAPPED,))
    with pytest.raises(ValueError, match="grid"):
        PairRequest(
            base=base,
            options=(StorePair(ordinary=TREE, rpi=DENSE.model_copy(update={"grid": None})),),
        )


@pytest.mark.asyncio
async def test_tie_and_verification() -> None:
    base = request(1602).base
    q = PairRequest(base=base, options=(MIXED, SWAPPED))
    assert (await choose(q)).reason == "ambiguous"
    result = await choose(q.model_copy(update={"preference": (SWAPPED,)}))
    assert result.selected == SWAPPED and result.reason == "preferred"
    assert len({a.plan.identity for a in result.alternatives}) == 2
    with patch("workshop.builder.verification.build") as construction:
        for reuse in (True, False):
            with pytest.raises(ValueError, match="prefix pair"):
                await verify(result, Session(), reuse=reuse)
        construction.assert_not_called()


@pytest.mark.asyncio
async def test_wrong_role_and_stale_loser() -> None:
    q = request(1602)
    result = await choose(q)
    assert result.plan is not None
    swapped = await resolve(SWAPPED.apply(q.base))
    with patch.object(choice, "resolve", return_value=swapped):
        with pytest.raises(ValueError, match="Unexpected depth specification"):
            await choose(q)
    changed = DENSE.model_copy(update={"grid": (901, 1301, 1)})
    for other in (
        SWAPPED,
        StorePair(ordinary=changed, rpi=TREE),
        StorePair(ordinary=STORES[2], rpi=TREE),
    ):
        edited = result.plan.model_dump()
        edited["specification"] = other.apply(q.base).model_dump()
        with pytest.raises(ValueError, match="mismatched"):
            _ = type(result.plan).model_validate(edited).compatibility
    loser = next(a for a in result.alternatives if a.option == BOTH)
    assert loser.plan.rejected
    altered = loser.plan.model_dump()
    altered["rejected"] = ("obsolete",)
    stale = loser.model_copy(update={"plan": type(loser.plan).model_validate(altered)})
    tampered = result.model_copy(
        update={"alternatives": tuple(stale if a is loser else a for a in result.alternatives)}
    )
    with pytest.raises(ValueError, match="Stale"):
        await construct(tampered)


def outside(i: int) -> bytes:
    return frame(
        json.dumps(
            {
                "arg": arg(i),
                "action": "update",
                "data": [
                    {
                        "asks": [],
                        "bids": [["10.01", "3", "0", "3"]],
                        "ts": "11",
                        "seqId": 11,
                        "prevSeqId": 10,
                    }
                ],
            }
        )
    )


def check_domain(pair: Artifact, dense: int) -> None:
    tree = 1 - dense
    with process(pair, (0, 1)) as (peers, child):
        for i in (tree, dense):
            peers[i].ws.sendall(ack(i) + data(i, 10, -1))
            peers[i].ping()
        # Fence the writer too. At most four lines can now be outstanding,
        # including both revocations, even if the writer is descheduled.
        assert child.stdout and select.select([child.stdout], [], [], WAIT)[0]
        peers[tree].ws.sendall(outside(tree))
        peers[tree].ping()
        peers[dense].ws.sendall(outside(dense))
        out, err = child.communicate(timeout=WAIT)
        assert child.returncode == 1
        assert f"stream {dense}: Integrity(Mutation(InvalidPrice))" in err.decode(), err
        first, second, update, *revoked = out.decode().splitlines()
        for line, owner in ((first, tree), (second, dense), (update, tree)):
            assert line.startswith(f"published StreamId {{ subscription: {owner},")
        assert "bid=Present(Level { price: 1001, quantity: 300," in update
        assert sorted(revoked) == [
            f"invalidated StreamId {{ subscription: {i}, generation: 1 }}" for i in range(2)
        ]


@pytest.mark.asyncio
@pytest.mark.parametrize("dense", [0, 1])
async def test_off_grid_by_owner(dense: int) -> None:
    grid = (DENSE, STORES[2])[dense].model_copy(update={"grid": (800, 1600, 2)})
    permission = (
        StorePair(ordinary=grid, rpi=TREE) if dense == 0 else StorePair(ordinary=TREE, rpi=grid)
    )
    pair = await build(await resolve(permission.apply(paired("prefix", limit=2048))))
    check_domain(pair, dense)
    writer_failure(pair, ("closed", "stalled")[dense])
