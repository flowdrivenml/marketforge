"""Generated answers are scoped to one successfully maintained publication."""

import asyncio
import resource
import socket
import subprocess
from tempfile import TemporaryFile

import pytest

from workshop.builder.artifact import Artifact, build
from workshop.builder.depth_peers import frame, image, receive, run_peer, upgrade
from workshop.builder.plan import resolve
from workshop.builder.test_depth import BASE, CASES, STORE


@pytest.mark.asyncio
async def test_prefix_replacement_and_failed_maintenance() -> None:
    spec = BASE.model_copy(update={"analytics": "prefix", "quote_scale": 2})
    artifact = await build(await resolve(spec), store=STORE)
    lines = run_peer(artifact.executable, "bybit-restart")
    assert [line.split()[0] for line in lines] == [
        "published",
        "invalidated",
        "unverified",
        "published",
        "invalidated",
    ]
    assert "ordinal: 1 " in lines[0] and "quote: 2000," in lines[0]
    assert "ordinal: 2 " in lines[3] and "quote: 5400," in lines[3]
    assert "last: Some(1)" in lines[3]
    assert all("generation: 1" in line for line in lines)
    failed = run_peer(artifact.executable, "bybit-inexact")
    assert [line.split()[0] for line in failed] == ["published", "invalidated"]
    assert "ordinal: 1 " in failed[0] and "quote: 2000," in failed[0]


@pytest.mark.asyncio
@pytest.mark.parametrize("case", ("bybit", "bybit-one"))
async def test_inline_terminal_refusal(case: str) -> None:
    release = await build(await resolve(CASES[case]), store=STORE)
    await asyncio.to_thread(_refuse_terminal, release, case)


def _refuse_terminal(release: Artifact, case: str) -> None:
    first, terminal = run_peer(release.executable, case)
    assert terminal.startswith("invalidated ")
    # Preserve the successful first line and refuse only the drop-time write.
    # Linux reports EFBIG to the writer when the child inherits ignored SIGXFSZ.
    limit = len(first.encode()) + 1
    with socket.create_server(("127.0.0.1", 0)) as listener, TemporaryFile() as output:
        listener.settimeout(5)
        cmd = release.command(f"127.0.0.1:{listener.getsockname()[1]}")
        with subprocess.Popen(
            cmd, stdout=output, stderr=subprocess.PIPE, restore_signals=False
        ) as child:
            try:
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(5)
                    resource.prlimit(child.pid, resource.RLIMIT_FSIZE, (limit, limit))
                    upgrade(ws, stream)
                    assert receive(stream, 1)
                    ack, data = image(case)
                    ws.sendall(frame(ack) + frame(data))
                    _, error = child.communicate(timeout=5)
                    output.seek(0)
                    line = output.read()
                    assert len(line) == limit and line.endswith(b"\n") and line.count(b"\n") == 1
                    assert child.returncode == 1 and error, (child.returncode, error)
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=5)
