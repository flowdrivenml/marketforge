"""Runs links use existing read-only producers and preserve exact trial identity."""

from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest
from textual.pilot import Pilot
from textual.widgets import Button

from forge.lab import Research
from forge.lab.optimization import StudyDefinition
from forge.tests.unit.lab.test_studies import study as study
from forge.tests.unit.tui.test_build_views import settled, snapshot, workspace
from forge.tui import lab, run_sources
from forge.tui.app import ForgeApp
from forge.tui.controller import Operation
from forge.tui.inspection import ActionMenu
from forge.tui.observation import Observation
from forge.tui.operation_view import OperationView
from forge.tui.screens import Detail


async def choose(app: ForgeApp, pilot: Pilot[str], label: str) -> None:
    await pilot.pause()
    menu = app.screen
    assert isinstance(menu, ActionMenu)
    index = menu.actions.index(label)
    menu.query_one(f"#menu-{index}", Button).focus()
    await pilot.press("enter")
    await pilot.pause()


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (138, 40)])
async def test_run_sources(study: StudyDefinition, size: tuple[int, int]) -> None:
    project = Research.open(str(study.project_id))
    app = workspace(project.paths.root)
    app.initial_area, app.initial_view = "Runs", "Retained"
    identity = str(uuid4())
    before = snapshot(project.paths.root)
    with (
        patch("forge.tui.app.selected_registry_id", return_value=identity),
        patch.object(lab, "database_dsn", side_effect=AssertionError),
        patch("forge.tui.workshop.workshop.browse") as browse,
    ):
        async with app.run_test(size=size) as pilot:
            await settled(app)
            app.resource_table().focus()
            await pilot.press("f2")
            await choose(app, pilot, "Run sources…")
            assert isinstance(app.screen, ActionMenu) and "1 project" in app.screen.heading
            await choose(app, pilot, "Live, bootstrap and collector · local")
            assert isinstance(app.screen, Observation)
            await pilot.press("escape")
            assert (app.area, app.view) == ("Runs", "Retained")
            app.resource_table().focus()
            await pilot.press("f2")
            await choose(app, pilot, "Run sources…")
            await choose(app, pilot, "Studies and trials · local")
            await choose(app, pilot, f"{project.project.name} · {project.project.id}")
            await settled(app)
            assert (app.area, app.view, app.lab_project) == ("Lab", "Studies", project.project.id)
            assert not app.controller.history
            browse.assert_not_awaited()

            app.controller.current = Operation("owned", "research replay", "failed")
            app.controller.history.append(app.controller.current)
            await app.switch("Runs", "Owned")
            await settled(app)
            app.resource_table().focus()
            await pilot.press("f2")
            await choose(app, pilot, "Run sources…")
            assert isinstance(app.screen, ActionMenu)
            await choose(app, pilot, "Latest · research replay · failed")
            assert isinstance(app.screen, OperationView)
            assert app.screen.operation is app.controller.current
            await pilot.press("escape")
            app.resource_table().focus()
            await pilot.press("f2")
            await choose(app, pilot, "Run sources…")
            await choose(app, pilot, "Build assessments · local")
            await settled(app)
            assert (app.area, app.view) == ("Instances", "Builds")
            browse.assert_not_awaited()
    assert snapshot(project.paths.root) == before


@pytest.mark.asyncio
async def test_selected_trial_link(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from optuna.storages import RDBStorage

    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    with open_study(project, study) as session:
        session.optimize(lambda trial: trial.suggest_int("x", 1, 1), n_trials=2)
        selection = session.selection(1, method="selected")
    app = workspace(project.paths.root)
    app.initial_area, app.initial_view = "Runs", "Owned"
    identity = str(uuid4())
    recorded = dict(
        result_id=str(uuid4()),
        project_id=project.project.id,
        digest="a" * 64,
        registered_at="2026-01-02",
    )
    trial = selection.model_dump(mode="json")
    run = str(uuid4())
    result = dict(
        recorded, payload=dict(selection=trial, run_id=run, artifacts={"model": "training-receipt"})
    )
    before = snapshot(project.experiments)
    with (
        patch.object(RDBStorage, "get_all_trials", side_effect=AssertionError("Unbounded read")),
        patch("forge.tui.app.selected_registry_id", return_value=identity),
        patch.object(lab, "database_dsn", return_value="offline-test"),
        patch.object(lab, "database_connection"),
        patch.object(lab, "registry_id", return_value=identity),
        patch.object(lab.registry, "results", return_value=[recorded]) as results,
        patch.object(lab.registry, "detail", return_value=result) as detail,
    ):
        async with app.run_test(size=(80, 24)) as pilot:
            await settled(app)
            app.resource_table().focus()
            await pilot.press("f2")
            await choose(app, pilot, "Run sources…")
            await choose(app, pilot, "Research results · registry")
            results.assert_not_awaited()
            await choose(app, pilot, f"{project.project.name} · {project.project.id}")
            await settled(app)
            (row,) = app.state.rows.values()
            assert row.name == recorded["result_id"]
            await lab.inspect_history(app, row)
            await pilot.pause()
            assert isinstance(app.screen, Detail) and "Selected trial" in app.screen.actions
            await pilot.click("#detail-0")
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            assert str(study.study_id) in app.screen.value_text
            assert '"trial": 1' in app.screen.value_text
            assert run in app.screen.value_text and "training-receipt" in app.screen.value_text
            assert '"status": "observed"' in app.screen.value_text
            assert '"count_status": "not inspected"' in app.screen.value_text
            detail.assert_awaited_once()
            await pilot.press("escape")
            with patch("forge.lab.optimization.sessions.observe", side_effect=OSError):
                await lab.inspect_history(app, row)
                await pilot.pause()
                await pilot.click("#detail-0")
                await pilot.pause()
                assert isinstance(app.screen, Detail) and not app.screen.error
                assert '"status": "unavailable"' in app.screen.value_text
                await pilot.press("escape")
            trial["parameters"]["x"] = 2
            await lab.inspect_history(app, row)
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            follow = app.screen.actions["Selected trial"]
            await pilot.click("#detail-0")
            await pilot.pause()
            assert isinstance(app.screen, Detail) and app.screen.error
            await pilot.press("escape")
            app.database_id = str(uuid4())
            follow()
            await pilot.pause()
            assert app.screen == app.root_screen
            assert not app.controller.history
    assert snapshot(project.experiments) == before


@pytest.mark.asyncio
async def test_overview_to_workshop(tmp_path: Path) -> None:
    from forge.orchestration import workshop

    app = workspace(tmp_path)
    app.initial_area = "Overview"
    identity = str(uuid4())
    with (
        patch("forge.tui.app.selected_registry_id", return_value=identity),
        patch("forge.tui.app.workspace_runs", return_value=[]),
        patch("forge.tui.app.workspace_inventory.summary", side_effect=OSError),
        patch("forge.tui.app.workspace_inventory.stage_page", return_value=([], False)),
        patch.object(workshop, "browse", return_value=workshop.Page(identity, (), False)) as browse,
    ):
        async with app.run_test(size=(80, 24)) as pilot:
            await pilot.pause()
            await pilot.press("f2")
            assert isinstance(app.screen, ActionMenu) and "0 projects" in app.screen.heading
            browse.assert_not_awaited()
            await choose(app, pilot, "Validation history · registry")
            await settled(app)
            assert (app.area, app.view) == ("Workshop", "Validation")
            assert browse.await_args and browse.await_args.kwargs["registry"] == identity
            assert not app.controller.history


@pytest.mark.asyncio
async def test_stale_source_menu(tmp_path: Path) -> None:
    app = workspace(tmp_path)
    app.initial_area, app.initial_view = "Runs", "Owned"
    with patch("forge.tui.app.selected_registry_id", return_value=str(uuid4())):
        async with app.run_test(size=(80, 24)) as pilot:
            await settled(app)

            async def delayed(*_: object) -> lab.Page:
                await app.switch("Instances", "Builds")
                await app.switch("Runs", "Owned")
                return lab.Page([], False, None)

            with patch.object(run_sources, "disk", side_effect=delayed):
                await run_sources.choose(app)
            await settled(app)
            await pilot.pause()
            assert (app.area, app.view) == ("Runs", "Owned")
            assert app.screen is app.root_screen
