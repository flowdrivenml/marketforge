"""One real single-owner session and two distinct output contracts."""

import json

import pytest

from workshop.builder import choice
from workshop.builder.artifact import build
from workshop.builder.compile import sources
from workshop.builder.depth import DepthPair
from workshop.builder.placement import OutputRequest, construct, place
from workshop.builder.plan import resolve
from workshop.conformance.paired_depth import WAIT, ack, data, paired, process, run

BASE = paired("prefix").ordinary
BOOK = choice.BookRequest(base=BASE, options=(choice.Store(storage="btree", capacity=400),))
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


@pytest.mark.asyncio
async def test_output_equivalence() -> None:
    book = await choice.choose(BOOK)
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
    assert "src/diagnostics.rs" not in sources(BASE)
    queued = sources(writer.plan.specification)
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


@pytest.mark.asyncio
async def test_blocked_pipe() -> None:
    spec = BASE.model_copy(update={"placement": "writer", "frame_limit": 2000})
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
