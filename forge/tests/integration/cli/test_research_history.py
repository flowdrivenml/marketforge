"""Research project previews, local trial history and explicitly scoped registry reads."""

import json
from pathlib import Path
from typing import Any
from unittest.mock import patch
from uuid import UUID, uuid4

import pytest

from forge.cli.commands import research
from forge.cli.main import main
from forge.lab import Research, projects
from forge.lab.optimization import StudyDefinition
from forge.shared.database.connection import is_testing
from forge.shared.paths import ProjectPaths
from forge.tests.unit.lab.test_studies import study as study


def test_project_preview(workspace: Path, capsys: pytest.CaptureFixture[str]) -> None:
    command = ["--project-root", str(workspace), "--json"]
    (workspace / "README.md").write_text("Notebook starter")
    assert (
        main(
            [
                *command,
                "template",
                "create",
                "guide",
                "--from",
                str(workspace),
                "--include",
                "README.md",
            ]
        )
        == 0
    )
    capsys.readouterr()
    init = [*command, "research", "init", "example"]
    args = [*init, "--template", "guide"]
    assert main(args) == 2
    assert main([*init, "--preview"]) == 2
    assert main([*args, "--preview"]) == 0
    preview = json.loads(capsys.readouterr().out)
    path = Path(preview["directory"])
    assert not path.exists() and not preview["published"]
    assert main([*args, "--confirm", "incorrect"]) == 2
    assert not path.exists()
    assert main([*args, "--confirm", preview["preview"]]) == 0
    result = json.loads(capsys.readouterr().out)
    assert result["published"] and result["project"]["name"] == "example"
    assert (path / "README.md").read_text() == "Notebook starter"
    assert set(result["files"]) == {p.name for p in path.iterdir()}


def test_pinned_trials(study: StudyDefinition, capsys: pytest.CaptureFixture[str]) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    with open_study(project, study) as session:
        session.optimize(lambda _: 1.0, n_trials=2)
    folder = project.experiments / "studies" / str(study.study_id)
    before = {p: p.read_bytes() for p in folder.rglob("*") if p.is_file()}
    command = ["--project-root", str(project.paths.root), "--json", "research"]
    capsys.readouterr()
    with patch.object(research, "database_dsn", side_effect=AssertionError):
        assert main([*command, "studies", project.project.id]) == 0
        (record,) = json.loads(capsys.readouterr().out)["studies"]
        assert record["digest"] == study.digest and record["backend"]
        args = [
            *command,
            "trials",
            project.project.id,
            str(study.study_id),
            "--limit",
            "1",
            "--digest",
        ]
        assert main([*args, "wrong"]) == 2
        assert main([*args, study.digest]) == 0
        page = json.loads(capsys.readouterr().out)
        assert page["trials"][0]["number"] == 0 and page["next_offset"] == 1
        assert main([*args, study.digest, "--offset", "1"]) == 0
        page = json.loads(capsys.readouterr().out)
        assert page["trials"][0]["number"] == 1 and page["next_offset"] is None
        assert main([*args, study.digest, "--offset", "-1"]) == 2
    assert {p: p.read_bytes() for p in folder.rglob("*") if p.is_file()} == before
    with open_study(project, study, resume_digest=study.digest) as session:
        session.optimize(lambda _: float("inf"), n_trials=1)
    assert main([*args, study.digest, "--offset", "2"]) == 2
    assert "nonfinite" in capsys.readouterr().err


def test_registry_scope(workspace: Path, capsys: pytest.CaptureFixture[str]) -> None:
    project = projects.initialize(ProjectPaths.resolve(root=workspace), "compare")
    first, second, identity = (str(uuid4()) for _ in range(3))
    command = ["--project-root", str(workspace), "--json", "research"]

    def testing(root: Path) -> str:
        assert root == workspace and is_testing()
        return "fixture"

    with (
        patch.object(research, "database_dsn", side_effect=testing) as dsn,
        patch.object(research, "database_connection"),
        patch.object(research, "registry_id", return_value=identity),
        patch.object(research.registry, "results", return_value=[{"result_id": first}]) as page,
        patch.object(
            research.registry, "detail", return_value={"payload": {"password": "private"}}
        ),
        patch.object(
            research.registry, "compare", return_value={"matching_inputs": False}
        ) as compare,
    ):
        assert main([*command, "compare", first, "bad", "--testing"]) == 2
        assert main([*command, "results", project.name, "--limit", "101", "--testing"]) == 2
        dsn.assert_not_called()
        assert main([*command, "results", project.name, "--offset", "2", "--testing"]) == 0
        results = json.loads(capsys.readouterr().out)
        assert results["registry"] == identity and results["environment"] == "testing"
        assert results["results"] == [{"result_id": first}]
        assert page.await_args and page.await_args.args[1] == UUID(project.id)
        assert page.await_args.kwargs == {"offset": 2, "limit": 25}
        assert main([*command, "result", first, "--testing"]) == 0
        assert json.loads(capsys.readouterr().out)["result"]["payload"]["password"] == "[redacted]"
        assert main([*command, "compare", first, second, "--testing"]) == 0
        assert not json.loads(capsys.readouterr().out)["comparison"]["matching_inputs"]
        assert compare.await_args and compare.await_args.args[1:] == (UUID(first), UUID(second))


def test_study_guide(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    guide = (Path(__file__).resolve().parents[4] / "docs/content/research/studies.md").read_text()
    project = Research.open(str(study.project_id))
    ns: dict[str, Any] = {"project": project, "study": study}
    for block in guide.split("```python")[1:4]:
        exec(block.split("```")[0], ns)
    assert ns["selected"].completed == 4
    assert ns["snapshot"].manifest["sha256"] == ns["snapshot_digest"]
