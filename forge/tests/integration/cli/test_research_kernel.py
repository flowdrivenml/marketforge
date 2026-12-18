"""Execute only the maintained synthetic notebook in an isolated local kernel."""

import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

from docs.content.examples.notebooks.dataset_fixtures import ID_BASE, build
from forge.lab import projects
from forge.lab.projects import templates
from forge.shared.paths import ProjectPaths


def test_research_kernel(workspace: Path) -> None:
    for module in ("nbconvert", "ipykernel", "pyarrow", "polars"):
        pytest.importorskip(module)
    root = Path(__file__).resolve().parents[4]
    paths = ProjectPaths.resolve(root=workspace)
    build(workspace / "example")
    project = projects.initialize(paths, "liquidity")
    templates.create(
        paths, None, "example", root / "docs/content/examples/notebooks/research_project.ipynb"
    )
    args = (paths, project.id, "query", "example", dict[str, object]())
    preview = templates.generate(*args)
    templates.generate(*args, preview.preview)
    before = preview.notebook.read_bytes()
    env = dict(
        HOME=str(workspace),
        PATH=str(Path(sys.executable).parent) + os.pathsep + os.defpath,
        PYTHONPATH=str(root),
        JUPYTER_PLATFORM_DIRS="1",
        POLARS_MAX_THREADS="1",
    )
    subprocess.run(
        [
            sys.executable,
            "-m",
            "nbconvert",
            "--to",
            "notebook",
            "--execute",
            "--ExecutePreprocessor.timeout=15",
            preview.notebook.name,
        ],
        cwd=preview.notebook.parent,
        env=env,
        check=True,
        timeout=45,
        capture_output=True,
    )
    executed = json.loads(preview.notebook.with_suffix(".nbconvert.ipynb").read_bytes())
    identity, rows = [
        cell["outputs"][0]["data"]["text/plain"]
        for cell in executed["cells"]
        if cell["cell_type"] == "code"
    ]
    assert project.id in "".join(identity)
    assert str(ID_BASE) in "".join(rows)
    assert preview.notebook.read_bytes() == before
