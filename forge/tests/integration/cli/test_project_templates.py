"""Non-executing project import, preview and publication."""

import json
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.cli.main import main
from forge.lab import projects
from forge.lab.projects import bundles
from forge.lab.tracking import files
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths


def test_import_project(workspace: Path, capsys: pytest.CaptureFixture[str]) -> None:
    pytest.importorskip("nbformat")
    paths = ProjectPaths(workspace, workspace / "data")
    original = projects.initialize(paths, "original")
    note = projects.notebook(paths, "original", "first")
    doc = json.loads(note.read_bytes())
    doc["cells"][1].update(
        source="raise AssertionError()",
        execution_count=2,
        outputs=[dict(output_type="stream", name="stdout", text="old")],
    )
    note.write_text(json.dumps(doc))
    (original.directory / "src").mkdir()
    helper = original.directory / "src/helper.py"
    helper.write_text("raise AssertionError()")
    command = ["--project-root", str(workspace), "--json", "template"]
    assert (
        main(
            [
                *command,
                "create",
                "starter",
                "--from",
                str(original.directory),
                "--include",
                "src/helper.py",
                "--include",
                "notebooks/first.ipynb",
            ]
        )
        == 0
    )
    template = Path(json.loads(capsys.readouterr().out)["path"])
    assert main([*command, "validate", "starter"]) == 0
    assert json.loads(capsys.readouterr().out)["valid"]
    assert main([*command, "list"]) == 0
    assert (
        "workspace:research/projects/starter@1.0.0"
        in json.loads(capsys.readouterr().out)["templates"]
    )
    args = paths, "new", "starter", dict[str, object]()
    preview = bundles.generate(*args)
    assert not preview.directory.exists()
    with (
        patch.object(files, "commit", side_effect=KeyboardInterrupt),
        pytest.raises(KeyboardInterrupt),
    ):
        bundles.generate(*args, preview.preview)
    assert list(preview.directory.parent.iterdir()) == [original.directory]
    source = template / "files/src/helper.py"
    source.write_text("different")
    with pytest.raises(MarketForgeError, match="Stale"):
        bundles.generate(*args, preview.preview)
    source.write_text(helper.read_text())
    output = bundles.generate(*args, preview.preview)
    assert output.project is not None and output.project.id != original.id
    assert projects.resolve(paths, "new") == output.project
    assert (preview.directory / "src/helper.py").read_text() == helper.read_text()
    cell = json.loads((preview.directory / "notebooks/first.ipynb").read_text())["cells"][1]
    assert not cell["outputs"] and cell["execution_count"] is None
    assert cell["source"] == "raise AssertionError()"
    assert json.loads(note.read_text()) == doc
    with pytest.raises(MarketForgeError, match="exists"):
        bundles.generate(*args, preview.preview)


def test_refuse_project_files(workspace: Path) -> None:
    paths = ProjectPaths(workspace, workspace / "data")
    for names in (
        ["project.toml"],
        ["../README.md"],
        [".env"],
        ["data.parquet"],
        ["README.md", "README.md"],
    ):
        with pytest.raises(MarketForgeError):
            bundles.create(paths, "unsafe", workspace, names)
    (workspace / "README.md").symlink_to(workspace / "forge/pyproject.toml")
    with pytest.raises(OSError):
        bundles.create(paths, "unsafe", workspace, ["README.md"])
    assert not (workspace / "workspace/templates").exists()


@pytest.mark.parametrize("stem", ["-bad", "n" * 97, "expanded"])
def test_unreadable_bundle(workspace: Path, stem: str) -> None:
    pytest.importorskip("nbformat")
    paths = ProjectPaths(workspace, workspace / "data")
    project = projects.initialize(paths, "author")
    notebook = projects.notebook(paths, "author", "example")
    doc = json.loads(notebook.read_bytes())
    if stem == "expanded":
        doc["cells"][0]["source"] = "δ" * 1_410_000
    raw = json.dumps(doc, ensure_ascii=False).encode()
    name = f"templates/{stem}.ipynb"
    source = project.directory / name
    source.parent.mkdir(exist_ok=True)
    source.write_bytes(raw)
    (project.directory / "README.md").write_text("preserve")
    bundles.create(paths, "baseline", project.directory, ["README.md"])
    before = bundles.inventory(paths)
    with pytest.raises(MarketForgeError):
        bundles.create(paths, "invalid", project.directory, [name])
    assert source.read_bytes() == raw and bundles.inventory(paths) == before
    assert not (workspace / "workspace/templates/research/projects/invalid").exists()
    malformed = before[0].model_copy(update={"sources": {name: raw}})
    with pytest.raises(MarketForgeError):
        bundles.validate(malformed)
    with (
        patch.object(bundles, "inventory", return_value=[malformed]),
        pytest.raises(MarketForgeError),
    ):
        bundles.generate(paths, "copy", "baseline", {})
    assert not (workspace / "workspace/research/copy").exists()


def test_bundle_logical_conflict_and_capacity(workspace: Path) -> None:
    paths = ProjectPaths(workspace, workspace / "data")
    (workspace / "README.md").write_text("Notes")
    original = bundles.create(paths, "flow", workspace, ["README.md"])
    original.rename(original.with_name("flow-v1"))
    before = bundles.inventory(paths)
    with pytest.raises(MarketForgeError, match="already exists"):
        bundles.create(paths, "flow", workspace, ["README.md"])
    assert not original.exists() and bundles.inventory(paths) == before
    for i in range(63):
        (original.parent / f".reserved-{i}").mkdir()
    with pytest.raises(MarketForgeError, match="Too many"):
        bundles.create(paths, "next", workspace, ["README.md"])
    assert bundles.inventory(paths) == before
