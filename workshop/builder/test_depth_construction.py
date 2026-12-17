"""Static bindings and immutable release boundaries for paired depth."""

import asyncio
import json
import shutil
import socket
import subprocess
from dataclasses import replace
from pathlib import Path

import pytest

from workshop.builder.artifact import Artifact, build
from workshop.builder.depth import DepthPair
from workshop.builder.generate import rust_literal, validate
from workshop.builder.generate_depth import emit_depth
from workshop.builder.inputs import file_digest
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_depth import CASES, STORE
from workshop.registry.catalog import digest

PAIR = DepthPair(ordinary=CASES["okx"])


@pytest.fixture(scope="module")
def artifact() -> Artifact:
    async def concurrent() -> Artifact:
        plan = await resolve(PAIR)
        a, b = await asyncio.gather(build(plan), build(plan))
        assert a.reused or b.reused
        assert a.executable == b.executable and a.assessment == b.assessment
        return a

    return asyncio.run(concurrent())


def test_pair_source(artifact: Artifact) -> None:
    root = artifact.executable.parent
    assert root.parent == STORE and artifact.executable.name == "generated-depth"
    source = (root / "source/src/main.rs").read_text()
    assert source == emit_depth(PAIR)
    for i, member in enumerate(PAIR.members):
        assert f"prepare({i}, {rust_literal(member.feed)})" in source
    assert "live_depth::run::<Okx" in source and "tokio::try_join!" in source
    assert "DenseBook" in source and "terms.direct" in source
    assert "is_loopback()" in source and '"catalog"' not in source
    hostile = 'X"; panic!(); // 💥'
    escaped = emit_depth(DepthPair(ordinary=PAIR.ordinary.model_copy(update={"symbol": hostile})))
    assert rust_literal(hostile) in escaped and "panic!" not in escaped
    manifest = json.loads((root / "manifest.json").read_text())
    assert digest(manifest["recipe"]) == artifact.build == manifest["build"]
    assert file_digest(artifact.executable) == artifact.sha256 == manifest["executable"]
    graph = "\n".join(manifest["recipe"]["graph"])
    for dep in ("http", "recovery", "trades", "auth", "declarations", "conformance", "execution"):
        assert f"marketforge-{dep} " not in graph
    assert "marketforge-book-analytics " in graph
    for role in ("0.feed", "1.session", "0.socket"):
        nodes = artifact.plan.nodes.copy()
        del nodes[role]
        with pytest.raises(ValueError, match="Unsupported"):
            validate(artifact.plan.model_copy(update={"nodes": nodes}))
        nodes[role] = nodes["1.feed" if role == "0.socket" else "1.socket"]
        with pytest.raises(ValueError, match=role):
            validate(artifact.plan.model_copy(update={"nodes": nodes}))


def test_pair_arguments(artifact: Artifact) -> None:
    for peer in ("127.0.0.2:1", "[::1]:65535"):
        assert artifact.command(peer)[1:] == (peer, "10000", "1")
    for bad in ("catalog", "localhost:3", "[::1%1]:2", "192.0.2.1:2", "127.0.0.1:0", "[::1]:65536"):
        with pytest.raises(ValueError):
            artifact.command(bad)
    with pytest.raises(ValueError, match="HTTP"):
        artifact.command("[::1]:1", http="[::1]:2")
    for setting, value in (("ack_ms", 0), ("frame_limit", 0), ("frame_limit", 2**64)):
        invalid = PAIR.ordinary.model_copy(update={setting: value})
        pair = PAIR.model_copy(update={"ordinary": invalid})
        edited = artifact.plan.model_copy(update={"specification": pair})
        with pytest.raises(ValueError, match=setting):
            replace(artifact, plan=edited).command("[::1]:1")
    with socket.create_server(("127.0.0.1", 0)) as listener:
        listener.setblocking(False)
        local = f"127.0.0.1:{listener.getsockname()[1]}"
        for args in (
            (local, "100", "1", local),
            (local, "0", "1"),
            (local, "20", "0"),
            (local, "100", "none"),
            (local, str(2**64), "1"),
            (local, "100", str(2**64)),
            ("localhost:1", "100", "1"),
            ("[::1%1]:2", "100", "1"),
            ("127.0.0.1:0", "100", "1"),
        ):
            child = subprocess.run(
                [artifact.executable, *args], cwd="/", env={}, capture_output=True, timeout=5
            )
            assert child.returncode == 1 and child.stderr and not child.stdout
            with pytest.raises(BlockingIOError):
                listener.accept()


@pytest.mark.asyncio
async def test_pair_cache(artifact: Artifact, tmp_path: Path) -> None:
    revised = PAIR.ordinary.model_copy(update={"ack_ms": 500, "frame_limit": 3})
    adjusted = await build(await resolve(DepthPair(ordinary=revised)))
    assert adjusted.reused and adjusted.executable == artifact.executable
    assert adjusted.assessment != artifact.assessment
    assert adjusted.command("[::1]:23")[1:] == ("[::1]:23", "500", "3")
    plain = PAIR.ordinary.model_copy(update={"analytics": "none", "quote_scale": None})
    changed = await build(await resolve(DepthPair(ordinary=plain)))
    assert changed.build != artifact.build and changed.sha256 != artifact.sha256
    manifest = json.loads((changed.executable.parent / "manifest.json").read_text())
    assert "marketforge-book-analytics " not in "\n".join(manifest["recipe"]["graph"])

    stale = artifact.plan.model_copy(update={"wiring": artifact.plan.wiring[::-1]})
    with pytest.raises(ValueError, match="differs"):
        await build(Plan.model_validate_json(stale.model_dump_json()))
    store = tmp_path / "private"
    store.mkdir(mode=0o700)
    folder = artifact.executable.parent
    damaged = shutil.copytree(folder, store / folder.name) / "source/src/main.rs"
    damaged.write_text(emit_depth(PAIR.ordinary))
    with pytest.raises(ValueError, match="Invalid committed"):
        await build(artifact.plan, store=store)
    assert not list(store.glob("assessment-*"))
