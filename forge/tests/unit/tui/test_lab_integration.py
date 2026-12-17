"""One trusted notebook across project creation, template publication and exact reads."""

import asyncio
import json
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from typing import Any
from unittest.mock import patch

import pytest
from textual.widgets import Input

from docs.content.examples.notebooks.dataset_fixtures import ID_BASE, build
from forge.cli.main import main
from forge.lab import Research
from forge.shared.terminal.window import GhosttyWindow
from forge.tests.unit.tui.test_build_views import settled, snapshot, workspace

EXAMPLE = (
    Path(__file__).resolve().parents[4] / "docs/content/examples/notebooks/research_project.ipynb"
)


def publish(root: Path, identity: str) -> Path:
    def cli(*args: str) -> dict[str, Any]:
        with redirect_stdout(StringIO()) as output:
            assert main(["--project-root", str(root), "--json", *args]) == 0
        return json.loads(output.getvalue())

    cli("template", "create", "sample", "--from", str(EXAMPLE))
    args = ("research", "notebook", identity, "result", "--template", "sample")
    before = snapshot(root / "workspace")
    preview = cli(*args, "--preview")
    path = Path(preview["notebook"])
    assert not path.exists() and snapshot(root / "workspace") == before
    assert cli(*args, "--confirm", preview["preview"])["published"]
    return path


@pytest.mark.asyncio
async def test_project_workflow(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    pytest.importorskip("nbformat")
    pytest.importorskip("polars")
    pytest.importorskip("pyarrow")
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    app = workspace(tmp_path)
    app.initial_area = "Lab"
    with patch.object(GhosttyWindow, "detect") as terminal:
        async with app.run_test(size=(120, 32)) as pilot:
            await settled(app)
            await pilot.click("#recipe-new")
            await pilot.pause()
            app.screen.query_one("#field-name", Input).value = "liquidity"
            await pilot.click("#submit")
            await pilot.pause()
            await pilot.click("#confirm")
            await pilot.pause()
            await settled(app)
            (identity,) = app.state.rows
            app.resource_table().focus()
            await pilot.press("enter")
            await pilot.pause()
            await settled(app)
            assert app.lab_project == identity and not app.state.rows
            path = await asyncio.to_thread(publish, tmp_path, identity)
            before = snapshot(tmp_path / "workspace")
            await pilot.press("ctrl+r")
            await pilot.pause()
            await settled(app)
            assert list(app.state.rows) == [f"{identity}:result.ipynb"]
            assert snapshot(tmp_path / "workspace") == before
        terminal.assert_not_called()
    monkeypatch.chdir(path.parent)
    assert Research.open(identity, notebook=path.name).notebook == path
    build(tmp_path / "example")
    trusted = json.loads(EXAMPLE.read_bytes())["cells"]
    assert json.loads(path.read_bytes())["cells"] == trusted
    namespace: dict[str, Any] = {}
    for cell in trusted:
        if cell["cell_type"] == "code":
            exec("".join(cell["source"]), namespace)
    assert namespace["project"].project.id == identity
    assert namespace["preview"].to_dicts() == [{"instrument_id": ID_BASE}]
