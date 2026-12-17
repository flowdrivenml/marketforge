"""Portable compiler profiles on fixed, independently checked diagnostic cases."""

import asyncio
import json
import logging
import subprocess
from pathlib import Path
from typing import cast

import pytest

from forge.tui.build_inventory import detail, scan
from workshop.benchmarking.composition.build import projected_recipe
from workshop.builder import artifact
from workshop.builder.artifact import Artifact, build
from workshop.builder.compile import Profile, Recipe, compile_release, prepare
from workshop.builder.inputs import ROOT, file_digest
from workshop.builder.plan import Limits, resolve
from workshop.builder.test_artifact import peer, selection
from workshop.builder.test_depth_pair import Trace, evidence, paired, run

TRADE = selection("json", True, 1)


def recipe(a: Artifact) -> Recipe:
    manifest = json.loads((a.executable.parent / "manifest.json").read_text())
    result = Recipe.model_validate(manifest["recipe"])
    assert result.identity == a.build == manifest["build"]
    assert manifest["executable"] == a.sha256 == file_digest(a.executable)
    return result


@pytest.mark.parametrize("depth", [False, True])
def test_profiles(tmp_path: Path, depth: bool, caplog: pytest.LogCaptureFixture) -> None:
    store = tmp_path / "target/workshop" / ("depth" if depth else "trades")
    spec = (
        paired("prefix").model_copy(update={"limits": Limits(sockets=2, book_slots=1600)})
        if depth
        else TRADE
    )
    plan = asyncio.run(resolve(spec))
    profiles: tuple[Profile, ...] = ("release", "thin-lto")
    results: dict[Profile, Recipe] = {}
    traces: list[list[Trace]] = []
    for profile in reversed(profiles) if depth else profiles:
        caplog.clear()
        with caplog.at_level(logging.DEBUG, logger="workshop.builder.compile"):
            a = asyncio.run(build(plan, store=store, profile=profile))
        assert not a.reused
        current = recipe(a)
        assert current.compiler.profile == profile
        results[profile] = current
        invocations = [
            line
            for name, _, message in caplog.record_tuples
            if name == "workshop.builder.compile"
            for line in message.splitlines()
            if "rustc --crate-name" in line and f"--target {current.compiler.target}" in line
        ]
        (final,) = [
            line
            for line in invocations
            if "--crate-name " + current.binary.replace("-", "_") + " " in line
        ]
        assert " -C opt-level=3 " in final
        assert all(
            "target-cpu" not in line and "target-feature" not in line for line in invocations
        )
        lto = [flag for flag in final.split() if flag.startswith("lto")]
        assert lto == (["lto=thin"] if profile == "thin-lto" else [])
        print(profile, current.identity, final, flush=True)
        again = asyncio.run(build(plan, store=store, profile=profile))
        assert again.reused and again.assessment == a.assessment
        if depth:
            scenarios = ["ordinary-first", "rpi-first", "wrong-ack", "gap", "checksum"]
            traces.append([run(a, scenario) for scenario in scenarios])
            evidence(a, scenarios)
        else:
            peer(a, "fixed1")
    selections = {plan.identity}
    if depth:
        assert traces[0] == traces[1]
        # Exercise admission against both populated caches. A tighter refusal
        # must leave no receipt. A looser ceiling can reuse both executables.
        for slots in (1599, 1601):
            changed = paired("prefix").model_copy(
                update={"limits": Limits(sockets=2, book_slots=slots)}
            )
            other = asyncio.run(resolve(changed))
            assert other.identity != plan.identity
            for profile in profiles:
                if slots == 1599:
                    with pytest.raises(ValueError, match="book_slots"):
                        asyncio.run(build(other, store=store, profile=profile))
                else:
                    reused = asyncio.run(build(other, store=store, profile=profile))
                    selections.add(other.identity)
                    assert reused.reused and reused.build == results[profile].identity
    before = {p: p.stat().st_mtime_ns for p in store.rglob("*")}
    page = scan(tmp_path)
    assert not page.issues and page.total == (4 if depth else 2)
    assert {row.profile for row in page.rows} == set(profiles)
    assert {row.selection for row in page.rows} == selections
    for row in page.rows:
        assert detail(tmp_path, row.key) == row and not row.error
        assert row.build == results[cast(Profile, row.profile)].identity
        assert row.roles == tuple(sorted(plan.nodes))
        if depth:
            assert (
                "book_slots=1600" if row.selection == plan.identity else "book_slots=1601"
            ) in row.limits
    assert before == {p: p.stat().st_mtime_ns for p in store.rglob("*")}
    baseline, candidate = results["release"], results["thin-lto"]
    assert baseline.identity != candidate.identity
    assert baseline.graph == candidate.graph
    assert baseline.compiler == candidate.compiler.model_copy(update={"profile": "release"})
    assert baseline.files.keys() == candidate.files.keys()
    assert [k for k in baseline.files if baseline.files[k] != candidate.files[k]] == ["Cargo.toml"]


def test_profile_inputs(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    with pytest.raises(ValueError, match="Unknown compiler profile"):
        prepare(tmp_path, TRADE, profile=cast(Profile, "-C target-cpu=native"))
    default = prepare(tmp_path, TRADE)
    monkeypatch.setenv("CARGO_PROFILE_RELEASE_LTO", "fat")
    monkeypatch.setenv("RUSTFLAGS", "-C target-cpu=native")
    assert prepare(tmp_path, TRADE, profile="release") == default
    thin = prepare(tmp_path, TRADE, profile="thin-lto")
    for wrong in (default, thin.model_copy(update={"compiler": default.compiler})):
        with pytest.raises(ValueError, match="conflicts"):
            compile_release(tmp_path, wrong, tmp_path / "cache")


def test_profile_publication(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    plan = asyncio.run(resolve(TRADE))
    baseline = asyncio.run(build(plan))
    store = tmp_path / "store"

    def failure(_root: Path, spec: Recipe, _cache: Path) -> Path:
        assert spec.compiler.profile == "thin-lto"
        raise subprocess.CalledProcessError(1, "cargo", stderr="candidate failed")

    def identical(_root: Path, _recipe: Recipe, _cache: Path) -> Path:
        return baseline.executable

    # Simulate the same linked bytes under distinct recipes in a disposable store.
    monkeypatch.setattr(artifact, "compile_release", identical)
    original = asyncio.run(build(plan, store=store))
    assert original.build == baseline.build
    monkeypatch.setattr(artifact, "compile_release", failure)
    with pytest.raises(subprocess.CalledProcessError):
        asyncio.run(build(plan, profile="thin-lto", store=store))
    assert list(store.glob("assessment-*")) == [original.assessment]
    assert [p for p in store.iterdir() if p.is_dir()] == [original.executable.parent]
    monkeypatch.setattr(artifact, "compile_release", identical)
    candidate = asyncio.run(build(plan, profile="thin-lto", store=store))
    assert candidate.build != original.build and candidate.sha256 == original.sha256
    assert candidate.assessment != original.assessment
    for target in (candidate.executable.parent / "manifest.json", candidate.executable):
        contents = target.read_bytes()
        target.chmod(0o700)
        target.write_bytes(b"corrupt")
        with pytest.raises(ValueError, match="Invalid committed build contents"):
            asyncio.run(build(plan, profile="thin-lto", store=store))
        target.write_bytes(contents)
    assert asyncio.run(build(plan, store=store)).reused


def test_e08_construction(tmp_path: Path) -> None:
    for arm in ("generated", "hand"):
        folder = tmp_path / arm
        projected = projected_recipe(folder, TRADE, arm)
        assert projected.compiler.profile == "release"
        assert compile_release(folder, projected, ROOT / "target/workshop/e08-fixture").is_file()
