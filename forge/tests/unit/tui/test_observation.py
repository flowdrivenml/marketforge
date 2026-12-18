"""The local report screen can follow a file without taking ownership of a process."""

import asyncio
import json
import threading
from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest
from textual.widgets import Button, Input, Static

from forge.orchestration import observation
from forge.tests.unit.tui.test_build_views import settled, workspace
from forge.tui.observation import Observation


def write_report(path: Path, rows: int) -> None:
    data = dict(
        version=1,
        component="trades",
        pid=42,
        interval_ns=10**9,
        elapsed_ns=100,
        unix_ms=1,
        running=True,
        connected=True,
        live=True,
        valid=True,
        ready=True,
        degraded=False,
        frames=2,
        rows=rows,
        early_rows=0,
        lost_events=0,
    )
    path.write_text(json.dumps(data))


async def summary(screen: Observation) -> str:
    async with asyncio.timeout(5):
        for worker in tuple(screen.workers):
            if worker.group == "observation":
                await worker.wait()
    return " ".join(str(screen.query_one("#report-fields", Static).content).split())


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (138, 40)])
async def test_manual_follow_pause_and_recover(tmp_path: Path, size: tuple[int, int]) -> None:
    path = tmp_path / "health.json"
    app = workspace(tmp_path)
    app.initial_area, app.initial_view = "Runs", "Owned"
    with (
        patch("forge.tui.app.selected_registry_id", return_value=str(uuid4())),
        patch.object(observation, "time_ns", return_value=42_000_000),
    ):
        async with app.run_test(size=size) as pilot:
            await settled(app)
            screen = Observation()
            await app.push_screen(screen)
            screen.query_one(Input).value = str(path)
            await pilot.pause()
            assert "Press Enter" in await summary(screen)
            await pilot.press("enter")
            assert "accessible regular report" in await summary(screen)
            await asyncio.to_thread(write_report, path, 13)
            await pilot.press("ctrl+r")
            report = await summary(screen)
            assert "Recorded ready True" in report and "Sample age ms 41" in report
            assert "Rows 13" in report
            await asyncio.to_thread(write_report, path, 14)
            screen.tick()
            assert await summary(screen) == report
            assert await pilot.click("#report-auto")
            assert "Rows 14" in await summary(screen)
            assert "Pause" in str(screen.query_one("#report-auto", Button).label)
            await asyncio.to_thread(write_report, path, 15)
            async with asyncio.timeout(5):
                while "Rows 15" not in await summary(screen):
                    await pilot.pause(0.05)
            await pilot.press("f5")
            await asyncio.to_thread(path.unlink)
            screen.tick()
            assert "Rows 15" in await summary(screen)
            assert await pilot.click("#report-refresh")
            assert "accessible regular report" in await summary(screen)
            assert "Rows 15" not in await summary(screen)
            assert await pilot.click("#report-back")
            assert app.screen is app.root_screen
            assert not app.controller.history and app.controller.current is None


@pytest.mark.asyncio
async def test_discard_pending_reply_on_pause_and_path_change(tmp_path: Path) -> None:
    app = workspace(tmp_path)
    app.initial_area, app.initial_view = "Runs", "Owned"
    started, release = threading.Event(), threading.Event()

    def delayed(path: Path) -> dict[str, object]:
        if path.name == "late":
            started.set()
            assert release.wait(5)
        return {"source": path.name}

    with (
        patch("forge.tui.app.selected_registry_id", return_value=str(uuid4())),
        patch.object(observation, "read", side_effect=delayed),
    ):
        async with app.run_test(size=(80, 24)) as pilot:
            await settled(app)
            screen = Observation()
            await app.push_screen(screen)
            field = screen.query_one(Input)
            for mode in ("pause", "replace"):
                started.clear()
                release.clear()
                field.value = "late"
                await pilot.pause()
                await pilot.press("f5")
                assert await asyncio.to_thread(started.wait, 2)
                if mode == "pause":
                    await pilot.press("f5")
                else:
                    field.value = "replacement"
                    await pilot.pause()
                    await pilot.press("enter")
                release.set()
                text = await summary(screen)
                assert "late" not in text and not screen.following
                if mode == "replace":
                    assert "replacement" in text
            await pilot.press("escape")
            assert app.screen is app.root_screen and not app.controller.history
