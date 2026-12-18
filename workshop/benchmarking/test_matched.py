"""Campaign integrity and matched contrasts for direct and prefix depth workloads."""

import asyncio
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path
from unittest.mock import create_autospec, patch
from uuid import UUID, uuid4

import pytest
from psycopg import AsyncConnection

from forge.shared.database.testing import testing_connection as guarded
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.benchmarking import matched as m
from workshop.benchmarking.composition import run as runner
from workshop.benchmarking.composition.build import SPECS
from workshop.benchmarking.composition.run import rates
from workshop.benchmarking.evidence import attach, comparable
from workshop.builder.compile import Compiler, Recipe
from workshop.conformance.evidence import Outcome, record
from workshop.registry.catalog import digest

HASH = "0" * 64


def test_campaign_manifest_must_be_regular(tmp_path: Path) -> None:
    os.mkfifo(tmp_path / "manifest.json")
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys\n"
            "from pathlib import Path\n"
            "from workshop.benchmarking import analytics\n"
            "analytics.revision = lambda: 'local'\n"
            "analytics.contrast(Path(sys.argv[1]), 1000)",
            str(tmp_path),
        ],
        capture_output=True,
        timeout=5,
    )
    assert result.returncode == 1 and b"Expected a regular file" in result.stderr


def test_recipe_hash_binds_checked_bytes(campaign: Path) -> None:
    name = "bybit-direct-generated.recipe"
    recipe = campaign / name
    expected = hashlib.sha256(recipe.read_bytes()).hexdigest()
    project = m.project_sources

    def replace_recipe(folder: Path, case: str, arm: str) -> dict[str, str]:
        if (case, arm) == ("bybit-direct", "generated"):
            recipe.write_bytes(b"replaced")
        return project(folder, case, arm)

    with patch.object(m, "project_sources", side_effect=replace_recipe):
        samples, _ = m.audit(campaign, "local")
    _, measurement = samples["bybit-direct", "generated", 1000]
    assert measurement.artifacts is not None
    assert measurement.artifacts.sha256[name] == expected
    with pytest.raises(ValueError, match="Invalid artifact"):
        measurement.artifacts.verify(campaign.parent)


def write(root: Path, file: str, payload: object) -> str:
    data = json.dumps(payload).encode()
    (root / file).write_bytes(data)
    return hashlib.sha256(data).hexdigest()


def next_control(control: m.Control, mode: str, diagnostic: str, step: int) -> m.Control:
    offset = 20_000_000 * step
    rows = [
        (d + offset, s + offset, r + offset, a + offset, c + offset)
        for d, s, r, a, c in control.rows
    ]
    return control.model_copy(update={"mode": mode, "diagnostic": diagnostic, "rows": rows})


@pytest.fixture
def campaign(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    root = tmp_path / str(uuid4())
    root.mkdir()
    monkeypatch.setattr(m, "TRADE", ())
    monkeypatch.setattr(m, "DEPTH", ("bybit-direct", "bybit-prefix"))
    builds: list[m.Binary] = []
    trials: list[m.Trial] = []
    refs = {case: m.reference(case) for case in m.DEPTH}
    for case in m.DEPTH:
        for arm in m.ARMS:
            name = f"{case}-{arm}"
            binary = write(root, name, name)
            compiler = Compiler(
                rustc="rust", cargo="cargo", target="target", tools={}, environment="test"
            )
            (root / (name + ".src")).mkdir()
            recipe = Recipe(
                compiler=compiler,
                files={
                    **m.project_sources(root / (name + ".src"), case, arm),
                    "Cargo.lock": write(root, name + ".src/Cargo.lock", "lock"),
                },
                graph=("one",),
            )
            (root / (name + ".recipe")).write_text(recipe.model_dump_json())
            binding = digest(SPECS[case].model_dump(exclude={"analytics"}))
            fixture, expected = m.control_reference(case, False)
            metrics = dict(
                cold_ns=1000,
                upgrade_ns=2000,
                subscription_ns=200,
                observer_ns=65,
                clock_ns=15,
                warmup_ns=20000000,
                allocations=0,
                peak=32,
                retained=16,
                refused=0,
                unfinished=0,
            )
            rows_control: list[tuple[int, int, int, int, int]] = []
            for i in range(32):
                due = (len(builds) + 1) * 100_000_000 + i // 16 * 320000
                receipt = due + i * 10 + int(i > 0) * 10000000
                rows_control.append(
                    (due, due, receipt, receipt, receipt + 10000000 * int(i == 0) + 1)
                )
            control = m.Control.model_validate(
                dict(
                    **(metrics | {"warmup_ns": 200000}),
                    offered=32,
                    admitted=32,
                    committed=32,
                    workload=fixture,
                    terminal="ok",
                    invalidated=1,
                    actual=expected,
                    expected=expected,
                    rows=rows_control,
                    mode="delay",
                    diagnostic="",
                )
            )
            proof = m.Preflight.model_validate(
                dict(
                    **metrics,
                    mode="check",
                    offered=4096,
                    admitted=4096,
                    committed=4096,
                    diagnostic="",
                    workload=m.schedule(case, refs[case][0], 500000),
                    invalidated=1,
                    cancel=m.Cancellation(terminated=True, admitted=0, committed=0),
                    delay=control,
                    close=next_control(control, "close", "Error: Transport(Closed)\n", 1),
                    error=next_control(control, "error", "Error: Integrity(Decode)\n", 2),
                    binding=binding,
                    binary_sha256=binary,
                    actual=refs[case][1],
                    expected=refs[case][1],
                    terminal="ok",
                )
            )
            builds.append(
                m.Binary.model_validate(
                    dict(
                        case=case,
                        arm=arm,
                        binary=name,
                        binary_sha256=binary,
                        plan=digest(case),
                        recipe=recipe.identity,
                        graph=digest(recipe.graph),
                        compiler=digest(compiler.model_dump()),
                        binding=binding,
                        conformance=write(root, name + ".check", proof.model_dump()),
                    )
                )
            )
    for run in m.RUNS:
        for build in builds if run != 2 else reversed(builds):
            for rate in rates(build.case):
                first = (len(trials) + 1) * 10**10
                rows: list[list[int]] = []
                for i in range(4096):
                    due = first + i // 16 * 16 * 10**9 // rate
                    offset = due + i % 16 * 100
                    rows.append([due, due, offset + 2, offset + 3, offset + 5 * run])
                file = f"trace-{len(trials)}"
                identity = m.Experiment(
                    case=build.case,
                    arm=build.arm,
                    rate=rate,
                    run=run,
                    workload=m.schedule(build.case, refs[build.case][0], rate),
                )
                trace = dict(
                    **identity.model_dump(),
                    mode="sample",
                    terminal="ok",
                    binary_sha256=build.binary_sha256,
                    binding=build.binding,
                    actual=refs[build.case][1],
                    expected=refs[build.case][1],
                    invalidated=1,
                    cold_ns=1000,
                    clock_ns=15,
                    upgrade_ns=2000,
                    subscription_ns=200,
                    observer_ns=65,
                    offered=4096,
                    admitted=4096,
                    committed=4096,
                    refused=0,
                    unfinished=0,
                    diagnostic="",
                    warmup_ns=256 * 10**9 // rate,
                    allocations=0,
                    peak=32,
                    retained=16,
                    rows=rows,
                )
                trials.append(
                    m.Trial(**identity.model_dump(), file=file, sha256=write(root, file, trace))
                )
    manifest = m.Manifest(
        host="test", revision="local", flags="release", builds=builds, trials=trials
    )
    (root / "manifest.json").write_text(manifest.model_dump_json())
    return root


def test_matched(campaign: Path) -> None:
    samples, report = m.audit(campaign, "local")
    assert len(samples) == 8
    for (_, _, rate), (scope, sample) in samples.items():
        sample.validate_evidence(scope)
        assert sample.samples == 3
        assert sample.warmup_ms == round(256000 / rate)
        assert sample.lower < sample.mean < sample.upper
    assert len(report) == 16
    with pytest.raises(ValueError, match="Stale"):
        m.audit(campaign, "previous")
    (campaign / "bybit-direct-hand").write_bytes(b"changed")
    with pytest.raises(ValueError, match="Invalid artifact"):
        m.audit(campaign, "local")


@pytest.mark.parametrize(
    "fault",
    [
        "binding",
        "actual",
        "terminal",
        "receipt",
        "burst",
        "retained",
        "warmup_early",
        "warmup_late",
        "mode",
        "missing",
        "binary_sha256",
        "unfinished",
        "diagnostic",
    ],
)
def test_failed_proof(campaign: Path, fault: str) -> None:
    path = campaign / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    trial = manifest.trials[0]
    trace = m.Trace.model_validate_json((campaign / trial.file).read_bytes())
    if fault == "receipt":
        d, s, _, a, c = trace.rows[5]
        trace.rows[5] = (d, s, s - 1, a, c)
    elif fault == "burst":
        # Chronology remains valid but the peer emits one stamp for all 16 frames.
        d, s, r, a, c = trace.rows[15]
        trace.rows[15] = (d, s + 1, r, a, c)
    elif fault == "missing":
        trace.rows.pop()
    data = trace.model_dump()
    if fault == "retained":
        data["retained"] = trace.peak + 1
    elif fault == "warmup_early":
        data["warmup_ns"] = 240 * 10**9 // trial.rate - 1
    elif fault == "warmup_late":
        data["warmup_ns"] = 256 * 10**9 // trial.rate + 3
    elif fault == "mode":
        data["mode"] = "check"
    elif fault not in ("receipt", "missing", "burst"):
        data[fault] = 1 if fault == "unfinished" else "a" * 64
    digest = write(campaign, trial.file, data)
    manifest.trials[0] = trial.model_copy(update={"sha256": digest})
    path.write_text(manifest.model_dump_json())
    with pytest.raises(ValueError):
        m.audit(campaign, "local")


@pytest.mark.parametrize("gap", ["warmup", "startup"])
def test_overlapping_warmup(campaign: Path, gap: str) -> None:
    path = campaign / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    prior, trial = manifest.trials[:2]
    first = m.Trace.model_validate_json((campaign / prior.file).read_bytes())
    second = m.Trace.model_validate_json((campaign / trial.file).read_bytes())
    # Measured intervals are disjoint. The second launch nonetheless overlaps
    # in its warmup or the connection phases preceding the first warmup burst.
    spacing = 1_000_000 if gap == "warmup" else 256 * 10**9 // trial.rate + 2_003_200
    shift = second.rows[0][0] - first.rows[-1][-1] - spacing
    second.rows[:] = [
        (d - shift, s - shift, r - shift, a - shift, c - shift) for d, s, r, a, c in second.rows
    ]
    checksum = write(campaign, trial.file, second.model_dump())
    manifest.trials[1] = trial.model_copy(update={"sha256": checksum})
    path.write_text(manifest.model_dump_json())
    with pytest.raises(ValueError, match="Overlapping"):
        m.audit(campaign, "local")


def test_out_of_range_timestamp() -> None:
    with pytest.raises(ValueError, match="Invalid schedule"):
        m.validate_rows([(10, 10, 11, 12, 1 << 64)], 1000)


@pytest.mark.database
@pytest.mark.asyncio
async def test_archive(campaign: Path) -> None:
    samples, _ = m.audit(campaign, "local")
    async with guarded(guarded_dsn()) as connection, connection.transaction(force_rollback=True):
        last = next(reversed(samples))
        scope, sample = samples[last]
        stale = scope.model_copy(update={"revision": "old"})
        with pytest.raises(ValueError, match="scope"):
            await m.archive(connection, {**samples, last: (stale, sample)}, campaign)
        async with connection.transaction(force_rollback=True):
            await record(connection, scope, Outcome.FAILED, "failed")
            with pytest.raises(ValueError, match="correctness"):
                await m.archive(connection, samples, campaign)
        ids = await m.archive(connection, samples, campaign)
        with pytest.raises(ValueError, match="already"):
            await m.archive(connection, samples, campaign)
        a, b = (UUID(ids[str(("bybit-direct", arm, 1000))]) for arm in m.ARMS)
        with pytest.raises(ValueError, match="Non-equivalent"):
            await comparable(connection, a, b)


@pytest.mark.parametrize(
    "fault", ["cancel", "delay", "close", "error", "output", "swapped", "mode", "warmup", "overlap"]
)
def test_failed_controls(campaign: Path, fault: str) -> None:
    path = campaign / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    build = manifest.builds[0]
    file = build.binary + ".check"
    proof = m.Preflight.model_validate_json((campaign / file).read_bytes())
    data = proof.model_dump()
    if fault == "mode":
        data["mode"] = "sample"
    elif fault == "cancel":
        data["cancel"]["terminated"] = False
    elif fault == "delay":
        due, src, receipt, start, _ = proof.delay.rows[0]
        data["delay"]["rows"][0] = (due, src, receipt, start, start + 1)
    elif fault == "warmup":
        data["close"]["warmup_ns"] = 320001
    elif fault == "overlap":
        data["close"]["rows"] = data["delay"]["rows"]
    elif fault == "swapped":
        data["close"]["mode"] = "delay"
    elif fault == "output":
        data["delay"].update(actual=HASH, expected=HASH)
    else:
        data[fault]["diagnostic"] = ""
    checksum = write(campaign, file, data)
    manifest.builds[0] = build.model_copy(update={"conformance": checksum})
    path.write_text(manifest.model_dump_json())
    with pytest.raises(ValueError):
        m.audit(campaign, "local")


def test_different_plans_per_arm(campaign: Path) -> None:
    path = campaign / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    manifest.builds[0] = manifest.builds[0].model_copy(update={"plan": HASH})
    path.write_text(manifest.model_dump_json())
    with pytest.raises(ValueError, match="Unmatched workload or build"):
        m.audit(campaign, "local")


def test_stale_projection(campaign: Path) -> None:
    path = campaign / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    build = manifest.builds[0]
    recipe_file = campaign / (build.binary + ".recipe")
    recipe = Recipe.model_validate_json(recipe_file.read_bytes())
    recipe.files["src/main.rs"] = write(campaign, build.binary + ".src/src/main.rs", "stale")
    recipe_file.write_text(recipe.model_dump_json())
    manifest.builds[0] = build.model_copy(update={"recipe": recipe.identity})
    path.write_text(manifest.model_dump_json())
    with pytest.raises(ValueError, match="Stale composition"):
        m.audit(campaign, "local")


def test_audit_rejects_retained_trial_failure(campaign: Path) -> None:
    manifest = m.Manifest.model_validate_json((campaign / "manifest.json").read_bytes())
    trial = manifest.trials[0]
    name = f"{trial.case}-{trial.arm}-{trial.rate}-{trial.run}.json.failed"
    (campaign / name).write_text("TimeoutError()")
    with pytest.raises(ValueError):
        m.audit(campaign, "local")


def test_audit_rejects_unreversed_second_run(campaign: Path) -> None:
    path = campaign / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    # Use run one's arm order throughout, retaining increasing process times.
    order = [t.cell for t in manifest.trials if t.run == 1]
    second = {t.cell: t for t in manifest.trials if t.run == 2}
    for i, cell in enumerate(order, start=len(order)):
        trial = second[cell]
        trace = json.loads((campaign / trial.file).read_bytes())
        shift = (i + 1) * 10**10 - trace["rows"][0][0]
        trace["rows"] = [[stamp + shift for stamp in row] for row in trace["rows"]]
        checksum = write(campaign, trial.file, trace)
        manifest.trials[i] = trial.model_copy(update={"sha256": checksum})
    path.write_text(manifest.model_dump_json())
    with pytest.raises(ValueError):
        m.audit(campaign, "local")


@pytest.mark.parametrize("failure", ["delay", "sample"])
def test_failed_attempt_blocks_measurement_retry(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, failure: str
) -> None:
    root = tmp_path / str(uuid4())
    root.mkdir()
    name = "bybit-direct-hand"
    build = dict(
        case="bybit-direct",
        arm="hand",
        binary=name,
        binary_sha256=write(root, name, name),
        binding=HASH,
    )
    write(root, "builds.json", [build])

    def skip_recipes(_: Path) -> None:
        pass

    def skip_affinity(*_: object) -> None:
        pass

    monkeypatch.setattr(runner, "verify_recipes", skip_recipes)
    monkeypatch.setattr(runner, "revision", lambda: "local")
    monkeypatch.setattr(runner.os, "sched_setaffinity", skip_affinity)
    fail = False
    attempts: list[str] = []

    def trial(binary: Path, case: str, rate: int, mode: str) -> dict[str, object]:
        attempts.append(mode)
        if fail and mode == failure:
            raise TimeoutError(mode)
        return dict(rows=[], terminal="ok", actual=HASH, expected=HASH, workload=HASH)

    monkeypatch.setattr(runner, "trial", trial)
    runner.main(root, check=True)
    fail = True
    with pytest.raises(TimeoutError):
        runner.main(root, check=failure == "delay")
    if failure == "delay":
        assert not (root / f"{name}.check").exists()
    fail = False
    attempts.clear()
    with pytest.raises((ValueError, FileNotFoundError, RuntimeError)):
        runner.main(root, check=False)
    assert attempts == []


@pytest.mark.database
@pytest.mark.asyncio
async def test_canonical_republication(campaign: Path) -> None:
    samples, _ = m.audit(campaign, "local")
    async with guarded(guarded_dsn()) as connection, connection.transaction(force_rollback=True):
        await m.archive(connection, samples, campaign)
        copy = await asyncio.to_thread(campaign.rename, campaign.parent / str(uuid4()))
        path = copy / "manifest.json"
        manifest = m.Manifest.model_validate_json(path.read_bytes())
        for i, t in enumerate(manifest.trials):
            raw = (copy / t.file).read_bytes()
            new = f"copy-{i}.json"
            encoded = json.dumps(json.loads(raw), sort_keys=True, indent=1).encode()
            (copy / new).write_bytes(encoded)
            manifest.trials[i] = t.model_copy(
                update={"file": new, "sha256": hashlib.sha256(encoded).hexdigest()}
            )
        path.write_text(manifest.model_dump_json(indent=2))
        copied, _ = m.audit(copy, "local")
        with pytest.raises(ValueError, match="already"):
            await m.archive(connection, copied, copy)


@pytest.mark.database
@pytest.mark.asyncio
async def test_failure_after_audit_blocks_publication(campaign: Path) -> None:
    samples, _ = m.audit(campaign, "local")
    (campaign / "attempt.failed").write_text("interrupted")
    async with guarded(guarded_dsn()) as connection, connection.transaction(force_rollback=True):
        with pytest.raises(ValueError, match="Failed"):
            await m.archive(connection, samples, campaign)


@pytest.mark.asyncio
async def test_revision_partial_reuse_is_not_an_independent_repeat(campaign: Path) -> None:
    original, _ = m.audit(campaign, "local")
    copy = await asyncio.to_thread(campaign.rename, campaign.parent / str(uuid4()))
    path = copy / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    # One new run, 23 reused runs, all raw trace hashes changed.
    for i, t in enumerate(manifest.trials):
        trace = m.Trace.model_validate_json((copy / t.file).read_bytes())
        if i == len(manifest.trials) - 1:
            shift = 10**10
            trace.rows[:] = [
                (d + shift, s + shift, r + shift, a + shift, c + shift)
                for d, s, r, a, c in trace.rows
            ]
        payload = trace.model_dump_json(indent=2).encode()
        checksum = hashlib.sha256(payload).hexdigest()
        assert checksum != t.sha256
        (copy / t.file).write_bytes(payload)
        manifest.trials[i] = t.model_copy(update={"sha256": checksum})
    path.write_text(manifest.model_dump_json())
    repeated, _ = m.audit(copy, "local")

    # The first cell reuses all three process traces. Only DB reads are mocked.
    cell = manifest.trials[0].cell
    assert cell != manifest.trials[-1].cell
    rows = [original[cell], repeated[cell]]
    with patch("workshop.benchmarking.evidence.read_sample", side_effect=rows):
        connection = create_autospec(AsyncConnection, instance=True)
        with pytest.raises(ValueError):
            await comparable(connection, uuid4(), uuid4())


def rewrite_campaign(root: Path, reused: int) -> Path:
    copy = root.rename(root.parent / str(uuid4()))
    path = copy / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    for i, t in enumerate(manifest.trials):
        trace = m.Trace.model_validate_json((copy / t.file).read_bytes())
        if i >= reused:
            trace.rows[:] = [
                (d + 10**13, s + 10**13, r + 10**13, a + 10**13, c + 10**13)
                for d, s, r, a, c in trace.rows
            ]
        payload = trace.model_dump_json(indent=2).encode()
        checksum = hashlib.sha256(payload).hexdigest()
        assert checksum != t.sha256
        (copy / t.file).write_bytes(payload)
        manifest.trials[i] = t.model_copy(update={"sha256": checksum})
    path.write_text(manifest.model_dump_json())
    return copy


@pytest.mark.database
@pytest.mark.asyncio
async def test_guarded_partial_overlap_and_independent_campaign(campaign: Path) -> None:
    original, _ = m.audit(campaign, "local")
    async with guarded(guarded_dsn()) as connection, connection.transaction(force_rollback=True):
        ids = await m.archive(connection, original, campaign)
        copy = await asyncio.to_thread(rewrite_campaign, campaign, 1)
        repeated, _ = m.audit(copy, "local")
        with pytest.raises(ValueError, match="already"):
            await m.archive(connection, repeated, copy)
        # Simulate previously inserted rows through the lower-level evidence API.
        # Compare a cell whose own three trials are fresh but whose campaign overlaps.
        key = next(reversed(original))
        scope, sample = repeated[key]
        async with connection.transaction(force_rollback=True):
            checked = await record(connection, scope, Outcome.PASSED, scope.provenance)
            row = await attach(connection, checked, scope, sample)
            with pytest.raises(ValueError, match="Overlapping"):
                await comparable(connection, UUID(ids[str(key)]), row)
        fresh = await asyncio.to_thread(rewrite_campaign, copy, 0)
        independent, _ = m.audit(fresh, "local")
        other = await m.archive(connection, independent, fresh)
        cell = str(next(iter(original)))
        await comparable(connection, UUID(ids[cell]), UUID(other[cell]))


def test_historical_campaign_is_readable_without_claiming_independence(campaign: Path) -> None:
    samples, _ = m.audit(campaign, "local")
    _, sample = next(iter(samples.values()))
    evidence = sample.artifacts
    assert evidence is not None
    old = m.Artifacts.model_validate_json(evidence.model_dump_json(exclude={"trial_sha256"}))
    old.verify(campaign.parent)
    assert old.campaign_sha256 == evidence.campaign_sha256
    with pytest.raises(ValueError, match="independent trial"):
        old.observations()
    with pytest.raises(ValueError, match="independent trial"):
        evidence.model_copy(update={"campaign_sha256": HASH}).observations()
