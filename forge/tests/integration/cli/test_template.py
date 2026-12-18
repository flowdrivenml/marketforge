"""Offline scoped notebook templates through Forge and the publication service."""

import ast
import json
from concurrent.futures import ThreadPoolExecutor
from importlib import import_module
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.cli.main import main
from forge.lab import projects
from forge.lab.projects import templates
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths
from forge.shared.templates import resolve

DESCRIPTOR = """
schema_version = 1
[template]
name = "sample"
category = "research/notebooks"
version = "2.0.0"
[parameters.label]
type = "string"
required = true
[parameters.window]
type = "integer"
minimum = 1
maximum = 20
default = 10
[parameters.kind]
type = "enum"
allowed = ["trade","book"]
default = "trade"
[parameters.rate]
type = "float"
default = 2.5
[parameters.enabled]
type = "boolean"
default = false
"""


@pytest.fixture
def paths(workspace: Path) -> ProjectPaths:
    paths = ProjectPaths(workspace, workspace / "data")
    projects.initialize(paths, "trial")
    return paths


def example(paths: ProjectPaths) -> Path:
    source = paths.root / "input.ipynb"
    doc = json.loads(templates.inventory(paths, None)[0].source)
    doc["cells"][0]["source"] = "$x^2$"
    doc["cells"][1].update(
        source=["# preserve\n", "raise AssertionError()"],
        metadata={"execution": {"state": "done"}},
        execution_count=2,
        outputs=[{"output_type": "stream", "name": "stdout", "text": "old"}],
    )
    doc["metadata"].update(widgets={}, project_id="prior")
    source.write_text(json.dumps(doc))
    return source


def managed(paths: ProjectPaths) -> Path:
    source = example(paths)
    directory = paths.root / "workspace/templates/research/notebooks/two"
    (directory / "files").mkdir(parents=True)
    (directory / "template.toml").write_text(DESCRIPTOR)
    source.rename(directory / "files/input.ipynb")
    return directory


def test_import_and_preview(paths: ProjectPaths, capsys: pytest.CaptureFixture[str]) -> None:
    pytest.importorskip("nbformat")
    source = example(paths)
    original = source.read_bytes()
    base = ["--project-root", str(paths.root), "--json"]
    assert main([*base, "template", "create", "sample", "--from", str(source)]) == 0
    template = Path(json.loads(capsys.readouterr().out)["path"])
    assert source.read_bytes() == original
    assert main([*base, "template", "validate", "sample"]) == 0
    assert json.loads(capsys.readouterr().out)["valid"]
    args = [*base, "research", "notebook", "trial", "draft", "--template", "sample"]
    assert main([*args, "--preview"]) == 0
    preview = json.loads(capsys.readouterr().out)
    path = Path(preview["notebook"])
    assert not path.parent.exists()
    assert not preview["published"]
    assert main([*args, "--confirm", preview["preview"]]) == 0
    assert json.loads(capsys.readouterr().out)["published"]
    template.unlink()
    doc = json.loads(path.read_bytes())
    import_module("nbformat").validate(doc)
    markdown, code = doc["cells"]
    assert markdown["source"] == "$x^2$"
    assert code["source"] == ["# preserve\n", "raise AssertionError()"]
    assert code["execution_count"] is None and not code["outputs"] and not code["metadata"]
    assert set(doc["metadata"]) == {"kernelspec", "marketforge"}
    assert doc["metadata"]["marketforge"]["fingerprint"] == preview["fingerprint"]


def test_scopes_and_parameters(paths: ProjectPaths) -> None:
    pytest.importorskip("nbformat")
    directory = managed(paths)
    project = projects.resolve(paths, "trial")
    templates.create(paths, project, "sample", example(paths))
    items = templates.inventory(paths, project)
    with pytest.raises(MarketForgeError, match="Ambiguous"):
        resolve(items, "sample")
    assert resolve(items, "project:sample").descriptor.template.version == "1.0.0"
    assert resolve(items, "sample@2.0.0").scope == "workspace"
    label = "it's quoted\nimport bad"
    args = (paths, "trial", "new", "workspace:research/notebooks/sample@2.0.0")
    for inputs in (
        {},
        {"label": 1},
        {"label": "ok", "enabled": 1},
        {"label": "ok", "window": True},
        {"label": "ok", "window": 21},
        {"label": "ok", "rate": float("inf")},
        {"label": "ok", "kind": "other"},
        {"label": "ok", "unknown": 1},
    ):
        with pytest.raises(MarketForgeError):
            templates.generate(*args, dict(inputs))
    preview = templates.generate(*args, {"label": label})
    with pytest.raises(MarketForgeError, match="Stale"):
        templates.generate(*args, {"label": "changed"}, preview.preview)
    descriptor = directory / "template.toml"
    descriptor.write_text(DESCRIPTOR + "\n")
    with pytest.raises(MarketForgeError, match="Stale"):
        templates.generate(*args, {"label": label}, preview.preview)
    descriptor.write_text(DESCRIPTOR)
    templates.generate(*args, {"label": label}, preview.preview)
    doc = json.loads(preview.notebook.read_bytes())
    cells = ast.parse(doc["cells"][0]["source"]).body
    assert len(cells) == 5 and all(isinstance(s, ast.Assign) for s in cells)
    assert doc["metadata"]["marketforge"]["parameters"] == {
        "label": label,
        "window": 10,
        "rate": 2.5,
        "enabled": False,
        "kind": "trade",
    }


def test_revalidation_and_exclusive_creation(paths: ProjectPaths) -> None:
    pytest.importorskip("nbformat")
    source = templates.create(paths, None, "sample", example(paths))
    args = (paths, "trial", "new", "sample", dict[str, object]())
    preview = templates.generate(*args)
    old = source.read_bytes()
    source.write_bytes(old + b" ")
    with pytest.raises(MarketForgeError, match="Stale"):
        templates.generate(*args, preview.preview)
    source.write_bytes(old)
    parent = preview.notebook.parent
    parent.symlink_to(paths.root)
    with pytest.raises(OSError):
        templates.generate(*args, preview.preview)
    parent.unlink()
    with patch("os.link", side_effect=KeyboardInterrupt), pytest.raises(KeyboardInterrupt):
        templates.generate(*args, preview.preview)
    assert not list(parent.iterdir())
    with ThreadPoolExecutor(2) as pool:
        jobs = [pool.submit(templates.generate, *args, preview.preview) for _ in range(2)]
        assert sum(job.exception() is None for job in jobs) == 1
        assert sum(isinstance(job.exception(), FileExistsError) for job in jobs) == 1
    with pytest.raises(MarketForgeError, match="exists"):
        templates.generate(*args)
    preview.notebook.unlink()
    parent.parent.rename(parent.parent.with_name("moved"))
    with pytest.raises(MarketForgeError, match="Stale"):
        templates.generate(*args, preview.preview)


def test_discovery_errors(paths: ProjectPaths) -> None:
    directory = managed(paths)
    (directory.parent / "sample.ipynb").write_bytes(example(paths).read_bytes())
    options = templates.inventory(paths, None)
    with pytest.raises(MarketForgeError, match="Ambiguous"):
        resolve(options, "workspace:sample")
    descriptor = directory / "template.toml"
    descriptor.write_text(DESCRIPTOR.replace("2.0.0", "1.0.0"))
    with pytest.raises(MarketForgeError, match="Ambiguous"):
        resolve(templates.inventory(paths, None), "workspace:sample@1.0.0")
    descriptor.write_text(DESCRIPTOR.replace("minimum = 1", "minimum = 30"))
    with pytest.raises(MarketForgeError, match="descriptor"):
        templates.inventory(paths, None)
    descriptor.unlink()
    descriptor.symlink_to(paths.root / "input.ipynb")
    with pytest.raises(OSError):
        templates.inventory(paths, None)


def test_cli_without_lab(paths: ProjectPaths, capsys: pytest.CaptureFixture[str]) -> None:
    args = ["--project-root", str(paths.root)]
    with patch.object(templates, "import_module", side_effect=ImportError):
        assert main([*args, "template", "list"]) == 0
        assert "builtin:research/notebooks/exploration@1.0.0" in capsys.readouterr().out
        assert main([*args, "--json", "template", "show", "exploration"]) == 0
        assert "source" not in json.loads(capsys.readouterr().out)
        assert main([*args, "--json", "template", "validate", "exploration"]) == 2
        assert "lab group" in json.loads(capsys.readouterr().err)["error"]["message"]
        assert main([*args, "research", "notebook", "trial", "default"]) == 0
        assert (
            main(
                [
                    *args,
                    "research",
                    "notebook",
                    "trial",
                    "../bad",
                    "--template",
                    "exploration",
                    "--preview",
                ]
            )
            == 2
        )
        assert (
            main(
                [
                    *args,
                    "research",
                    "notebook",
                    "trial",
                    "draft",
                    "--template",
                    "exploration",
                    "--preview",
                    "--param",
                    "x=unquoted",
                ]
            )
            == 2
        )


def test_reject_unsafe_source(paths: ProjectPaths) -> None:
    source = example(paths)
    alias = source.with_name("link.ipynb")
    alias.symlink_to(source)
    with pytest.raises(OSError):
        templates.create(paths, None, "alias", alias)
    source.write_text('{"cells":[],"cells":[],"metadata":{},"nbformat":4,"nbformat_minor":5}')
    with pytest.raises(MarketForgeError, match="Invalid notebook"):
        templates.create(paths, None, "duplicate", source)
    assert not (paths.root / "workspace/templates").exists()


def test_reject_project_bound_setup(paths: ProjectPaths) -> None:
    pytest.importorskip("nbformat")
    source = example(paths)
    doc = json.loads(source.read_text())
    doc["cells"][1].update(id="forge-data", source="await _forge_reopen('old selection')")
    source.write_text(json.dumps(doc))
    original = source.read_bytes()
    with pytest.raises(MarketForgeError, match="forge-data"):
        templates.create(paths, None, "unsafe", source)
    assert source.read_bytes() == original and not (paths.root / "workspace/templates").exists()
    root = paths.root / "workspace/templates/research/notebooks"
    root.mkdir(parents=True)
    (root / "unsafe.ipynb").write_bytes(original)
    item = resolve(templates.inventory(paths, None), "unsafe")
    with pytest.raises(MarketForgeError, match="forge-data"):
        templates.validate(item)
    for confirm in (None, "stale"):
        with pytest.raises(MarketForgeError, match="forge-data"):
            templates.generate(paths, "trial", "copy", "unsafe", {}, confirm)
    assert (root / "unsafe.ipynb").read_bytes() == original
    assert not (projects.resolve(paths, "trial").directory / "notebooks").exists()


def test_declarations(paths: ProjectPaths, capsys: pytest.CaptureFixture[str]) -> None:
    pytest.importorskip("nbformat")
    descriptor = managed(paths) / "template.toml"
    declared = (
        DESCRIPTOR
        + """
[dependencies]
python = ["unused-package>=2"]
rust = ["demo = 1"]
capabilities = ["trades"]
project_types = ["research"]
minimum_schema = 1
"""
    )
    descriptor.write_text(declared)
    args = [
        "--project-root",
        str(paths.root),
        "--json",
        "research",
        "notebook",
        "trial",
        "demo",
        "--template",
        "sample",
        "--param",
        'label="ok"',
    ]
    assert main([*args, "--preview"]) == 0
    preview = json.loads(capsys.readouterr().out)
    assert preview["parameters"]["window"] == 10
    assert preview["dependencies"]["python"] == ["unused-package>=2"]
    descriptor.write_text(declared.replace(">=2", ">=3"))
    assert main([*args, "--confirm", preview["preview"]]) == 2
    for bad in (
        declared.replace("schema = 1", "schema = 2"),
        declared.replace("trades", " "),
        declared.replace("trades", "x" * 161),
    ):
        descriptor.write_text(bad)
        assert main([*args, "--preview"]) == 2
    assert not Path(preview["notebook"]).exists()


def test_import_capacity(paths: ProjectPaths) -> None:
    pytest.importorskip("nbformat")
    source = example(paths)
    root = paths.root / "workspace/templates/research/notebooks"
    root.mkdir(parents=True)
    for i in range(256):
        (root / f".reserved-{i}").touch()
    before = templates.inventory(paths, None)
    with pytest.raises(MarketForgeError, match="Too many"):
        templates.create(paths, None, "overflow", source)
    assert templates.inventory(paths, None) == before


@pytest.mark.parametrize("stem", ["-bad", "n" * 97])
def test_plain_template_identity(paths: ProjectPaths, stem: str) -> None:
    project = projects.resolve(paths, "trial")
    directory = project.directory / "templates"
    directory.mkdir(exist_ok=True)
    file = directory / f"{stem}.ipynb"
    original = example(paths).read_bytes()
    file.write_bytes(original)
    with pytest.raises(MarketForgeError, match="plain notebook template name"):
        templates.inventory(paths, project)
    assert file.read_bytes() == original
