"""Offline and registered Lab views keep project and registry scope distinct."""

from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest

from forge.lab import Research, projects
from forge.lab.optimization import StudyDefinition
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths
from forge.tests.unit.lab.test_studies import study as study
from forge.tests.unit.tui.test_build_views import settled, snapshot, workspace
from forge.tui import lab
from forge.tui.screens import Detail


@pytest.mark.asyncio
async def test_history_inventory(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    app = workspace(project.paths.root)
    with open_study(project, study) as session:
        session.optimize(lambda _: 1.0, n_trials=1)
    before = snapshot(project.experiments)
    with patch.object(lab, "database_dsn", side_effect=AssertionError):
        page = await lab.history_page(app, "Studies", project.project.id, "", 0, 10)
        assert page.project == project.project and not page.more and not page.issues
        (row,) = page.rows
        assert row.name == str(study.study_id)
        assert lab.columns(row)[0].label == "Study UUID"
    assert snapshot(project.experiments) == before
    with patch.object(lab, "database_dsn", side_effect=MarketForgeError("offline")):
        page = await lab.history_page(app, "Results", project.project.id, "", 0, 10)
        assert page.project == project.project and not page.rows and page.issues
    db = project.experiments / "studies" / str(study.study_id) / "optuna/trials.db"
    db.write_bytes(b"damaged")
    damaged = snapshot(project.experiments)
    page = await lab.history_page(app, "Studies", project.project.id, "", 0, 10)
    assert page.issues and page.rows[0].state == "Storage unavailable"
    assert db.read_bytes() == b"damaged" and snapshot(project.experiments) == damaged


@pytest.mark.asyncio
async def test_study_details(study: StudyDefinition) -> None:
    pytest.importorskip("optuna")
    from forge.lab.optimization.sessions import open_study

    project = Research.open(str(study.project_id))
    with open_study(project, study) as session:
        session.optimize(lambda _: 1.0, n_trials=11)
    app = workspace(project.paths.root)
    app.initial_area = "Lab"
    async with app.run_test(size=(80, 24)) as pilot:
        await settled(app)
        app.select_lab(project.project.id)
        await app.switch("Lab", "Studies")
        await settled(app)
        (row,) = app.state.rows.values()
        await lab.inspect(app, row)
        await pilot.pause()
        assert isinstance(app.screen, Detail) and "COMPLETE" in app.screen.value_text
        assert "Next trials" in app.screen.actions
        await pilot.press("escape")
        await lab.inspect_history(app, row, offset=10)
        await pilot.pause()
        assert isinstance(app.screen, Detail) and '"number": 10' in app.screen.value_text
        assert "Previous trials" in app.screen.actions


@pytest.mark.asyncio
async def test_registered_comparison(tmp_path: Path) -> None:
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    project = projects.initialize(ProjectPaths.resolve(root=tmp_path), "compare")
    app = workspace(tmp_path)
    app.initial_area = "Lab"
    identity = str(uuid4())
    summaries = [
        dict(
            result_id=str(uuid4()),
            project_id=project.id,
            digest="a" * 64,
            registered_at="2026-01-01",
        )
        for _ in range(2)
    ]
    comparison = dict(
        left=summaries[0],
        right=summaries[1],
        matching_inputs=False,
        parameters={"secret": "private", "x": 1},
    )
    with (
        patch.object(lab, "database_dsn", return_value="fixture"),
        patch.object(lab, "database_connection"),
        patch.object(lab, "registry_id", return_value=identity) as verified,
        patch.object(lab.registry, "results", return_value=summaries),
        patch.object(lab.registry, "compare", return_value=comparison) as compared,
    ):
        async with app.run_test(size=(132, 34)) as pilot:
            await settled(app)
            app.select_lab(project.id)
            await app.switch("Lab", "Results")
            await settled(app)
            assert app.database_id == app.controller.registry_identity == identity
            assert app.database_indicator == "connected" and app.registry_checked
            first, second = app.state.rows.values()
            lab.history_actions(app, first)["Pin result"]()
            app.resource_table().focus()
            await pilot.press("down")
            assert "Compare with pinned" in lab.history_actions(app, second)
            await lab.inspect_history(app, second, compare=True)
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            assert (
                "matching_inputs" in app.screen.value_text
                and "private" not in app.screen.value_text
            )
            await pilot.press("escape")
            with patch.object(lab.registry, "detail", side_effect=ValueError("private")):
                await lab.inspect_history(app, second)
                await pilot.pause()
                assert isinstance(app.screen, Detail)
                assert (
                    "Cannot reopen" in app.screen.value_text
                    and "private" not in app.screen.value_text
                )
                await pilot.press("escape")
            verified.return_value = str(uuid4())
            rejected = await lab.history_page(app, "Results", project.id, "", 10, 10)
            assert not rejected.rows and rejected.issues
            assert app.database_indicator == "disconnected"
            assert app.database_id == app.controller.registry_identity == identity
            app.database_id = str(uuid4())
            await lab.inspect_history(app, second, compare=True)
            assert app.screen == app.root_screen
            compared.assert_awaited_once()


@pytest.mark.asyncio
async def test_template_creation(tmp_path: Path) -> None:
    pytest.importorskip("nbformat")
    from textual.widgets import Input

    from forge.lab.projects import bundles
    from forge.tui.screens import Confirm

    app = workspace(tmp_path)
    app.initial_area = "Lab"
    (tmp_path / "README.md").write_text("Example")
    path = bundles.create(app.context.paths, "starter", tmp_path, ["README.md"])
    with (path / "template.toml").open("a") as stream:
        stream.write(
            '\n[parameters.window]\ntype="integer"\ndefault=9\n[dependencies]\npython=["demo>=2"]\n'
        )
    async with app.run_test(size=(80, 24)) as pilot:
        await settled(app)
        for name, reference in (
            ("stale", "starter"),
            ("project", "starter"),
            ("demo", "exploration"),
        ):
            await pilot.click("#recipe-new")
            await pilot.pause()
            app.screen.query_one("#field-name", Input).value = name
            app.screen.query_one("#field-template", Input).value = reference
            app.screen.query_one("#field-parameters", Input).value = "{}"
            await pilot.click("#submit")
            await pilot.pause()
            assert isinstance(app.screen, Confirm) and reference in app.screen.explanation
            if reference == "starter":
                assert (
                    '"window": 9' in app.screen.explanation and "demo>=2" in app.screen.explanation
                )
            if name == "stale":
                (path / "files/README.md").write_text("Edited")
            await pilot.click("#confirm")
            await pilot.pause()
            await settled(app)
            if name == "stale":
                assert isinstance(app.screen, Detail) and "Stale" in app.screen.value_text
                assert not (tmp_path / "workspace/research/stale").exists()
                await pilot.press("escape")
            elif name == "project":
                app.resource_table().focus()
                await pilot.press("enter")
                await pilot.pause()
                await settled(app)
                assert app.view == "Notebooks"
            else:
                assert len(app.state.rows) == 1
        project = projects.resolve(app.context.paths, "project")
        assert (project.directory / "README.md").read_text() == "Edited"
        assert "Exploration" in (project.directory / "notebooks/demo.ipynb").read_text()


@pytest.mark.asyncio
@pytest.mark.parametrize("fails", [True, False])
@pytest.mark.parametrize("change", ["lab", "environment"])
async def test_late_heartbeat(tmp_path: Path, fails: bool, change: str) -> None:
    import asyncio
    from dataclasses import replace

    app = workspace(tmp_path)
    app.initial_area = "Lab"
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    project = projects.initialize(app.context.paths, "handoff")
    started, release = asyncio.Event(), asyncio.Event()
    identity = str(uuid4())

    async def probe(root: Path) -> str:
        started.set()
        await release.wait()
        if fails:
            raise MarketForgeError("offline")
        return str(uuid4())

    with (
        patch("forge.tui.app.selected_registry_id", side_effect=probe),
        patch.object(lab, "database_dsn", return_value="fixture"),
        patch.object(lab, "database_connection"),
        patch.object(lab, "registry_id", return_value=identity),
        patch.object(lab.registry, "results", return_value=[]),
    ):
        async with app.run_test():
            await settled(app)
            await app.switch("Runs", "Owned")
            await asyncio.wait_for(started.wait(), 3)
            (heartbeat,) = (w for w in app.workers if w.group == "workspace-registry")
            if change == "lab":
                app.select_lab(project.id)
                await app.switch("Lab", "Results")
                await settled(app)
                assert app.database_id == app.controller.registry_identity == identity
            else:
                app.context = replace(app.context, testing=False)
            expected = (
                app.database_id,
                app.controller.registry_identity,
                app.database_indicator,
                app.registry_checked,
            )
            release.set()
            await heartbeat.wait()
            assert (
                app.database_id,
                app.controller.registry_identity,
                app.database_indicator,
                app.registry_checked,
            ) == expected
