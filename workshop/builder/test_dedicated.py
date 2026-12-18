"""Construction and command boundaries for multi-owner diagnostics."""

import asyncio
import shutil
import socket
import subprocess
from pathlib import Path

import pytest

from workshop.builder.artifact import Artifact, build
from workshop.builder.generate import emit, validate
from workshop.builder.inputs import file_digest
from workshop.builder.plan import Hybrid, Subscription, Trades, resolve
from workshop.builder.test_artifact import selection

PAIR = selection("json", False, 2).model_copy(update={"allocation": "dedicated"})
HYBRID = Trades(
    feed="bitget",
    market="spot",
    encoding="json",
    subscriptions=(*PAIR.subscriptions, Subscription(symbol="SOLUSDT", revision=9, native="base")),
    allocation=Hybrid(isolated=1),
    frame_limit=2,
)


@pytest.fixture(
    scope="module",
    params=[PAIR, HYBRID, HYBRID.model_copy(update={"allocation": "dedicated_trio"})],
    ids=["dedicated", "hybrid", "trio"],
)
def pair(request: pytest.FixtureRequest) -> Artifact:
    return asyncio.run(build(asyncio.run(resolve(request.param))))


def test_single_connection_peer_validation() -> None:
    single = asyncio.run(build(asyncio.run(resolve(selection("json", False, 1)))))
    assert single.command("catalog")[1] == "catalog"
    for peer in ("127.0.0.1:0", "[::1%1]:123", "192.0.2.1:123"):
        result = subprocess.run(
            [single.executable, peer, "100", "1"],
            cwd="/",
            env={},
            capture_output=True,
            timeout=5,
        )
        assert result.returncode == 1 and not result.stdout
        assert b"expected a loopback peer with nonzero port" in result.stderr


def test_command_boundaries(pair: Artifact) -> None:
    for peer in ("127.0.0.1:1234", "127.0.0.2:1", "[::1]:65535"):
        assert pair.command(peer)[1:] == (peer, "10000", "2")
    for invalid in (
        "",
        "catalog",
        "localhost:8080",
        "192.0.2.1:80",
        "[::]:123",
        "[::1%1]:123",
        "::1:123",
        "127.0.0.1:0",
        "127.0.0.1:65536",
        "127.0.0.1:+1",
        "127.0.0.1: 1",
    ):
        with pytest.raises(ValueError):
            pair.command(invalid)
    with pytest.raises(ValueError, match="HTTP"):
        pair.command("127.0.0.1:1234", http="127.0.0.1:1234")

    # Test the executable independently of the Python command helper. Use a
    # listening socket to distinguish rejected settings from failed handshakes.
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.setblocking(False)
        local = f"127.0.0.1:{listener.getsockname()[1]}"
        for args in (
            [],
            [local, "100", "1", "extra"],
            [local, "0", "1"],
            [local, "100", "0"],
            [local, "bad", "none"],
            [local, "100", "-1"],
            ["127.0.0.1:0", "100", "1"],
            ["[::1%1]:123", "100", "1"],
            ["localhost:1", "100", "1"],
        ):
            result = subprocess.run(
                [pair.executable, *args], cwd="/", env={}, capture_output=True, timeout=5
            )
            assert result.returncode == 1 and not result.stdout and result.stderr, args
            with pytest.raises(BlockingIOError):
                listener.accept()


def test_paired_eligibility_and_reuse(pair: Artifact, tmp_path: Path) -> None:
    spec = pair.plan.specification
    assert isinstance(spec, Trades)
    revision = spec.model_copy(update={"ack_ms": 2000, "frame_limit": None})
    adjusted = asyncio.run(build(asyncio.run(resolve(revision))))
    assert adjusted.reused and adjusted.executable == pair.executable
    assert adjusted.assessment != pair.assessment
    assert adjusted.command("[::1]:123")[1:] == ("[::1]:123", "2000", "none")
    assert emit(revision) == emit(spec)

    mandatory = spec.model_copy(update={"require_verified": ("B03.1",)})
    with pytest.raises(ValueError, match="unsatisfied"):
        asyncio.run(build(asyncio.run(resolve(mandatory))))
    plan = pair.plan
    with pytest.raises(ValueError, match="modified"):
        asyncio.run(build(plan.model_copy(update={"execution": "single"})))
    swapped = plan.model_copy(update={"wiring": plan.wiring[::-1]})
    with pytest.raises(ValueError, match="differs"):
        asyncio.run(build(type(plan).model_validate_json(swapped.model_dump_json())))

    store = tmp_path / "private"
    store.mkdir(mode=0o700)
    folder = pair.executable.parent
    source = shutil.copytree(folder, store / folder.name) / "source/src/main.rs"
    source.write_text(emit(selection("json", False, 2)))
    with pytest.raises(ValueError, match="Invalid committed"):
        asyncio.run(build(plan, store=store))
    assert not list(store.glob("assessment-*"))
    assert file_digest(pair.executable) == pair.sha256


@pytest.mark.parametrize("role", ["0.requests", "1.heartbeat"])
def test_owner_role_validation(pair: Artifact, role: str) -> None:
    nodes = dict(pair.plan.nodes)
    del nodes[role]
    with pytest.raises(ValueError, match="Unsupported static composition"):
        validate(pair.plan.model_copy(update={"nodes": nodes}))
    nodes[role] = nodes["1.socket"]
    with pytest.raises(ValueError, match=role):
        validate(pair.plan.model_copy(update={"nodes": nodes}))


def test_repartition_same_instruments() -> None:
    moved = HYBRID.model_copy(update={"allocation": Hybrid(isolated=0)})
    middle = asyncio.run(build(asyncio.run(resolve(HYBRID))))
    first = asyncio.run(build(asyncio.run(resolve(moved))))
    assert middle.plan.identity != first.plan.identity
    assert middle.build != first.build
    assert middle.assessment != first.assessment
    assert middle.sha256 != first.sha256
    for artifact, shared, single in ((middle, (0, 2), 1), (first, (1, 2), 0)):
        source = (artifact.executable.parent / "source/src/main.rs").read_text()
        assert f"config(), [settings[{shared[0]}], settings[{shared[1]}]]" in source
        assert f"config(), [settings[{single}]]" in source
        assert file_digest(artifact.executable) == artifact.sha256

    # Even a re-serialized plan cannot use old wiring with a fresh allocation.
    stale = middle.plan.model_copy(update={"specification": moved})
    with pytest.raises(ValueError, match="differs"):
        asyncio.run(build(type(stale).model_validate_json(stale.model_dump_json())))
