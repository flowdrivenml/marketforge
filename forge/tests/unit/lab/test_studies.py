"""Declared scientific compatibility without optimizer or storage access."""

import hashlib
import json
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any
from unittest.mock import patch
from uuid import uuid4

import pytest

from forge.lab import Research, projects
from forge.lab.optimization import StudyDefinition, baselines, compare
from forge.lab.tracking import files
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths


@pytest.fixture
def study(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> StudyDefinition:
    root = Path(__file__).resolve().parents[4]
    guide = (root / "docs/content/research/notebooks.md").read_text()
    example = (
        guide.split("## Compare study definitions offline")[1].split("```python")[1].split("```")[0]
    )
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    monkeypatch.delenv("MARKETFORGE_PROJECT_ROOT", raising=False)
    monkeypatch.chdir(tmp_path)
    project = projects.initialize(ProjectPaths.resolve(root=tmp_path), "liquidity")
    ns: dict[str, Any] = {}
    exec(example, ns)
    project.directory.rename(project.directory.with_name("relocated"))
    saved: StudyDefinition = ns["saved"]
    assert str(saved.project_id) == Research.open(project.id).project.id
    assert compare(saved, ns["requested"]).outcome == "extension"
    return saved


def test_round_trip(study: StudyDefinition) -> None:
    raw = study.export()
    data = json.loads(raw)
    shuffled = json.dumps(dict(reversed(list(data.items()))), indent=2)
    assert StudyDefinition.load(shuffled).digest == study.digest
    assert data["inputs"][0]["selection"]["start"] == 1793059200000000001
    code = """import sys
from forge.lab.optimization import StudyDefinition
assert not {'optuna','pyarrow','polars','nbformat'}.intersection(sys.modules)
print(StudyDefinition.load(sys.stdin.read()).export())
"""
    result = subprocess.run(
        [sys.executable, "-c", code],
        cwd=Path(__file__).resolve().parents[4],
        input=shuffled,
        text=True,
        capture_output=True,
        check=True,
        timeout=20,
    )
    assert result.stdout.strip() == raw
    assert compare(study, study).outcome == "equal"
    more = study.model_copy(update={"trial_ceiling": 21})
    assert compare(more, study).outcome == "incompatible" and more.digest != study.digest
    assert compare(study, study.model_copy(update={"revision": 2})).outcome == "revision"
    for field in ("study_id", "project_id"):
        assert compare(study, study.model_copy(update={field: uuid4()})).outcome == "foreign"
    assert study.export() == raw


def test_differences(study: StudyDefinition) -> None:
    for key in (
        "workload",
        "implementation",
        "environment",
        "evaluation",
        "search_space",
        "constraints",
        "sampler",
        "pruner",
        "storage",
        "seed",
        "concurrency",
    ):
        next_value = 12 if key in ("seed", "concurrency") else "other@2"
        different = study.model_copy(update={key: next_value, "trial_ceiling": 30})
        decision = compare(study, different)
        assert decision.outcome == "incompatible"
        assert decision.differences == tuple(sorted([key, "trial_ceiling"]))
    for group, field, value in (
        ("objectives", "direction", "maximize"),
        ("objectives", "meaning", "Maximum absolute price error"),
        ("objectives", "unit", "EUR"),
        ("objectives", "revision", "2"),
        ("inputs", "dataset", "synthetic@2"),
        ("partitions", "start_ns", study.partitions[0].start_ns + 1),
        ("partitions", "end_ns", study.partitions[0].end_ns - 1),
    ):
        data = json.loads(study.export())
        data[group][0][field] = value
        data["trial_ceiling"] = 30
        decision = compare(study, StudyDefinition.load(json.dumps(data)))
        assert decision.outcome == "incompatible"
        assert decision.differences == (f"{group}[0].{field}", "trial_ceiling")
    for bound in ("start", "end"):
        data = json.loads(study.export())
        data["inputs"][0]["selection"][bound] += 1
        data["trial_ceiling"] = 30
        decision = compare(study, StudyDefinition.load(json.dumps(data)))
        assert decision.outcome == "incompatible"
        assert decision.differences == (f"inputs[0].selection.{bound}", "trial_ceiling")
    data = json.loads(study.export())
    data["objectives"][0].update(direction="maximize", unit="EUR", meaning="private")
    data["inputs"][0]["selection"]["end"] += 1
    data["partitions"][0]["start_ns"] += 2
    data["trial_ceiling"] = 50
    result = compare(study, StudyDefinition.load(json.dumps(data)))
    assert result.outcome == "incompatible"
    assert result.differences == (
        "inputs[0].selection.end",
        "objectives[0].direction",
        "objectives[0].meaning",
        "objectives[0].unit",
        "partitions[0].start_ns",
        "trial_ceiling",
    )
    for group in ("objectives", "inputs", "partitions"):
        items = data[group]
        items.append(dict(items[0], name="second"))
        ordered = StudyDefinition.load(json.dumps(data))
        items.reverse()
        assert compare(ordered, StudyDefinition.load(json.dumps(data))).outcome == "incompatible"


def test_invalid(study: StudyDefinition) -> None:
    raw = study.export()
    for change in (
        {"schema_version": 2},
        {"seed": True},
        {"concurrency": 0},
        {"trial_ceiling": False},
        {"trial_ceiling": 1.0},
        {"trial_ceiling": 0},
        {"seed": float("inf")},
        {"seed": float("nan")},
        {"sampler": "unversioned"},
        {"unknown": 1},
        {"inputs": list[object]()},
    ):
        with pytest.raises(ValueError):
            StudyDefinition.load(json.dumps(json.loads(raw) | change))
    with pytest.raises(ValueError, match="Duplicate"):
        StudyDefinition.load(raw.replace('"unit":', '"unit":"USD","unit":'))
    for field in ("objectives", "partitions", "inputs"):
        data = json.loads(raw)
        data[field] *= 2
        with pytest.raises(ValueError):
            StudyDefinition.load(json.dumps(data))
    with pytest.raises(ValueError):
        StudyDefinition.load(raw.replace('"pruner":null,', ""))
    with pytest.raises(ValueError):
        compare(study, study.model_copy(update={"trial_ceiling": True}))


def test_pinned_guide(study: StudyDefinition) -> None:
    guide = (Path(__file__).resolve().parents[4] / "docs/content/research/notebooks.md").read_text()
    examples = guide.split("### Reopen a pinned study definition")[1].split("```python")[1:]
    create, restart = (example.split("```")[0] for example in examples)
    project = Research.open(str(study.project_id))
    ns: dict[str, Any] = {"project": project, "study": study}
    exec(create, ns)
    assert ns["digest"] == study.digest
    path = project.experiments / "studies" / str(study.study_id) / "definition.json"
    before = path.stat()
    assert path.read_text() == study.export()
    project.directory.rename(project.directory.with_name("moved-again"))
    with pytest.raises(ValueError, match="relocated"):
        baselines.create(project, study)
    code = (
        """import sys
project_id,study_id,digest=sys.argv[1:]
"""
        + restart
        + """
assert original.digest==digest and original.inputs[0].selection.start==1793059200000000001
assert not {'pyarrow','optuna','nbformat'}.intersection(sys.modules)
"""
    )
    check = subprocess.run(
        [sys.executable, "-c", code, ns["project_id"], ns["study_id"], ns["digest"]],
        capture_output=True,
        text=True,
        timeout=15,
        check=True,
    )
    assert check.stdout.strip() == "extension"
    current = Research.open(str(study.project_id))
    shifted = study.partitions[0].model_copy(update={"start_ns": study.partitions[0].start_ns + 1})
    for update, outcome in (
        ({}, "equal"),
        ({"trial_ceiling": 1}, "incompatible"),
        ({"trial_ceiling": 30, "partitions": (shifted,)}, "incompatible"),
        ({"revision": 2}, "revision"),
        ({"study_id": uuid4()}, "foreign"),
    ):
        assert (
            baselines.preflight(
                current, study.study_id, study.model_copy(update=update), digest=study.digest
            ).outcome
            == outcome
        )
    assert path.stat().st_mtime_ns == before.st_mtime_ns and path.read_text() == study.export()
    shutil.copytree(current.directory, current.directory.with_name("duplicate"))
    with pytest.raises(MarketForgeError, match="Duplicate"):
        baselines.reopen(current, study.study_id, digest=study.digest)


def test_publish_baseline(study: StudyDefinition) -> None:
    project = Research.open(str(study.project_id))
    with pytest.raises(FileNotFoundError):
        baselines.reopen(project, study.study_id, digest=study.digest)
    with pytest.raises(ValueError):
        baselines.create(project, study.model_copy(update={"project_id": uuid4()}))
    assert not project.experiments.exists()
    parent = project.experiments / "studies"
    with (
        patch.object(files, "commit", side_effect=KeyboardInterrupt),
        pytest.raises(KeyboardInterrupt),
    ):
        baselines.create(project, study)
    assert not list(parent.iterdir())
    with ThreadPoolExecutor(max_workers=4) as pool:
        jobs = [pool.submit(baselines.create, project, study) for _ in range(4)]
        assert all(job.result(timeout=10) == study.digest for job in jobs)
    for update in ({"revision": 2}, {"trial_ceiling": 30}):
        with pytest.raises(ValueError, match="mismatch"):
            baselines.create(project, study.model_copy(update=update))
    assert baselines.reopen(project, study.study_id, digest=study.digest) == study
    other = study.model_copy(update={"study_id": uuid4()})
    dest = parent / str(other.study_id)
    dest.mkdir()
    with pytest.raises(ValueError):
        baselines.create(project, other)
    assert not list(dest.iterdir())
    (dest / "unknown").write_text("preserve")
    with pytest.raises(ValueError):
        baselines.create(project, other)
    assert (dest / "unknown").read_text() == "preserve"


def test_invalid_baseline(study: StudyDefinition, tmp_path: Path) -> None:
    project = Research.open(str(study.project_id))
    digest = baselines.create(project, study)
    path = project.experiments / "studies" / str(study.study_id) / "definition.json"
    replaced = study.model_copy(update={"trial_ceiling": 31})
    for data in (
        b"{}",
        study.export().encode() + b" ",
        b"a" * (4 * 1024 * 1024 + 1),
        replaced.export().encode(),
    ):
        path.write_bytes(data)
        with pytest.raises(ValueError):
            baselines.reopen(project, study.study_id, digest=digest)
        assert path.read_bytes() == data
    target = path.rename(tmp_path / "other")
    path.symlink_to(target)
    with pytest.raises(OSError):
        baselines.reopen(project, study.study_id, digest=replaced.digest)
    path.unlink()
    path.hardlink_to(target)
    with pytest.raises(ValueError):
        baselines.reopen(project, study.study_id, digest=replaced.digest)


def test_sequential_session(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    import optuna

    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    assert baselines.discover(project)["studies"] == []
    with open_study(project, study) as session:
        session.optimize(lambda trial: float(trial.suggest_int("x", 2, 2)), n_trials=1)
        session.study.tell(session.study.ask(), state=optuna.trial.TrialState.PRUNED)
        session.study.ask()
        chosen = session.selection(0, method="first")
        assert chosen.parameters == {"x": 2} and chosen.objectives == (2.0,)
        with pytest.raises(ValueError):
            session.selection(1, method="pruned")
        with pytest.raises(BlockingIOError), open_study(project, study, resume_digest=study.digest):
            pass
    assert baselines.discover(project)["studies"][0]["backend"]
    with pytest.raises(FileExistsError), open_study(project, study):
        pass
    with (
        pytest.raises(ValueError),
        open_study(project, study.model_copy(update={"seed": 8}), resume_digest=study.digest),
    ):
        pass
    code = """import sys
from forge.lab import Research
from forge.lab.optimization import StudyDefinition
from forge.lab.optimization.sessions import open_study
d = StudyDefinition.load(sys.stdin.read())
with open_study(Research.open(str(d.project_id)),d,resume_digest=d.digest) as s:
    assert s.interrupted==(2,)
    s.fail_interrupted(2)
    s.optimize(lambda trial:1.,n_trials=1)
"""
    subprocess.run(
        [sys.executable, "-c", code], input=study.export(), text=True, timeout=20, check=True
    )
    more = study.model_copy(update={"trial_ceiling": 21})
    with open_study(project, more, resume_digest=study.digest) as session:
        assert [t.state.name for t in session.study.trials] == [
            "COMPLETE",
            "PRUNED",
            "FAIL",
            "COMPLETE",
        ]
        assert session.selection(0, method="first").completed == 2 and chosen.completed == 1
        with pytest.raises(ValueError):
            session.optimize(lambda _: 1.0, n_trials=18)
    with pytest.raises(ValueError), open_study(project, study, resume_digest=study.digest):
        pass


def test_in_memory(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    extra = study.objectives[0].model_copy(update={"name": "risk"})
    multi = study.model_copy(
        update={"objectives": (*study.objectives, extra), "storage": "memory@1"}
    )
    with open_study(project, multi) as session:
        session.optimize(lambda _: (1.0, 2.0), n_trials=1)
        assert session.selection(0, method="pareto").objectives == (1.0, 2.0)
    assert not project.experiments.exists()


def test_history_and_restart_seed(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import history, open_study

    project = Research.open(str(study.project_id))
    with (
        patch.object(files, "commit", side_effect=KeyboardInterrupt),
        pytest.raises(KeyboardInterrupt),
    ):
        baselines.create(project, study)
    baselines.create(project, study)
    with (
        patch.object(files, "commit", side_effect=KeyboardInterrupt),
        pytest.raises(KeyboardInterrupt),
        open_study(project, study),
    ):
        pass
    with open_study(project, study) as session:
        session.optimize(lambda trial: trial.suggest_float("x", 0, 1), n_trials=1)
    more = study.model_copy(update={"trial_ceiling": 30})
    with open_study(project, more, resume_digest=study.digest) as session:
        session.optimize(lambda trial: trial.suggest_float("x", 0, 1), n_trials=1)
    db = project.experiments / "studies" / str(study.study_id) / "optuna/trials.db"
    before = db.read_bytes()
    item = baselines.discover(project)["studies"][0]
    assert item["trial_ceiling"] == 30 and item["baseline_ceiling"] == study.trial_ceiling
    first = history(project, study.study_id, digest=study.digest, limit=1)
    second = history(project, study.study_id, digest=study.digest, offset=first["next_offset"])
    assert second["next_offset"] is None
    assert first["trials"][0]["parameters"] != second["trials"][0]["parameters"]
    assert db.read_bytes() == before
    with pytest.raises(ValueError):
        history(project, study.study_id, digest="invalid")


def test_retired_native_handle_cannot_write_into_next_study(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    with open_study(project, study) as first:
        stale = first.study
    other = study.model_copy(update={"study_id": uuid4()})
    with open_study(project, other) as second:
        with pytest.raises(ValueError, match="closed"):
            stale.ask()
        assert second.study.trials == []
    with open_study(project, study, resume_digest=study.digest) as resumed:
        assert resumed.study.trials == []


@pytest.mark.asyncio
async def test_selected_parameter_comparison(study: StudyDefinition) -> None:
    from unittest.mock import AsyncMock

    from forge.lab.tracking import registry

    baseline, candidate = uuid4(), uuid4()

    def result(parameters: dict[str, object], definition: StudyDefinition) -> dict[str, Any]:
        return {
            "payload": dict(
                selection=dict(
                    parameters=parameters,
                    definition=definition.model_dump(mode="json"),
                    constraints={},
                ),
                parameters={},
                metrics={},
                inputs=[],
                artifacts={},
                environment={},
                evidence_at_preparation={},
                reproduced_from=None,
            )
        }

    first = result(dict(null=None, flag=True, number=1, fixed=5), study)
    second = result(
        dict(flag=1, number=1.0, fixed=5), study.model_copy(update={"evaluation": "different@1"})
    )
    first["payload"]["reproduced_from"] = str(uuid4())
    with patch.object(registry, "detail", side_effect=[first, second]):
        comparison = await registry.compare(AsyncMock(), baseline, candidate)
    assert not comparison["directly_related"]
    assert comparison["reproducibility"] == "separate reproduction history"
    assert comparison["reproduced_from"]["left"] == first["payload"]["reproduced_from"]
    assert not comparison["matching_evaluation"] and not comparison["matching_inputs"]
    assert "trial_observation" in comparison["missing_evidence"]
    assert comparison["differences"]["parameters"] == []
    assert comparison["differences"]["trial_parameters"] == ["flag", "null", "number"]
    assert comparison["differences"]["study_definition"] == ["evaluation"]


def test_registration_time_observation(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from optuna.trial import TrialState

    from forge.lab.optimization import Selection
    from forge.lab.optimization.sessions import open_study
    from forge.lab.tracking.registry import observe_trial

    project = Research.open(str(study.project_id))
    memory = study.model_copy(update={"storage": "memory@1"})
    with open_study(project, memory) as session:
        session.optimize(lambda _: 1.0, n_trials=1)
        selected = session.selection(0, method="first")
        assert observe_trial(project, selected) == dict(
            status="unavailable", completed=None, baseline_digest=None
        )

    with open_study(project, study) as session:
        session.optimize(lambda trial: float(trial.suggest_int("x", 1, 1)), n_trials=1)
        chosen = session.selection(0, method="first")
        assert observe_trial(project, chosen)["status"] == "unavailable"
    more = study.model_copy(update={"trial_ceiling": study.trial_ceiling + 1})
    with open_study(project, more, resume_digest=study.digest) as session:
        session.study.tell(session.study.ask(), state=TrialState.PRUNED)
        session.study.tell(session.study.ask(), state=TrialState.FAIL)
        session.optimize(lambda _: 2.0, n_trials=1)
        extended = session.selection(0, method="first")
    assert chosen.completed == 1
    assert extended.baseline_digest == study.digest
    assert Selection.model_validate_json(extended.model_dump_json()) == extended
    expected = dict(status="observed", completed=2, baseline_digest=study.digest)
    assert observe_trial(project, chosen) == expected
    assert observe_trial(project, extended) == expected
    with pytest.raises(ValueError, match="differs"):
        observe_trial(project, chosen.model_copy(update={"parameters": {"x": True}}))
    with pytest.raises(ValueError, match="digest"):
        observe_trial(project, extended.model_copy(update={"baseline_digest": "0" * 64}))
    folder = project.experiments / "studies" / str(study.study_id)
    (folder / "optuna").rename(project.experiments / "saved")
    assert observe_trial(project, extended) == dict(
        status="unavailable", completed=None, baseline_digest=study.digest
    )


@pytest.mark.asyncio
async def test_registered_history_integrity(study: StudyDefinition) -> None:
    from datetime import UTC, datetime
    from unittest.mock import AsyncMock

    from forge.lab.optimization import Selection
    from forge.lab.tracking import Metric, prepare, publish, registry

    project = Research.open(str(study.project_id))
    run, result = uuid4(), uuid4()
    snapshot = publish(
        project,
        prepare(project, run, metrics={"test": Metric(value=1, meaning="example", unit="ticks")}),
    )
    selection = Selection(
        definition=study,
        backend_version="fixture",
        trial_number=0,
        completed=1,
        state="COMPLETE",
        method="first",
        parameters={"x": 1},
        objectives=(1.0,),
        constraints={},
    )
    data = dict(
        **snapshot.manifest["result"],
        registration_version=1,
        snapshot_digest=snapshot.manifest["sha256"],
        created_ns=snapshot.manifest["created_ns"],
        environment={},
        selection=selection.model_dump(mode="json"),
        reproduced_from=str(uuid4()),
    )
    observation = dict(status="observed", baseline_digest=study.digest, completed=2)
    conn = AsyncMock()

    def encode(value: object) -> bytes:
        return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()

    def load(raw: bytes) -> None:
        conn.execute.return_value.fetchone.return_value = (
            result,
            study.project_id,
            run,
            datetime.now(UTC),
            hashlib.sha256(raw).hexdigest(),
            raw,
        )

    for record in (data, dict(data, trial_observation=observation)):
        load(encode(record))
        assert (await registry.detail(conn, result))["payload"] == record
    raw = encode(data)
    for invalid in (
        raw.replace(b'{"artifacts":', b'{"version":1,"artifacts":'),
        raw.replace(b'"objectives":[1.0]', b'"objectives":[NaN]'),
        encode(dict(data, project_id=str(uuid4()))),
        encode(dict(data, snapshot_digest="0" * 64)),
        encode(
            dict(
                data,
                metrics={
                    "test": {
                        "meaning": "example",
                        "unit": "ticks",
                        "value": {"type": "int", "value": "1.0"},
                    }
                },
            )
        ),
        encode(dict(data, trial_observation=dict(observation, completed=0))),
        encode({k: v for k, v in data.items() if k != "inputs"}),
        encode({k: v for k, v in data.items() if k != "environment"}),
    ):
        assert invalid != raw
        load(invalid)
        with pytest.raises(ValueError, match="Invalid registered result evidence"):
            await registry.compare(conn, result, uuid4())


def test_resume_at_queued_ceiling(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    definition = study.model_copy(update={"trial_ceiling": 2})
    with open_study(project, definition) as session:
        session.study.enqueue_trial({"target": 100})
        session.optimize(lambda t: abs(t.suggest_int("target", 100, 125) - 125), n_trials=1)
    with open_study(project, definition, resume_digest=definition.digest) as session:
        session.study.enqueue_trial({"target": 125})
        with pytest.raises(ValueError, match="budget"):
            session.optimize(lambda _: 0.0, n_trials=2)
        session.optimize(lambda t: abs(t.suggest_int("target", 100, 125) - 125), n_trials=1)
        assert [trial.value for trial in session.study.trials] == [25.0, 0.0]
        with pytest.raises(ValueError, match="budget"):
            session.optimize(lambda _: 0.0, n_trials=1)


def test_queued_slots_and_terminal_states(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from optuna.trial import TrialState

    from forge.lab.optimization.sessions import open_study
    from forge.lab.tracking.registry import observe_trial

    project = Research.open(str(study.project_id))
    definition = study.model_copy(update={"trial_ceiling": 5})
    with open_study(project, definition) as session:
        session.study.tell(session.study.ask(), state=TrialState.PRUNED)
        session.study.tell(session.study.ask(), state=TrialState.FAIL)
        session.study.enqueue_trial({"x": 1})
        session.study.enqueue_trial({"x": 2})
        session.optimize(lambda t: t.suggest_int("x", 1, 2), n_trials=1)
    with open_study(project, definition, resume_digest=definition.digest) as session:
        with pytest.raises(ValueError, match="budget"):
            session.optimize(lambda _: 1.0, n_trials=3)
        session.optimize(lambda t: t.suggest_int("x", 1, 2), n_trials=2)
        assert len(session.study.trials) == 5 and session.study.trials[3].value == 2.0
        chosen = session.selection(2, method="first")
        session.study.enqueue_trial({"x": 2})
        with pytest.raises(ValueError, match="budget"):
            session.optimize(lambda _: 1.0, n_trials=1)
        with pytest.raises(ValueError, match="budget"):
            session.selection(2, method="first")
    for count_completed in (True, False):
        with pytest.raises(ValueError, match="budget"):
            observe_trial(project, chosen, count_completed=count_completed)
    with (
        pytest.raises(ValueError, match="ceiling"),
        open_study(project, definition, resume_digest=definition.digest),
    ):
        pass


def test_resume_recovers_hot_journal(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import history, open_study

    project = Research.open(str(study.project_id))
    with open_study(project, study) as session:
        session.optimize(lambda _: 4.0, n_trials=1)
    backend = project.experiments / "studies" / str(study.study_id) / "optuna"
    database = backend / "trials.db"
    journal = backend / "trials.db-journal"
    original = database.read_bytes()
    # Spill an uncommitted transaction before abrupt process loss.
    code = """
import os, sqlite3, sys
db = sqlite3.connect(sys.argv[1])
assert db.execute("PRAGMA journal_mode=DELETE").fetchone() == ("delete",)
db.execute("PRAGMA synchronous=FULL")
db.execute("PRAGMA cache_size=2")
db.execute("PRAGMA cache_spill=ON")
db.execute("BEGIN IMMEDIATE")
db.execute("CREATE TABLE spill (body BLOB)")
for _ in range(64):
    db.execute("INSERT INTO spill VALUES (zeroblob(4096))")
os._exit(0)
"""
    subprocess.run([sys.executable, "-c", code, database], check=True, timeout=10)
    dirty = database.read_bytes(), journal.read_bytes()
    assert dirty[0] != original and len(dirty[1]) > 512
    with pytest.raises(ValueError):
        history(project, study.study_id, digest=study.digest)
    with pytest.raises(ValueError), open_study(project, study, resume_digest="0" * 64):
        pass
    with (
        pytest.raises(ValueError),
        open_study(project, study.model_copy(update={"seed": 8}), resume_digest=study.digest),
    ):
        pass
    alias = project.experiments / "journal-alias"
    alias.hardlink_to(journal)
    with (
        pytest.raises(ValueError, match="unaliased"),
        open_study(project, study, resume_digest=study.digest),
    ):
        pass
    alias.unlink()
    assert (database.read_bytes(), journal.read_bytes()) == dirty
    with open_study(project, study, resume_digest=study.digest) as session:
        assert [trial.value for trial in session.study.trials] == [4.0]
        assert not journal.exists()
        assert database.read_bytes() == original
        session.optimize(lambda _: 3.0, n_trials=1)
    page = history(project, study.study_id, digest=study.digest)
    assert [trial["values"] for trial in page["trials"]] == [[4.0], [3.0]]
