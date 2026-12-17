"""Offline inspection in the real workspace shell."""

import asyncio
import threading
from dataclasses import replace
from pathlib import Path

import pytest
from rich.console import Console
from textual.widgets import Input, Static, TextArea

from forge.shared.config.models import AppSettings
from forge.shared.paths import ProjectPaths
from forge.startup.context import ApplicationContext
from forge.tests.unit.tui.test_build_inventory import ORDINARY, publish
from forge.tui import build_inventory
from forge.tui.app import ForgeApp
from forge.tui.build_inventory import Build, Key, Page
from forge.tui.screens import Detail


def workspace(root: Path) -> ForgeApp:
    context = ApplicationContext(
        AppSettings(), ProjectPaths(root, root / "data"), None, Console(), Console(), True
    )
    app = ForgeApp(context)
    app.initial_area = "Instances"
    return app


async def settled(app: ForgeApp) -> None:
    async with asyncio.timeout(5):
        for worker in tuple(app.workers):
            if worker.group == "query":
                await worker.wait()


def snapshot(root: Path) -> dict[Path, int]:
    return {p: p.stat().st_mtime_ns for p in root.rglob("*")}


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (138, 40)])
async def test_build_navigation(tmp_path: Path, size: tuple[int, int]) -> None:
    pair = publish(
        tmp_path,
        "depth",
        roles=("0.socket", "1.socket"),
        specification={"limits": {"sockets": 2}, "ordinary": ORDINARY},
        execution="inline callbacks",
        dispatch="ordinary and RPI",
        wiring=[{"provider": "1.socket", "consumer": "1.consumer", "value": "[red]literal[/red]"}],
    )
    publish(tmp_path)
    publish(tmp_path, selection="c" * 64)
    thin = publish(tmp_path, profile="thin-lto")
    before = await asyncio.to_thread(snapshot, tmp_path)
    app = workspace(tmp_path)
    async with app.run_test(size=size) as pilot:
        await settled(app)
        assert len(app.state.rows) == 4
        assert app.state.selection == f"depth:{pair.digest}"
        app.resource_table().focus()
        await pilot.press("enter")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        for text in (pair.digest, "1.socket", "sockets=2", "declared", "unverified", "Historical"):
            assert text in app.screen.value_text
        area = app.screen.query_one("#detail-text", TextArea)
        assert area.text.count("c" * 64) == 2
        for value in (
            "Stream 0  books X",
            "Stream 1  books-rpi X",
            "separate liquidity",
            "inline callbacks",
            "ordinary and RPI",
            "1.consumer (callback)",
            "[red]literal[/red]",
        ):
            assert value in area.text
        area.focus()
        await pilot.press("pagedown")
        await pilot.pause()
        assert area.scroll_y > 0
        await pilot.press("escape")
        if size[0] == 80:
            await pilot.press("ctrl+n")
        await pilot.click("#area-5")
        assert app.area == "Runs"
        await pilot.click("#area-7")
        await settled(app)
        field = app.query_one("#filter", Input)
        field.value = "thin-lto"
        await pilot.pause()
        await settled(app)
        assert list(app.state.rows) == [f"trades:{thin.digest}"]
        field.value = ""
        await pilot.pause()
        await settled(app)
        await pilot.pause()
        assert app.state.selection == f"trades:{thin.digest}"
        app.resource_table().focus()
        await pilot.press("ctrl+r")
        await settled(app)
        assert app.state.selection == f"trades:{thin.digest}"
        await pilot.press("enter")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        assert "Not recorded" in app.screen.value_text
        assert "thin-lto" in app.screen.value_text
    assert before == await asyncio.to_thread(snapshot, tmp_path)


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (138, 40)])
async def test_refresh_and_errors(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, size: tuple[int, int]
) -> None:
    calls: list[Path] = []

    async def registry(root: Path) -> str:
        calls.append(root)
        return "unexpected"

    monkeypatch.setattr("forge.tui.app.selected_registry_id", registry)
    app = workspace(tmp_path)
    async with app.run_test(size=size) as pilot:
        await settled(app)
        await app.check_registry().wait()
        assert not calls
        assert not app.state.rows
        assert not (tmp_path / "target").exists()
        for value in range(51):
            publish(tmp_path, selection=f"{value:064x}")
        app.action_reload()
        await settled(app)
        assert len(app.state.rows) == 50 and app.state.more
        app.action_next()
        await settled(app)
        assert len(app.state.rows) == 1 and not app.state.more
        record = next(iter(app.state.rows.values())).value
        assert isinstance(record, Build)
        receipt = tmp_path / "target/workshop/trades" / f"assessment-{record.key.digest}.json"
        receipt.write_text("[red]unsafe[/red]")
        app.resource_table().focus()
        await pilot.press("enter")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        assert "Metadata error" in app.screen.value_text
        assert record.selection not in app.screen.value_text
        await pilot.press("escape")
        receipt.unlink()
        (tmp_path / "target/workshop/depth").symlink_to(tmp_path)
        app.action_reload()
        await settled(app)
        assert not app.state.rows and app.state.selection is None
        assert "store unavailable" in str(app.query_one("#resource-state", Static).content)
        app.action_previous()
        await settled(app)
        assert len(app.state.rows) == 50
        assert "store unavailable" in str(app.query_one("#query-state", Static).content)


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (138, 40)])
async def test_stale_inspection(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, size: tuple[int, int]
) -> None:
    started = threading.Event()
    release = threading.Event()
    newer = Build(Key("depth", "a" * 64), profile="[red]literal[/red]")
    older = Build(Key("trades", "b" * 64))

    def scan(root: Path, **options: object) -> Page:
        if not started.is_set():
            started.set()
            assert release.wait(5)
            return Page((older,), 1, ())
        return Page((newer,), 1, ("depth scan incomplete",))

    def detail(root: Path, key: Key) -> Build:
        started.set()
        assert release.wait(5)
        return newer

    monkeypatch.setattr(build_inventory, "scan", scan)
    monkeypatch.setattr(build_inventory, "detail", detail)
    app = workspace(tmp_path)
    async with app.run_test(size=size) as pilot:
        assert await asyncio.to_thread(started.wait, 3)
        await app.switch("Runs", "Owned")
        await app.switch("Instances")
        async with asyncio.timeout(3):
            while not app.state.rows:
                await pilot.pause(0.05)
        release.set()
        await settled(app)
        assert "scan incomplete" in str(app.query_one("#query-state", Static).content)
        row = next(iter(app.state.rows.values()))
        assert row.value == newer
        release.clear()
        started.clear()
        worker = app.open_row(row)
        assert await asyncio.to_thread(started.wait, 3)
        await app.switch("Runs", "Owned")
        await app.switch("Instances")
        await settled(app)
        release.set()
        await worker.wait()
        assert app.screen == app.root_screen
        await pilot.press("ctrl+p")
        await pilot.press(*"go to instances builds")
        await pilot.pause()
        await pilot.press("enter")
        await pilot.pause()
        await settled(app)
        app.resource_table().focus()
        await pilot.press("enter")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        assert newer.profile in app.screen.value_text


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (138, 40)])
async def test_compare_navigation(tmp_path: Path, size: tuple[int, int]) -> None:
    for i in range(51):
        publish(tmp_path, selection=f"{i:064x}", limits={"writer_threads": 0, "queue_lines": i})
    before = await asyncio.to_thread(snapshot, tmp_path)
    app = workspace(tmp_path)
    async with app.run_test(size=size) as pilot:
        await settled(app)
        first = next(iter(app.state.rows.values())).value
        assert isinstance(first, Build)
        app.resource_table().focus()
        await pilot.press("f2", "down", "enter")
        await pilot.pause()
        assert app.build_baseline == first.key
        field = app.query_one("#filter", Input)
        field.value = first.key.digest
        await pilot.pause()
        await settled(app)
        assert len(app.state.rows) == 1
        field.value = ""
        await pilot.pause()
        await settled(app)
        app.resource_table().focus()
        await pilot.press("pagedown")
        await settled(app)
        assert app.build_baseline == first.key and len(app.state.rows) == 1
        last = next(iter(app.state.rows.values())).value
        assert isinstance(last, Build)
        await pilot.press("f2")
        await pilot.click("#menu-2")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        area = app.screen.query_one("#detail-text", TextArea)
        assert first.key.digest in area.text and last.key.digest in area.text
        assert "Selection  Changed" in area.text
        assert "Limits  Changed" in area.text
        assert area.text.count("writer_threads=0") == 2 and "queue_lines=" in area.text
        area.focus()
        await pilot.press("pagedown")
        await pilot.pause()
        assert area.scroll_y > 0
        await pilot.click("#back")
        await pilot.pause()
        assert app.focused == app.resource_table()
        await pilot.press("f2")
        await pilot.click("#menu-3")
        await pilot.pause()
        assert app.build_baseline is None
    assert before == await asyncio.to_thread(snapshot, tmp_path)


@pytest.mark.asyncio
@pytest.mark.parametrize("change", ["repin", "navigate", "root", "selection"])
async def test_stale_compare(tmp_path: Path, monkeypatch: pytest.MonkeyPatch, change: str) -> None:
    publish(tmp_path)
    publish(tmp_path, profile="thin-lto")
    started, release = threading.Event(), threading.Event()
    real = build_inventory.compare

    def compare(root: Path, a: Key, b: Key) -> tuple[Build, Build]:
        result = real(root, a, b)
        started.set()
        assert release.wait(5)
        return result

    monkeypatch.setattr(build_inventory, "compare", compare)
    app = workspace(tmp_path)
    async with app.run_test() as pilot:
        await settled(app)
        first, second = app.state.rows.values()
        app.pin_build(first)
        app.resource_table().focus()
        await pilot.press("down")
        worker = app.compare_build(second)
        assert await asyncio.to_thread(started.wait, 3)
        if change == "repin":
            app.pin_build(second)
        elif change == "navigate":
            await app.switch("Runs", "Owned")
            await app.switch("Instances")
        elif change == "root":
            new_root = tmp_path / "other"
            app.context = replace(app.context, paths=ProjectPaths(new_root, new_root / "data"))
            app.action_reload()
            await settled(app)
            assert app.build_baseline is None
        else:
            await pilot.press("up", "down")
        release.set()
        await worker.wait()
        await pilot.pause()
        assert app.screen == app.root_screen
