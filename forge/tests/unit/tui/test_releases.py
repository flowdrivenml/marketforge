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
from forge.tui.operation_view import OperationView
from forge.tui.resources import Row
from forge.tui.screens import Confirm, Detail


async def row_context(app: ForgeApp) -> Row:
    await settled(app)
    await app.switch("Instances", "Releases")
    await settled(app)
    (row,) = app.state.rows.values()
    assert app.current_build(row)
    return row


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (140, 40)])
async def test_release_review(paths: ProjectPaths, size: tuple[int, int]) -> None:
    first = local.create_fixture(paths, "demo", "book")
    fixture = paths.root / "workspace/deployments/demo"
    app = workspace(paths.root)
    async with app.run_test(size=size) as pilot:
        await settled(app)
        await pilot.click("#view-1")
        await pilot.pause()
        await settled(app)
        assert app.view == "Releases"
        (row,) = app.state.rows.values()
        assert releases.columns(row)[0].value == "demo"
        with patch.object(local.FixtureService, "start", side_effect=AssertionError):
            app.resource_table().focus()
            await pilot.press("enter")
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            assert first in app.screen.value_text
            await pilot.press("escape")
            await pilot.press("f2")
            await pilot.pause()
            await pilot.click("#menu-2")
            await pilot.pause()
            assert isinstance(app.screen, Confirm)
            await pilot.press("escape")
            await pilot.pause()
            assert not local.history(paths, "demo", "book", fixture)
        app.resource_table().focus()
        await pilot.press("f2", "down", "down", "enter")
        await pilot.pause()
        assert isinstance(app.screen, Confirm)
        await pilot.click("#confirm")
        async with asyncio.timeout(5):
            for worker in tuple(app.workers):
                await worker.wait()
        assert app.controller.history[-1].state == "complete"
        receipt = local.history(paths, "demo", "book", fixture)[0]
        assert receipt.active == first
        await pilot.pause()
        assert isinstance(app.screen, OperationView)
        await pilot.press("escape")
        with patch("forge.tui.app.selected_registry_id", side_effect=OSError):
            await app.switch("Runs", "Owned")
            await settled(app)
            app.resource_table().focus()
            await pilot.press("enter")
            await pilot.pause()
            assert isinstance(app.screen, OperationView)
            await pilot.press("f2")
            await pilot.pause()
            assert isinstance(app.screen, ActionMenu)
            assert "Inspect release attempt" in app.screen.actions
            await pilot.press("enter")
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            assert receipt.attempt and receipt.attempt in app.screen.value_text
            await pilot.press("escape")
            second = local.create_fixture(paths, "demo", "book", revision="v2")
            assert local.run(paths, "demo", "book", fixture).active == second
            await pilot.press("f2")
            await pilot.pause()
            assert isinstance(app.screen, ActionMenu)
            index = app.screen.actions.index("Refresh fixture status")
            await pilot.click(f"#menu-{index}")
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            assert second in app.screen.value_text and first not in app.screen.value_text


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


@pytest.mark.asyncio
@pytest.mark.parametrize("operation", ["deploy", "rollback", "recovery"])
async def test_stop_keeps_committed_attempt(paths: ProjectPaths, operation: str) -> None:
    from threading import Event

    fixture = paths.root / "workspace/deployments/demo"
    args = paths, "demo", "book", fixture
    first = local.create_fixture(paths, "demo", "book")
    assert local.run(*args).active == first
    second = local.create_fixture(*args, revision="v2", ready=operation != "recovery")
    if operation == "rollback":
        assert local.run(*args).active == second
    original = local.FixtureService.start
    entered, resume = Event(), Event()

    def pause_start(service: local.FixtureService, release: str) -> None:
        if operation != "recovery" or release == first:
            entered.set()
            assert resume.wait(10)
        original(service, release)

    app = workspace(paths.root)
    async with app.run_test() as pilot:
        row = await row_context(app)
        menu = releases.actions(app, row)
        if operation == "rollback":
            menu["Roll back…"]()
            await pilot.pause()
            await pilot.click("#menu-1")
        else:
            menu["Deploy fixture…"]()
        await pilot.pause()
        assert isinstance(app.screen, Confirm)
        with patch.object(local.FixtureService, "start", new=pause_start):
            try:
                await pilot.click("#confirm")
                assert await asyncio.to_thread(entered.wait, 5)
                stop = asyncio.create_task(app.controller.cancel())
                await asyncio.sleep(0)
                assert app.controller.active() and not stop.done()
                assert app.controller.current and app.controller.current.state == "interrupting"
            finally:
                resume.set()
            await asyncio.wait_for(stop, timeout=5)
        (op,) = app.controller.history
        receipt = local.history(*args)[0]
        assert receipt.attempt and receipt.active == (second if operation == "deploy" else first)
        assert op.state == ("failed" if operation == "recovery" else "complete")
        links = releases.operation_links(app, op)
        assert "Refresh fixture status" in links
        await pilot.pause()
        links["Inspect release attempt"]()
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        assert receipt.attempt in app.screen.value_text
