"""A reviewed selection and one persistent study across two isolated Jupyter kernels."""

import asyncio
import json
import os
import subprocess
import sys
from collections.abc import Iterator
from dataclasses import dataclass, replace
from decimal import Decimal
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Any, LiteralString, cast
from unittest.mock import patch
from uuid import UUID, uuid4

import pytest

from docs.content.examples.notebooks import dataset_fixtures as data
from forge.datasets import Dataset, MarketData
from forge.lab import Research, handoff, projects
from forge.lab.optimization import Input, Objective, Partition, Selection, StudyDefinition
from forge.lab.tracking import inspect, registry
from forge.shared.database.migrations import load_migrations
from forge.shared.ownership import WorkspaceOwnership
from forge.shared.paths import ProjectPaths
from forge.tests.integration.cli.test_replay import ROOT, install

pytestmark = pytest.mark.engine
REGISTRY = "7bf11896-f07d-4c06-bd61-87187519c989"
STREAM = "binance.linear.perpetual.ETHUSDT.trades"


async def publication(market: MarketData, **lookup: object) -> Dataset:
    """Replace only database lookup. Open fresh physical files at every review and restart."""
    assert lookup == dict(publication_id=43, file_id=None, output_ref=None, testing=True)
    physical = market.open(market.paths.data_root / "datasets/merged/501", strict=True)
    return replace(physical, publication_id=43, registry_context=f"testing:{REGISTRY}")


async def _review(project: Research) -> tuple[Path, StudyDefinition]:
    with patch.object(MarketData, "open_registered", publication):
        (members,) = await handoff.choices(
            project.paths,
            "Merged",
            [{"publication": 43, "file_count": 1}],
            registry=REGISTRY,
            testing=True,
        )
        assert len(members) == 2
        (trade,) = (m for m in members if m.members[0].request.stream_id == STREAM)
        selected = trade.interval(
            start=data.START, end=data.START + 2, time_field="event_timestamp_ns"
        )
        args = (project.paths, project.project.id, "bars", "exploration", dict[str, object]())
        plan = await handoff.preview(*args, (selected,))
        checked = await handoff.validate(project.paths, (selected,))
        with WorkspaceOwnership(project.paths):
            assert handoff.publish(*args, checked, plan.preview) == plan
    study = StudyDefinition(
        schema_version=1,
        project_id=UUID(project.project.id),
        study_id=uuid4(),
        revision=1,
        inputs=(
            Input(name="trades", dataset="synthetic@501", selection=selected.members[0].request),
        ),
        partitions=(Partition(name="fixture", start_ns=data.START, end_ns=data.START + 2),),
        objectives=(
            Objective(
                name="error",
                revision="1",
                meaning="Absolute volume difference",
                unit="0.001 base",
                direction="minimize",
            ),
        ),
        workload="volume@1",
        implementation="spectra@1",
        evaluation="one-bar@1",
        environment="local@1",
        search_space="target@1",
        constraints=None,
        sampler="random@1",
        pruner=None,
        seed=5,
        concurrency=1,
        storage="sequential@1",
        trial_ceiling=2,
    )
    return plan.notebook, study


@dataclass(frozen=True)
class Run:
    project: Research
    identity: UUID
    digest: str
    selection: Selection


def _kernel(root: Path, notebook: Path, study: StudyDefinition, index: int) -> Run:
    before = notebook.read_bytes()
    doc = json.loads(before)
    assert doc["cells"][0]["id"] == "forge-data"
    # Add a test adapter and the maintained workflow cells to an in-memory copy.
    setup = """from unittest.mock import patch
from forge.tests.integration.cli.test_handoff_kernel import MarketData, publication
lookup = patch.object(MarketData, "open_registered", publication)
lookup.start()
"""
    resume = study.digest if index else None
    trial = f"""from uuid import uuid4
from forge.lab.optimization import StudyDefinition
from forge.lab.optimization.sessions import open_study
from forge.lab.tracking import Metric, prepare, publish
import json
study = StudyDefinition.load({study.export()!r})
assert study.inputs[0].selection == rows.request
bar, = receipt["report"]["bars"]
with open_study(project, study, resume_digest={resume!r}) as session:
    session.study.enqueue_trial({{"target": {(100, 125)[index]}}})
    session.optimize(lambda t: abs(t.suggest_int("target", 100, 125) - bar["volume"]), n_trials=1)
    selected = session.selection({index}, method="fixture candidate")
run = uuid4()
snapshot = publish(project, prepare(
    project, run, inputs=(rows,),
    metrics={{"error": Metric(value=selected.objectives[0], unit="0.001 base",
                              meaning="Absolute volume difference")}},
    parameters={{"input": receipt["input_sha256"], "executable": receipt["executable_sha256"]}},
))
print(json.dumps(dict(run=str(run), digest=snapshot.manifest["sha256"],
                      selected=selected.model_dump(mode="json"), bar=bar)))
"""
    guide = (ROOT / "docs/content/research/reviewed-selection.md").read_text()
    examples = [block.split("```")[0] for block in guide.split("```python")[1:]]

    def cell(name: str, source: str) -> dict[str, object]:
        return dict(
            cell_type="code", id=name, metadata={}, execution_count=None, outputs=[], source=source
        )

    doc["cells"].insert(0, cell("adapter", setup))
    doc["cells"].append(cell("close-adapter", "lookup.stop()"))
    doc["cells"].extend(cell(f"example-{i}", source) for i, source in enumerate(examples))
    doc["cells"].append(cell("trial", trial))
    env = dict(
        HOME=str(root),
        PATH=str(Path(sys.executable).parent) + os.pathsep + os.defpath,
        PYTHONPATH=str(ROOT),
        JUPYTER_PLATFORM_DIRS="1",
        POLARS_MAX_THREADS="1",
    )
    result = subprocess.run(
        [
            sys.executable,
            "-m",
            "nbconvert",
            "--stdin",
            "--stdout",
            "--to",
            "notebook",
            "--execute",
            "--ExecutePreprocessor.timeout=15",
        ],
        cwd=notebook.parent,
        env=env,
        input=json.dumps(doc),
        text=True,
        capture_output=True,
        timeout=45,
    )
    assert result.returncode == 0, result.stderr[-2500:]
    assert notebook.read_bytes() == before
    outputs = json.loads(result.stdout)["cells"][-1]["outputs"]
    execution = json.loads("".join(next(o["text"] for o in outputs if o.get("name") == "stdout")))
    bar = execution["bar"]
    assert bar["first_ns"] == bar["last_ns"] == bar["available_ns"] == data.START
    assert (bar["volume"], bar["delta"], bar["notional"]) == (125, 125, 345601 * 125)
    selected = Selection.model_validate_json(json.dumps(execution["selected"]))
    assert selected.definition == study and selected.completed == index + 1
    assert selected.trial_number == index and selected.parameters["target"] == (100, 125)[index]
    assert selected.objectives == ((25.0,) if index == 0 else (0.0,))
    project = Research.open(str(study.project_id), root=root)
    return Run(project, UUID(execution["run"]), execution["digest"], selected)


@pytest.fixture(scope="module")
def runs() -> Iterator[tuple[Run, Run]]:
    for module in ("nbconvert", "ipykernel", "pyarrow", "polars", "optuna"):
        pytest.importorskip(module)
    with TemporaryDirectory(prefix="mf-kernel-") as directory:
        root = Path(directory)
        (root / "engine").mkdir()
        (root / "forge").mkdir()
        (root / "forge/pyproject.toml").touch()
        paths = ProjectPaths.resolve(root=root)
        install(paths, "spectra")
        with patch.object(data, "PRICE", Decimal("3456.01")):
            data.build(paths.data_root)
        project = projects.initialize(paths, "bars")
        notebook, study = asyncio.run(_review(Research.open(project.id, root=root)))
        yield _kernel(root, notebook, study, 0), _kernel(root, notebook, study, 1)


def test_scoped_replay_and_resume(runs: tuple[Run, Run]) -> None:
    evidence: list[dict[str, Any]] = []
    for run in runs:
        snapshot = inspect(run.project, run.identity)
        assert snapshot.manifest["sha256"] == run.digest
        result = snapshot.manifest["result"]
        (source,) = result["inputs"]
        assert source["registered"]["registry"] == REGISTRY
        assert source["registered"]["publication_id"] == 43
        assert source["request"]["instrument_id"] == data.ID_BASE
        assert source["request"]["stream_id"] == STREAM
        assert (source["request"]["start"], source["request"]["end"]) == (
            data.START,
            data.START + 2,
        )
        evidence.append(result["parameters"])
    assert evidence[0] == evidence[1]


@pytest.mark.database
@pytest.mark.asyncio
async def test_registered_comparison(database: registry.Connection, runs: tuple[Run, Run]) -> None:
    await database.execute("SET LOCAL lock_timeout='2s'")
    if await (await database.execute("SELECT to_regnamespace('research')")).fetchone() == (None,):
        sql = next(m.sql for m in load_migrations() if m.version == 28)
        await database.execute(cast(LiteralString, sql))
    results: list[UUID] = []
    for run in runs:
        saved = await run.project.register_result(
            database,
            run.identity,
            digest=run.digest,
            selection=run.selection,
        )
        assert saved["payload"]["trial_observation"]["completed"] == 2
        results.append(UUID(saved["result_id"]))
    pair = await registry.compare(database, results[0], results[1])
    assert (
        pair["matching_inputs"]
        and pair["matching_metric_definitions"]
        and pair["matching_evaluation"]
    )
    assert pair["differences"]["trial_parameters"] == ["target"]
    assert pair["differences"]["metrics"] == ["error"]
    assert not pair["independently_verified"]
