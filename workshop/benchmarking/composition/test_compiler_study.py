"""Synthetic clocks and fixture files only. No timing trials."""

import json
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.benchmarking import matched
from workshop.benchmarking.composition import compiler_study as study
from workshop.builder import compile, invocations
from workshop.conformance.evidence import canonical
from workshop.conformance.sources import LoadedSource, file_digest
from workshop.registry.catalog import digest

CONDITIONS = study.Conditions(
    node="lab",
    compiler="1" * 64,
    objective="scheduled-completion-p99-ns",
    isolation="exclusive",
    noise="quiet",
)


def sample(mode: str, delay: int, start: int = 1_000_000_000) -> bytes:
    control = mode in ("delay", "error")
    count = 32 if control else 4096
    interval = 320000 if control else 16000000
    checksum, expected = matched.reference(study.CASE)
    workload = matched.schedule(study.CASE, checksum, 1000)
    if control:
        workload, expected = matched.control_reference(study.CASE, False)
    rows: list[list[int]] = []
    last = 0
    for i in range(count):
        due = start + i // 16 * interval
        received = max(last, due)
        last = received + (10_000_000 if i == 0 and mode == "delay" else delay)
        rows.append([due, due, received, received, last])
    return canonical(
        dict(
            terminal="ok",
            mode=mode,
            invalidated=1,
            workload=workload,
            rows=rows,
            actual=expected,
            expected=expected,
            diagnostic="Error: Integrity(Decode)\n" if mode == "error" else "",
            refused=0,
            unfinished=0,
            admitted=count,
            offered=count,
            committed=count,
            clock_ns=1,
            observer_ns=1,
            warmup_ns=200000 if control else 250000000,
            peak=32,
            retained=12,
            allocations=1,
            cold_ns=1000,
            upgrade_ns=1000,
            subscription_ns=1000,
        )
    ).encode()


def test_reference_rows() -> None:
    assert study.check(sample("delay", 1), "delay")[1] is None
    assert study.check(sample("error", 1), "error")[1] is None
    raw = sample("sample", 100)
    assert study.check(raw, "sample-1")[1] == 1600
    for mode, value, epoch in (
        ("delay", sample("delay", 1), 999_680_000),
        ("sample-1", raw, 744_000_000),
    ):
        earliest = epoch - 2_003_000
        study.check(value, mode, previous=earliest - 1)
        for previous in (earliest, epoch - 1, epoch):
            with pytest.raises(ValueError, match="Overlapping"):
                study.check(value, mode, previous=previous)
    for key, value in (
        ("warmup_ns", 1),
        ("committed", 4095),
        ("invalidated", 0),
        ("actual", "3" * 64),
        ("workload", "1" * 64),
    ):
        with pytest.raises(ValueError):
            study.check(canonical({**json.loads(raw), key: value}).encode(), "sample-1")
    changed = json.loads(raw)
    changed["rows"][18][1] += 1
    with pytest.raises(ValueError, match="schedule"):
        study.check(canonical(changed).encode(), "sample-1")


def test_projection(tmp_path: Path) -> None:
    release, thin = (study.projection(tmp_path / p, p) for p in study.PROFILES)
    assert [p for p in release.files if release.files[p] != thin.files[p]] == ["Cargo.toml"]
    assert release.graph == thin.graph and release.identity != thin.identity
    assert "src/meter.rs" in release.files and "src/sink.rs" in release.files


def test_aborted_before_build(tmp_path: Path) -> None:
    with (
        patch.object(study.os, "sched_getaffinity", return_value={10}),
        patch.object(study, "context", side_effect=ValueError("drift")),
        pytest.raises(ValueError, match="drift"),
    ):
        study.measure(tmp_path / "study", host="synthetic", checkout="x", conditions=CONDITIONS)
    with pytest.raises(ValueError, match="interrupted"):
        study.audit(tmp_path / "study", host="synthetic", checkout="x", manifest_sha256="0" * 64)


def test_checkout_and_output_origin(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from unittest.mock import Mock

    from workshop.builder.plan import Plan

    alias = tmp_path / "alias"
    alias.symlink_to(study.CHECKOUT)
    with (
        patch.object(study.os, "sched_getaffinity", return_value={10}),
        patch.object(study.platform, "node", return_value="lab"),
        patch.object(study.run, "host_identity", return_value="fixture"),
        patch.object(study, "revision", return_value="x") as revision,
    ):
        for root in (study.CHECKOUT, alias):
            folder = root / "target" / tmp_path.name
            assert not folder.exists()
            with pytest.raises(ValueError, match="outside the checkout"):
                study.measure(folder, host="fixture", checkout="x", conditions=CONDITIONS)
            with pytest.raises(ValueError, match="outside the checkout"):
                study.measure_pgo(
                    Mock(spec=Plan),
                    (),
                    (),
                    folder,
                    host="lab",
                    cpu=10,
                    checkout="x",
                    profdata=tmp_path,
                    control_sha256="a" * 64,
                    objective="c04-session-processing-ns",
                )
            assert not folder.exists()
        with (
            patch.dict(study.os.environ, {"GIT_DIR": str(tmp_path)}),
            pytest.raises(ValueError, match="own checkout"),
        ):
            study.context("fixture", "x", CONDITIONS)
        foreign = tmp_path / "foreign.py"
        foreign.write_text("external")
        with (
            patch.object(study, "SOURCES", (LoadedSource(str(foreign)),)),
            pytest.raises(ValueError, match="outside the checkout"),
        ):
            study.context("fixture", "x", CONDITIONS)
        monkeypatch.chdir(tmp_path)
        with pytest.raises(ValueError, match="own checkout"):
            study.context("fixture", "x", CONDITIONS)
        revision.assert_not_called()


def test_preflight() -> None:
    with pytest.raises(ValueError, match="objective"):
        study.context("fixture", "x", CONDITIONS.model_copy(update={"objective": "ordinary"}))
    with pytest.raises(ValueError):
        study.Conditions(
            node="lab",
            compiler="1" * 64,
            objective="scheduled-completion-p99-ns",
            isolation="",
            noise="quiet",
        )
    with pytest.raises(ValueError):
        study.Conditions(
            node="lab",
            compiler="1" * 64,
            objective="scheduled-completion-p99-ns",
            isolation="private",
            noise="  ",
        )
    with (
        patch.object(study.platform, "node", return_value="other"),
        patch.object(study.run, "host_identity", return_value="fixture"),
        pytest.raises(ValueError, match="Host or checkout"),
    ):
        study.context("fixture", "x", CONDITIONS)


def recipe(folder: Path, profile: compile.Profile) -> compile.Recipe:
    folder.mkdir(exist_ok=True)
    (folder / "Cargo.toml").write_text(profile)
    (folder / "src").mkdir()
    (folder / "src/sink.rs").write_text("sink")
    return compile.Recipe(
        compiler=compile.Compiler(
            rustc="rust",
            cargo="cargo",
            target="target",
            environment="env",
            tools={"rustc": file_digest("/usr/bin/true"), "cargo": file_digest("/usr/bin/true")},
            profile=profile,
        ),
        files={name: file_digest(folder / name) for name in compile.workspace_files(folder)},
        graph=("generated-trades v0.1.0 (.) ", "dep v1.0.0 "),
    )


def fake_build(
    source: Path, recipe: compile.Recipe, directory: Path, pgo: compile.Pgo
) -> invocations.Commands:
    assert pgo is None and source.is_dir()
    directory.mkdir()
    binary = directory / recipe.binary
    binary.write_text(recipe.compiler.profile)
    tool = "/usr/bin/true"
    thin = recipe.compiler.profile == "thin-lto"
    release = directory / "target" / "release"
    host = directory / "release/build/dep-0000000000000001"
    suffix = "0000000000000001"
    common = (
        "-C",
        "strip=debuginfo",
        "-C",
        f"metadata={suffix}",
        "-C",
        f"extra-filename=-{suffix}",
    )
    target = ("--out-dir", str(release / "deps"), "--target", "target", "-C", "opt-level=3")
    library = release / "deps" / f"libdep-{suffix}.rlib"
    commands = invocations.Commands(
        recipe=recipe.identity,
        executable=file_digest(binary),
        cargo=(
            tool,
            *compile.build_args(recipe, directory, pgo, verbose=True),
            "--message-format=json",
        ),
        units=(
            invocations.Unit(
                package="dep@1.0.0",
                runs_build_script=True,
                name="build-script-build",
                source="build.rs",
                kind="custom-build",
                outputs=(str(host / "build-script-build"),),
            ),
            invocations.Unit(
                package="dep@1.0.0",
                runs_build_script=True,
                name="dep",
                source="src/lib.rs",
                kind="lib",
                outputs=(str(library), str(library.with_suffix(".rmeta"))),
            ),
            invocations.Unit(
                package="generated-trades@0.1.0",
                runs_build_script=False,
                name="generated-trades",
                source="src/main.rs",
                kind="bin",
                outputs=(str(release / "generated-trades"),),
            ),
        ),
        rustc=(
            (
                tool,
                "--crate-name",
                "build_script_build",
                "build.rs",
                "--crate-type",
                "bin",
                *common,
                "--out-dir",
                str(host),
                "-C",
                "debug-assertions=off",
                "-C",
                "embed-bitcode=no",
            ),
            (
                tool,
                "--crate-name",
                "dep",
                "src/lib.rs",
                "--crate-type",
                "lib",
                *common,
                *target,
                "-C",
                "linker-plugin-lto" if thin else "embed-bitcode=no",
            ),
            (
                tool,
                "--crate-name",
                "generated_trades",
                "src/main.rs",
                "--crate-type",
                "bin",
                *common,
                *target,
                "-C",
                "lto=thin" if thin else "embed-bitcode=no",
                "--extern",
                f"dep={library}",
            ),
        ),
    )
    (directory / "commands.json").write_text(canonical(commands.model_dump()))
    return commands


def test_comparable(tmp_path: Path) -> None:
    base, thin = (recipe(tmp_path / p, p) for p in study.PROFILES)
    arms = {"release": base, "thin-lto": thin}
    expected = CONDITIONS.model_copy(update={"compiler": digest(base.compiler.model_dump())})
    study.comparable(arms, expected)
    with pytest.raises(ValueError, match="Mismatched"):
        study.comparable(arms, CONDITIONS)
    for changed in (
        thin.model_copy(update={"graph": ("unexpected",)}),
        thin.model_copy(update={"files": {**thin.files, "Cargo.lock": "f" * 64}}),
        thin.model_copy(update={"compiler": base.compiler}),
    ):
        with pytest.raises(ValueError, match="Mismatched"):
            study.comparable({**arms, "thin-lto": changed}, expected)


def test_synthetic_pairs(tmp_path: Path) -> None:
    out = tmp_path / "study"
    compiler = recipe(tmp_path / "subject", "release").compiler
    conditions = CONDITIONS.model_copy(update={"compiler": digest(compiler.model_dump())})
    offsets = iter(range(10))

    def fake(binary: Path, case: str, rate: int, mode: str) -> object:
        assert rate == (1000 if mode == "sample" else 50000) and case == "bybit-prefix"
        due = 1_000_000_000 + next(offsets) * 5_000_000_000
        return json.loads(sample(mode, 100 if binary.name == "release" else 90, due))

    with (
        patch.object(study.os, "sched_getaffinity", return_value={10}),
        patch.object(study.platform, "node", return_value="lab"),
        patch.object(study.processes, "run"),
        patch.object(study, "revision", return_value="x"),
        patch.object(study.run, "host_identity", return_value="fixture"),
        patch.object(
            study,
            "context",
            return_value={"order": study.ORDER, "conditions": conditions.model_dump()},
        ),
        patch.object(study, "projection", side_effect=recipe),
        patch.object(study.invocations, "build", side_effect=fake_build),
        patch.object(study.run, "trial", side_effect=fake) as trials,
    ):
        pin = study.measure(out, host="fixture", checkout="x", conditions=conditions)
        assert trials.call_count == 10
        assert [c.args[0].name for c in trials.call_args_list[4:]] == [
            "release",
            "thin-lto",
            "thin-lto",
            "release",
            "release",
            "thin-lto",
        ]
        assert study.audit(out, host="fixture", checkout="x", manifest_sha256=pin) == (
            ((1600, 1440),) * 3,
            "inconclusive",
        )
        with pytest.raises(ValueError, match="conditions"):
            study.audit(
                out,
                host="fixture",
                checkout="x",
                manifest_sha256=pin,
                conditions=conditions.model_copy(update={"noise": "noisy"}),
            )
        sink = out / "release.src/src/sink.rs"
        sink.write_text("changed")
        with pytest.raises(ValueError, match="sources changed"):
            study.audit(out, host="fixture", checkout="x", manifest_sha256=pin)
        sink.write_text("sink")
        (out / "release-sample-1.json").write_bytes((out / "thin-lto-sample-1.json").read_bytes())
        with pytest.raises(ValueError, match="identity"):
            study.audit(out, host="fixture", checkout="x", manifest_sha256=pin)
        # Preserve arm labels and repin a duplicated observation from a later pair.
        file = out / "release-sample-1.json"
        entry = json.loads((out / "release-sample-3.json").read_bytes())
        entry["mode"] = "sample-1"
        file.write_text(canonical(entry))
        manifest = out / "manifest.json"
        data = json.loads(manifest.read_bytes())
        data["pins"][file.name] = file_digest(file)
        manifest.write_text(canonical(data))
        with pytest.raises(ValueError, match="Overlapping"):
            study.audit(out, host="fixture", checkout="x", manifest_sha256=file_digest(manifest))
        offsets = iter([0, 0])
        failed = tmp_path / "failed"
        with pytest.raises(ValueError, match="Overlapping"):
            study.measure(failed, host="fixture", checkout="x", conditions=conditions)
        assert (failed / "attempt.failed").is_file()
        assert (failed / "release-error.json").is_file()
        assert not (failed / "manifest.json").exists()


def test_synthetic_pgo_order(tmp_path: Path) -> None:
    from unittest.mock import Mock

    from workshop.builder import pgo
    from workshop.builder.plan import Plan
    from workshop.builder.test_pgo import replay

    trace = replay(31, 31000)
    paths = [tmp_path / p for p in ("release", "candidate", "profile")]
    for path in paths:
        path.write_text(path.name)
    release, candidate, profile = paths
    report = tmp_path / "comparison.json"
    report.write_text("test-only")
    control_sha = file_digest(report)
    control = pgo.Comparison(profile, False, report, release, candidate)
    expected = digest(("synthetic", "expected"))
    training = (replay(1, 1000),)
    out = tmp_path / "results"

    def measure(folder: Path, objective: str = "c04-session-processing-ns") -> str:
        return study.measure_pgo(
            Mock(spec=Plan),
            training,
            (trace,),
            folder,
            host="test",
            cpu=1,
            checkout="fixture",
            profdata=profile,
            control_sha256=control_sha,
            objective=objective,
        )

    def audit(pin: str, host: str = "test", control_pin: str = control_sha) -> object:
        return study.audit_pgo(
            out,
            control,
            training,
            (trace,),
            checkout="fixture",
            host=host,
            cpu=1,
            control_sha256=control_pin,
            objective="c04-session-processing-ns",
            manifest_sha256=pin,
        )

    with (
        patch.object(pgo, "ROOT", tmp_path),
        patch.object(pgo, "compare", side_effect=AssertionError("unexpected training")),
        patch.object(pgo, "replay", side_effect=AssertionError("unexpected replay")),
        patch.object(study.platform, "node", return_value="test"),
        patch.object(study.os, "sched_getaffinity", return_value={1}),
        patch.object(study, "revision", return_value="fixture"),
    ):
        with pytest.raises(ValueError, match="Invalid PGO control pin"):
            measure(tmp_path / "unknown")
        retained = tmp_path / "target/workshop/pgo"
        retained.mkdir(parents=True)
        (retained / f"comparison-{control_sha}.json").write_text("different")
        with pytest.raises(ValueError, match="Invalid PGO control pin"):
            measure(tmp_path / "changed")
        for directory in ("unknown", "changed"):
            assert [f.name for f in (tmp_path / directory).iterdir()] == ["attempt.failed"]

    with (
        patch.object(pgo, "compare", side_effect=AssertionError("unexpected training")),
        patch.object(pgo, "recheck", return_value=(control, (expected,))),
        patch.object(pgo, "review", return_value=(expected,)),
        patch.object(pgo, "replay", return_value=(expected, "15")) as launch,
        patch.object(study.platform, "node", return_value="test"),
        patch.object(study.os, "sched_getaffinity", return_value={1}),
        patch.object(study, "revision", return_value="fixture"),
        patch.object(study, "time") as clock,
    ):
        clock.monotonic_ns.side_effect = range(1000, 10000, 50)
        with pytest.raises(ValueError, match="Unsupported PGO objective"):
            measure(out, "event-p99-ns")
        assert not out.exists() and not launch.called
        pin = measure(out)
        manifest = out / "manifest.json"
        assert pin == file_digest(manifest)
        assert [c.args[0] for c in launch.call_args_list] == [
            release,
            candidate,
            candidate,
            release,
            release,
            candidate,
        ]
        assert audit(pin) == (((15,), (15,)),) * 3
        with pytest.raises(ValueError, match="host"):
            audit(pin, host="another")
        with pytest.raises(ValueError, match="inputs changed"):
            audit(pin, control_pin="1" * 64)
        with pytest.raises(ValueError, match="Invalid artifact"):
            audit("2" * 64)
        file = out / "pgo-2.json"
        original = json.loads(file.read_bytes())
        for field, value, reason in (
            ("arm", "release", "identity"),
            ("executable", file_digest(release), "identity"),
            ("run", 3, "identity"),
            ("started_ns", 1, "Overlapping"),
            ("processing_ns", 51, "impossible"),
            ("output", digest("different"), "behavior"),
        ):
            changed = dict(original)
            if field in original:
                changed[field] = value
            else:
                changed["sessions"] = [{**original["sessions"][0], field: value}]
            file.write_text(canonical(changed))
            data = json.loads(manifest.read_bytes())
            data["files"][file.name] = file_digest(file)
            manifest.write_text(canonical(data))
            with pytest.raises(ValueError, match=reason):
                audit(file_digest(manifest))
        launch.return_value = (digest("wrong"), "15")
        with pytest.raises(ValueError, match="Holdout behavior"):
            measure(tmp_path / "failed")
        assert (tmp_path / "failed/attempt.failed").is_file()
        assert (tmp_path / "failed/release-1.json").is_file()
