"""Real release binaries on deterministic C04 peers, plus construction failure probes."""

import asyncio
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path
from typing import Literal

import pytest

from workshop.builder import artifact, compile
from workshop.builder.artifact import Artifact, build
from workshop.builder.compile import Recipe
from workshop.builder.depth import Depth, Units
from workshop.builder.generate import emit
from workshop.builder.inputs import file_digest
from workshop.builder.plan import Hybrid, Subscription, Trades, resolve
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import digest


def selection(
    encoding: Literal["json", "sbe"], fixed: bool, n: int, *, isolated: int | None = None
) -> Trades:
    return Trades(
        feed="bitget",
        market="spot",
        encoding=encoding,
        allocation=Hybrid(isolated=isolated) if isolated is not None else "one_connection",
        frame_limit=2 if isolated is not None else n,
        subscriptions=tuple(
            Subscription(
                symbol=symbol,
                revision=scale if fixed else 7,
                native="base",
                price_scale=scale if fixed else None,
                quantity_scale=scale + 1 if fixed else None,
                signed_size=not fixed,
            )
            for symbol, scale in (("BTCUSDT", 2), ("ETHUSDT", 4), ("SOLUSDT", 6))[:n]
        ),
    )


BASE = selection("json", False, 1)


def inspect(a: Artifact) -> None:
    folder = a.executable.parent
    source = (folder / "source/src/main.rs").read_text()
    spec = a.plan.specification
    assert isinstance(spec, Trades)
    assert source == emit(spec)
    if spec.allocation != "one_connection":
        hybrid = isinstance(spec.allocation, Hybrid)
        assert source.count("run::<Bitget, _, _, 1>") == (1 if hybrid else 2)
        assert source.count("run::<Bitget, _, _, 2>") == (1 if hybrid else 0)
        assert "run::<Bitget, _, _, 3>" not in source and "try_join!" in source
        assert '"catalog"' not in source and "is_loopback()" in source
    else:
        assert f"run::<Bitget, _, _, {len(spec.subscriptions)}>" in source
        assert "try_join!" not in source
    manifest = json.loads((folder / "manifest.json").read_text())
    assert manifest["build"] == digest(manifest["recipe"]) == a.build
    assert manifest["executable"] == a.sha256 == file_digest(a.executable)
    graph = "\n".join(manifest["recipe"]["graph"])
    assert "marketforge-trades v0.1.0 (./workshop/components/parsing/trades) normalize" in graph
    for name in (
        "conformance",
        "declarations",
        "live",
        "engine",
        "measurement",
        "http",
        "auth",
        "execution",
        "benchmarking",
    ):
        assert f"marketforge-{name} " not in graph
    receipt = json.loads(a.assessment.read_text())
    assert receipt["artifact"] == folder.name
    assert receipt["plan"] == json.loads(a.plan.snapshot())
    assert receipt["compiled"] and receipt["composition"] == "unverified"
    symbols = subprocess.check_output(["nm", "-C", a.executable], text=True)
    assert "generated_trades::live_trades::prepare" in symbols
    assert "trade_command" not in symbols
    assert "marketforge_subscription::Bybit," not in symbols


def peer(
    a: Artifact, binding: str, *, shared: Artifact | None = None, reverse: bool = False
) -> None:
    # Capture the actual independent test executable as well as all fixture sources.
    metadata = subprocess.check_output(
        [
            "cargo",
            "test",
            "--locked",
            "--offline",
            "-p",
            "marketforge-live",
            "--features",
            "live-trades",
            "--test",
            "live_trades",
            "--no-run",
            "--message-format=json",
        ],
        text=True,
        timeout=300,
    )
    messages = [json.loads(line) for line in metadata.splitlines()]
    (driver,) = (
        m["executable"]
        for m in messages
        if m.get("executable") and m["target"]["name"] == "live_trades"
    )
    spec = a.plan.specification
    assert isinstance(spec, Trades)
    assert (spec.allocation == "dedicated") == (shared is not None)
    case = "generated::dedicated" if shared else "generated::differential"
    if isinstance(spec.allocation, Hybrid):
        case = "generated::hybrid"
    env = {
        "MARKETFORGE_GENERATED_TRADES": str(a.executable),
        "C06_BINDING": binding,
        "C06_ENCODING": spec.encoding,
    }
    report: dict[str, object] = {
        "case": case,
        "binding": binding,
        "allocation": spec.model_dump(mode="json")["allocation"],
        "encoding": spec.encoding,
        "harness": file_digest(__file__),
        "fixture": file_digest("engine/src/live/tests/live_trades.rs"),
        "bitget": file_digest("engine/src/live/tests/support/bitget.rs"),
        "suite": file_digest("engine/src/live/tests/combined/generated.rs"),
        "driver": file_digest(driver),
        "assessment": file_digest(a.assessment),
        "plan": a.plan.identity,
        "build": a.build,
        "executable": a.sha256,
    }
    if isinstance(spec.allocation, Hybrid):
        env["C06_ISOLATED"] = str(spec.allocation.isolated)
        report.update(
            groups=spec.groups,
            dedicated=file_digest("engine/src/live/tests/combined/dedicated.rs"),
            hybrid=file_digest("engine/src/live/tests/combined/hybrid.rs"),
        )
    if shared is not None:
        env["C06_SHARED_TRADES"] = str(shared.executable)
        env["C06_REVERSED"] = "1" if reverse else "0"
        report.update(
            dedicated=file_digest("engine/src/live/tests/combined/dedicated.rs"),
            reversed=env["C06_REVERSED"],
        )
        if not reverse:
            report.update(
                shared_plan=shared.plan.identity,
                shared_assessment=file_digest(shared.assessment),
                shared_build=shared.build,
                shared_executable=shared.sha256,
            )
    result = subprocess.run(
        [driver, "--exact", case, "--ignored"],
        env=env,
        capture_output=True,
        text=True,
        timeout=90,
    )
    passed = (
        result.returncode == 0
        and "1 passed; 0 failed" in result.stdout
        and file_digest(driver) == report["driver"]
        and file_digest(a.executable) == report["executable"]
        and (shared is None or file_digest(shared.executable) == shared.sha256)
    )
    record = canonical({**report, "passed": passed})
    print(record)
    with tempfile.NamedTemporaryFile(dir=a.assessment.parent, mode="w") as staging:
        staging.write(record)
        staging.flush()
        target = a.assessment.parent / f"case-{digest(record)}.json"
        try:
            os.link(staging.name, target)
        except FileExistsError:
            assert target.read_text() == record
    assert passed, (result.stdout, result.stderr)


def concurrent_build(spec: Trades) -> Artifact:
    plan = asyncio.run(resolve(spec))

    async def race() -> tuple[Artifact, Artifact]:
        return await asyncio.gather(build(plan), build(plan))

    first, second = asyncio.run(race())
    assert first.reused or second.reused
    assert first.executable == second.executable
    assert first.assessment == second.assessment
    inspect(first)
    return first


@pytest.mark.parametrize("encoding", ["json", "sbe"])
@pytest.mark.parametrize("n", [1, 2])
@pytest.mark.parametrize("fixed", [False, True])
def test_release(encoding: Literal["json", "sbe"], n: int, fixed: bool) -> None:
    first = concurrent_build(selection(encoding, fixed, n))
    peer(first, ("fixed" if fixed else "decimal") + str(n))


@pytest.mark.parametrize(
    ("encoding", "fixed", "reverse"),
    [
        ("json", False, False),
        ("json", True, False),
        ("sbe", False, False),
        ("sbe", True, False),
        ("json", True, True),
    ],
)
def test_dedicated_release(encoding: Literal["json", "sbe"], fixed: bool, reverse: bool) -> None:
    spec = selection(encoding, fixed, 2)
    shared = asyncio.run(build(asyncio.run(resolve(spec))))
    symbols = spec.subscriptions[::-1] if reverse else spec.subscriptions
    pair = concurrent_build(
        spec.model_copy(update={"allocation": "dedicated", "subscriptions": symbols})
    )
    assert pair.plan.identity != shared.plan.identity
    assert pair.build != shared.build
    assert pair.assessment != shared.assessment
    assert pair.sha256 != shared.sha256
    peer(pair, "fixed2" if fixed else "decimal2", shared=shared, reverse=reverse)


@pytest.mark.parametrize(
    ("encoding", "fixed", "isolated"),
    [
        ("json", False, 1),
        ("json", True, 1),
        ("sbe", False, 1),
        ("sbe", True, 1),
        ("json", True, 0),
    ],
)
def test_hybrid_release(encoding: Literal["json", "sbe"], fixed: bool, isolated: int) -> None:
    hybrid = concurrent_build(selection(encoding, fixed, 3, isolated=isolated))
    peer(hybrid, "fixed3" if fixed else "decimal3")


def test_source_and_assessment_independence() -> None:
    plan = asyncio.run(resolve(BASE))
    artifact = asyncio.run(build(plan))
    revision = BASE.model_copy(update={"ack_ms": 2000, "frame_limit": None})
    adjusted = asyncio.run(build(asyncio.run(resolve(revision))))
    assert adjusted.reused and adjusted.executable == artifact.executable
    assert adjusted.assessment != artifact.assessment
    assert adjusted.command("127.0.0.1:123")[1:] == ("127.0.0.1:123", "2000", "none")
    assert emit(revision) == emit(BASE)
    assert emit(selection("json", True, 1)) != emit(BASE)
    assert emit(selection("sbe", False, 1)) != emit(BASE)
    mandatory = asyncio.run(resolve(BASE.model_copy(update={"require_verified": ("B03.1",)})))
    with pytest.raises(ValueError, match="unsatisfied"):
        asyncio.run(build(mandatory))
    edited = plan.model_copy(update={"dispatch": "registry interpreter"})
    with pytest.raises(ValueError, match="modified"):
        asyncio.run(build(edited))
    stale = plan.model_copy(update={"inputs": plan.inputs.model_copy(update={"source": "old"})})
    with pytest.raises(ValueError, match="differs"):
        asyncio.run(build(type(plan).model_validate_json(stale.model_dump_json())))
    symbol = '"; panic!(); // 💥'
    source = emit(
        BASE.model_copy(
            update={"subscriptions": (BASE.subscriptions[0].model_copy(update={"symbol": symbol}),)}
        )
    )
    assert "panic!" not in source and r"\u{1f4a5}" in source


@pytest.mark.parametrize(
    "file", ["generated-trades", "manifest.json", "source/src/main.rs", "source/Cargo.lock"]
)
def test_corrupt_copy_never_promoted(tmp_path: Path, file: str) -> None:
    plan = asyncio.run(resolve(BASE))
    original = asyncio.run(build(plan))
    store = tmp_path / "private"
    store.mkdir(mode=0o700)
    folder = original.executable.parent
    damaged = shutil.copytree(folder, store / folder.name) / file
    damaged.chmod(0o700)
    damaged.write_bytes(b"corrupt")
    with pytest.raises(ValueError, match="Invalid committed"):
        asyncio.run(build(plan, store=store))
    assert damaged.read_bytes() == b"corrupt"
    assert not list(store.glob("assessment-*"))
    assert file_digest(original.executable) == original.sha256


def test_linker_change_invalidates_cached_recipe(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    plan = asyncio.run(resolve(BASE))
    previous = asyncio.run(build(plan))
    folder = previous.executable.parent
    store = tmp_path / "private"
    store.mkdir(mode=0o700)
    shutil.copytree(folder, store / folder.name)
    prior = json.loads((folder / "manifest.json").read_text())["recipe"]["compiler"]["tools"]
    assert {"ld.lld", "rust-lld", "cc", "ld"} <= prior.keys()

    def changed(path: str | Path) -> str:
        return "0" * 64 if Path(path).name == "rust-lld" else file_digest(path)

    def miss(_source: Path, recipe: Recipe, _cache: Path) -> Path:
        assert recipe.identity != previous.build
        assert recipe.compiler.tools["rust-lld"] == "0" * 64
        raise InterruptedError("cache miss")

    monkeypatch.setattr(compile, "file_digest", changed)
    monkeypatch.setattr(artifact, "compile_release", miss)
    with pytest.raises(InterruptedError, match="cache miss"):
        asyncio.run(build(plan, store=store))
    assert list(store.iterdir()) == [store / folder.name]


@pytest.mark.parametrize(
    "spec",
    [
        BASE,
        Depth(
            venue="bybit",
            market="spot",
            feed="orderbook",
            depth=50,
            interval_ms=20,
            symbol="X",
            revision=7,
            native="base",
            price=Units(scale=2),
            quantity=Units(scale=2),
            storage="btree",
            capacity=50,
        ),
    ],
)
def test_compilation_and_commit_interruptions(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, spec: Trades | Depth
) -> None:
    plan = asyncio.run(resolve(spec))
    original = asyncio.run(build(plan))
    store = tmp_path / "private"

    def fail(_root: Path, _recipe: Recipe, _cache: Path) -> Path:
        raise subprocess.CalledProcessError(1, "cargo", stderr="binding failed")

    monkeypatch.setattr(artifact, "compile_release", fail)
    with pytest.raises(subprocess.CalledProcessError):
        asyncio.run(build(plan, store=store))
    (report,) = store.glob("failure-*")
    role = "session" if isinstance(spec, Depth) else "projection"
    assert json.loads(report.read_text())["bindings"][role] == plan.nodes[role].identity

    def changed(root: Path, _recipe: Recipe, _cache: Path) -> Path:
        (root / "src/session.rs").write_text("interrupted source")
        return original.executable

    monkeypatch.setattr(artifact, "compile_release", changed)
    with pytest.raises(ValueError, match="Invalid committed"):
        asyncio.run(build(plan, store=store))

    def stand_in(_root: Path, _recipe: Recipe, _cache: Path) -> Path:
        return original.executable

    def interrupt(_source: Path, _final: Path) -> None:
        raise InterruptedError

    monkeypatch.setattr(artifact, "compile_release", stand_in)
    monkeypatch.setattr(artifact, "_publish", interrupt)
    with pytest.raises(InterruptedError):
        asyncio.run(build(plan, store=store))
    assert list(store.iterdir()) == [report]
    monkeypatch.undo()
    assert asyncio.run(build(plan)).executable == original.executable


def test_cancel_and_interrupted_assessment(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    import threading

    plan = asyncio.run(resolve(BASE))
    original = asyncio.run(build(plan))
    store = tmp_path / "private"
    started = threading.Event()
    release = threading.Event()

    def compile_barrier(_root: Path, _recipe: Recipe, _cache: Path) -> Path:
        started.set()
        assert release.wait(5)
        return original.executable

    async def cancel() -> None:
        task = asyncio.create_task(build(plan, store=store))
        assert await asyncio.to_thread(started.wait, 15)
        task.cancel()
        release.set()
        with pytest.raises(asyncio.CancelledError):
            await task

    monkeypatch.setattr(artifact, "compile_release", compile_barrier)
    asyncio.run(cancel())
    assert not list(store.iterdir())

    def interrupt_receipt(source: Path, final: Path) -> Path:
        if final.name.startswith("assessment-"):
            raise InterruptedError
        return source.rename(final)

    monkeypatch.setattr(artifact, "_publish", interrupt_receipt)
    with pytest.raises(InterruptedError):
        asyncio.run(build(plan, store=store))
    (complete,) = store.iterdir()
    assert (complete / "manifest.json").is_file()
    assert file_digest(complete / original.executable.name) == original.sha256
    monkeypatch.undo()
    refreshed = asyncio.run(build(plan, store=store))
    assert refreshed.reused
    inspect(refreshed)


@pytest.mark.parametrize("shutdown", [False, True])
def test_staging_owns_lock_until_worker_exit(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, shutdown: bool
) -> None:
    import fcntl
    import threading
    from concurrent.futures import ThreadPoolExecutor

    from workshop.builder.plan import Plan

    store = tmp_path / "private"
    started = threading.Event()
    release = threading.Event()
    wrote = threading.Event()
    inspect_lock = threading.Event()

    def stage(_store: Path, staging: Path, _plan: Plan) -> tuple[Recipe, str, bool]:
        staging.mkdir()
        started.set()
        assert release.wait(10)
        (staging / "late").write_text("worker still owns staging")
        wrote.set()
        raise RuntimeError("late worker failure")

    monkeypatch.setattr(artifact, "_stage", stage)

    async def cancel() -> asyncio.Task[Artifact]:
        task = asyncio.create_task(build(await resolve(BASE), store=store))
        assert await asyncio.to_thread(started.wait, 15)
        task.cancel()
        await asyncio.sleep(0)  # Enter cancellation cleanup.
        loop = asyncio.get_running_loop()

        def probe(turns: int) -> None:
            # Let cancellation propagate through the shield and cleanup awaits.
            if turns:
                loop.call_soon(probe, turns - 1)
                return
            inspect_lock.set()

        loop.call_soon(probe, 8)
        if not shutdown:
            task.cancel()
            with pytest.raises(asyncio.CancelledError):
                await task
        return task  # asyncio.run cancels every remaining task on shutdown.

    # The controller remains alive even when Runner shuts the loop down.
    with ThreadPoolExecutor(max_workers=1) as controller:
        result = controller.submit(lambda: asyncio.run(cancel()))
        try:
            assert inspect_lock.wait(30)
            fd = os.open(store, os.O_DIRECTORY)
            try:
                with pytest.raises(BlockingIOError):
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            finally:
                os.close(fd)
        finally:
            release.set()
        task = result.result(timeout=10)
    assert wrote.is_set() and task.cancelled()
    assert not list(store.iterdir())
    fd = os.open(store, os.O_DIRECTORY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    finally:
        os.close(fd)
