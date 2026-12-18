"""One real single-owner session and two distinct output contracts."""

import json
import time
from unittest.mock import patch

import pytest

from workshop.builder import choice, joint
from workshop.builder import placement as staged_placement
from workshop.builder.artifact import build
from workshop.builder.compatibility import Limits
from workshop.builder.compile import sources
from workshop.builder.depth import DepthPair
from workshop.builder.depth_peers import frame
from workshop.builder.placement import OutputRequest, construct, place
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_choice import DENSE, TREE
from workshop.conformance.bybit_reset import fixture
from workshop.conformance.paired_depth import (
    WAIT,
    ack,
    arg,
    check_publication,
    data,
    paired,
    process,
    run,
)

BASE = paired("prefix").ordinary
LINEAR = choice.Store(storage="dense-linear", capacity=401, grid=DENSE.grid)
BOOK = choice.BookRequest(base=BASE, options=(TREE,))
BOTH = OutputRequest(options=("inline", "writer"))


@pytest.mark.asyncio
async def test_budget_and_freshness() -> None:
    book = await choice.choose(BOOK)
    tie = await place(book, BOTH)
    assert tie.reason == "ambiguous" and tie.plan is None
    with pytest.raises(ValueError, match="ambiguous"):
        await construct(tie)
    preferred = await place(book, BOTH.model_copy(update={"preference": ("writer", "inline")}))
    assert preferred.selected == "writer" and preferred.reason == "preferred"
    zero = await place(book, BOTH.model_copy(update={"max_threads": 0, "max_lines": 0}))
    assert zero.selected == "inline" and zero.plan == book.plan
    assert [(a.threads, a.lines, len(a.rejected)) for a in zero.alternatives] == [
        (0, 0, 0),
        (1, 4, 2),
    ]
    impossible = await place(book, BOTH.model_copy(update={"nonwaiting": True, "max_lines": 3}))
    assert impossible.reason == "incompatible" and all(a.rejected for a in impossible.alternatives)
    assert (
        await place(
            book, BOTH.model_copy(update={"options": ("writer", "inline")}), imported=tie.snapshot()
        )
    ) == tie
    with pytest.raises(ValueError, match="Stale output"):
        await construct(preferred.model_copy(update={"request": BOTH}))
    with pytest.raises(ValueError, match="Stale book"):
        await place(book.model_copy(update={"selected": None}), BOTH)
    for change in (
        {"max_lines": True},
        {"options": ("inline", "inline")},
        {"preference": ("writer", "writer")},
        {"max_threads": -1},
    ):
        with pytest.raises(ValueError):
            await place(book, BOTH.model_copy(update=change))


@pytest.mark.asyncio
async def test_scope() -> None:
    direct = paired("direct").ordinary
    with pytest.raises(ValueError, match="ordinary single"):
        await place(await choice.choose(BOOK.model_copy(update={"base": direct})), BOTH)
    with pytest.raises(ValueError, match="prefix fixture"):
        await resolve(direct.model_copy(update={"placement": "writer"}))
    with pytest.raises(ValueError, match="override"):
        DepthPair(ordinary=BASE.model_copy(update={"placement": "writer"}))


@pytest.mark.parametrize("store", [TREE, DENSE, LINEAR])
@pytest.mark.asyncio
async def test_output_equivalence(store: choice.Store) -> None:
    book = await choice.choose(choice.BookRequest(base=BASE, options=(store,)))
    request = OutputRequest(options=BOTH.options, nonwaiting=True, max_threads=1, max_lines=4)
    selected = await place(book, request)
    assert selected.selected == "writer" and selected.reason == "unique"
    inline = await construct(await place(book, OutputRequest(options=("inline",))))
    writer = await construct(selected)
    assert inline.plan == book.plan
    assert writer.plan.identity != inline.plan.identity and writer.build != inline.build
    assert writer.plan.nodes == inline.plan.nodes
    assert "placement" not in json.loads(inline.assessment.read_bytes())["plan"]["specification"]
    assert (
        json.loads(writer.assessment.read_bytes())["plan"]["specification"]["placement"] == "writer"
    )
    assert (await construct(selected)).reused and (await choice.construct(book)).reused
    direct = store.single(BASE).model_copy(update={"placement": "writer"})
    direct_plan = await resolve(direct)
    assert writer.plan == direct_plan
    explicit = await build(direct_plan)
    assert explicit.reused and explicit.assessment == writer.assessment
    with pytest.raises(ValueError, match="override"):
        DepthPair(ordinary=direct)
    assert "src/diagnostics.rs" not in sources(store.single(BASE))
    option = joint.Pair(store=store, placement="writer")
    only = joint.JointRequest(base=BASE, options=(option,), nonwaiting=True)
    decision = await joint.choose(only)
    assert decision.plan == writer.plan
    combined = await joint.construct(decision)
    assert combined.reused and combined.assessment == writer.assessment
    if store.grid:
        tight = BASE.model_copy(update={"limits": Limits(book_slots=801)})
        for change in ({"base": tight}, {"max_threads": 0}, {"max_lines": 3}):
            refused = await joint.choose(only.model_copy(update=change))
            with pytest.raises(ValueError, match="incompatible"):
                await joint.construct(refused)
    queued = sources(writer.plan.specification)
    assert queued == sources(direct)
    assert "src/diagnostics.rs" in queued
    assert b"try_send" in queued["src/main.rs"] and b"books-rpi" not in queued["src/main.rs"]
    assert run(inline, "single", members=(0,)) == run(writer, "single", members=(0,))
    with process(writer, (0,), pipe="closed") as (peers, child):
        peers[0].ws.sendall(ack(0) + data(0, 10, -1))
        # No final frame. The writer failure must interrupt the pending session.
        assert child.wait(timeout=WAIT) == 1 and child.stderr
        assert b"BrokenPipe" in child.stderr.read()
    denied = await place(book, request.model_copy(update={"max_threads": 0}))
    with pytest.raises(ValueError, match="incompatible"):
        await construct(denied)


@pytest.mark.parametrize("store", [TREE, DENSE, LINEAR])
@pytest.mark.asyncio
async def test_blocked_pipe(store: choice.Store) -> None:
    spec = store.single(BASE).model_copy(update={"placement": "writer", "frame_limit": 2000})
    artifact = await build(await resolve(spec))
    with process(artifact, (0,)) as (peers, child):
        peers[0].ws.sendall(ack(0) + data(0, 10, -1))
        try:
            for seq in range(11, 1024):
                peers[0].ws.sendall(data(0, seq, seq - 1))
        except (BrokenPipeError, ConnectionResetError):
            pass
        assert child.wait(timeout=WAIT) == 1 and child.stderr
        assert b"stream 0: Backpressure" in child.stderr.read()


@pytest.mark.parametrize("store", [DENSE, LINEAR])
@pytest.mark.asyncio
async def test_off_grid_revokes(store: choice.Store) -> None:
    # The better bid is representable at scale two but falls between slots.
    base = store.model_copy(update={"grid": (800, 1600, 2)}).single(BASE)
    update = frame(
        json.dumps(
            {
                "arg": arg(0),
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
    for placement in ("inline", "writer"):
        spec = base.model_copy(update={"placement": placement})
        artifact = await build(await resolve(spec))
        start = time.time_ns()
        with process(artifact, (0,)) as (peers, child):
            peers[0].ws.sendall(ack(0) + data(0, 10, -1) + update)
            output, error = child.communicate(timeout=WAIT)
            assert child.returncode == 1 and b"Integrity(Mutation(InvalidPrice))" in error, error
            published, invalidated = output.decode().splitlines()
            check_publication(published, 0, 1, True, start)
            assert invalidated == "invalidated StreamId { subscription: 0, generation: 1 }"


@pytest.mark.asyncio
async def test_writer_limits_and_cache() -> None:
    direct = BASE.model_copy(update={"placement": "writer"})
    first = await build(await resolve(direct))
    bounded = direct.model_copy(update={"limits": Limits(writer_threads=2, queue_lines=5)})
    second = await build(await resolve(bounded))
    assert second.reused and first.build == second.build
    assert first.plan.identity != second.plan.identity and first.assessment != second.assessment
    refused = direct.model_copy(update={"limits": Limits(writer_threads=0)})
    with pytest.raises(ValueError, match="Imported"):
        await resolve(refused, imported=second.plan.snapshot())
    with pytest.raises(ValueError, match="aggregate writer_threads"):
        await build(await resolve(refused))


@pytest.mark.asyncio
@pytest.mark.parametrize(("queue_lines", "max_lines"), [(3, 4), (4, 3)])
async def test_stricter_output_limit(queue_lines: int, max_lines: int) -> None:
    base = BASE.model_copy(update={"limits": Limits(queue_lines=queue_lines)})
    book = await choice.choose(choice.BookRequest(base=base, options=(TREE,)))
    options = tuple(joint.Pair(store=TREE, placement=p) for p in BOTH.options)
    for nonwaiting in (False, True):
        request = OutputRequest(
            options=BOTH.options, preference=("writer",), max_lines=max_lines, nonwaiting=nonwaiting
        )
        staged = await place(book, request)
        combined = await joint.choose(
            joint.JointRequest(
                base=base,
                options=options,
                preference=(options[1],),
                max_lines=max_lines,
                nonwaiting=nonwaiting,
            )
        )
        assert staged.selected == (None if nonwaiting else "inline")
        assert combined.selected == (None if nonwaiting else options[0])
        assert staged.plan == combined.plan
        assert next(a.rejected for a in staged.alternatives if a.placement == "writer")
        assert next(a.rejected for a in combined.alternatives if a.option == options[1])
    assert (await place(book, OutputRequest(options=("writer",), max_lines=max_lines))).plan is None


@pytest.mark.asyncio
@pytest.mark.parametrize("store", [TREE, choice.Store(storage="vec-binary", capacity=400)])
async def test_all_writer_refusals(store: choice.Store) -> None:
    base = BASE.model_copy(update={"limits": Limits(writer_threads=0, queue_lines=3)})
    book = await choice.choose(choice.BookRequest(base=base, options=(store,)))
    request = OutputRequest(options=("writer",), max_threads=0, max_lines=2)
    staged = await place(book, request)
    pair = joint.Pair(store=store, placement="writer")
    combined = await joint.choose(
        joint.JointRequest(base=base, options=(pair,), max_threads=0, max_lines=2)
    )
    expected = {
        "aggregate writer_threads: 1 exceeds 0",
        "aggregate queue_lines: 4 exceeds 3",
        "request max_threads: 1 exceeds 0",
        "request max_lines: 4 exceeds 2",
    }
    if store.storage == "vec-binary":
        expected.add("writer unsupported for this store")
    assert staged.plan is combined.plan is None
    for reasons in (combined.alternatives[0].rejected, staged.alternatives[0].rejected):
        assert len(reasons) == len(expected) and set(reasons) == expected


@pytest.mark.asyncio
async def test_inline_only_store() -> None:
    store = choice.Store(storage="vec-binary", capacity=400)
    book = await choice.choose(choice.BookRequest(base=BASE, options=(store,)))
    permitted = OutputRequest(options=BOTH.options, preference=("writer",))
    decision = await place(book, permitted)
    assert decision.selected == "inline" and decision.reason == "unique"
    _, writer = decision.alternatives
    assert (writer.threads, writer.lines, writer.rejected) == (
        1,
        4,
        ("writer unsupported for this store",),
    )
    for req in (
        OutputRequest(options=("writer",)),
        permitted.model_copy(update={"nonwaiting": True}),
    ):
        assert (await place(book, req)).reason == "incompatible"
    staged = await construct(decision)
    direct = await build(await resolve(store.single(BASE)))
    both = await joint.choose(
        joint.JointRequest(
            base=BASE, options=tuple(joint.Pair(store=store, placement=p) for p in BOTH.options)
        )
    )
    assert (await joint.construct(both)).assessment == staged.assessment == direct.assessment


@pytest.mark.asyncio
async def test_recovery_writer_evidence() -> None:
    base = fixture("prefix").model_copy(
        update={"limits": Limits(book_slots=20000, writer_threads=1, queue_lines=4)}
    )
    tree = choice.Store(storage="btree", capacity=10000)
    book = await choice.choose(choice.BookRequest(base=base, options=(tree,)))
    request = OutputRequest(options=BOTH.options, nonwaiting=True, max_threads=1, max_lines=4)
    writer = await place(book, request)
    assert writer.selected == "writer" and writer.plan is not None
    warmed = await construct(writer)
    assert (
        warmed.assessment
        == (await build(await resolve(base.model_copy(update={"placement": "writer"})))).assessment
    )
    assert (await place(book, request.model_copy(update={"max_lines": 3}))).selected is None
    tight = base.model_copy(update={"limits": Limits(queue_lines=3)})
    limited = await choice.choose(choice.BookRequest(base=tight, options=(tree,)))
    assert (await place(limited, request)).selected is None
    changed = writer.plan.model_copy(deep=True)
    config = changed.nodes["session"].candidate.binding.configuration
    assert config["request_weight"] == 1
    config["request_weight"] = True
    inconsistent = Plan.model_validate(changed.model_dump())
    for bad in (book.plan, inconsistent, writer.plan.model_copy(update={"status": "incompatible"})):
        with (
            patch.object(staged_placement, "resolve", return_value=bad),
            patch.object(staged_placement, "build") as cached,
        ):
            with pytest.raises(ValueError, match="Book evidence changed"):
                await place(book, request)
            with pytest.raises(ValueError, match="Book evidence changed"):
                await construct(writer)
            cached.assert_not_called()
