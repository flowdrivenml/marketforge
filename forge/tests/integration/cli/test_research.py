"""Exercise project commands with ordinary workspace discovery and no server."""

import hashlib
import json
import shutil
import subprocess
import sys
from decimal import Decimal
from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest

from forge.cli.main import main
from forge.lab import Research
from forge.lab.tracking import Metric, prepare, publish


def test_project_commands(workspace: Path, capsys: pytest.CaptureFixture[str]) -> None:
    args = ["--project-root", str(workspace), "--json", "research"]
    assert main([*args, "list"]) == 0
    assert json.loads(capsys.readouterr().out)["projects"] == []
    assert main([*args, "init", "liquidity"]) == 0
    project = json.loads(capsys.readouterr().out)["project"]
    assert project["name"] == "liquidity"
    assert main([*args, "show", project["id"]]) == 0
    assert json.loads(capsys.readouterr().out)["project"] == project
    assert main([*args, "notebook", "liquidity", "exploration"]) == 0
    path = Path(json.loads(capsys.readouterr().out)["notebook"])
    assert path == workspace / "workspace/research/liquidity/notebooks/exploration.ipynb"
    assert path.is_file()
    assert main([*args, "init", "liquidity"]) == 2
    output = capsys.readouterr()
    assert not output.out
    assert "already exists" in json.loads(output.err)["error"]["message"]
    assert main(["--project-root", str(workspace), "research", "list"]) == 0
    assert project["id"] in capsys.readouterr().out


def test_interactive_launch(workspace: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("MARKETFORGE_PROJECT_ROOT", str(workspace))
    assert main(["research", "init", "liquidity"]) == 0
    assert main(["research", "notebook", "liquidity", "exploration"]) == 0
    project = workspace / "workspace/research/liquidity"
    item = project / "notebooks/exploration.ipynb"
    before = item.read_bytes()
    args = ["research", "open", "liquidity"]
    with patch("forge.lab.projects.find_spec") as installed, patch("subprocess.run") as launch:
        assert main(["--json", *args]) == 2
        installed.assert_not_called()
        installed.return_value = None
        assert main(args) == 2
        launch.assert_not_called()
        installed.return_value = object()
        launch.return_value.returncode = 1
        assert main(args) == 2
        launch.return_value.returncode = 0
        assert main(args) == 0
        launch.assert_called_with(
            [
                sys.executable,
                "-I",
                "-m",
                "jupyterlab",
                "--ServerApp.ip=127.0.0.1",
                "--ServerApp.root_dir=.",
            ],
            cwd=project,
            check=False,
        )
    assert item.read_bytes() == before


def test_snapshot_commands(workspace: Path, capsys: pytest.CaptureFixture[str]) -> None:
    args = ["--project-root", str(workspace)]
    query = [*args, "--json", "research", "snapshots"]
    assert main([*args, "research", "init", "trial"]) == 0
    capsys.readouterr()
    assert main([*query, "trial"]) == 0
    assert not json.loads(capsys.readouterr().out)["summaries"]
    research = Research.open("trial", root=workspace)
    assert not research.experiments.exists()
    ids = sorted(uuid4() for _ in range(2))
    helper = research.directory / "src/model.py"
    helper.parent.mkdir(exist_ok=True)
    helper.write_text("raise AssertionError")
    for run in ids:
        publish(
            research,
            prepare(
                research,
                run,
                parameters={"n": 2**54 + 1, "api_key": "synthetic-private"},
                source_files=["src/model.py"],
                metrics={
                    "rate": Metric(
                        value=Decimal("3.00000000000000001"), unit="USD", meaning="[red]price[/red]"
                    )
                },
            ),
        )
    moved = research.directory.rename(research.directory.with_name("moved"))
    project = research.project.id
    before = {p: p.stat().st_mtime_ns for p in research.experiments.rglob("*")}
    result = subprocess.run(
        [sys.executable, "-m", "forge.cli.main", *query, project, "--limit", "1"],
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    )
    page = json.loads(result.stdout)
    assert page["schema_version"] == 1 and page["next_offset"] == 1
    assert page["summaries"][0]["run_id"] == str(ids[0])
    assert main([*query, "trial", "--offset", "1"]) == 0
    assert json.loads(capsys.readouterr().out)["summaries"][0]["run_id"] == str(ids[1])
    assert main([*query, project, str(ids[1])]) == 0
    detail = json.loads(capsys.readouterr().out)
    assert detail["changes"] == [] and detail["manifest"]["status"] == "unregistered"
    record = detail["manifest"]["result"]
    assert record["parameters"]["n"] == {"type": "int", "value": str(2**54 + 1)}
    assert record["metrics"]["rate"]["value"] == {"type": "Decimal", "value": "3.00000000000000001"}
    assert main([*args, "research", "snapshots", "trial", str(ids[1])]) == 0
    text = capsys.readouterr().out
    assert "[red]price[/red]" in text and "synthetic-private" not in text
    assert record["parameters"]["api_key"] == "[redacted]"
    stored = research.experiments / "runs" / str(ids[1]) / "manifest.json"
    assert (
        json.loads(stored.read_bytes())["result"]["parameters"]["api_key"]["value"]
        == "synthetic-private"
    )
    (moved / "src/model.py").unlink()
    assert main([*query, project, str(ids[1])]) == 0
    assert json.loads(capsys.readouterr().out)["changes"] == ["missing: project/src/model.py"]
    assert before == {p: p.stat().st_mtime_ns for p in research.experiments.rglob("*")}
    path = research.experiments / "runs" / str(ids[0]) / "manifest.json"
    damaged = json.loads(path.read_bytes())
    del damaged["sha256"]
    del damaged["result"]["metrics"]["rate"]["unit"]
    damaged["sha256"] = hashlib.sha256(
        json.dumps(damaged, sort_keys=True, separators=(",", ":")).encode()
    ).hexdigest()
    path.write_text(json.dumps(damaged, sort_keys=True, separators=(",", ":")))
    assert main([*query, project]) == 0
    listing = json.loads(capsys.readouterr().out)
    assert [s["run_id"] for s in listing["summaries"]] == [str(ids[1])]
    assert [i["entry"] for i in listing["issues"]] == [str(ids[0])]
    assert main([*args, "research", "snapshots", project, str(ids[0])]) == 2
    assert "Cannot verify" in capsys.readouterr().err
    for option in (
        ["bad"],
        [str(uuid4())],
        [str(ids[0])],
        ["--limit", "0"],
        [str(ids[1]), "--offset", "1"],
    ):
        assert main([*query, project, *option]) == 2
        assert json.loads(capsys.readouterr().err)["error"]["message"]
    shutil.copytree(moved, moved.with_name("duplicate"))
    assert main([*query, project]) == 2
    assert "Duplicate" in capsys.readouterr().err
