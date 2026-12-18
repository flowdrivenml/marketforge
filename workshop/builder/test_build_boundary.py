"""Contract checks at the generated compiler and launch boundaries."""

import asyncio
import os
import socket
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.builder import compile
from workshop.builder.artifact import Artifact, build, discard_intermediates
from workshop.builder.inputs import Inputs, file_digest
from workshop.builder.plan import resolve
from workshop.builder.test_artifact import BASE
from workshop.conformance.bybit_reset import fixture
from workshop.registry.catalog import digest


@pytest.mark.parametrize("name", ["src/main.rs", "Cargo.lock"])
def test_writable_projection_refuses_hard_links(tmp_path: Path, name: str) -> None:
    root = tmp_path / "source"
    external = tmp_path / "other" / name
    external.parent.mkdir(parents=True)
    external.write_bytes(b"independent projection")
    member = root / name
    member.parent.mkdir(parents=True)
    member.hardlink_to(external)
    with (
        patch.object(compile.Compiler, "host") as compiler,
        patch.object(compile, "_tree") as tree,
        pytest.raises(ValueError, match="workspace"),
    ):
        compile.prepare(root, BASE)
    assert external.read_bytes() == b"independent projection"
    assert not (root / "Cargo.toml").exists()
    compiler.assert_not_called()
    tree.assert_not_called()


def test_stale_compiler_inputs(tmp_path: Path) -> None:
    root = tmp_path / "source"
    cache = tmp_path / "cargo"
    recipe = compile.prepare(root, BASE)
    relative = Path(os.path.relpath(root))
    assert compile.prepare(relative, BASE) == recipe
    with (
        patch.object(compile.Compiler, "host", return_value=recipe.compiler),
        patch.object(compile, "_output", return_value="\n".join(recipe.graph)) as invocation,
    ):
        for name in ("src/main.rs", "Cargo.lock", "src/session.rs"):
            path = root / name
            original = path.read_bytes()
            path.write_bytes(original + b"\n")
            with pytest.raises(ValueError, match="source"):
                compile.compile_release(root, recipe, cache)
            path.write_bytes(original)
        compiler = recipe.compiler.model_copy(update={"cargo": "different toolchain"})
        for update in ({"compiler": compiler}, {"graph": recipe.graph[:-1]}):
            with pytest.raises(ValueError, match="compiler|graph"):
                compile.compile_release(root, recipe.model_copy(update=update), cache)

        (root / "build.rs").write_text("fn main() {}")
        with pytest.raises(ValueError, match="workspace"):
            compile.compile_release(root, recipe, cache)
        with pytest.raises(ValueError, match="workspace"):
            compile.prepare(root, BASE)
        assert [call.args[1:3] for call in invocation.call_args_list] == [("cargo", "tree")]
    assert not cache.exists()


@pytest.mark.asyncio
async def test_literal_launch_arguments(tmp_path: Path) -> None:
    exe = tmp_path / "generated"
    exe.write_text("command validation only")
    exe.chmod(0o500)
    for spec in (BASE, fixture("prefix")):
        item = Artifact(await resolve(spec), "build", exe, file_digest(exe), tmp_path, False)
        peer = "127.0.0.2:1"
        http = None if spec == BASE else "[::1]:65535"
        assert item.command(peer, http=http)[1] == peer
        if http is None:
            assert item.command("catalog")[1] == "catalog"
        else:
            with pytest.raises(ValueError):
                item.command("catalog", http=http)
        for invalid in ("0.0.0.0:1", "127.0.0.1:0", "[::1%1]:80", "127.0.0.1:+1"):
            with pytest.raises(ValueError):
                item.command(invalid, http=http)
            if http:
                with pytest.raises(ValueError):
                    item.command(peer, http=invalid)


def test_tool_timeout_retires_descendant(tmp_path: Path) -> None:
    # Simulate a driver still waiting for a long-lived compiler when it times out.
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind("")
        listener.listen()
        listener.settimeout(1)
        driver = tmp_path / "driver"
        driver.write_text(
            f"#!{sys.executable}\n"
            "import os, socket, time\n"
            "if os.fork() == 0:\n"
            "    peer = socket.socket(socket.AF_UNIX)\n"
            f"    peer.connect({listener.getsockname()!r})\n"
            "time.sleep(10)\n"
        )
        driver.chmod(0o700)
        with (
            patch.object(compile, "_environment", return_value={"RUSTC": str(driver)}),
            patch.object(compile, "_TOOL_TIMEOUT", 1),
            pytest.raises(subprocess.TimeoutExpired),
        ):
            compile.Compiler.host(tmp_path)
        with listener.accept()[0] as child:
            child.settimeout(1)
            assert child.recv(1) == b""


@pytest.mark.asyncio
async def test_discard_intermediates(tmp_path: Path) -> None:
    plan = await resolve(BASE)
    original = await build(plan)
    store = tmp_path / "store"
    with patch("workshop.builder.artifact.compile_release", return_value=original.executable):
        item = await build(plan, store=store)
    assert not await discard_intermediates(item)
    intermediate = store / "intermediate"
    intermediate.mkdir()
    recipe = compile.prepare(tmp_path / "projection", BASE)
    cache = intermediate / digest(recipe.compiler.model_dump())
    other = intermediate / "unrelated"
    other.mkdir()
    cache.symlink_to(other)
    with pytest.raises(ValueError, match="private Cargo"):
        await discard_intermediates(item)
    cache.unlink()
    cache.mkdir()
    with pytest.raises(ValueError, match="Unrecognized"):
        await discard_intermediates(item)
    (cache / "CACHEDIR.TAG").write_text("Signature: 8a477f597d28d172789f06886806bc55\n")
    assert await discard_intermediates(item)
    assert other.is_dir() and not cache.exists()
    again = await build(plan, store=store)
    assert again.reused and again.assessment == item.assessment and again.sha256 == item.sha256
    item.assessment.unlink()
    item.assessment.mkdir()
    with pytest.raises(ValueError, match="Corrupt assessment"):
        await build(plan, store=store)


@pytest.mark.asyncio
async def test_cancel_during_final_validation(tmp_path: Path) -> None:
    plan = await resolve(BASE)
    original = await build(plan)
    store = tmp_path / "store"
    loop = asyncio.get_running_loop()

    def cancel() -> Inputs:
        # A caller can request cancellation while the final Cargo lookup runs.
        loop.call_soon_threadsafe(publishing.cancel)
        return plan.inputs

    with (
        patch("workshop.builder.artifact.compile_release", return_value=original.executable),
        patch("workshop.builder.artifact.current", side_effect=cancel),
    ):
        publishing = asyncio.create_task(build(plan, store=store))
        with pytest.raises(asyncio.CancelledError):
            await publishing
    assert not list(store.iterdir())
