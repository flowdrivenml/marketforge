"""Bybit full-book recovery with an isolated diagnostic pipe."""

import contextlib
import os
import select
import socket
import subprocess
from pathlib import Path

import pytest

from workshop.builder import choice, compile, joint, placement
from workshop.builder.artifact import Artifact, build
from workshop.builder.depth_peers import frame, receive, upgrade
from workshop.builder.inputs import ROOT
from workshop.builder.plan import Limits, resolve
from workshop.builder.recovery_verification import complete
from workshop.builder.test_depth_terminal import HELD_WRITER
from workshop.conformance import bybit_reset, recovery_cases, recovery_peer

TREE = choice.Store(storage="btree", capacity=10000)
WRITER = joint.Pair(store=TREE, placement="writer")


@pytest.mark.asyncio
@pytest.mark.parametrize("weight", (1, 2))
async def test_recovery_writer(weight: int) -> None:
    base = bybit_reset.fixture("prefix", weight)
    request = choice.BookRequest(base=base, options=(TREE,))
    book = await choice.choose(request)
    placed = await placement.place(book, placement.OutputRequest(options=("writer",)))
    writer = await placement.construct(placed)
    inline = await choice.construct(book)
    explicit = await build(await resolve(base.model_copy(update={"placement": "writer"})))
    decision = await joint.choose(joint.JointRequest(base=base, options=(WRITER,)))
    made = await joint.construct(decision)
    assert (
        made.reused
        and explicit.reused
        and made.assessment == explicit.assessment == writer.assessment
    )
    assert writer.build != inline.build and writer.plan.nodes == inline.plan.nodes
    for name, script in bybit_reset.SCRIPTS.items():
        if (script.image is None) == (weight == 1):
            assert recovery_peer.run(writer, name) == recovery_peer.run(inline, name)
    _check_arguments(writer)
    _check_arguments(inline)
    if weight == 1:
        _broken_pipe(writer)
    with pytest.raises(ValueError, match="matching"):
        await complete(
            await resolve(bybit_reset.fixture("direct", weight)),
            writer.plan,
            recovery_cases.Session(),
        )


@pytest.mark.asyncio
async def test_recovery_writer_limits() -> None:
    for threads, lines, slots, fits in [
        (1, 4, 20000, True),
        (0, 4, 20000, False),
        (1, 3, 20000, False),
        (1, 4, 19999, False),
    ]:
        base = bybit_reset.fixture("prefix").model_copy(
            update={"limits": Limits(writer_threads=threads, queue_lines=lines, book_slots=slots)}
        )
        decision = await joint.choose(
            joint.JointRequest(base=base, options=(WRITER,), nonwaiting=True)
        )
        assert (decision.selected == WRITER) == fits
    base = bybit_reset.fixture("prefix")
    inline = joint.Pair(store=TREE, placement="inline")
    unsupported = joint.Pair(
        store=choice.Store(storage="vec-binary", capacity=10000), placement="writer"
    )
    request = joint.JointRequest(base=base, options=(inline, WRITER, unsupported), max_lines=3)
    allowed = await joint.choose(request)
    assert allowed.selected == inline
    denied = await joint.choose(request.model_copy(update={"nonwaiting": True}))
    assert denied.selected is None
    assert any(
        "unsupported" in reason
        for a in denied.alternatives
        if a.option == unsupported
        for reason in a.rejected
    )
    with pytest.raises(ValueError, match="Stale joint"):
        await joint.choose(request, imported=denied.snapshot())
    for change in (
        {"storage": "vec-linear"},
        {"ack_ms": 2999},
        {"weight": 3},
        {"frame_limit": 3},
        {"analytics": "direct"},
    ):
        assert not bybit_reset.fixture("prefix").model_copy(update=change).supports_writer


def _check_arguments(subject: Artifact) -> None:
    with socket.create_server(("127.0.0.1", 0)) as listener:
        cmd = subject.command(f"127.0.0.1:{listener.getsockname()[1]}", http="127.0.0.1:1")
        for args, error in (
            (cmd[:-1], b"expected PEER ACK_MS FRAME_LIMIT HTTP"),
            ((*cmd[:-1], "127.0.0.1:0"), b"loopback HTTP"),
            ((*cmd[:-1], "0.0.0.0:1"), b"loopback HTTP"),
            ((*cmd[:-1], "[::1%1]:2"), b"loopback HTTP"),
            ((cmd[0], "[::1%1]:2", *cmd[2:]), b"loopback peer"),
            ((cmd[0], "127.0.0.1:0", *cmd[2:]), b"loopback peer"),
            ((cmd[0], "0.0.0.0:1", *cmd[2:]), b"loopback peer"),
        ):
            failed = subprocess.run(args, check=False, capture_output=True, timeout=5)
            assert failed.returncode and error in failed.stderr
        assert not select.select([listener], [], [], 0)[0]


ACK = frame('{"success":true,"ret_msg":"subscribe","op":"subscribe","req_id":"1"}')


def _broken_pipe(writer: Artifact) -> None:
    with (
        socket.create_server(("127.0.0.1", 0)) as ws,
        socket.create_server(("127.0.0.1", 0)) as http,
        contextlib.ExitStack() as stack,
    ):
        ws.settimeout(5)
        cmd = writer.command(
            f"127.0.0.1:{ws.getsockname()[1]}",
            http=f"127.0.0.1:{http.getsockname()[1]}",
        )
        reader, sink = os.pipe()
        with os.fdopen(reader, "rb") as full_pipe, os.fdopen(sink, "wb") as out:
            # Back up the writer until the snapshot server observes the outstanding GET.
            os.set_blocking(sink, False)
            while True:
                try:
                    os.write(sink, bytes(4096))
                except BlockingIOError:
                    break
            os.set_blocking(sink, True)
            child = stack.enter_context(subprocess.Popen(cmd, stdout=out, stderr=subprocess.PIPE))
            try:
                peer = stack.enter_context(ws.accept()[0])
                peer.settimeout(5)
                stream = stack.enter_context(peer.makefile("rb"))
                upgrade(peer, stream)
                assert b"orderbook.full.X" in receive(stream, 1)
                peer.sendall(ACK)
                http.settimeout(5)
                pending = stack.enter_context(http.accept()[0])
                recovery_peer.expect_request(pending, bybit_reset.ROUTE)
                full_pipe.close()
                _, errors = child.communicate(timeout=5)
                assert child.returncode == 1 and b"BrokenPipe" in errors
                assert not stream.read(1) and not pending.recv(1)
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=5)


def test_recovery_terminal(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    spec = bybit_reset.fixture("prefix").model_copy(update={"placement": "writer"})
    files = compile.sources(spec)
    # Hold the recovery notice and first publication, refusing the terminal invalidation.
    files["src/diagnostics.rs"] = HELD_WRITER.replace(b"channel(1)", b"channel(2)").replace(
        b"drop(self.frames);",
        b'drop(self.frames); assert!(self.held.try_recv().unwrap().starts_with("recovering "));',
    )
    marker = b"Event::Invalidated(id)=>{prefix.invalidate();"
    assert files["src/main.rs"].count(marker) == 1
    files["src/main.rs"] = files["src/main.rs"].replace(
        marker,
        b"""Event::Invalidated(id)=>{
        assert!(prefix.last_publication().is_some());
        prefix.invalidate();
        assert!(prefix.last_publication().is_none());
        eprintln!("revoked {}", id.subscription);""",
    )

    def fixture_sources(selection: object) -> dict[str, bytes]:
        assert selection == spec
        return files

    monkeypatch.setattr(compile, "sources", fixture_sources)
    recipe = compile.prepare(tmp_path, spec)
    exe = compile.compile_release(tmp_path, recipe, ROOT / "target/workshop/terminal-fixture")
    with (
        socket.create_server(("127.0.0.1", 0)) as ws,
        socket.create_server(("127.0.0.1", 0)) as http,
    ):
        ws.settimeout(5)
        http.settimeout(5)
        cmd = [
            exe,
            f"127.0.0.1:{ws.getsockname()[1]}",
            "3000",
            "1",
            f"127.0.0.1:{http.getsockname()[1]}",
        ]
        with subprocess.Popen(cmd, stderr=subprocess.PIPE) as child:
            try:
                with ws.accept()[0] as peer, peer.makefile("rb") as stream:
                    peer.settimeout(5)
                    upgrade(peer, stream)
                    assert b"orderbook.full.X" in receive(stream, 1)
                    peer.sendall(ACK)
                    with http.accept()[0] as pending:
                        recovery_peer.expect_request(pending, bybit_reset.ROUTE)
                        recovery_peer.fence(peer, stream, bybit_reset.delta(bybit_reset.INITIAL))
                        recovery_peer.respond(pending, bybit_reset.image(bybit_reset.INITIAL))
                    _, errors = child.communicate(timeout=5)
                    assert child.returncode == 1 and errors.splitlines() == [
                        b"revoked 0",
                        b'Error: "stream 0: terminal diagnostic refused"',
                    ], errors
                    assert not stream.read(1)
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=5)
