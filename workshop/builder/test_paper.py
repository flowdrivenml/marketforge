"""Generated local robots use equivalent recorded and withheld-suffix offers."""

import asyncio
import json
import socket
from dataclasses import replace
from pathlib import Path
from typing import Any

import pytest

from workshop.builder.artifact import PaperArtifact, build_paper
from workshop.builder.generate_paper import PaperRobot, emit_paper
from workshop.builder.inputs import ROOT
from workshop.conformance import processes

BASE = PaperRobot(
    policy="direct", goal=10, max_position=10, max_price=110, latency_ms=1, fee_bps=10
)
RECORDING = ROOT / "workshop/components/execution/examples/offers.ndjson"
OFFERS = (
    (0, 0, 111, 20, "quote"),
    (1, 2, 100, 9, "quote"),
    (2, 2, 100, 10, "quote"),
    (3, 3, 99, 3, "quote"),
    (4, 4, 100, 2, "quote"),
    (5, 5, 90, 10, "gap"),
    (6, 6, 98, 9, "quote"),
    (7, 7, 99, 0, "resume"),
    (8, 8, 99, 5, "quote"),
    (9, 9, 99, 9, "quote"),
)
EXPOSURE = [(0, 0), (0, 10), (0, 10), (3, 7), (5, 5), (5, 0), (5, 0), (5, 5), (10, 0), (10, 0)]


def test_revalidate_limits_at_generation() -> None:
    for key, value in (
        ("goal", True),
        ("max_price", 2**32),
        ("max_position", 0),
        ("latency_ms", -1),
        ("fee_bps", 10_001),
        ("policy", "venue"),
    ):
        with pytest.raises(ValueError):
            emit_paper(BASE.model_copy(update={key: value}))


def packet(i: int) -> bytes:
    time, available, ask, size, signal = OFFERS[i]
    offer = {"time_ms": time, "available_ms": available, "ask": ask, "size": size, "signal": signal}
    return (json.dumps({"sequence": i + 1, "event": offer}) + "\n").encode()


async def stream(item: PaperArtifact, *, interrupt: bool = False) -> dict[str, Any]:
    loop = asyncio.get_running_loop()
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        listener.setblocking(False)
        command = item.command(f"127.0.0.1:{listener.getsockname()[1]}")
        proc = await asyncio.create_subprocess_exec(
            *command,
            stdin=asyncio.subprocess.DEVNULL,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        try:
            async with asyncio.timeout(8):
                client, _ = await loop.sock_accept(listener)
                with client:
                    assert proc.stdout is not None
                    await loop.sock_sendall(
                        client,
                        b'{"stream":"synthetic-fresh-spot-asks-v1:BASEQUOTE","events":10}\n',
                    )
                    for i, (filled, reserved) in enumerate(EXPOSURE):
                        if interrupt and i == 4:
                            break
                        # Require owner progress before making the next quote available.
                        await loop.sock_sendall(client, packet(i))
                        assert json.loads(await proc.stdout.readline()) == {
                            "admitted": i + 1,
                            "filled": filled,
                            "reserved": reserved,
                        }
                    client.shutdown(socket.SHUT_WR)
                    stdout, stderr = await proc.communicate()
                    assert not await loop.sock_recv(client, 1)
            if interrupt:
                assert proc.returncode == 1 and not stdout and b"missing" in stderr
                return {}
            assert proc.returncode == 0 and not stderr
            return json.loads(stdout)
        finally:
            if proc.returncode is None:
                proc.kill()
                await proc.wait()


@pytest.mark.asyncio
async def test_generated_robots(tmp_path: Path) -> None:
    recording = RECORDING.read_text()
    direct = await build_paper(BASE, store=tmp_path)
    reprice = await build_paper(BASE.model_copy(update={"policy": "reprice"}), store=tmp_path)
    assert direct.recipe.identity != reprice.recipe.identity
    assert direct.sha256 != reprice.sha256
    for item in (direct, reprice):
        assert not item.reused
        graph = "\n".join(item.recipe.graph)
        assert "marketforge-execution " in graph
        for crate in ("auth", "exchanges", "live", "http", "websocket", "conformance"):
            assert f"marketforge-{crate} " not in graph
        output = processes.run(item.command(), input=recording, timeout=5, check=True)
        result = json.loads(output.stdout)
        assert result == await stream(item)
        assert (result["filled"], result["spent"], result["fee_1e4"]) == (10, 992, 9920)
        assert result["status"] == "filled" and result["reserved"] == 0
        actions = ["refused", "place", "fill"]
        if item == reprice:
            actions.extend(["cancel", "fill", "cancelled", "place"])
        else:
            actions.append("fill")
        actions.extend(["pause", "cancel", "cancelled", "resume", "place", "fill"])
        assert [x["action"] for x in result["trace"]] == actions
        assert [(x["order"], x["quantity"]) for x in result["trace"] if x["action"] == "place"] == (
            [(2, 10), (5, 5), (8, 5)] if item == reprice else [(2, 10), (8, 5)]
        )
        assert result["trace"][2]["time_ms"] == 3
    await stream(reprice, interrupt=True)
    again = await build_paper(BASE, store=tmp_path)
    assert again.reused and again.executable == direct.executable
    for invalid in (
        recording.replace("synthetic-fresh", "snapshot"),
        recording.replace('"gap"', '{"gap":null}'),
        recording.replace('"sequence":2', '"sequence":1'),
        recording.replace('"sequence":2', '"sequence":3'),
        recording.replace('"ask":111', '"ask":110,"ask":111'),
        recording.replace('"ask":111', '"policy":"reprice","ask":111'),
        recording.replace('"events":10', '"events":4097'),
        recording[:-1],
        recording + "\n",
        " " * 256 + recording,
    ):
        result = processes.run(direct.command(), input=invalid, timeout=5)
        assert result.returncode == 1 and not result.stdout
    for address in ("catalog", "localhost:8080", "127.0.0.1:0", "[::]:1234"):
        with pytest.raises(ValueError):
            direct.command(address)
        rejected = processes.run([direct.executable, "paper", address], timeout=3)
        assert rejected.returncode == 1 and "LOOPBACK" in rejected.stderr
    with pytest.raises(ValueError, match="Paper artifact changed"):
        replace(direct, executable=direct.executable.parent / "manifest.json").command()
    (direct.executable.parent / "source/src/main.rs").write_text("changed")
    with pytest.raises(ValueError, match="Invalid committed"):
        direct.command()
    with pytest.raises(ValueError, match="Invalid committed"):
        await build_paper(BASE, store=tmp_path)
