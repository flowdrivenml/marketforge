"""Reviewed registry selections, using isolated normalized and interleaved Parquet files."""

import ast
import json
from dataclasses import replace
from pathlib import Path
from typing import Any
from unittest.mock import patch
from uuid import uuid4

import pytest

from docs.content.examples.notebooks.dataset_fixtures import ID_BASE, NAMESPACE, PRICE, START, build
from forge.datasets import MarketData
from forge.lab import Research, handoff, projects
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths

REGISTRY = str(uuid4())
CONTEXT = f"testing:{REGISTRY}"
OUTPUT = "f" * 64
TRADE = "binance.linear.perpetual.ETHUSDT.trades"
NORMAL: dict[str, Any] = dict(
    publication=42,
    engine_publication="101",
    namespace=NAMESPACE,
    instrument=str(ID_BASE),
    stream=TRADE,
    exchange="binance",
    data_type="trade",
    primary_files=[15, 17],
    start=START,
    finish=START + 2,
)
MERGE: dict[str, Any] = dict(publication=43, file_count=1)
CONVERT: dict[str, Any] = dict(output_ref=OUTPUT, target_quote="EUR", data_type="combined")
CLOCK = "event_timestamp_ns"


@pytest.fixture
def lab(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Research:
    for module in ("pyarrow", "polars", "nbformat"):
        pytest.importorskip(module)
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    monkeypatch.delenv("MARKETFORGE_PROJECT_ROOT", raising=False)
    paths = ProjectPaths.resolve(root=tmp_path)
    projects.initialize(paths, "trial")
    build(paths.data_root)
    return Research.open("trial", root=tmp_path)


async def select(
    lab: Research, view: str, *rows: dict[str, Any]
) -> tuple[tuple[handoff.Group, ...], ...]:
    return await handoff.choices(lab.paths, view, rows, registry=REGISTRY, testing=True)


@pytest.mark.asyncio
async def test_files_and_fail_closed(lab: Research) -> None:
    file = lab.market.open(lab.paths.data_root / "datasets/normalized/101")
    ds = replace(file, registry_context=CONTEXT, publication_id=42, dataset_id=15)
    with patch.object(
        MarketData, "open_registered", side_effect=[ds, replace(ds, dataset_id=17)]
    ) as opened:
        ((group,),) = await select(lab, "Normalized", NORMAL)
        assert [c.kwargs["file_id"] for c in opened.await_args_list] == [15, 17]
        assert all(
            c.kwargs["publication_id"] is None and c.kwargs["testing"]
            for c in opened.await_args_list
        )
        assert [m.source.file_id for m in group.members] == [15, 17]
        assert str(ID_BASE) in group.label and NAMESPACE in group.label
        assert group.members[0].request.end is None
    with patch.object(MarketData, "open_registered", side_effect=[ds, FileNotFoundError()]):
        with pytest.raises(FileNotFoundError):
            await handoff.validate(lab.paths, (group,))
    with patch.object(MarketData, "open_registered", return_value=ds) as opened:
        for bad in (
            replace(ds, publication_id=44),
            replace(ds, registry_context=f"production:{REGISTRY}"),
            replace(ds, registry_context=f"testing:{uuid4()}"),
            replace(ds, dataset_id=17),
            replace(ds, instrument_namespace="other"),
            replace(ds, manifest_sha256="b" * 64),
            replace(ds, metadata_scope="unknown membership"),
        ):
            opened.return_value = bad
            with pytest.raises(ValueError):
                await handoff.preview(
                    lab.paths, lab.project.id, "study", "exploration", {}, (group,)
                )
        opened.return_value = ds
        for changes in (
            dict(namespace="foreign"),
            dict(instrument=float(ID_BASE)),
            dict(instrument=True),
            dict(exchange="other"),
            dict(primary_files=[15, 15]),
            dict(primary_files=[]),
            dict(primary_files=[True]),
            dict(unsupported_filter="ignore me"),
            dict(data_type="depth"),
        ):
            with pytest.raises(ValueError):
                await select(lab, "Normalized", NORMAL | changes)
        with pytest.raises(ValueError):
            await select(lab, "Raw", {})
        ((bounded,),) = await select(
            lab, "Normalized", NORMAL | dict(primary_files=[15], requested_start_ns=START)
        )
        with pytest.raises(ValueError):
            bounded.interval(start=None, end=None, time_field=CLOCK)
        with pytest.raises(ValueError):
            bounded.interval(start=START, end=START + 1, time_field="system_timestamp_ns")


@pytest.mark.asyncio
async def test_notebook(lab: Research, monkeypatch: pytest.MonkeyPatch) -> None:
    merged = replace(
        lab.market.open(lab.paths.data_root / "datasets/merged/501"),
        registry_context=CONTEXT,
        publication_id=43,
    )
    args = (lab.paths, lab.project.id, "study", "exploration", dict[str, object]())
    with patch.object(MarketData, "open_registered", return_value=merged) as opened:
        ((trade, depth),) = await select(lab, "Merged", MERGE)
        assert TRADE in trade.label
        assert ((trade,),) == await select(lab, "Merged", MERGE | dict(stream=TRADE))
        opened.return_value = replace(merged, streams_by_key=merged.streams_by_key * 2)
        with pytest.raises(ValueError):
            await select(lab, "Merged", MERGE)
        opened.return_value = merged
        groups = (
            depth,
            trade.interval(start=START, end=START + 2, time_field=CLOCK),
            trade.interval(start=START + 1, end=START + 2, time_field=CLOCK),
            trade.interval(start=START + 100, end=None, time_field="system_timestamp_ns"),
        )
        plan = await handoff.preview(*args, groups)
        assert not plan.notebook.parent.exists()
        opened.return_value = replace(merged, publication_id=44)
        with pytest.raises(ValueError):
            await handoff.validate(lab.paths, groups)
        opened.return_value = merged
        with pytest.raises(MarketForgeError, match="Stale"):
            handoff.publish(*args, await handoff.validate(lab.paths, groups[::-1]), plan.preview)
        checked = await handoff.validate(lab.paths, groups)
        assert handoff.publish(*args, checked, plan.preview) == plan
        with pytest.raises(FileExistsError):
            handoff.publish(*args, checked, plan.preview)
        text = plan.notebook.read_text()
        assert str(lab.paths.root) not in text
        setup = json.loads(text)["cells"][0]
        assert setup["id"] == "forge-data"
        monkeypatch.chdir(plan.notebook.parent)
        code = compile(
            setup["source"], "trusted setup", "exec", flags=ast.PyCF_ALLOW_TOP_LEVEL_AWAIT
        )
        ns: dict[str, Any] = {}
        await eval(code, ns)
        assert ns["research_project"].project.id == lab.project.id
        (book,), (first,), (empty,), (system,) = ns["research_inputs"]
        assert book.head(columns=["instrument_id"]).to_dicts() == [{"instrument_id": ID_BASE + 1}]
        assert [
            r["trade"]["price"]
            for b in first.batches(columns=["trade"], batch_size=1)
            for r in b.to_pylist()
        ] == [PRICE]
        assert empty.head().height == 0
        assert system.head().height == 2
        opened.return_value = replace(merged, registry_context=f"testing:{uuid4()}")
        with pytest.raises(ValueError):
            await eval(code, {})


@pytest.mark.asyncio
async def test_conversion_and_templates(lab: Research) -> None:
    merged = lab.market.open(lab.paths.data_root / "datasets/merged/501")
    converted = replace(
        merged, operation="convert", registry_context=CONTEXT, output_ref=OUTPUT, target_quote="EUR"
    )
    folder = lab.paths.root / "workspace/templates/research/notebooks/source"
    (folder / "files").mkdir(parents=True)
    spec = folder / "template.toml"
    header = """schema_version=1
[template]
name="flow"
category="research/notebooks"
version="1.0.0"
"""
    spec.write_text(header)
    source = folder / "files/example.ipynb"
    doc = json.loads(projects.notebook(lab.paths, lab.project.id, "original").read_text())
    source.write_text(json.dumps(doc))
    args = (lab.paths, lab.project.id, "study", "flow", dict[str, object]())
    with patch.object(MarketData, "open_registered", return_value=converted) as opened:
        ((trade, _),) = await select(lab, "Converted", CONVERT)
        assert OUTPUT in trade.label and "EUR" in trade.label
        opened.assert_awaited_once_with(
            publication_id=None, file_id=None, output_ref=OUTPUT, testing=True
        )
        for changes in (dict(output_ref=OUTPUT[:12]), dict(target_quote="USD")):
            with pytest.raises(ValueError):
                await select(lab, "Converted", CONVERT | changes)
        opened.return_value = replace(converted, output_ref="c" * 64)
        with pytest.raises(ValueError):
            await handoff.validate(lab.paths, (trade,))
        opened.return_value = converted
        checked = await handoff.validate(lab.paths, (trade,))
        first = await handoff.preview(*args, (trade,))
        source.write_text(json.dumps(doc, indent=2))
        with pytest.raises(MarketForgeError, match="Stale"):
            handoff.publish(*args, checked, first.preview)
        spec.write_text(header + '[parameters.research_inputs]\ntype="string"\n')
        with pytest.raises(MarketForgeError, match="Reserved"):
            await handoff.preview(*args, (trade,))
        spec.write_text(header)
        doc["metadata"]["kernelspec"]["language"] = "R"
        source.write_text(json.dumps(doc))
        with pytest.raises(MarketForgeError, match="Python notebook"):
            await handoff.preview(*args, (trade,))
        doc["metadata"]["kernelspec"]["language"] = "python"
        source.write_text(json.dumps(doc))
        latest = await handoff.preview(*args, (trade,))
        lab.directory.rename(lab.directory.with_name("relocated"))
        with pytest.raises(MarketForgeError, match="Stale"):
            handoff.publish(*args, checked, latest.preview)


@pytest.mark.asyncio
async def test_literal_labels(lab: Research) -> None:
    merged = lab.market.open(lab.paths.data_root / "datasets/merged/501")
    first = merged.streams_by_key[0]
    label = "')\nraise RuntimeError('untrusted')\n#"
    stream = replace(first, identity=dict(first.identity or {}, exchange=label))
    changed = replace(merged, streams_by_key=(stream,), registry_context=CONTEXT, publication_id=43)
    args = (lab.paths, lab.project.id, "study", "exploration", dict[str, object]())
    with patch.object(MarketData, "open_registered", return_value=changed):
        ((group,),) = await select(lab, "Merged", MERGE)
        plan = await handoff.preview(*args, (group,))
        checked = await handoff.validate(lab.paths, (group,))
        handoff.publish(*args, checked, plan.preview)
        setup = json.loads(plan.notebook.read_bytes())["cells"][0]["source"]
        tree = ast.parse(setup)
        assert len(tree.body) == 2
        call = next(n for n in ast.walk(tree) if isinstance(n, ast.Call))
        payload = json.loads(ast.literal_eval(call.args[0]))
        assert payload["selection"]["groups"][0]["members"][0]["exchange"] == label
