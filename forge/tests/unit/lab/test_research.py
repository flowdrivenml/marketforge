"""One project and one bounded input, using real local MarketData predicates."""

import json
import shutil
import subprocess
import sys
from dataclasses import replace
from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest
from docs.content.examples.notebooks.dataset_fixtures import ID_BASE, NAMESPACE, PRICE, START, build

from forge.cli.main import main
from forge.datasets import MarketData
from forge.lab import RegisteredSource, Research, StreamRequest, projects
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths

TRADE = StreamRequest(
    stream_id="binance.linear.perpetual.ETHUSDT.trades",
    kind="trades",
    instrument_id=ID_BASE,
    instrument_namespace=NAMESPACE,
)
PUB = Path("example/datasets/merged/501")


@pytest.fixture
def workspace(tmp_path: Path) -> ProjectPaths:
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    paths = ProjectPaths.resolve(root=tmp_path, data_root=Path("example"))
    projects.initialize(paths, "liquidity")
    return paths


def test_local_project(
    workspace: ProjectPaths, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    root = workspace.root
    monkeypatch.delenv("MARKETFORGE_PROJECT_ROOT", raising=False)
    assert main(["--project-root", str(root), "--json", "research", "show", "liquidity"]) == 0
    identity = json.loads(capsys.readouterr().out)["project"]["id"]
    note = projects.notebook(workspace, identity, "draft")
    (note.parent / "link.ipynb").symlink_to(note)
    p = Research.open(identity, root=root, data_root=Path("example"))
    assert p.notebook is p.notebook_metadata is None
    assert p.project == Research.discover(root=root).projects[0]
    assert p.configuration["project"]["id"] == p.project.id == identity
    assert p.market.paths == workspace
    assert p.experiments == root / "workspace/experiments" / identity
    assert not p.experiments.parent.exists()
    moved = p.directory.rename(p.directory.with_name("relocated"))
    for cwd in (root, moved, moved / "notebooks"):
        monkeypatch.chdir(cwd)
        current = Research.open("liquidity", notebook="draft.ipynb")
        assert current.notebook == moved / "notebooks/draft.ipynb"
        assert (
            current.notebook_metadata
            and current.notebook_metadata["kernelspec"]["name"] == "python3"
        )
        assert current.experiments == p.experiments
    for name in ("../project.toml", "link.ipynb", "absent.ipynb"):
        with pytest.raises(ValueError):
            Research.open(identity, notebook=name)
    shutil.copytree(moved, moved.with_name("copy"), symlinks=True)
    with pytest.raises(MarketForgeError, match="Duplicate"):
        Research.open("liquidity")


def test_without_extras(workspace: ProjectPaths) -> None:
    code = """
import sys
from forge.lab import Research
assert Research.open('liquidity').project.name == 'liquidity'
assert not {'pyarrow','polars','optuna','jupyterlab','forge.lab.tracking'} & sys.modules.keys()
"""
    subprocess.run([sys.executable, "-c", code], cwd=workspace.root, check=True, timeout=10)


@pytest.fixture
def research(workspace: ProjectPaths) -> Research:
    pytest.importorskip("pyarrow")
    pytest.importorskip("polars")
    build(workspace.data_root)
    return Research.open("liquidity", root=workspace.root, data_root=workspace.data_root)


def test_scoped_reads(research: Research) -> None:
    scoped = TRADE.model_copy(update={"start": START, "end": START + 2})
    for path in (PUB, PUB / "part-000000.parquet"):
        rows = research.select(path, scoped)
        assert rows.source == research.paths.root / path
        assert rows.membership["instrument_namespace"] == NAMESPACE
        assert rows.head(columns=["instrument_id"]).to_dicts() == [{"instrument_id": ID_BASE}]
        batches = rows.batches(columns=["trade"], batch_size=1)
        assert [r["trade"]["price"] for b in batches for r in b.to_pylist()] == [PRICE]
    all_trades = research.select(PUB, TRADE)
    assert [
        r["event_timestamp_ns"] for b in all_trades.batches(batch_size=1) for r in b.to_pylist()
    ] == [START, START + 2]
    assert (
        research.select(PUB, TRADE.model_copy(update={"start": START + 1, "end": START + 2}))
        .head()
        .height
        == 0
    )
    system = TRADE.model_copy(update={"start": START + 100, "time_field": "system_timestamp_ns"})
    assert research.select(PUB, system).head().height == 2
    normalized = research.select(
        "example/datasets/normalized/101", TRADE.model_copy(update={"fingerprint": "a" * 64})
    )
    assert normalized.membership["fingerprint"] == "a" * 64
    with pytest.raises(ValueError, match="committed"):
        research.select("example/datasets/unknown.parquet", TRADE)


@pytest.mark.parametrize(
    "change",
    [
        {"instrument_namespace": "another"},
        {"instrument_namespace": None},
        {"instrument_id": ID_BASE + 1},
        {"instrument_id": True},
        {"kind": "depth"},
        {"time_field": "unsupported"},
        {"start": START, "end": START},
        {"start": 1.5},
        {"fingerprint": "wrong"},
        {"stream_id": "unknown"},
    ],
)
def test_refuse_broadening(research: Research, change: dict[str, object]) -> None:
    with pytest.raises(ValueError):
        research.select(PUB, TRADE.model_copy(update=change))


@pytest.mark.asyncio
async def test_registered_source(research: Research) -> None:
    registry = uuid4()
    source = RegisteredSource(registry=registry, environment="testing", publication_id=12)
    dataset = replace(
        research.market.open(PUB), registry_context=f"testing:{registry}", publication_id=12
    )
    with patch.object(MarketData, "open_registered", return_value=dataset) as opened:
        rows = await research.select_registered(source, TRADE)
        opened.assert_awaited_once_with(
            publication_id=12, file_id=None, output_ref=None, testing=True
        )
        assert rows.source == source and rows.head().height == 2
        for bad in (
            replace(dataset, registry_context=f"production:{registry}"),
            replace(dataset, registry_context=f"testing:{uuid4()}"),
            replace(dataset, publication_id=13),
            replace(dataset, metadata_scope="unknown membership"),
            replace(dataset, streams_by_key=dataset.streams_by_key * 2),
        ):
            opened.return_value = bad
            with pytest.raises(ValueError):
                await research.select_registered(source, TRADE)
        for change in (
            {"publication_id": None},
            {"output_ref": "a" * 64},
            {"publication_id": None, "output_ref": "a" * 63},
            {"file_id": True},
        ):
            with pytest.raises(ValueError):
                await research.select_registered(source.model_copy(update=change), TRADE)
        converted = RegisteredSource(registry=registry, environment="testing", output_ref="b" * 64)
        opened.return_value = replace(dataset, output_ref=converted.output_ref)
        assert (await research.select_registered(converted, TRADE)).source == converted
        opened.side_effect = MarketForgeError("Unavailable output")
        with pytest.raises(MarketForgeError, match="Unavailable"):
            await research.select_registered(converted, TRADE)


def test_same_numeric_identity_in_another_namespace(research: Research) -> None:
    other = (
        shutil.copytree(research.paths.data_root, research.paths.root / "other")
        / "datasets/normalized/101"
    )
    path = other / "manifest.json"
    manifest = json.loads(path.read_bytes())
    manifest["instrument_namespace"] = "marketforge:other:historical:v1"
    path.write_text(json.dumps(manifest))
    with pytest.raises(ValueError, match="namespace"):
        research.select(other, TRADE)
    alternate = TRADE.model_copy(update={"instrument_namespace": manifest["instrument_namespace"]})
    assert research.select(other, alternate).head()["instrument_id"][0] == ID_BASE
    with pytest.raises(ValueError, match="namespace"):
        research.select(PUB, alternate)


def test_restricted_intervals(research: Research) -> None:
    from forge.lab.evaluation import restrict
    from forge.lab.optimization import Partition

    rows = research.select(PUB, TRADE.model_copy(update={"start": START, "end": START + 3}))
    subset = restrict(rows, Partition(name="last", start_ns=START + 1, end_ns=START + 3))
    assert [r["event_timestamp_ns"] for b in subset.batches() for r in b.to_pylist()] == [START + 2]
    with pytest.raises(ValueError):
        restrict(subset, Partition(name="too-wide", start_ns=START, end_ns=START + 3))


def test_purged_windows() -> None:
    from forge.lab.evaluation import walk_forward
    from forge.lab.optimization import Partition

    development = Partition(name="dev", start_ns=1, end_ns=25)
    holdout = Partition(name="test", start_ns=25, end_ns=29)
    for expanding in (True, False):
        folds = list(
            walk_forward(
                development,
                holdout,
                train_ns=8,
                validation_ns=5,
                horizon_ns=2,
                embargo_ns=1,
                expanding=expanding,
            )
        )
        assert [(a.start_ns, a.end_ns, b.start_ns, b.end_ns) for a, b in folds] == [
            (1, 9, 12, 17),
            (1 if expanding else 6, 14, 17, 22),
        ]
    for wrong in (True, -1, 50):
        with pytest.raises(ValueError):
            next(walk_forward(development, holdout, train_ns=8, validation_ns=5, horizon_ns=wrong))
    with pytest.raises(ValueError):
        next(walk_forward(development, development, train_ns=8, validation_ns=5, horizon_ns=2))
