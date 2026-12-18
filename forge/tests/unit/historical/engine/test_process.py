"""Cancellation can arrive again while an owned process is launching or stopping."""

import asyncio
import signal
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.historical.engine import process

RESISTANT = """import signal, time
from pathlib import Path
signal.signal(signal.SIGTERM, signal.SIG_IGN)
print("ready", flush=True)
Path("ready").touch()
time.sleep(20)
"""


async def ready(root: Path) -> None:
    async with asyncio.timeout(5):
        while not (root / "ready").exists():  # noqa: ASYNC110
            await asyncio.sleep(0.01)


@pytest.mark.asyncio
@pytest.mark.parametrize("phase", ["launch", "drain", "unconfirmed"])
async def test_overlapping_cancellation(tmp_path: Path, phase: str) -> None:
    # Gate delivery of a real, already running child to the supervisor.
    child = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        RESISTANT,
        cwd=tmp_path,
        start_new_session=True,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    launch, release, term = asyncio.Event(), asyncio.Event(), asyncio.Event()
    kill = asyncio.Event()
    deadline = asyncio.timeout(None)
    calls: list[int] = []
    send = process.signal_isolated_child
    state = process.Shutdown()

    async def delayed_launch(*args: object, **kwargs: object) -> asyncio.subprocess.Process:
        launch.set()
        await release.wait()
        return child

    async def execute() -> tuple[int, bool]:
        async with deadline:
            return await process.supervise(["fixture"], tmp_path, tmp_path, grace=0.1)

    def observe(pid: int, number: int) -> None:
        assert pid == child.pid
        calls.append(number)
        if phase != "unconfirmed":
            send(pid, number)
        if number == signal.SIGTERM:
            term.set()
        elif number == signal.SIGKILL:
            kill.set()

    token = process.shutdown.set(state)
    try:
        await ready(tmp_path)
        with (
            patch.object(asyncio, "create_subprocess_exec", new=delayed_launch),
            patch.object(process, "signal_isolated_child", side_effect=observe),
        ):
            owner = asyncio.create_task(execute())
            await asyncio.wait_for(launch.wait(), timeout=2)
            if phase == "launch":
                owner.cancel()
                await asyncio.sleep(0)
                owner.cancel()
                await asyncio.sleep(0)
            release.set()
            if phase != "launch":
                async with asyncio.timeout(2):
                    while not state.process_count():  # noqa: ASYNC110
                        await asyncio.sleep(0.01)
                state.emergency = phase == "unconfirmed"
                deadline.reschedule(asyncio.get_running_loop().time())
            await asyncio.wait_for(term.wait(), timeout=2)
            owner.cancel()
            assert deadline.expired() == (phase != "launch")
            if phase == "unconfirmed":
                await asyncio.wait_for(kill.wait(), timeout=2)
                owner.cancel()
                with pytest.raises(process.EngineOutcomeUnknown):
                    await asyncio.wait_for(owner, timeout=3)
                assert state.unverified and state.process_count() == 1
            else:
                assert await asyncio.wait_for(owner, timeout=3) == (-signal.SIGKILL, True)
                assert not state.unverified and not state.process_count()
                assert child.returncode == -signal.SIGKILL
                assert (tmp_path / "engine-stdout.log").read_text() == "ready\n"
            assert calls == [signal.SIGTERM, signal.SIGKILL]
    finally:
        process.shutdown.reset(token)
        release.set()
        if child.returncode is None:
            child.kill()
        await child.wait()


@pytest.mark.asyncio
async def test_thread_owner_repeated_cancel(tmp_path: Path) -> None:
    term = asyncio.Event()
    send = process.signal_isolated_child
    state = process.Shutdown()
    children: list[subprocess.Popen[bytes]] = []

    def observe(pid: int, number: int) -> None:
        send(pid, number)
        if number == signal.SIGTERM:
            term.set()

    def work(control: process.ProcessControl) -> int:
        with (
            subprocess.Popen(
                [sys.executable, "-c", RESISTANT],
                cwd=tmp_path,
                stdout=subprocess.DEVNULL,
                start_new_session=True,
            ) as child,
            control.track(child),
        ):
            children.append(child)
            return child.wait()

    token = process.shutdown.set(state)
    try:
        with patch.object(process, "signal_isolated_child", side_effect=observe):
            owner = asyncio.create_task(process.controlled_thread(work))
            await ready(tmp_path)
            assert state.process_count() == 1
            state.emergency = True
            owner.cancel()
            await asyncio.wait_for(term.wait(), timeout=2)
            owner.cancel()
            with pytest.raises(asyncio.CancelledError):
                await asyncio.wait_for(owner, timeout=3)
            assert children[0].returncode == -signal.SIGKILL
            assert not state.process_count()
    finally:
        process.shutdown.reset(token)
        for child in children:
            if child.poll() is None:
                child.kill()
            await asyncio.to_thread(child.wait)
