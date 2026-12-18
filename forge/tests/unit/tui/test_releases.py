"""Rehearse releases in the real workspace without a host or registry."""

import asyncio
from unittest.mock import patch

import pytest

from forge.deployment import local
from forge.shared.paths import ProjectPaths
from forge.tests.unit.test_deployment import paths as paths
from forge.tests.unit.tui.test_build_views import settled, workspace
from forge.tui import releases
from forge.tui.app import ForgeApp
from forge.tui.inspection import ActionMenu
from forge.tui.resources import Row
from forge.tui.screens import Confirm, Detail


async def row_context(app: ForgeApp) -> Row:
    await settled(app)
    rows, more, issues = await releases.page(app, "book", 0, 10)
    assert not more and not issues
    (row,) = rows
    app.state.rows = {row.id: row}
    app.state.selection = row.id
    app.local_page_version = app.version
    return row


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (140, 40)])
async def test_release_review(paths: ProjectPaths, size: tuple[int, int]) -> None:
    first = local.create_fixture(paths, "demo", "book")
    fixture = paths.root / "workspace/deployments/demo"
    app = workspace(paths.root)
    async with app.run_test(size=size) as pilot:
        row = await row_context(app)
        assert releases.columns(row)[0].value == "demo"
        with patch.object(local.FixtureService, "start", side_effect=AssertionError):
            await releases.inspect(app, row)
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            assert first in app.screen.value_text
            await pilot.press("escape")
            menu = releases.actions(app, row)
            menu["Deploy fixture…"]()
            await pilot.pause()
            assert isinstance(app.screen, Confirm)
            await pilot.press("escape")
            await pilot.pause()
            assert not local.history(paths, "demo", "book", fixture)
        menu["Deploy fixture…"]()
        await pilot.pause()
        assert isinstance(app.screen, Confirm)
        await pilot.click("#confirm")
        async with asyncio.timeout(5):
            for worker in tuple(app.workers):
                await worker.wait()
        assert app.controller.history[-1].state == "complete"
        assert local.history(paths, "demo", "book", fixture)[0].active == first


@pytest.mark.asyncio
async def test_history_and_rollback(paths: ProjectPaths) -> None:
    first = local.create_fixture(paths, "demo", "book")
    fixture = paths.root / "workspace/deployments/demo"
    args = paths, "demo", "book", fixture
    assert local.run(*args).ready
    second = local.create_fixture(*args, revision="v2")
    assert local.run(*args).ready
    app = workspace(paths.root)
    async with app.run_test() as pilot:
        row = await row_context(app)
        menu = releases.actions(app, row)
        menu["Attempt history"]()
        await pilot.pause()
        assert isinstance(app.screen, ActionMenu)
        await pilot.press("enter")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        assert second in app.screen.value_text
        await pilot.press("escape")
        menu["Roll back…"]()
        await pilot.pause()
        await pilot.click("#menu-1")
        await pilot.pause()
        assert isinstance(app.screen, Confirm)
        assert first in app.screen.explanation and second in app.screen.explanation
        await pilot.click("#confirm")
        async with asyncio.timeout(5):
            for worker in tuple(app.workers):
                await worker.wait()
        assert local.run(*args, status=True).active == first


@pytest.mark.asyncio
async def test_refresh_discards_release_action(paths: ProjectPaths) -> None:
    local.create_fixture(paths, "demo", "book")
    app = workspace(paths.root)
    async with app.run_test() as pilot:
        row = await row_context(app)
        stale = releases.actions(app, row)
        app.action_reload()
        await settled(app)
        stale["Deploy fixture…"]()
        await pilot.pause()
        assert app.screen == app.root_screen and not app.controller.history
