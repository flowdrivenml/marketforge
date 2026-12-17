"""Unregistered run publication and independent evidence checks."""

import hashlib
import json
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from dataclasses import replace
from decimal import Decimal
from pathlib import Path
from typing import BinaryIO
from unittest.mock import patch
from uuid import uuid4

import pytest

from docs.content.examples.notebooks.dataset_fixtures import ID_BASE, START, build
from forge.datasets import MarketData
from forge.lab import RegisteredSource, Research, StreamRequest, projects
from forge.lab.tracking import Metric, discover, files, inspect, prepare, publish
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths


@pytest.fixture
def project(tmp_path: Path) -> Research:
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    paths = ProjectPaths.resolve(root=tmp_path)
    p = projects.initialize(paths, "trial")
    note = projects.notebook(paths, p.id, "draft")
    return Research.open(p.id, root=tmp_path, notebook=note.name)


def test_commit(project: Research, tmp_path: Path) -> None:
    run = uuid4()
    source = tmp_path / "example"
    source.write_bytes(b"abcdef")
    other = tmp_path / "sample"
    other.write_bytes(b"\x00")
    value = Decimal("1000.00000000000000000000000001")
    spec = prepare(
        project,
        run,
        metrics={"price": Metric(value=value, meaning="last", unit="USD")},
        parameters={"id": ID_BASE},
        artifacts={"a.csv": source, "b.bin": other},
    )
    assert not project.experiments.exists()
    with pytest.raises(FileNotFoundError):
        inspect(project, run)
    assert not project.experiments.exists()
    with ThreadPoolExecutor(max_workers=4) as pool:
        jobs = [pool.submit(publish, project, spec) for _ in range(4)]
        results = [job.result() for job in jobs]
    saved = results[0]
    assert all(r == saved for r in results)
    assert saved.status == "unregistered" and not saved.changes
    raw = (saved.directory / "manifest.json").read_bytes()
    assert str(tmp_path).encode() not in raw
    record = json.loads(raw)["result"]
    assert record["parameters"]["id"] == {"type": "int", "value": str(ID_BASE)}
    assert record["metrics"]["price"] == {
        "value": {"type": "Decimal", "value": str(value)},
        "meaning": "last",
        "unit": "USD",
    }
    for key, path in (("a.csv", source), ("b.bin", other)):
        expected = path.read_bytes()
        assert (
            record["artifacts"][key]
            == f"sha256:{hashlib.sha256(expected).hexdigest()}:{len(expected)}"
        )
        assert (saved.directory / "artifacts" / key).read_bytes() == expected
    source.unlink()
    assert publish(project, spec) == saved
    with pytest.raises(ValueError, match="Conflicting"):
        publish(project, prepare(project, run, metrics={}))
    assert inspect(project, run) == saved
    (saved.directory / "artifacts/a.csv").write_bytes(b"tamper")
    with pytest.raises(ValueError, match="Corrupt"):
        publish(project, spec)


def test_interrupted(project: Research, tmp_path: Path) -> None:
    run = uuid4()
    file = tmp_path / "payload"
    file.write_text("first")
    spec = prepare(project, run, metrics={}, artifacts={"file": file})
    file.write_text("later")
    with pytest.raises(ValueError, match="changed"):
        publish(project, spec)
    runs = project.experiments / "runs"
    assert not list(runs.iterdir())
    file.write_text("first")
    with (
        patch.object(files, "commit", side_effect=KeyboardInterrupt),
        pytest.raises(KeyboardInterrupt),
    ):
        publish(project, spec)
    assert not list(runs.iterdir())
    commit = files.commit

    def interrupt(parent: int, stage: str, name: str) -> None:
        commit(parent, stage, name)
        raise KeyboardInterrupt

    with patch.object(files, "commit", interrupt), pytest.raises(KeyboardInterrupt):
        publish(project, spec)
    assert publish(project, spec) == inspect(project, run)
    (runs / str(run) / "manifest.json").write_text("{}")
    with pytest.raises(ValueError):
        inspect(project, run)


def test_aliases(project: Research, tmp_path: Path) -> None:
    source = tmp_path / "file"
    source.write_text("untouched")
    alias = tmp_path / "alias"
    alias.symlink_to(source)
    fifo = tmp_path / "pipe"
    os.mkfifo(fifo)
    run = uuid4()
    for path in (alias, fifo, tmp_path / "x/../file"):
        with pytest.raises((ValueError, OSError)):
            prepare(project, run, metrics={}, artifacts={"x": path})
    for names in ([".."], ["../file"], ["a", "A"], [".hidden"]):
        with pytest.raises(ValueError):
            prepare(project, run, metrics={}, artifacts=dict.fromkeys(names, source))
    spec = prepare(project, run, metrics={}, artifacts={"x": source})
    parent = project.experiments / "runs"
    parent.mkdir(parents=True)
    entry = parent / str(run)
    entry.symlink_to(tmp_path)
    with pytest.raises(OSError):
        publish(project, spec)
    entry.unlink()
    entry.mkdir()
    with pytest.raises(ValueError):
        publish(project, spec)
    assert not list(entry.iterdir())
    entry.rmdir()
    source.rename(tmp_path / "moved")
    source.symlink_to(tmp_path / "moved")
    with pytest.raises(OSError):
        publish(project, spec)
    assert not list(parent.iterdir()) and source.read_text() == "untouched"


def test_relocation(project: Research) -> None:
    run = uuid4()
    saved = publish(project, prepare(project, run, metrics={}))
    moved = project.directory.rename(project.directory.with_name("new"))
    assert inspect(project, run) == saved
    (moved / "notebooks/draft.ipynb").unlink()
    with (moved / "project.toml").open("a") as out:
        out.write("# changed\n")
    checked = inspect(project, run)
    assert checked.manifest == saved.manifest
    assert set(checked.changes) == {
        "changed: project/project.toml",
        "missing: project/notebooks/draft.ipynb",
    }
    shutil.copytree(moved, moved.with_name("duplicate"))
    with pytest.raises(MarketForgeError, match="Duplicate"):
        inspect(project, run)


@pytest.mark.asyncio
async def test_inputs(project: Research) -> None:
    pytest.importorskip("pyarrow")
    build(project.paths.data_root)
    path = project.paths.data_root / "datasets/merged/501"
    request = StreamRequest(
        stream_id="binance.linear.perpetual.ETHUSDT.trades",
        kind="trades",
        start=START,
        end=START + 2,
    )
    local = project.select(path, request)
    registry = uuid4()
    ref = RegisteredSource(registry=registry, environment="testing", publication_id=5)
    dataset = replace(
        project.market.open(path), registry_context=f"testing:{registry}", publication_id=5
    )
    with patch.object(MarketData, "open_registered", return_value=dataset) as opened:
        registered = await project.select_registered(ref, request)
        run = uuid4()
        spec = prepare(project, run, metrics={}, inputs=[local, registered])
        (path / "part-000000.parquet").write_bytes(b"later")
        saved = publish(project, spec)
        assert any(change.startswith("changed: data/") for change in saved.changes)
        assert "registry not rechecked: input 1" in saved.changes
        assert opened.await_count == 1
    first, second = saved.manifest["result"]["inputs"]
    assert first["request"] == request.model_dump(mode="json")
    assert first["membership"]["instrument_id"] == ID_BASE
    assert second["registered"] == ref.model_dump(mode="json")
    # Multi-stream footer summaries need not establish exact extents or counts.
    declared = json.loads(spec.payload)
    observed = declared["inputs"][1]["membership"]
    observed.pop("reconstruction_rows", None)
    observed.update(
        matching_rows=None,
        observed_start_ns=None,
        observed_end_ns=None,
        membership_evidence="merge manifest + footer rank statistics",
    )
    declared["run_id"] = str(uuid4())
    nullable = replace(
        spec, payload=json.dumps(declared, sort_keys=True, separators=(",", ":")).encode()
    )
    assert publish(project, nullable).manifest["result"] == declared
    declared["inputs"][1]["registered"]["file_id"] = 1
    with pytest.raises(ValueError):
        publish(
            project,
            replace(
                spec, payload=json.dumps(declared, sort_keys=True, separators=(",", ":")).encode()
            ),
        )


def test_no_extras(project: Research) -> None:
    code = """
import sys
from forge.lab import Research
from forge.lab.tracking import prepare, publish
from uuid import uuid4
p=Research.open('trial')
publish(p,prepare(p,uuid4(),metrics={}))
assert not {'pyarrow','polars','optuna','jupyterlab'} & sys.modules.keys()
"""
    subprocess.run([sys.executable, "-c", code], cwd=project.paths.root, check=True, timeout=10)
    for value in (float("inf"), Decimal("NaN")):
        with pytest.raises(ValueError):
            prepare(project, uuid4(), metrics={}, parameters={"invalid": value})
        with pytest.raises(ValueError):
            Metric(value=value, meaning="mean", unit="USD")


def test_competing_publication(project: Research) -> None:
    run = uuid4()
    plans = [prepare(project, run, metrics={}, parameters={"seed": n}) for n in range(2)]
    with ThreadPoolExecutor(max_workers=2) as pool:
        jobs = [pool.submit(publish, project, plan) for plan in plans]
    successes = [job.result() for job in jobs if job.exception() is None]
    assert successes == [inspect(project, run)]
    errors = [job.exception() for job in jobs if job.exception() is not None]
    assert (
        len(errors) == 1 and isinstance(errors[0], ValueError) and "Conflicting" in str(errors[0])
    )
    assert list((project.experiments / "runs").iterdir()) == [successes[0].directory]


def test_empty_destination_race(project: Research) -> None:
    run = uuid4()
    plan = prepare(project, run, metrics={})
    commit = files.commit

    def race(parent: int, stage: str, name: str) -> None:
        os.mkdir(name, dir_fd=parent)
        commit(parent, stage, name)

    with patch.object(files, "commit", race), pytest.raises(ValueError, match="Incomplete"):
        publish(project, plan)
    assert not list((project.experiments / "runs" / str(run)).iterdir())


def test_inventory(project: Research, tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    assert not discover(project).summaries and not project.experiments.exists()
    for bad in (0, -1, 101, True):
        with pytest.raises(ValueError):
            discover(project, limit=bad)
    source = tmp_path / "input"
    source.write_text("original")
    runs = sorted(uuid4() for _ in range(3))
    for run in reversed(runs):
        publish(project, prepare(project, run, metrics={}, artifacts={"a": source}))
    root = project.experiments / "runs"
    (root / f".{uuid4()}.tmp").mkdir()
    first = root / str(runs[0])
    (first / "artifacts/a").write_text("tampered")
    with (
        patch.object(files, "digest", side_effect=AssertionError),
        patch.object(files, "fingerprint", side_effect=AssertionError),
    ):
        page = discover(project, limit=2)
        assert [s.run_id for s in page.summaries] == runs[:2]
        assert page.next_offset == 2 and not page.issues
        last = discover(project, offset=page.next_offset)
        assert [s.run_id for s in last.summaries] == runs[2:]
        assert last.next_offset is None and not last.truncated
    with pytest.raises(ValueError, match="Corrupt"):
        inspect(project, runs[0])
    monkeypatch.setattr("forge.lab.tracking._SCAN_LIMIT", 2)
    assert discover(project).truncated


def test_inventory_issues(project: Research) -> None:
    good, bad = uuid4(), uuid4()
    saved = publish(project, prepare(project, good, metrics={}))
    root = saved.directory.parent
    (root / str(uuid4())).symlink_to(saved.directory)
    (root / "unexpected").touch()
    (root / str(uuid4())).mkdir()
    for raw in (
        b"{}",
        b"a" * (4 * 1024 * 1024 + 1),
        (saved.directory / "manifest.json").read_bytes(),
    ):
        entry = root / str(uuid4())
        entry.mkdir()
        (entry / "artifacts").mkdir()
        (entry / "manifest.json").write_bytes(raw)
    corrupt = publish(project, prepare(project, bad, metrics={}))
    doc = corrupt.manifest
    result = doc["result"]
    result["evidence_at_preparation"]["outside/secret"] = result["evidence_at_preparation"][
        "project/project.toml"
    ]
    body = {k: v for k, v in doc.items() if k != "sha256"}
    doc["sha256"] = hashlib.sha256(
        json.dumps(body, sort_keys=True, separators=(",", ":")).encode()
    ).hexdigest()
    (corrupt.directory / "manifest.json").write_text(
        json.dumps(doc, sort_keys=True, separators=(",", ":"))
    )
    with pytest.raises(ValueError, match="evidence location"):
        inspect(project, bad)
    page = discover(project)
    assert [s.run_id for s in page.summaries] == [good]
    assert len(page.issues) == 7
    shutil.rmtree(saved.directory)
    with pytest.raises(FileNotFoundError):
        inspect(project, good)
    assert not discover(project).summaries


def test_disappearing_run(project: Research) -> None:
    lost, retained = uuid4(), uuid4()
    saved = publish(project, prepare(project, lost, metrics={}))
    publish(project, prepare(project, retained, metrics={}))
    directory = files.directory

    def remove_before_open(parent: int, name: str):
        if name == str(lost):
            shutil.rmtree(saved.directory)
        return directory(parent, name)

    with patch.object(files, "directory", side_effect=remove_before_open):
        page = discover(project)
    assert [s.run_id for s in page.summaries] == [retained]
    assert [issue.entry for issue in page.issues] == [str(lost)]


def test_saved_declarations(project: Research) -> None:
    run = uuid4()
    prepared = prepare(
        project,
        run,
        metrics={"cost": Metric(value=Decimal("-0.00"), meaning="fee", unit="USD")},
        parameters={"integer": 2**59, "negative": -0.0, "enabled": True, "text": "True"},
    )
    assert json.loads(prepared.payload)["parameters"] == {
        "integer": {"type": "int", "value": str(2**59)},
        "negative": {"type": "float", "value": "-0.0"},
        "enabled": {"type": "bool", "value": "True"},
        "text": {"type": "str", "value": "True"},
    }
    for tag, value in (
        ("bool", "true"),
        ("int", "01"),
        ("Decimal", "NaN"),
        ("Decimal", "bad"),
        ("float", "inf"),
        ("float", "-0"),
        ("float", "1.00"),
        ("int", True),
        ("unknown", "0"),
    ):
        result = json.loads(prepared.payload)
        result["parameters"]["text"] = {"type": tag, "value": value}
        invalid = json.dumps(result, sort_keys=True, separators=(",", ":")).encode()
        with pytest.raises(ValueError):
            publish(project, replace(prepared, payload=invalid))
    assert not project.experiments.exists()
    saved = publish(project, prepared)
    assert saved.manifest["result"]["metrics"]["cost"]["value"] == {
        "type": "Decimal",
        "value": "-0.00",
    }
    manifest = saved.directory / "manifest.json"
    original = manifest.read_bytes()
    for change in (
        {"meaning": ""},
        {"unit": None},
        {"value": {"type": "bool", "value": "True"}},
        {"value": {"type": "str", "value": "1"}},
        {"extra": 0},
    ):
        body = json.loads(original)
        del body["sha256"]
        body["result"]["metrics"]["cost"].update(change)
        body["sha256"] = hashlib.sha256(
            json.dumps(body, sort_keys=True, separators=(",", ":")).encode()
        ).hexdigest()
        manifest.write_text(json.dumps(body, sort_keys=True, separators=(",", ":")))
        with pytest.raises(ValueError):
            inspect(project, run)
        assert [issue.entry for issue in discover(project).issues] == [str(run)]


def test_input_declarations(project: Research) -> None:
    pytest.importorskip("pyarrow")
    build(project.paths.data_root)
    path = project.paths.data_root / "datasets/merged/501"
    request = StreamRequest(
        stream_id="okx.linear.perpetual.BTC-USDT-SWAP.depth",
        kind="depth",
        time_field="system_timestamp_ns",
        start=START + 500,
        end=START + 501,
    )
    depth = project.select(path, request)
    run = uuid4()
    prepared = prepare(project, run, metrics={}, inputs=[depth])
    saved = publish(project, prepared)
    assert inspect(project, run) == publish(project, prepared) == saved
    assert saved.manifest["result"]["inputs"][0]["membership"] == depth.membership
    raw = (saved.directory / "manifest.json").read_bytes()
    for field, change in (
        ("request", {"kind": "trades"}),
        ("request", {"start": True}),
        ("request", {"end": START}),
        ("membership", {"matching_rows": False}),
        ("membership", {"stream_id": "other"}),
        ("membership", {"reconstruction_rows": -1}),
        ("membership", {"observed_end_ns": START - 1}),
        ("membership", {"fingerprint": "bad", "unexpected": None}),
        ("source", {"local": "root/../escape"}),
        ("source", {"local": "/tmp/path"}),
        (
            "source",
            {
                "registered": RegisteredSource(
                    registry=uuid4(), environment="testing", file_id=5
                ).model_dump(mode="json")
            },
        ),
    ):
        body = json.loads(raw)
        del body["sha256"]
        record = body["result"]["inputs"][0]
        (record if field == "source" else record[field]).update(change)
        body["sha256"] = hashlib.sha256(
            json.dumps(body, sort_keys=True, separators=(",", ":")).encode()
        ).hexdigest()
        (saved.directory / "manifest.json").write_text(
            json.dumps(body, sort_keys=True, separators=(",", ":"))
        )
        with pytest.raises(ValueError):
            inspect(project, run)
        assert len(discover(project).issues) == 1


def test_selected_source_evidence(project: Research) -> None:
    run = uuid4()
    names = ("src/model.py", "src/util/empty.py")
    model, empty = (project.directory / name for name in names)
    empty.parent.mkdir(parents=True)
    empty.touch()
    model.write_bytes(b"raise AssertionError")
    original = prepare(project, run, metrics={})
    assert original == prepare(project, run, metrics={}, source_files=[])
    prepared = prepare(project, run, metrics={}, source_files=names)
    expected = json.loads(original.payload)
    for name in names:
        data = (project.directory / name).read_bytes()
        expected["evidence_at_preparation"][f"project/{name}"] = (
            f"sha256:{hashlib.sha256(data).hexdigest()}:{len(data)}"
        )
    assert json.loads(prepared.payload) == expected
    (empty.parent / "unused.py").write_text("ignored")
    assert prepare(project, run, metrics={}, source_files=names[::-1]) == prepared
    assert prepare(project, run, metrics={}, source_files=names[:1]) != prepared

    model.write_text("changed")
    empty.unlink()
    saved = publish(project, prepared)
    assert saved.manifest["result"] == expected
    assert saved.changes == ("changed: project/src/model.py", "missing: project/src/util/empty.py")
    empty.touch()
    with pytest.raises(ValueError, match="Conflicting"):
        publish(project, prepare(project, run, metrics={}, source_files=names))
    with pytest.raises(ValueError, match="Conflicting"):
        publish(project, original)
    model.unlink()
    empty.write_bytes(b"later")
    moved = project.directory.rename(project.directory.with_name("relocated"))
    with patch.object(files, "fingerprint", side_effect=AssertionError):
        assert discover(project).summaries[0].run_id == run
    checked = inspect(project, run)
    assert checked.manifest == saved.manifest
    assert checked.changes == (
        "missing: project/src/model.py",
        "changed: project/src/util/empty.py",
    )
    assert publish(project, prepared) == checked
    (moved / names[0]).symlink_to(moved / names[1])
    assert inspect(project, run).changes[0] == "unavailable: project/src/model.py"


def test_invalid_sources(project: Research) -> None:
    src = project.directory / "src"
    src.mkdir(exist_ok=True)
    helper = src / "a"
    helper.touch()
    (src / "link").symlink_to(helper)
    (src / "dir").symlink_to(src)
    os.mkfifo(src / "pipe")
    (src / "other").touch()
    (src / "hard").hardlink_to(src / "other")
    for name in (
        "",
        "src",
        "src/",
        "src//a",
        "src/./a",
        "src/../project.toml",
        "project.toml",
        "src/a/",
        "src/dir/a",
        "src/link",
        "src/hard",
        "src/pipe",
        "src/missing",
        "src/abc\\file",
        str(helper),
    ):
        with pytest.raises((ValueError, OSError)):
            prepare(project, uuid4(), metrics={}, source_files=[name])
    with pytest.raises(ValueError, match="Duplicate"):
        prepare(project, uuid4(), metrics={}, source_files=["src/a", "src/a"])
    assert not project.experiments.exists()


def test_source_replacement(project: Research) -> None:
    helper = project.directory / "src/helper.py"
    helper.parent.mkdir(exist_ok=True)
    helper.touch()
    digest = files.digest

    def replace_helper(stream: BinaryIO, copy_to: BinaryIO | None) -> str:
        value = digest(stream, copy_to)
        if os.path.samestat(os.fstat(stream.fileno()), helper.stat()):
            helper.unlink()
            helper.touch()
        return value

    with patch.object(files, "digest", replace_helper), pytest.raises(ValueError, match="changed"):
        prepare(project, uuid4(), metrics={}, source_files=["src/helper.py"])
    with (project.directory / "project.toml").open("a") as out:
        out.write("revision = 2\n")
    with pytest.raises(ValueError, match="Reopen"):
        prepare(project, uuid4(), metrics={}, source_files=["src/helper.py"])
    shutil.copytree(project.directory, project.directory.with_name("duplicate"))
    with pytest.raises(MarketForgeError, match="Duplicate"):
        prepare(project, uuid4(), metrics={}, source_files=["src/helper.py"])
    assert not project.experiments.exists()
