"""Declared scientific compatibility without optimizer or storage access."""

import json
import subprocess
import sys
from pathlib import Path
from typing import Any
from uuid import uuid4

import pytest

from forge.lab import Research, projects
from forge.lab.optimization import StudyDefinition, compare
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
