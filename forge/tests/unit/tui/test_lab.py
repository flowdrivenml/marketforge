"""Local Lab navigation, identity and independent terminal handoff."""

import asyncio
import shutil
import threading
from pathlib import Path
from unittest.mock import AsyncMock, patch

import pytest
from textual.widgets import Input

from forge.lab import projects
from forge.shared.ownership import WorkspaceOwnership
from forge.shared.terminal.window import GhosttyWindow, WindowUnavailable
from forge.tests.unit.tui.test_build_views import settled, workspace
from forge.tui.inspection import ActionMenu
from forge.tui.screens import Confirm, Detail, Form


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (140, 40)])
async def test_local_creation(tmp_path: Path, size: tuple[int, int]) -> None:
    app = workspace(tmp_path)
    app.initial_area = "Lab"
    async with app.run_test(size=size) as pilot:
        await settled(app)
        assert not app.state.rows
        for title, name in (("Projects", "study"), ("Notebooks", "explore")):
            assert app.view == title
            await pilot.click("#recipe-new")
            await pilot.pause()
            assert isinstance(app.screen, Form)
            app.screen.query_one("#field-name", Input).value = name
            await pilot.click("#submit")
            await pilot.pause()
            assert isinstance(app.screen, Confirm)
            assert name in app.screen.explanation
            await pilot.click("#confirm")
            await pilot.pause()
            await settled(app)
            assert len(app.state.rows) == 1
            app.resource_table().focus()
            await pilot.press("enter")
            await pilot.pause()
            await settled(app)
        assert isinstance(app.screen, Detail)
        assert "explore.ipynb" in app.screen.value_text
        await pilot.press("escape")
        assert app.lab_project == projects.resolve(app.context.paths, "study").id
        await pilot.press("ctrl+p")
        await pilot.press(*"go to lab projects")
        await pilot.pause()
        await pilot.press("enter")
        await pilot.pause()
        await settled(app)
        assert app.view == "Projects"


@pytest.mark.asyncio
async def test_conflicts_and_relocation(tmp_path: Path) -> None:
    app = workspace(tmp_path)
    paths = app.context.paths
    p = projects.initialize(paths, "trial")
    projects.notebook(paths, p.id, "draft")
    (p.directory.parent / "other").mkdir()
    app.initial_area = "Lab"
    async with app.run_test() as pilot:
        await settled(app)
        assert list(app.state.rows) == [p.id]
        app.resource_table().focus()
        await pilot.press("enter")
        await pilot.pause()
        await settled(app)
        assert app.lab_project == p.id and app.state.rows
        moved = p.directory.rename(p.directory.parent / "moved")
        app.action_reload()
        await settled(app)
        assert app.lab_project == p.id and app.state.rows
        shutil.copytree(moved, moved.parent / "copied")
        app.action_reload()
        await settled(app)
        assert app.lab_project is None and not app.state.rows
        (moved.parent / "other/project.toml").write_text("?")
        await app.switch("Lab", "Projects")
        await settled(app)
        assert len(app.state.rows) == 3
        assert all(isinstance(row.value, projects.Issue) for row in app.state.rows.values())


@pytest.mark.asyncio
async def test_terminal_retry(tmp_path: Path) -> None:
    app = workspace(tmp_path)
    paths = app.context.paths
    p = projects.initialize(paths, "trial")
    app.initial_area = "Lab"
    terminal = AsyncMock()
    with (
        patch.object(
            GhosttyWindow, "detect", side_effect=[WindowUnavailable("no display"), terminal]
        ),
        patch.object(projects, "find_spec", return_value=object()),
    ):
        async with app.run_test() as pilot:
            await settled(app)
            for attempt in range(2):
                await pilot.press("f2")
                await pilot.pause()
                menu = app.screen
                assert isinstance(menu, ActionMenu)
                index = menu.actions.index("Open in JupyterLab")
                await pilot.click(f"#menu-{index}")
                await pilot.pause()
                await pilot.click("#confirm")
                async with asyncio.timeout(3):
                    while not (
                        terminal.launch_command.await_count
                        if attempt
                        else isinstance(app.screen, Detail)
                    ):
                        await pilot.pause()
                await pilot.pause()
                if not attempt:
                    assert isinstance(app.screen, Detail)
                    assert "research open" in app.screen.value_text
                    await pilot.press("escape")
            with WorkspaceOwnership(paths):
                terminal.launch_command.assert_awaited_once_with(
                    projects.lab_command(paths, p.id)[1],
                    cwd=p.directory,
                    title="JupyterLab",
                    detached_lifetime=True,
                )
            await app.switch("Instances")
            await pilot.press("ctrl+shift+x")
            assert isinstance(app.screen, Confirm)
            await pilot.click("#confirm")
        assert app.controller.shutdown.emergency
        handle = terminal.launch_command.return_value
        handle.wait.assert_not_called()
        handle.kill.assert_not_called()
        handle.terminate.assert_not_called()


@pytest.mark.asyncio
async def test_stale_selection_and_registry(tmp_path: Path) -> None:
    app = workspace(tmp_path)
    paths = app.context.paths
    first = projects.initialize(paths, "aaa")
    second = projects.initialize(paths, "bbb")
    projects.notebook(paths, first.id, "old")
    projects.notebook(paths, second.id, "fresh")
    app.initial_area = "Lab"
    started = threading.Event()
    release = threading.Event()
    original = projects.notebooks

    def slow(project: projects.Project) -> tuple[str, ...]:
        if project == first:
            started.set()
            assert release.wait(5)
        return original(project)

    with (
        patch("forge.tui.app.selected_registry_id", return_value="registry") as probe,
        patch.object(projects, "notebooks", slow),
    ):
        async with app.run_test() as pilot:
            await settled(app)
            app.resource_table().focus()
            await pilot.press("enter")
            assert await asyncio.to_thread(started.wait, 3)
            await app.switch("Lab", "Projects")
            app.select_lab(second.id)
            await app.switch("Lab", "Notebooks")
            release.set()
            await settled(app)
            assert list(app.state.rows) == [f"{second.id}:fresh.ipynb"]
            started.clear()
            release.clear()
            row = next(iter(app.state.rows.values()))

            def pending(project: projects.Project) -> tuple[str, ...]:
                started.set()
                assert release.wait(5)
                return original(project)

            with patch.object(projects, "notebooks", pending):
                task = app.open_row(row)
                assert await asyncio.to_thread(started.wait, 3)
                await app.switch("Instances")
                release.set()
                await task.wait()
                assert app.screen == app.root_screen
            await app.check_registry().wait()
            probe.assert_not_called()
            await app.switch("Runs", "Owned")
            await pilot.pause()
            probe.assert_awaited_once()


@pytest.mark.asyncio
async def test_cancel_and_collision(tmp_path: Path) -> None:
    app = workspace(tmp_path)
    app.initial_area = "Lab"
    async with app.run_test() as pilot:
        await settled(app)
        for cancel in (True, False):
            await pilot.click("#recipe-new")
            await pilot.pause()
            app.screen.query_one("#field-name", Input).value = "same"
            await pilot.click("#submit")
            await pilot.pause()
            if cancel:
                await pilot.press("escape")
                assert not projects.discover(app.context.paths).projects
            else:
                p = projects.initialize(app.context.paths, "same")
                await pilot.click("#confirm")
                await pilot.pause()
                assert isinstance(app.screen, Detail)
                assert "already exists" in app.screen.value_text
                assert projects.resolve(app.context.paths, "same") == p
                with WorkspaceOwnership(app.context.paths):
                    pass
