"""Read-only local snapshots through the workspace."""

import asyncio
import shutil
import threading
from dataclasses import replace
from decimal import Decimal
from pathlib import Path
from unittest.mock import patch
from uuid import UUID, uuid4

import pytest
from textual.widgets import Button, Input, Static, TextArea

from forge.lab import Research, projects, tracking
from forge.shared.paths import ProjectPaths
from forge.shared.terminal.window import GhosttyWindow
from forge.tests.unit.tui.test_build_views import settled, snapshot, workspace
from forge.tui import lab
from forge.tui.inspection import ActionMenu
from forge.tui.screens import Detail


@pytest.fixture
def project(tmp_path: Path) -> Research:
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    projects.initialize(ProjectPaths.resolve(root=tmp_path), "trial")
    return Research.open("trial", root=tmp_path)


def save(project: Research, run: UUID) -> tracking.Snapshot:
    return tracking.publish(
        project,
        tracking.prepare(
            project,
            run,
            metrics={
                "cost": tracking.Metric(
                    value=Decimal("3.00000000000000001"), unit="USD", meaning="[red]literal[/red]"
                )
            },
            parameters={"n": 2**54 + 1, "secret": "private", "text": "x" * 300},
            artifacts={"copy": project.directory / "project.toml"},
        ),
    )


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (140, 40)])
async def test_snapshots(project: Research, size: tuple[int, int]) -> None:
    run = uuid4()
    saved = save(project, run)
    app = workspace(project.paths.root)
    app.initial_area = "Lab"
    before = snapshot(project.paths.root)
    with (
        patch("forge.tui.app.selected_registry_id", side_effect=AssertionError) as registry,
        patch.object(GhosttyWindow, "detect", side_effect=AssertionError) as launch,
    ):
        async with app.run_test(size=size) as pilot:
            await settled(app)
            app.resource_table().focus()
            await pilot.press("enter")
            await pilot.pause()
            await settled(app)
            assert app.view == "Notebooks"
            with patch.object(tracking.files, "digest", side_effect=AssertionError) as hashed:
                await pilot.click("#view-2")
                await settled(app)
                assert app.view == "Snapshots"
                assert not app.query_one("#recipe-new", Button).display
                assert app.state.selection == f"{project.project.id}:{run}"
                await lab.create(app)
                await lab.launch(app, project.project)
                app.resource_table().focus()
                await pilot.press("f2")
                assert isinstance(app.screen, ActionMenu) and app.screen.actions == (
                    "Verify snapshot",
                )
                hashed.assert_not_called()
            await pilot.press("escape")
            app.resource_table().focus()
            await pilot.press("enter")
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            content = app.screen.query_one(TextArea).text
            for expected in [
                str(run),
                project.project.id,
                saved.manifest["sha256"],
                "unregistered",
                "Decimal",
                "3.00000000000000001",
                "USD",
                "[red]literal[/red]",
                str(2**54 + 1),
                "x" * 300,
                "copy",
                "Inputs",
            ]:
                assert expected in content
            assert "private" not in content
            await pilot.press("escape")
            await app.check_registry().wait()
            registry.assert_not_called()
            launch.assert_not_called()
    assert before == snapshot(project.paths.root)


@pytest.mark.asyncio
async def test_paging(project: Research, monkeypatch: pytest.MonkeyPatch) -> None:
    app = workspace(project.paths.root)
    app.initial_area = "Lab"
    async with app.run_test() as pilot:
        await settled(app)
        app.select_lab(project.project.id)
        await app.switch("Lab", "Snapshots")
        await settled(app)
        assert not app.state.rows and not project.experiments.exists()
        run = uuid4()
        saved = save(project, run)
        for i in range(50):
            (saved.directory.parent / f"!bad{i}").touch()
        await pilot.press("ctrl+r")
        await settled(app)
        assert len(app.state.rows) == 50 and app.state.more
        assert all(r.kind == "Run issue" for r in app.state.rows.values())
        await pilot.click("#page-next")
        await settled(app)
        assert len(app.state.rows) == 1 and not app.state.more
        field = app.query_one("#filter", Input)
        field.value = str(run)
        await pilot.pause()
        await settled(app)
        assert app.state.offset == 50 and app.state.selection == f"{project.project.id}:{run}"
        field.value = ""
        await pilot.pause()
        await settled(app)
        monkeypatch.setattr(tracking, "_SCAN_LIMIT", 10)
        await pilot.click("#page-previous")
        await settled(app)
        assert app.state.offset == 0 and not app.state.more
        assert "Partial scan" in str(app.query_one("#query-state", Static).content)


@pytest.mark.asyncio
async def test_identity(project: Research) -> None:
    run = uuid4()
    saved = save(project, run)
    app = workspace(project.paths.root)
    app.initial_area = "Lab"
    async with app.run_test() as pilot:
        await settled(app)
        app.select_lab(project.project.id)
        await app.switch("Lab", "Snapshots")
        await settled(app)

        async def detail(failed: bool) -> str:
            await app.open_row(next(iter(app.state.rows.values()))).wait()
            await pilot.pause()
            assert isinstance(app.screen, Detail) and app.screen.error == failed
            message = app.screen.value_text
            await pilot.press("escape")
            return message

        moved = project.directory.rename(project.directory.with_name("relocated"))
        config = moved / "project.toml"
        config.write_text(config.read_text() + "\n")
        assert "changed: project/project.toml" in await detail(False)
        manifest = saved.directory / "manifest.json"
        original = manifest.read_bytes()
        manifest.write_bytes(original.replace(b'"value":"private"', b'"value":["private"]'))
        assert "private" not in await detail(True)
        manifest.write_bytes(original)
        (saved.directory / "artifacts/copy").write_text("different")
        assert "Corrupt" in await detail(True)
        shutil.rmtree(saved.directory)
        assert "Cannot verify" in await detail(True)
        save(Research.open(project.project.id, root=project.paths.root), run)
        assert "changed since listing" in await detail(True)
        app.action_reload()
        await settled(app)
        assert "verified" in await detail(False)
        shutil.copytree(moved, moved.with_name("duplicate"))
        assert "Duplicate" in await detail(True)
        app.action_reload()
        await settled(app)
        assert not app.state.rows and app.lab_project is None


@pytest.mark.asyncio
async def test_stale_details(project: Research) -> None:
    app = workspace(project.paths.root)
    app.initial_area = "Lab"
    for _ in range(2):
        save(project, uuid4())
    started, release = threading.Event(), threading.Event()
    original = lab.verify

    def pending(paths: ProjectPaths, identity: str, summary: tracking.Summary) -> str:
        value = original(paths, identity, summary)
        started.set()
        assert release.wait(5)
        return value

    with patch.object(lab, "verify", pending):
        async with app.run_test() as pilot:
            await settled(app)
            app.select_lab(project.project.id)
            await app.switch("Lab", "Snapshots")
            await settled(app)
            for change in ("selection", "refresh", "revisit", "root"):
                started.clear()
                release.clear()
                task = app.open_row(next(iter(app.state.rows.values())))
                assert await asyncio.to_thread(started.wait, 3)
                if change == "selection":
                    app.resource_table().focus()
                    await pilot.press("down", "up")
                elif change == "refresh":
                    app.action_reload()
                elif change == "revisit":
                    await app.switch("Lab", "Notebooks")
                    await app.switch("Lab", "Snapshots")
                else:
                    app.context = replace(
                        app.context,
                        paths=replace(project.paths, data_root=project.paths.root / "other"),
                    )
                release.set()
                await task.wait()
                await settled(app)
                assert app.screen == app.root_screen


@pytest.mark.asyncio
async def test_registered_source(project: Research) -> None:
    pytest.importorskip("pyarrow")
    from docs.content.examples.notebooks.dataset_fixtures import START, build
    from forge.datasets import MarketData
    from forge.lab import RegisteredSource, StreamRequest

    build(project.paths.data_root)
    path = project.paths.data_root / "datasets/merged/501"
    request = StreamRequest(
        stream_id="binance.linear.perpetual.ETHUSDT.trades",
        kind="trades",
        start=START,
        end=START + 2,
    )
    ref = RegisteredSource(registry=uuid4(), environment="testing", publication_id=5)
    dataset = replace(
        project.market.open(path), registry_context=f"testing:{ref.registry}", publication_id=5
    )
    with patch.object(MarketData, "open_registered", return_value=dataset) as opened:
        registered = await project.select_registered(ref, request)
        tracking.publish(
            project, tracking.prepare(project, uuid4(), metrics={}, inputs=[registered])
        )
        listed = lab.page(project.paths, "Snapshots", project.project.id, "", 0, 50)
        summary = listed.rows[0].value
        assert isinstance(summary, tracking.Summary)
        text = lab.verify(project.paths, project.project.id, summary)
        assert "registry not rechecked: input 0" in text
        assert str(START) in text and str(ref.registry) in text
        opened.assert_awaited_once()
