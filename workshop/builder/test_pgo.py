"""Small synthetic SBE checks of the optional LLVM path, with no timing campaign."""

import json
import shutil
import struct
from dataclasses import replace
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.builder import artifact, compile, invocations, pgo
from workshop.builder.plan import Plan, resolve
from workshop.builder.test_shared_trio import trio
from workshop.conformance import trade_cases, trade_driver
from workshop.conformance.sources import file_digest
from workshop.registry.catalog import digest


def replay(first: int, stamp: int) -> pgo.Replay:
    def data(symbol: bytes) -> bytes:
        header = struct.pack("<4HbbQ6xHH", 16, 1003, 1, 5, -2, -3, stamp + 2000, 40, 2)
        return (
            header
            + b"".join(
                struct.pack("<4QB7x", stamp + i * 1000, first + i, 1234 + i, 123 + i, 1 - i)
                for i in range(2)
            )
            + b"\x07"
            + symbol
        )

    return pgo.Replay(
        digest(("synthetic", first, stamp)), (data(b"SOLUSDT"), data(b"BTCUSDT"), data(b"ETHUSDT"))
    )


def test_split() -> None:
    trace = replay(11, 11000)
    pgo.split((trace,), (replay(13, 13000),))
    for other in (
        trace,
        replay(12, 15000),
        replay(20, 12000),
        replay(20, 10000),
        replace(trace, acquisition=""),
        replace(trace, frames=(b"x", *trace.frames[1:])),
    ):
        with pytest.raises(ValueError):
            pgo.split((trace,), (other,))
    with pytest.raises(ValueError):
        pgo.split((), (trace,))


@pytest.mark.asyncio
async def test_profile_use() -> None:
    tool = shutil.which("llvm-profdata-21")
    if tool is None:
        pytest.skip("Requires LLVM 21 profile tools")
    plan = await resolve(trio("sbe", True))
    training = (replay(11, 11000), replay(13, 13000))

    async def compare(first: int) -> pgo.Comparison:
        return await pgo.compare(
            plan, training=training, holdout=(replay(first, 17000),), profdata=Path(tool)
        )

    first = await compare(17)
    assert first.baseline != first.candidate and first.profile.stat().st_size > 0
    data = json.loads(first.report.read_bytes())
    assert data["candidate"]["executable"] == file_digest(first.candidate)
    assert data["candidate"]["executable"] != file_digest(first.baseline)
    assert data["use"]["profile"] == {
        p.name: file_digest(p) for p in first.profile.parent.iterdir()
    }
    assert len(data["use"]["profile"]) == 3
    assert [case["name"] for case in data["controls"]] == ["Accepted", "Exhausted"]
    independent = file_digest(first.report)
    assert pgo.review(first, independent, training, (replay(17, 17000),)) == tuple(data["outputs"])
    with pytest.raises(ValueError, match="control pin"):
        pgo.review(first, "a" * 64, training, (replay(17, 17000),))
    with pytest.raises(ValueError, match="changed PGO"):
        pgo.review(first, independent, training, (replay(18, 17000),))

    def recheck(
        train: tuple[pgo.Replay, ...] = training,
        held: tuple[pgo.Replay, ...] = (replay(17, 17000),),
        profdata: Path = Path(tool),
        selected: Plan = plan,
    ) -> tuple[pgo.Comparison, tuple[str, ...]]:
        return pgo.recheck(
            selected, pin=independent, training=train, holdout=held, profdata=profdata
        )

    # Admission must reuse even the C04 driver and rerun only controls and holdout.
    with (
        patch.object(artifact, "build", side_effect=AssertionError("unexpected build")),
        patch.object(trade_driver, "driver_path", side_effect=AssertionError("unexpected Cargo")),
        patch.object(invocations, "build", side_effect=AssertionError("unexpected compilation")),
        patch.object(pgo, "merge_profiles", side_effect=AssertionError("unexpected merge")),
        patch.object(trade_cases, "observe", wraps=trade_cases.observe) as observe,
        patch.object(pgo, "replay", wraps=pgo.replay) as launch,
    ):
        assert recheck() == (replace(first, reused=True), tuple(data["outputs"]))
        assert [c.args[0].name for c in observe.call_args_list] == [
            "Accepted",
            "Accepted",
            "Exhausted",
            "Exhausted",
        ]
        assert [c.args for c in launch.call_args_list] == [
            (first.baseline, replay(17, 17000)),
            (first.candidate, replay(17, 17000)),
        ]
        launch.side_effect = observe.side_effect = AssertionError("unexpected execution")
        with pytest.raises(ValueError, match="changed PGO"):
            recheck(train=(replay(1, 1000), training[1]))
        with pytest.raises(ValueError, match="changed PGO"):
            recheck(train=(replace(training[0], acquisition="1" * 64), training[1]))
        with pytest.raises(ValueError, match="changed PGO"):
            recheck(held=(replay(19, 17000),))
        with pytest.raises(ValueError, match="merge tool"):
            recheck(profdata=Path("/usr/bin/true"))
        changed_plan = Plan.model_validate({**plan.model_dump(), "status": "incompatible"})
        assert changed_plan.identity == plan.identity
        with pytest.raises(ValueError, match="assessment changed"):
            recheck(selected=changed_plan)
        # Simulate eviction without disturbing other readers of the immutable entries.
        inventory = compile.workspace_files
        for missing, reason in (
            (first.profile.parent, "profile inventory"),
            (first.candidate.parent, "experimental build files"),
        ):

            def removed(path: Path, missing: Path = missing) -> set[str]:
                return set() if path == missing else inventory(path)

            with (
                patch.object(compile, "workspace_files", side_effect=removed),
                pytest.raises(ValueError, match=reason),
            ):
                recheck()

    # A consuming target must use the exact pinned profile and host units must stay ordinary.
    recipe = compile.Recipe.model_validate(data["baseline"])
    log = first.candidate.with_name("commands.json")
    commands = invocations.verify(first.candidate.parent, recipe, first.profile)
    assert data["use_commands"] == file_digest(log)
    flag = f"-Cprofile-use={first.profile}"
    foreign = (commands.rustc[0] + (flag,), *commands.rustc[1:])
    for units in (
        foreign,
        (commands.rustc[0], commands.rustc[-2], commands.rustc[-1]),
        (
            *commands.rustc[:-1],
            commands.rustc[-1] + ("-C", "panic=abort", "-C", "codegen-units=256"),
        ),
        (*commands.rustc[:-1], commands.rustc[-1] + ("--codegen=panic=abort",)),
        (*commands.rustc[:-1], commands.rustc[-1] + ("--extern", "extra=/missing.rlib")),
        (*commands.rustc[:-1], tuple(arg for arg in commands.rustc[-1] if arg != flag)),
        (
            *commands.rustc[:-1],
            tuple(arg if arg != flag else flag + ".other" for arg in commands.rustc[-1]),
        ),
        commands.rustc[:-1],
    ):
        with pytest.raises(ValueError):
            invocations.check(commands.model_copy(update={"rustc": units}), recipe, first.profile)

    def malformed(select: list[int]) -> invocations.Commands:
        return commands.model_copy(
            update={
                "units": tuple(commands.units[i] for i in select),
                "rustc": tuple(commands.rustc[i] for i in select),
            }
        )

    all_indices = list(range(len(commands.units)))
    script = next(i for i, unit in enumerate(commands.units) if unit.kind == "custom-build")
    for selected in ([0, -2, -1], [0, *all_indices], [i for i in all_indices if i != script]):
        with pytest.raises(ValueError):
            invocations.check(malformed(selected), recipe, first.profile)

    def wrong_digest(path: Path | str) -> str:
        return "f" * 64 if Path(path) == log else file_digest(path)

    with (
        patch.object(pgo, "file_digest", side_effect=wrong_digest),
        patch.object(pgo, "replay", side_effect=AssertionError("unexpected execution")),
        pytest.raises(ValueError, match="Cached compiler receipt changed"),
    ):
        await compare(17)
    warm = await compare(21)
    assert warm.reused and warm.profile == first.profile and warm.report != first.report
    assert data["outputs"] != json.loads(warm.report.read_bytes())["outputs"]

    # Observe corruption without modifying any committed profile bytes.
    def changed(path: Path | str) -> str:
        return "f" * 64 if Path(path).suffix == ".profraw" else file_digest(path)

    with (
        patch.object(pgo, "file_digest", side_effect=changed),
        pytest.raises(ValueError, match="cached profiles"),
    ):
        await compare(17)
    with (
        patch.object(pgo, "replay", side_effect=[("baseline", "1"), ("changed", "1")]),
        pytest.raises(ValueError, match="Holdout differs"),
    ):
        await compare(17)


def test_bad_tool_and_profile_set(tmp_path: Path) -> None:
    from workshop.builder.compile import Compiler, Recipe

    compiler = Compiler(
        rustc="LLVM version: 1.2.3", cargo="fixture", target="target", environment="env", tools={}
    )
    with pytest.raises(ValueError, match="Incompatible LLVM"):
        pgo.tool_identity(Path("/usr/bin/echo"), Recipe(compiler=compiler, files={}, graph=()))
    (tmp_path / "0.profraw").write_bytes(b"fixture")
    (tmp_path / "1.profraw").hardlink_to(tmp_path / "0.profraw")
    with pytest.raises(ValueError, match="workspace member"):
        pgo.merge_profiles(Path("/missing"), tmp_path, 2)
