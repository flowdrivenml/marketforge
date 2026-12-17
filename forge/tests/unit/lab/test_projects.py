"""Filesystem boundaries of the offline research workflow."""

import json
import shutil
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest

from forge.lab import projects
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths


@pytest.fixture
def paths(tmp_path: Path) -> ProjectPaths:
    return ProjectPaths(tmp_path, tmp_path / "elsewhere")


def test_discovery_conflicts(paths: ProjectPaths) -> None:
    assert projects.discover(paths) == projects.Inventory((), ())
    assert not list(paths.root.iterdir())
    first = projects.initialize(paths, "trial")
    assert not paths.data_root.exists()
    moved = first.directory.rename(first.directory.with_name("moved"))
    assert projects.resolve(paths, "trial").directory == moved
    assert projects.resolve(paths, first.id).directory == moved
    copied = shutil.copytree(moved, moved.with_name("copy"))
    assert {issue.directory for issue in projects.discover(paths).issues} == {moved, copied}
    for ref in (first.id, "trial"):
        with pytest.raises(MarketForgeError, match="Duplicate"):
            projects.notebook(paths, ref, "draft")
    descriptor = copied / "project.toml"
    descriptor.write_text(descriptor.read_text().replace(first.id, str(uuid4())))
    with pytest.raises(MarketForgeError, match="Ambiguous"):
        projects.resolve(paths, "trial")
    assert projects.resolve(paths, first.id).directory == moved


def test_discovery_preserves_unmanaged_and_reports_bad_descriptors(paths: ProjectPaths) -> None:
    good = projects.initialize(paths, "working")
    root = good.directory.parent
    unmanaged = root / "other"
    unmanaged.mkdir()
    with pytest.raises(FileExistsError):
        projects.initialize(paths, "other")
    assert not list(unmanaged.iterdir())
    for name, value in (("bad", "???"), ("wrong", "true"), ("future", "42")):
        folder = root / name
        folder.mkdir()
        (folder / "project.toml").write_text(
            (good.directory / "project.toml").read_text().replace("= 1", f"= {value}")
        )
    (root / "linked").symlink_to(good.directory)
    (root / "descriptor").mkdir()
    (root / "descriptor/project.toml").symlink_to(good.directory / "project.toml")
    inventory = projects.discover(paths)
    assert inventory.projects == (good,)
    issues = {i.directory.name: i.reason for i in inventory.issues}
    assert set(issues) == {"bad", "wrong", "future", "linked", "descriptor"}
    assert "Unsupported" in issues["future"]


@pytest.mark.parametrize(
    "name",
    ["", ".", "..", "a/b", "/root", "../leak", "x.ipynb", "f31f55c0-3604-4c48-bb56-dde9d63bda90"],
)
def test_bad_names(paths: ProjectPaths, name: str) -> None:
    with pytest.raises(MarketForgeError):
        projects.initialize(paths, name)
    projects.initialize(paths, "trial")
    with pytest.raises(MarketForgeError):
        projects.notebook(paths, "trial", name)


def test_linked_parents_and_existing_content(paths: ProjectPaths) -> None:
    outside = paths.data_root
    outside.mkdir()
    link = paths.root / "workspace"
    link.symlink_to(outside)
    with pytest.raises(OSError):
        projects.initialize(paths, "trial")
    link.unlink()
    p = projects.initialize(paths, "trial")
    folder = p.directory / "notebooks"
    folder.symlink_to(outside)
    with pytest.raises(OSError):
        projects.notebook(paths, p.id, "draft")
    assert not list(outside.iterdir())
    folder.unlink()
    item = projects.notebook(paths, p.id, "draft")
    item.write_text("existing work")
    with pytest.raises(FileExistsError):
        projects.notebook(paths, p.id, "draft")
    assert item.read_text() == "existing work"


def test_exclusive_publication(paths: ProjectPaths) -> None:
    with ThreadPoolExecutor(2) as pool:
        init = [pool.submit(projects.initialize, paths, "trial") for _ in range(2)]
        assert sum(task.exception() is None for task in init) == 1
        jobs = [pool.submit(projects.notebook, paths, "trial", "draft") for _ in range(2)]
        assert sum(isinstance(job.exception(), FileExistsError) for job in jobs) == 1
        (result,) = [job.result() for job in jobs if job.exception() is None]
    cells = json.loads(result.read_text())["cells"]
    assert cells[1]["execution_count"] is None
    assert cells[1]["outputs"] == []
    assert cells[1]["source"] == ""


def test_interruption(paths: ProjectPaths) -> None:
    with patch("os.link", side_effect=KeyboardInterrupt), pytest.raises(KeyboardInterrupt):
        projects.initialize(paths, "trial")
    project = projects.initialize(paths, "trial")
    existing = projects.notebook(paths, "trial", "original")
    with patch("os.link", side_effect=OSError), pytest.raises(OSError):
        projects.notebook(paths, "trial", "draft")
    assert list(existing.parent.iterdir()) == [existing]
    assert projects.resolve(paths, "trial") == project


def test_configuration_and_inventory(paths: ProjectPaths) -> None:
    project = projects.initialize(paths, "data")
    assert projects.notebooks(project) == ()
    descriptor = project.directory / "project.toml"
    descriptor.write_text(descriptor.read_text() + 'title = "Title"\n')
    assert projects.configuration(project)["project"]["title"] == "Title"
    notebook = projects.notebook(paths, project.id, "draft")
    (notebook.parent / "link.ipynb").symlink_to(notebook)
    assert projects.notebooks(project) == ("draft.ipynb",)
    with pytest.raises(MarketForgeError, match="limit"):
        projects.discover(paths, limit=0)
    descriptor.write_text(descriptor.read_text().replace(project.id, str(uuid4())))
    with pytest.raises(MarketForgeError, match="changed"):
        projects.configuration(project)
