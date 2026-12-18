"""Fixed composition admission against actual C04 and D13 exports."""

import asyncio
from pathlib import Path

import pytest

from workshop.builder.artifact import build
from workshop.builder.depth import Depth, DepthPair, Store
from workshop.builder.generate import emit
from workshop.builder.generate_depth import emit_depth
from workshop.builder.plan import Limits, Plan, Trades, resolve
from workshop.builder.test_allocation import PAIR, TRIO
from workshop.builder.test_depth import BRIDGE, OBS
from workshop.builder.test_depth_resolution import PAIR as DENSE
from workshop.conformance.paired_depth import paired

BOOK = DENSE.ordinary.model_copy(update={"grid": None, "capacity": 400, "storage": "btree"})
BOOKS = DepthPair(ordinary=BOOK)
SHARED = PAIR.model_copy(update={"allocation": "one_connection"})
SBE = TRIO.model_copy(update={"encoding": "sbe"})


@pytest.mark.asyncio
@pytest.mark.parametrize("spec", [SBE, BOOK, BOOKS, BRIDGE])
async def test_proof_refusal_roundtrip(spec: Trades | Depth | DepthPair) -> None:
    initial = await resolve(spec)
    requirements = tuple(dict.fromkeys(r for n in initial.nodes.values() for r in n.requirements))
    mandatory = {"require_verified": requirements}
    if isinstance(spec, DepthPair):
        spec = spec.model_copy(update={"ordinary": spec.ordinary.model_copy(update=mandatory)})
    else:
        spec = spec.model_copy(update=mandatory)
    rejected = await resolve(spec)
    expected = [
        (role, requirement)
        for role, node in initial.nodes.items()
        for requirement in node.candidate.binding.declaration.requirements
    ]
    assert len(expected) > 2
    assert [r.split(":")[0] for r in rejected.rejected] == [f"{k} {r}" for k, r in expected]
    restored = Plan.model_validate_json(rejected.snapshot())
    assert restored.compatibility.rejected == rejected.rejected
    assert restored.compatibility.table() == rejected.compatibility.table()


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("spec", "sockets", "slots"),
    [
        (SHARED, 1, 0),
        (PAIR, 2, 0),
        (SBE, 2, 0),
        (OBS, 1, 0),
        (BRIDGE, 1, 100),
        (BOOK, 1, 800),
        (BOOKS, 2, 1600),
        (DENSE, 2, 1604),
    ],
)
async def test_resources(spec: Trades | Depth | DepthPair, sockets: int, slots: int) -> None:
    plain = await resolve(spec)
    assert '"limits":' not in plain.snapshot()
    limits = Limits(sockets=sockets, book_slots=slots)
    exact = spec.model_copy(update={"limits": limits})
    result = await resolve(exact)
    assert result.status == "experimental" and result.identity != plain.identity
    assert plain.nodes == result.nodes
    report = result.compatibility
    assert (report.sockets, report.book_slots) == (sockets, slots)
    assert not report.rejected
    assert len(report.contributions) == sockets * (2 if slots else 1)
    assert sum(c.book_slots for c in report.contributions) == slots
    assert report == (await resolve(exact, imported=result.snapshot())).compatibility
    if isinstance(spec, Trades) and isinstance(exact, Trades):
        for owner in range(sockets):
            assert spec.export(owner) == exact.export(owner)
        assert emit(spec) == emit(exact)
    else:
        assert isinstance(spec, (Depth, DepthPair)) and isinstance(exact, (Depth, DepthPair))
        assert emit_depth(spec) == emit_depth(exact)


@pytest.mark.asyncio
async def test_aggregate_refusal(tmp_path: Path) -> None:
    for member in BOOKS.members:
        assert not (
            await resolve(member.model_copy(update={"limits": Limits(book_slots=800)}))
        ).rejected
    for sockets, slots in ((1, 1599), (0, 800)):
        spec = BOOKS.model_copy(update={"limits": Limits(sockets=sockets, book_slots=slots)})
        result = await resolve(spec)
        assert result.status == "incompatible"
        assert (
            result.compatibility.rejected
            == result.rejected
            == (
                f"aggregate sockets: 2 exceeds {sockets}",
                f"aggregate book_slots: 1600 exceeds {slots}",
            )
        )
        with pytest.raises(ValueError, match="aggregate book_slots"):
            await build(result, store=tmp_path)
        assert not await asyncio.to_thread(lambda: list(tmp_path.glob("assessment-*")))
    assert (await resolve(TRIO.model_copy(update={"limits": Limits(sockets=1)}))).rejected == (
        "aggregate sockets: 2 exceeds 1",
    )


@pytest.mark.asyncio
async def test_limits_change_assessment_only() -> None:
    first = BOOKS.model_copy(update={"limits": Limits(book_slots=1600)})
    second = BOOKS.model_copy(update={"limits": Limits(book_slots=1601)})
    a, b = await resolve(first), await resolve(second)
    assert a.identity != b.identity and a.nodes == b.nodes
    assert emit_depth(first) == emit_depth(second)
    with pytest.raises(ValueError, match="Imported"):
        await resolve(second, imported=a.snapshot())
    with pytest.raises(ValueError, match="DepthPair"):
        await resolve(
            BOOKS.model_copy(
                update={"ordinary": BOOK.model_copy(update={"limits": Limits(sockets=1)})}
            )
        )


@pytest.mark.asyncio
@pytest.mark.parametrize("value", [-1, False, 1.0, "2"])
async def test_revalidate_limits(value: object) -> None:
    for field in ("book_slots", "sockets", "writer_threads", "queue_lines"):
        with pytest.raises(ValueError):
            Limits.model_validate({field: value})
        invalid = Limits().model_copy(update={field: value})
        for spec in (SBE, BOOK, BOOKS):
            with pytest.raises(ValueError):
                await resolve(spec.model_copy(update={"limits": invalid}))


@pytest.mark.asyncio
async def test_owner_graph() -> None:
    result = await resolve(SBE)
    graph = result.compatibility
    assert graph.occurrences["consumer"].node is None
    assert graph.occurrences["2.price"].owner == 0
    assert graph.occurrences["1.price"].owner == 1
    assert [edge.logical for edge in graph.edges if edge.logical] == [(0, 2), (1,)]
    for i in ("0.", "1."):
        links = {(e.provider, e.consumer) for e in graph.edges if e.kind == "control"}
        assert {
            (i + "heartbeat", i + "socket"),
            (i + "socket", i + "projection"),
            (i + "projection", i + "heartbeat"),
        } <= links
    for role in ("classifier", "projection"):
        nodes = dict(result.nodes)
        nodes["0." + role] = nodes["1." + role]
        edited = Plan.model_validate(result.model_copy(update={"nodes": nodes}).model_dump())
        with pytest.raises(ValueError, match="request group"):
            _ = edited.compatibility


@pytest.mark.asyncio
async def test_crossed_links() -> None:
    for spec, src, bad in (
        (SBE, "0.classifier", "1.projection"),
        (BOOKS, "1.session", "0.consumer"),
    ):
        result = await resolve(spec)
        links = tuple(
            w.model_copy(update={"consumer": bad}) if w.provider == src else w
            for w in result.wiring
        )
        edited = Plan.model_validate(result.model_copy(update={"wiring": links}).model_dump())
        with pytest.raises(ValueError, match="Incorrect wiring"):
            _ = edited.compatibility
        with pytest.raises(ValueError, match="Imported"):
            await resolve(spec, imported=edited.snapshot())


@pytest.mark.asyncio
async def test_proof_scope() -> None:
    optional = await resolve(BOOKS)
    assert not optional.rejected
    for i in range(2):
        node = optional.compatibility.occurrences[f"{i}.session"].node
        assert node and node.requirements["D13.1"].status == "declared"
    mandatory = DepthPair(
        ordinary=BOOK.model_copy(update={"require_verified": ("D13.1",)}), limits=Limits(sockets=1)
    )
    refused = await resolve(mandatory)
    assert refused.compatibility.rejected == (
        "0.session D13.1: Registry evidence not requested",
        "1.session D13.1: Registry evidence not requested",
        "aggregate sockets: 2 exceeds 1",
    )


def test_legacy_limits() -> None:
    assert Limits(sockets=1).model_dump() == {"sockets": 1, "book_slots": None}
    assert Limits(book_slots=0).model_dump() == {"book_slots": 0, "sockets": None}
    assert Limits(queue_lines=0).model_dump() == {
        "sockets": None,
        "book_slots": None,
        "queue_lines": 0,
    }


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "spec",
    [
        paired("prefix").ordinary.model_copy(update={"placement": "writer"}),
        BOOKS,
        DepthPair(ordinary=DENSE.ordinary, rpi_store=Store(storage="btree", capacity=400)),
        TRIO.model_copy(update={"allocation": "shared_trio"}),
        TRIO,
        TRIO.model_copy(update={"allocation": "dedicated_trio"}),
    ],
)
async def test_one_writer_per_executable(spec: Trades | Depth | DepthPair) -> None:
    code = emit(spec) if isinstance(spec, Trades) else emit_depth(spec)
    assert code.count("diagnostics::Diagnostics::start()") == 1
    for limits, rejected in (
        (Limits(writer_threads=1, queue_lines=4), ()),
        (Limits(writer_threads=0), ("aggregate writer_threads: 1 exceeds 0",)),
        (Limits(queue_lines=3), ("aggregate queue_lines: 4 exceeds 3",)),
    ):
        result = await resolve(spec.model_copy(update={"limits": limits}))
        report = result.compatibility
        assert (report.writer_threads, report.queue_lines) == (1, 4)
        assert result.rejected == report.rejected == rejected


@pytest.mark.asyncio
async def test_inline_zero_budget() -> None:
    spec = BOOK.model_copy(update={"limits": Limits(writer_threads=0, queue_lines=0)})
    assert "diagnostics::Diagnostics::start()" not in emit_depth(spec)
    report = (await resolve(spec)).compatibility
    assert (report.writer_threads, report.queue_lines) == (0, 0)
    assert not report.rejected


@pytest.mark.asyncio
@pytest.mark.parametrize(("spec", "role"), [(PAIR, "1.feed"), (BOOKS, "1.session")])
async def test_occurrence_findings(spec: Trades | DepthPair, role: str) -> None:
    plan = await resolve(spec)
    for fault in ("missing", "extra", "revision", "identity"):
        imported = Plan.model_validate_json(plan.snapshot())
        node = imported.nodes[role]
        requirement = next(iter(node.requirements))
        if fault == "missing":
            del node.requirements[requirement]
            message = requirement
        elif fault == "extra":
            node.requirements["foreign"] = node.requirements[requirement]
            message = "foreign"
        else:
            imported.nodes[role] = node.model_copy(update={fault: "obsolete"})
            message = fault
        with pytest.raises(ValueError, match=rf"{role}: .*{message}"):
            _ = Plan.model_validate(imported.model_dump()).compatibility


@pytest.mark.asyncio
@pytest.mark.parametrize(("spec", "role"), [(BOOK, "session"), (BOOKS, "1.session")])
async def test_generation_declaration(spec: Depth | DepthPair, role: str) -> None:
    plan = await resolve(spec)
    for replacement in ((), ("two loopback generations",)):
        imported = Plan.model_validate_json(plan.snapshot())
        declaration = imported.nodes[role].candidate.binding.declaration
        constraints = tuple(c for c in declaration.constraints if c != "one loopback generation")
        binding = imported.nodes[role].candidate.binding
        updated = declaration.model_copy(update={"constraints": constraints + replacement})
        candidate = imported.nodes[role].candidate.model_copy(
            update={"binding": binding.model_copy(update={"declaration": updated})}
        )
        imported.nodes[role] = imported.nodes[role].model_copy(
            update={
                "candidate": candidate,
                "identity": candidate.identity,
                "revision": candidate.revision,
            }
        )
        with pytest.raises(ValueError, match=rf"{role} -> .*one loopback generation"):
            _ = Plan.model_validate(imported.model_dump()).compatibility
