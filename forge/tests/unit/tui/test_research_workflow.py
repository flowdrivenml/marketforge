"""One reviewed Data selection through explicit local experiment publication."""

import ast
import json
from pathlib import Path
from typing import Any
from uuid import uuid4

import pytest
from textual.widgets import Input

from docs.content.examples.notebooks.dataset_fixtures import PRICE, START
from forge.lab import Research, projects
from forge.lab.projects import templates
from forge.lab.tracking import Metric, inspect, prepare, publish
from forge.tests.unit.tui.test_build_views import settled
from forge.tests.unit.tui.test_lab_integration import EXAMPLE
from forge.tests.unit.tui.test_research import wait, workspace
from forge.tui.screens import Confirm, EntityPicker, Form


@pytest.mark.asyncio
async def test_data_to_result(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.delenv("MARKETFORGE_PROJECT_ROOT", raising=False)
    app = workspace(tmp_path, monkeypatch, initialize=False)
    paths = app.context.paths
    app.initial_area = "Lab"
    app.initial_view = "Projects"
    async with app.run_test(size=(140, 40)) as pilot:
        await settled(app)
        await pilot.click("#recipe-new")
        (await wait(app, Form)).query_one("#field-name", Input).value = "trial"
        await pilot.click("#submit")
        await wait(app, Confirm)
        await pilot.click("#confirm")
        await pilot.pause()
        await settled(app)
        (identity,) = app.state.rows
        project = projects.resolve(paths, identity)
        templates.create(paths, project, "sample", EXAMPLE)
        await app.switch("Data", "Normalized")
        await settled(app)
        app.resource_table().focus()
        await pilot.press("space")
        assert len(app.state.basket) == 1
        await pilot.press("f2")
        await pilot.click("#menu-5")
        picker = await wait(app, EntityPicker)
        picker.query_one("#entity-query", Input).value = "exploration"
        await pilot.click("#entity-search")
        await pilot.pause()
        await pilot.press("enter", "down", "enter")
        await pilot.click("#entity-use")
        form = await wait(app, Form)
        form.query_one("#field-name", Input).value = "bounded"
        form.query_one("#field-start-1", Input).value = str(START)
        form.query_one("#field-end-1", Input).value = str(START + 2)
        await pilot.click("#submit")
        review = (await wait(app, Confirm)).explanation
        for expected in [identity, "exploration", "files 15, 17", str(START), str(START + 2)]:
            assert expected in review
        assert not projects.notebooks(project)
        await pilot.click("#confirm")
        await pilot.pause(0.3)
        await wait(app, Confirm)
        await pilot.click("#confirm")
        await pilot.pause()
        await settled(app)
        assert app.lab_project == identity and app.state.selection == f"{identity}:bounded.ipynb"
    assert not Research.open(identity, root=tmp_path).experiments.exists()
    note = project.directory / "notebooks/bounded.ipynb"
    setup = json.loads(note.read_text())["cells"][0]
    assert setup["id"] == "forge-data"
    monkeypatch.chdir(note.parent)
    ns: dict[str, Any] = {}
    await eval(
        compile(setup["source"], "trusted setup", "exec", flags=ast.PyCF_ALLOW_TOP_LEVEL_AWAIT), ns
    )
    research: Research = ns["research_project"]
    (members,) = ns["research_inputs"]
    assert research.project.id == identity and len(members) == 2
    for rows in members:
        assert rows.head(columns=["price"]).to_dicts() == [{"price": str(PRICE)}]
        assert [
            r
            for batch in rows.batches(columns=["event_timestamp_ns", "price"])
            for r in batch.to_pylist()
        ] == [{"event_timestamp_ns": START, "price": PRICE}]
    run = uuid4()
    request = prepare(
        research,
        run,
        metrics={"price": Metric(value=PRICE, meaning="first trade", unit="USDT")},
        inputs=members,
    )
    assert not research.experiments.exists()
    saved = publish(research, request)
    monkeypatch.chdir(tmp_path)
    research.directory.rename(research.directory.with_name("relocated"))
    relocated = Research.open(identity, root=tmp_path, notebook=note.name)
    assert publish(relocated, request) == inspect(relocated, run) == saved
    assert saved.status == "unregistered"
