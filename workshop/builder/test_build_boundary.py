"""Contract checks at the generated compiler and launch boundaries."""

import socket
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.builder import compile
from workshop.builder.artifact import Artifact
from workshop.builder.inputs import file_digest
from workshop.builder.plan import resolve
from workshop.builder.test_artifact import BASE
from workshop.conformance.bybit_reset import fixture


def test_stale_compiler_inputs(tmp_path: Path) -> None:
    root = tmp_path / "source"
    cache = tmp_path / "cargo"
    recipe = compile.prepare(root, BASE)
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
