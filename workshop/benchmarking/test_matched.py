"""Campaign integrity and matched contrasts for direct and prefix depth workloads."""

import hashlib
import json
from pathlib import Path
from uuid import UUID, uuid4

import pytest

from forge.shared.database.testing import testing_connection as guarded
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.benchmarking import matched as m
from workshop.benchmarking.composition.build import SPECS
from workshop.benchmarking.composition.run import rates
from workshop.benchmarking.evidence import comparable
from workshop.builder.compile import Compiler, Recipe
from workshop.conformance.evidence import Outcome, record
from workshop.registry.catalog import digest

HASH = "0" * 64


def write(root: Path, file: str, payload: object) -> str:
    data = json.dumps(payload).encode()
    (root / file).write_bytes(data)
    return hashlib.sha256(data).hexdigest()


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
                due = 100 + i // 16 * 320000
                receipt = due + i * 10 + int(i > 0) * 10000000
                rows_control.append(
                    (due, due, receipt, receipt, receipt + 10000000 * int(i == 0) + 1)
                )
            control = m.Control.model_validate(
                dict(
                    **metrics,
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
                    offered=4096,
                    admitted=4096,
                    committed=4096,
                    diagnostic="",
                    workload=m.schedule(case, refs[case][0], 500000),
                    invalidated=1,
                    cancel=m.Cancellation(terminated=True, admitted=0, committed=0),
                    delay=control,
                    error=control.model_copy(
                        update={"mode": "error", "diagnostic": "Error: Integrity(Decode)\n"}
                    ),
                    close=control.model_copy(
                        update={"mode": "close", "diagnostic": "Error: Transport(Closed)\n"}
                    ),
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
                    source = due + i % 16 * 100
                    rows.append([due, source, source + 2, source + 3, source + 5 * run])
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
                    warmup_ns=20000000,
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
    for scope, sample in samples.values():
        sample.validate_evidence(scope)
        assert sample.samples == 3
        assert sample.warmup_ms == 20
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
    elif fault == "missing":
        trace.rows.pop()
    data = trace.model_dump()
    if fault not in ("receipt", "missing"):
        data[fault] = 1 if fault == "unfinished" else "a" * 64
    digest = write(campaign, trial.file, data)
    manifest.trials[0] = trial.model_copy(update={"sha256": digest})
    path.write_text(manifest.model_dump_json())
    with pytest.raises(ValueError):
        m.audit(campaign, "local")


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


@pytest.mark.parametrize("fault", ["cancel", "delay", "close", "error", "output", "swapped"])
def test_failed_controls(campaign: Path, fault: str) -> None:
    path = campaign / "manifest.json"
    manifest = m.Manifest.model_validate_json(path.read_bytes())
    build = manifest.builds[0]
    file = build.binary + ".check"
    proof = m.Preflight.model_validate_json((campaign / file).read_bytes())
    data = proof.model_dump()
    if fault == "cancel":
        data["cancel"]["terminated"] = False
    elif fault == "delay":
        due, src, receipt, start, _ = proof.delay.rows[0]
        data["delay"]["rows"][0] = (due, src, receipt, start, start + 1)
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
