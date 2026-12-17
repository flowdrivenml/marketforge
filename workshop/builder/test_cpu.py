"""Contract boundaries and native differential controls for the local v2 profile."""

import asyncio
import logging
import subprocess
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.builder import artifact, cpu
from workshop.builder.artifact import build
from workshop.builder.compile import Compiler, Recipe, compile_release, prepare
from workshop.builder.plan import resolve
from workshop.builder.test_artifact import peer
from workshop.builder.test_depth_pair import evidence, paired, run
from workshop.builder.test_profiles import TRADE, recipe


@pytest.mark.parametrize("depth", [False, True])
def test_local_release(
    tmp_path: Path, depth: bool, caplog: pytest.LogCaptureFixture, monkeypatch: pytest.MonkeyPatch
) -> None:
    try:
        Compiler.host(tmp_path, "x86-64-v2")
    except cpu.CpuUnavailable as error:
        pytest.skip(str(error))
    store = tmp_path / "store"
    plan = asyncio.run(resolve(paired("prefix") if depth else TRADE))
    baseline = asyncio.run(build(plan))
    with caplog.at_level(logging.DEBUG, logger="workshop.builder.compile"):
        local = asyncio.run(build(plan, store=store, profile="x86-64-v2"))
    invocations = [
        line
        for name, _, message in caplog.record_tuples
        if name == "workshop.builder.compile"
        for line in message.splitlines()
        if "rustc --crate-name" in line
    ]
    target = [line for line in invocations if f"--target {cpu.TARGET}" in line]
    assert len(target) > 1 and len(invocations) > len(target)
    current = recipe(local)
    assert any("--crate-name " + current.binary.replace("-", "_") + " " in line for line in target)
    for line in invocations:
        assert (cpu.FLAG in line) == (line in target)
        assert "target-feature" not in line and "lto=thin" not in line
    assert local.cpu == current.compiler.cpu == cpu.Cpu()
    assert baseline.cpu is None and local.build != baseline.build
    generic = recipe(baseline)
    assert generic.files == current.files and generic.graph == current.graph
    print(
        current.binary,
        local.build,
        local.sha256,
        len(target),
        len(invocations) - len(target),
        flush=True,
    )
    again = asyncio.run(build(plan, store=store, profile="x86-64-v2"))
    assert again.reused and again.cpu == local.cpu
    if depth:
        cases = ["ordinary-first", "rpi-first", "wrong-ack", "gap", "checksum"]
        assert [run(local, case) for case in cases] == [run(baseline, case) for case in cases]
        evidence(local, cases)
    else:
        for item in (baseline, local):
            item.command("127.0.0.1:8080")
            peer(item, "fixed1")

    def denied(_: cpu.Cpu) -> None:
        raise cpu.CpuUnavailable("capability lost")

    monkeypatch.setattr(cpu, "preflight", denied)
    with pytest.raises(cpu.CpuUnavailable):
        again.command("127.0.0.1:8080")
    with pytest.raises(cpu.CpuUnavailable):
        asyncio.run(build(plan, store=store, profile="x86-64-v2"))
    assert baseline.command("127.0.0.1:8080")


def test_compiler_requirements() -> None:
    features = ["cmpxchg16b", "fxsr", "popcnt", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]
    cfg = "\n".join(f'target_feature="{name}"' for name in features)
    assert cpu.requirements(cpu.TARGET, cfg) == cpu.Cpu()
    for target, output in (
        ("aarch64-unknown-linux-gnu", cfg),
        (cpu.TARGET, ""),
        (cpu.TARGET, cfg.replace("sse3", "other")),
        (cpu.TARGET, cfg + '\ntarget_feature="avx2"'),
    ):
        with pytest.raises(cpu.CpuUnavailable):
            cpu.requirements(target, output)


def test_processor_evidence(monkeypatch: pytest.MonkeyPatch) -> None:
    flags = "lm fpu cx8 cmov fxsr mmx syscall sse sse2 cx16 lahf_lm popcnt pni sse4_1 sse4_2 ssse3"
    first = f"processor : 0\nflags : {flags}"
    second = f"processor : 2\nflags : {flags}"
    both = first + "\n\n" + second
    monkeypatch.setattr(cpu.platform, "system", lambda: "Linux")
    monkeypatch.setattr(cpu.platform, "machine", lambda: "x86_64")

    def affinity(_: int) -> set[int]:
        return {0}

    def online(_: str) -> int:
        return 2

    monkeypatch.setattr(cpu.os, "sched_getaffinity", affinity)
    monkeypatch.setattr(cpu.os, "sysconf", online)
    with patch.object(Path, "read_text", return_value=both):
        cpu.preflight(cpu.Cpu())
        with pytest.raises(cpu.CpuUnavailable):
            cpu.preflight(cpu.Cpu().model_copy(update={"linux_flags": ()}))
        with (
            patch.object(cpu.os, "sched_getaffinity", side_effect=[{0}, {2}]),
            pytest.raises(cpu.CpuUnavailable, match="changed"),
        ):
            cpu.preflight(cpu.Cpu())
    for invalid in (
        "",
        first,
        both.replace("2\n", "0\n"),
        both.replace("0\n", "1\n"),
        both + "\nflags : " + flags,
        first + "\n\n" + second.replace("lahf_lm", ""),
        both.replace("pni", ""),
        both.replace("cx16", ""),
    ):
        with (
            patch.object(Path, "read_text", return_value=invalid),
            pytest.raises(cpu.CpuUnavailable),
        ):
            cpu.preflight(cpu.Cpu())
    with patch.object(Path, "read_text", side_effect=OSError), pytest.raises(cpu.CpuUnavailable):
        cpu.preflight(cpu.Cpu())


def test_cpu_publication(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    try:
        Compiler.host(tmp_path, "x86-64-v2")
    except cpu.CpuUnavailable as error:
        pytest.skip(str(error))
    plan = asyncio.run(resolve(TRADE))
    baseline = asyncio.run(build(plan))
    store = tmp_path / "store"
    caches: list[Path] = []

    def link(_root: Path, recipe: Recipe, cache: Path) -> Path:
        caches.append(cache)
        if recipe.compiler.cpu and len(caches) == 2:
            raise subprocess.CalledProcessError(1, "cargo", stderr="failure")
        return baseline.executable

    monkeypatch.setattr(artifact, "compile_release", link)
    generic = asyncio.run(build(plan, store=store))
    with pytest.raises(subprocess.CalledProcessError):
        asyncio.run(build(plan, store=store, profile="x86-64-v2"))
    assert list(store.glob("assessment-*")) == [generic.assessment]
    other = asyncio.run(build(plan, store=store, profile="x86-64-v2"))
    assert caches[0] != caches[1] == caches[2]
    assert generic.build != other.build and generic.sha256 == other.sha256
    assert generic.assessment != other.assessment
    for target in (other.executable.parent / "manifest.json", other.executable):
        contents = target.read_bytes()
        target.chmod(0o700)
        target.write_bytes(b"corrupt")
        with pytest.raises(ValueError, match="Invalid committed build contents"):
            asyncio.run(build(plan, store=store, profile="x86-64-v2"))
        target.write_bytes(contents)
    assert asyncio.run(build(plan, store=store)).reused


def test_reject_conflicting_recipes(tmp_path: Path) -> None:
    generic = prepare(tmp_path, TRADE)
    assert "cpu" not in generic.compiler.model_dump()
    for update in ({"cpu": cpu.Cpu()}, {"profile": "x86-64-v2"}):
        compiler = generic.compiler.model_copy(update=update)
        with pytest.raises(ValueError, match="CPU"):
            compile_release(
                tmp_path, generic.model_copy(update={"compiler": compiler}), tmp_path / "cache"
            )
    assert not (tmp_path / "cache").exists()


def test_unavailable_tool(tmp_path: Path) -> None:
    with (
        patch(
            "workshop.builder.compile._output",
            side_effect=[f"host: {cpu.TARGET}", FileNotFoundError("rustc unavailable")],
        ),
        pytest.raises(FileNotFoundError),
    ):
        prepare(tmp_path, TRADE, profile="x86-64-v2")
    assert not (tmp_path / "Cargo.lock").exists()
