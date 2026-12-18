"""Public deployment entry point with a real, local service signal."""

import json
from pathlib import Path

import pytest

from forge.cli.main import main
from forge.deployment.local import create_fixture
from forge.shared.paths import ProjectPaths
from forge.tests.unit.test_deployment import paths as paths


def test_rehearsal_cli(paths: ProjectPaths, capsys: pytest.CaptureFixture[str]) -> None:
    host: Path = paths.root / "host"
    args = ["--project-root", str(paths.root), "--json", "deploy", "demo", "book"]
    assert main(args) == 2
    assert "--fixture" in json.loads(capsys.readouterr().err)["error"]["message"]
    first = create_fixture(paths, "demo", "book", host)
    args += ["--fixture", str(host)]
    assert main([*args, "--plan"]) == 0
    assert json.loads(capsys.readouterr().out)["candidate"] == first
    assert main(args) == 0
    assert json.loads(capsys.readouterr().out)["active"] == first
    create_fixture(paths, "demo", "book", host, revision="v2", ready=False)
    assert main(args) == 1
    failure = json.loads(capsys.readouterr().out)
    assert failure["active"] == first and failure["rollback"] == "restored"
    assert main([*args, "--status"]) == 0
    assert json.loads(capsys.readouterr().out)["ready"]
