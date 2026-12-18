"""H08.1 and H08.2 direct and prefix comparisons on one generated subscription."""

import asyncio
import json
import platform
import socket
import subprocess
import sys
from dataclasses import replace
from pathlib import Path
from threading import Event
from typing import BinaryIO
from unittest.mock import patch

import pytest

from workshop.builder.artifact import build
from workshop.builder.plan import Plan, resolve
from workshop.builder.recovery_verification import complete, verify
from workshop.builder.test_depth import BRIDGE
from workshop.conformance import recovery_peer
from workshop.conformance.evidence import Outcome, canonical
from workshop.conformance.recovery_cases import Session, fixture, initial_fixture


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("weight", "names"),
    [
        (10, ("fresh", "stale", "behind_gap", "malformed")),
        (5, ("refused",)),
        (
            None,
            ("early", "duplicate_early", "wrong_ack", "expired", "capacity", "overflow", "close"),
        ),
    ],
)
async def test_recovery(weight: int | None, names: tuple[str, ...]) -> None:
    session = Session()
    if weight is None:
        plans = await resolve(initial_fixture("direct")), await resolve(initial_fixture("prefix"))
    else:
        plans = await resolve(fixture("direct", weight)), await resolve(fixture("prefix", weight))
    with patch.object(recovery_peer, "run", wraps=recovery_peer.run) as peer:
        missing = await verify(*plans, session, reuse=True)
        assert tuple(r.scope.name for r in missing) == names
        assert all(r.outcome == Outcome.NOT_VERIFIED for r in missing)
        peer.assert_not_called()
        ran = await verify(*plans, session, reuse=False)
        assert all(r.outcome == Outcome.PASSED and not r.reused for r in ran), [
            (r.scope.name, r.outcome, r.detail) for r in ran
        ]
        assert peer.call_count == len(names) * 2
        subset = await verify(*plans, session, reuse=True, cases=names[-2:])
        assert tuple(r.scope.name for r in subset) == names[-2:] and all(r.reused for r in subset)
        assert peer.call_count == len(names) * 2
        report = await complete(*plans, session)
        assert report.complete and tuple(r.scope.name for r in report.results) == names
        assert all(r.reused for r in report.results)
        assert peer.call_count == len(names) * 2


@pytest.mark.parametrize("call", ["verify(None,None,None,reuse=False)", "complete(None,None,None)"])
def test_optimized_python(call: str) -> None:
    result = subprocess.run(
        [
            sys.executable,
            "-O",
            "-c",
            "from workshop.builder.recovery_verification import complete, verify; import asyncio; "
            f"asyncio.run({call})",
        ],
        capture_output=True,
        timeout=15,
    )
    assert result.returncode and b"requires assertions" in result.stderr


@pytest.mark.asyncio
async def test_recovery_selection() -> None:
    session = Session()
    assert fixture("prefix") == BRIDGE.model_copy(update={"ack_ms": 3000, "frame_limit": 2})
    with patch.object(recovery_peer, "run") as peer:
        with pytest.raises(ValueError):
            await resolve(fixture("direct", 4))
        direct = await resolve(fixture("direct"))
        prefix = await resolve(fixture("prefix"))
        for cases in ((), ("fresh", "fresh"), ("missing",), ("refused",)):
            with pytest.raises(ValueError, match="supported"):
                await verify(direct, prefix, session, cases=cases, reuse=False)
        for setting in ({"frame_limit": 1}, {"ack_ms": 10000}, {"weight": 5}):
            other = await resolve(fixture("prefix").model_copy(update=setting))
            with pytest.raises(ValueError, match="matching"):
                await verify(direct, other, session, reuse=True)
        with pytest.raises(ValueError, match="modified"):
            await verify(
                direct.model_copy(update={"rejected": ("stale",)}), prefix, session, reuse=True
            )
        initial = await resolve(initial_fixture("direct")), await resolve(initial_fixture("prefix"))
        for case in ("fresh", "refused"):
            with pytest.raises(ValueError, match="supported"):
                await verify(*initial, session, cases=(case,), reuse=False)
        with pytest.raises(ValueError, match="supported"):
            await verify(direct, prefix, session, cases=("early",), reuse=True)
        mismatched = await resolve(fixture("prefix", 5))
        with pytest.raises(ValueError, match="matching"):
            await verify(initial[0], mismatched, session, reuse=True)
        peer.assert_not_called()


async def _unchanged() -> None:
    pass


@pytest.mark.asyncio
@pytest.mark.parametrize("initial", [False, True])
async def test_recovery_evidence(tmp_path: Path, initial: bool) -> None:
    session = Session()
    make = initial_fixture if initial else fixture
    direct = await build(await resolve(make("direct")))
    prefix = await build(await resolve(make("prefix")))
    names = ("early" if initial else "fresh",)
    args = direct, prefix, names, __file__
    (first,) = await session.evaluate(*args, reuse=False, recheck=_unchanged)
    assert first.outcome == Outcome.PASSED
    with patch.object(recovery_peer, "run") as peer:
        changed = tmp_path / "changed"
        changed.write_bytes(b"other")
        for a, b in (
            (replace(direct, assessment=changed), prefix),
            (direct, replace(prefix, assessment=changed)),
            (replace(direct, executable=changed), prefix),
            (direct, replace(prefix, executable=changed)),
        ):
            with pytest.raises(ValueError, match="changed"):
                await session.evaluate(a, b, names, __file__, reuse=True, recheck=_unchanged)
        # Reassess either side without changing the selected composition or executable.
        for item in (direct, prefix):
            revised = item.plan.model_copy(deep=True)
            findings = next(
                node.requirements for node in revised.nodes.values() if node.requirements
            )
            key = next(iter(findings))
            findings[key] = findings[key].model_copy(update={"reason": "reassessed"})
            proof = Plan.model_validate(revised.model_dump())
            assert proof.identity == item.plan.identity
            receipt = json.loads(item.assessment.read_bytes())
            receipt["plan"] = proof.model_dump(mode="json")
            changed.write_text(canonical(receipt))
            revised_item = replace(item, assessment=changed, plan=proof)
            pair = (revised_item, prefix) if item is direct else (direct, revised_item)
            (miss,) = await session.evaluate(*pair, names, __file__, reuse=True, recheck=_unchanged)
            assert miss.outcome == Outcome.NOT_VERIFIED
        changed.write_bytes(b"other")
        other = (
            replace(recovery_peer.INITIAL["early"], error="changed")
            if initial
            else replace(recovery_peer.SCRIPTS["fresh"], image=20)
        )
        scripts = recovery_peer.INITIAL if initial else recovery_peer.SCRIPTS
        with patch.object(
            recovery_peer, "INITIAL" if initial else "SCRIPTS", {**scripts, names[0]: other}
        ):
            (miss,) = await session.evaluate(*args, reuse=True, recheck=_unchanged)
            assert miss.outcome == Outcome.NOT_VERIFIED
        peer.assert_not_called()

    async def drift() -> None:
        changed.write_bytes(b"changed again")

    with pytest.raises(ValueError, match="scope changed"):
        await session.evaluate(direct, prefix, names, str(changed), reuse=False, recheck=drift)
    changed.write_bytes(b"other")
    (miss,) = await session.evaluate(
        direct, prefix, names, str(changed), reuse=True, recheck=_unchanged
    )
    assert miss.outcome == Outcome.NOT_VERIFIED

    with patch.object(recovery_peer, "run", side_effect=TimeoutError):
        (error,) = await session.evaluate(*args, reuse=False, recheck=_unchanged)
        assert error.outcome == Outcome.EXECUTION_ERROR
    with patch.object(recovery_peer, "run", side_effect=[("a",), ("b",)]):
        (failure,) = await session.evaluate(*args, reuse=False, recheck=_unchanged)
        assert failure.outcome == Outcome.FAILED
    for reuse in (False, True):
        (blocked,) = await session.evaluate(*args, reuse=reuse, recheck=_unchanged)
        assert blocked.outcome == Outcome.FAILED and not blocked.reused


@pytest.mark.asyncio
@pytest.mark.parametrize("initial", [False, True])
async def test_interrupt_stalled_recovery(initial: bool) -> None:
    # Resolve the lazy processor field before intercepting peer launches.
    _ = platform.uname().processor
    session = Session()
    make = initial_fixture if initial else fixture
    direct = await build(await resolve(make("direct")))
    prefix = await build(await resolve(make("prefix")))
    args = direct, prefix, ("early" if initial else "fresh",), __file__
    started = Event()
    children: list[subprocess.Popen[bytes]] = []
    listeners: list[socket.socket] = []
    launch = subprocess.Popen
    server = socket.create_server

    def track(
        command: tuple[str, ...], *, cwd: str, env: dict[str, str], stdout: int, stderr: int
    ) -> subprocess.Popen[bytes]:
        child = launch(command, cwd=cwd, env=env, stdout=stdout, stderr=stderr)
        children.append(child)
        return child

    def listen(address: tuple[str, int]) -> socket.socket:
        listener = server(address)
        listeners.append(listener)
        return listener

    def stall(ws: socket.socket, stream: BinaryIO) -> None:
        started.set()
        stream.read()  # The peer never completes the WebSocket handshake.

    def hold_response(peer: socket.socket, image: int) -> None:
        started.set()
        peer.recv(1)  # Hold the reply while acquisition is pending.

    with (
        patch.object(subprocess, "Popen", track),
        patch.object(socket, "create_server", listen),
        (
            patch.object(recovery_peer, "_reply", hold_response)
            if initial
            else patch.object(recovery_peer, "upgrade", stall)
        ),
        patch.object(recovery_peer, "WAIT", 1),
    ):
        task = asyncio.create_task(session.evaluate(*args, reuse=False, recheck=_unchanged))
        assert await asyncio.to_thread(started.wait, 5)
        task.cancel()
        with pytest.raises(asyncio.CancelledError):
            await asyncio.wait_for(task, 5)
        assert len(children) == 1 and children[0].returncode is not None
        assert len(listeners) == 2 and all(s.fileno() == -1 for s in listeners)
        (missing,) = await session.evaluate(*args, reuse=True, recheck=_unchanged)
        assert missing.outcome == Outcome.NOT_VERIFIED and len(children) == 1


def test_unexpected_exits() -> None:
    for status in (-9, 0, 1, 101):
        with pytest.raises(AssertionError):
            recovery_peer.check_termination(recovery_peer.SCRIPTS["refused"], status, b"Budget")
    with pytest.raises(AssertionError):
        recovery_peer.check_termination(recovery_peer.SCRIPTS["fresh"], 1, b"")
