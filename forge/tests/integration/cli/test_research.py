"""Exercise project commands with ordinary workspace discovery and no server."""

import json
import sys
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.cli.main import main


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
