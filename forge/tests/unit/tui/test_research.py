"""Offline Data to Lab handoff through Textual and the real research renderer."""

import asyncio
import json
from dataclasses import replace
from pathlib import Path
from typing import Any
from unittest.mock import AsyncMock, Mock, patch

import pytest
from textual.widgets import Input

from docs.content.examples.notebooks.dataset_fixtures import START, build
from forge.datasets import MarketData, workspace_inventory
from forge.lab import handoff, projects
from forge.shared.ownership import WorkspaceOwnership
from forge.shared.terminal.window import GhosttyWindow
from forge.tests.unit.lab.test_handoff import MERGE, NORMAL, TRADE
from forge.tests.unit.tui.test_data_recipe_workflows import RAW, REGISTRY, FixtureApp, app_for
from forge.tui.inspection import ActionMenu
from forge.tui.screens import Confirm, Detail, EntityPicker, Form


def workspace(
    root: Path,
    monkeypatch: pytest.MonkeyPatch,
    view: str = "Normalized",
    *,
    initialize: bool = True,
) -> FixtureApp:
    (root / "forge").mkdir(exist_ok=True)
    (root / "engine").mkdir(exist_ok=True)
    (root / "forge/pyproject.toml").touch()
    app = app_for(root, view)
    paths = app.context.paths
    if initialize:
        projects.initialize(paths, "trial")
    rows = {"Raw": RAW, "Normalized": NORMAL, "Merged": MERGE}

    async def stage_page(*_args: object) -> tuple[list[dict[str, object]], bool]:
        return [dict(rows[view], state="Registered")], False

    monkeypatch.setattr(workspace_inventory, "stage_page", stage_page)
    if view == "Raw":
        return app
    for module in ("pyarrow", "polars", "nbformat"):
        pytest.importorskip(module)
    build(paths.data_root)
    market = MarketData(root=root, data_root=paths.data_root)
    path = "normalized/101" if view == "Normalized" else "merged/501"
    ds = market.open(paths.data_root / "datasets" / path)

    async def registered(
        *_args: object,
        file_id: int | None = None,
        publication_id: int | None = None,
        **_kwargs: object,
    ):
        return replace(
            ds,
            registry_context=f"testing:{REGISTRY}",
            publication_id=42 if file_id else publication_id,
            dataset_id=file_id,
        )

    monkeypatch.setattr(MarketData, "open_registered", registered)
    return app


async def wait[T](app: FixtureApp, kind: type[T]) -> T:
    async with asyncio.timeout(5):
        while True:
            screen = app.screen
            if isinstance(screen, kind) and screen.is_mounted:
                return screen
            if isinstance(screen, Detail):
                pytest.fail(screen.value_text)
            await asyncio.sleep(0.02)


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (145, 39)])
async def test_publish(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, size: tuple[int, int]
) -> None:
    app = workspace(tmp_path, monkeypatch)
    paths = app.context.paths
    project = projects.resolve(paths, "trial")
    terminal = AsyncMock()
    with (
        patch.object(GhosttyWindow, "detect", return_value=terminal),
        patch.object(projects, "find_spec", return_value=object()),
        patch.object(handoff, "publish", wraps=handoff.publish) as publish,
    ):
        async with app.run_test(size=size) as pilot:
            await pilot.pause(0.3)
            app.resource_table().focus()
            for cancel in (True, False):
                await pilot.press("f2")
                await pilot.click("#menu-5")
                form = await wait(app, Form)
                form.query_one("#field-name", Input).value = "study"
                form.query_one("#field-start-1", Input).value = str(START)
                await pilot.click("#submit")
                confirm = await wait(app, Confirm)
                assert project.id in confirm.explanation and "files 15, 17" in confirm.explanation
                assert str(START) in confirm.explanation
                with WorkspaceOwnership(paths):
                    assert not projects.notebooks(project)
                if cancel:
                    await pilot.press("escape")
                    assert app.focused is app.resource_table()
            await pilot.click("#confirm", times=2)
            await pilot.pause(0.3)
            assert publish.call_count == 1
            assert projects.notebooks(project) == ("study.ipynb",)
            terminal.launch_command.assert_not_called()
            if isinstance(app.screen, Confirm):
                await pilot.click("#confirm")
            await pilot.pause(0.3)
            assert app.lab_project == project.id and app.view == "Notebooks"
            assert app.state.selection == f"{project.id}:study.ipynb"
            app.resource_table().focus()
            await pilot.press("f2")
            menu = await wait(app, ActionMenu)
            await pilot.click(f"#menu-{menu.actions.index('Open in JupyterLab')}")
            await pilot.click("#confirm")
            await pilot.pause(0.2)
            terminal.launch_command.assert_awaited_once()
            with WorkspaceOwnership(paths):
                assert (
                    json.loads((project.directory / "notebooks/study.ipynb").read_text())["cells"][
                        0
                    ]["id"]
                    == "forge-data"
                )


@pytest.mark.asyncio
async def test_raw(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    app = workspace(tmp_path, monkeypatch, "Raw")
    async with app.run_test(size=(80, 24)) as pilot:
        await pilot.pause(0.3)
        table = app.resource_table()
        await pilot.click(
            table,
            offset=(table.styles.gutter.left + 6, table.styles.gutter.top + table.header_height),
            button=3,
        )
        await pilot.click("#menu-5")
        assert "Normalize Raw" in (await wait(app, Detail)).value_text


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "change", ["registry", "project", "selection", "same-key", "generation", "scope"]
)
async def test_stale(tmp_path: Path, monkeypatch: pytest.MonkeyPatch, change: str) -> None:
    app = workspace(tmp_path, monkeypatch)
    entered, release = asyncio.Event(), asyncio.Event()
    real = handoff.choices

    async def delayed(*args: object, **kwargs: object):
        entered.set()
        await release.wait()
        return await real(
            app.context.paths, "Normalized", [NORMAL], registry=REGISTRY, testing=True
        )

    monkeypatch.setattr(handoff, "choices", delayed)
    async with app.run_test(size=(80, 24)) as pilot:
        await pilot.pause(0.3)
        app.resource_table().focus()
        await pilot.press("f2")
        await pilot.click("#menu-5")
        await asyncio.wait_for(entered.wait(), 3)
        row = next(iter(app.state.rows.values()))
        match change:
            case "registry":
                app.database_id = None
            case "project":
                app.select_lab("other")
            case "selection":
                app.state.selection = "other"
            case "same-key":
                app.state.rows[row.id] = replace(row, value=dict(NORMAL, primary_files=[18]))
            case "generation":
                app.version += 1
            case "scope":
                await app.switch("Lab", "Projects")
            case _:
                pytest.fail(change)
        release.set()
        async with asyncio.timeout(3):
            while app.recipe_activation:
                await pilot.pause()
        assert app.screen is app.root_screen
        assert not projects.notebooks(projects.resolve(app.context.paths, "trial"))


@pytest.mark.asyncio
async def test_search_and_typed_template(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from forge.lab.projects import templates

    app = workspace(tmp_path, monkeypatch, "Merged")
    paths = app.context.paths
    project = projects.initialize(paths, "choice")
    folder = project.directory / "templates" / "typed"
    (folder / "files").mkdir(parents=True)
    (folder / "files" / "test.ipynb").write_bytes(templates.inventory(paths, None)[0].source)
    (folder / "template.toml").write_text(
        'schema_version=1\n[template]\nname="sample"\nversion="1.0.0"\ncategory="research/notebooks"\n'
        '[parameters.count]\ntype="integer"\nrequired=true\n'
    )
    async with app.run_test(size=(80, 24)) as pilot:
        await pilot.pause(0.3)
        app.resource_table().focus()
        await pilot.press("f2", *["down"] * 5, "enter")
        for term in ("trades", "choice", "sample"):
            picker = await wait(app, EntityPicker)
            picker.query_one("#entity-query", Input).value = term
            await pilot.click("#entity-search")
            await pilot.pause()
            await pilot.press("enter", "down", "enter")
            await pilot.click("#entity-use")
            await pilot.pause()
        form = await wait(app, Form)
        form.query_one("#field-name", Input).value = "study"
        form.query_one("#field-param-count", Input).value = "3"
        await pilot.click("#submit")
        confirm = await wait(app, Confirm)
        assert "trades" in confirm.explanation and project.id in confirm.explanation
        assert '"count": 3' in confirm.explanation and "sample" in confirm.explanation
        await pilot.press("escape")
        assert not projects.notebooks(project)


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "problem",
    ["moved", "competing", "missing", "invalid", "incomplete", "mixed", "busy", "interrupted"],
)
async def test_failures(tmp_path: Path, monkeypatch: pytest.MonkeyPatch, problem: str) -> None:
    app = workspace(tmp_path, monkeypatch)
    paths = app.context.paths
    project = projects.resolve(paths, "trial")
    if problem == "invalid":
        (project.directory / "project.toml").write_text("invalid")
    if problem == "mixed":
        original = MarketData.open_registered

        async def missing(*args: object, **kwargs: object):
            if kwargs["file_id"] == 17:
                raise FileNotFoundError("missing file")
            return await original(
                MarketData(root=tmp_path, data_root=paths.data_root), testing=True, file_id=15
            )

        monkeypatch.setattr(MarketData, "open_registered", missing)
    async with app.run_test() as pilot:
        await pilot.pause(0.3)
        app.resource_table().focus()
        if problem == "incomplete":
            row = next(iter(app.state.rows.values()))
            app.state.rows[row.id] = replace(row, value=dict(NORMAL, primary_files=[]))
        await pilot.press("f2")
        await pilot.click("#menu-5")
        if problem in ("invalid", "incomplete", "mixed"):
            await wait(app, Detail)
            return
        form = await wait(app, Form)
        form.query_one("#field-name", Input).value = "study"
        if problem == "missing":
            monkeypatch.setattr(
                "forge.lab.projects.templates.import_module",
                Mock(side_effect=ModuleNotFoundError("nbformat")),
            )
        await pilot.click("#submit")
        if problem == "missing":
            await wait(app, Detail)
            assert not projects.notebooks(project)
            return
        await wait(app, Confirm)
        if problem == "moved":
            project.directory.rename(project.directory.parent / "renamed")
        if problem == "competing":
            projects.notebook(paths, project.id, "study")
        if problem == "interrupted":
            commit = handoff.publish

            def interrupted(*args: Any, **kwargs: Any) -> None:
                commit(*args, **kwargs)
                raise OSError("interrupted")

            monkeypatch.setattr(handoff, "publish", interrupted)
        if problem == "busy":
            with WorkspaceOwnership(paths):
                await pilot.click("#confirm")
                await wait(app, Detail)
        else:
            await pilot.click("#confirm")
            await wait(app, Detail)
        with WorkspaceOwnership(paths):
            notebooks = projects.notebooks(projects.resolve(paths, project.id))
            assert notebooks == (
                ("study.ipynb",) if problem in ("competing", "interrupted") else ()
            )


@pytest.mark.asyncio
async def test_marked_pages_and_unmarked_focus(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from textual.containers import VerticalScroll

    app = workspace(tmp_path, monkeypatch, "Merged")

    async def stage_page(
        _paths: object, _view: str, offset: int, _query: str
    ) -> tuple[list[dict[str, object]], bool]:
        return [
            dict(MERGE, publication=44 if offset else 43, state="Registered", stream=TRADE)
        ], not offset

    monkeypatch.setattr(workspace_inventory, "stage_page", stage_page)
    async with app.run_test(size=(80, 24)) as pilot:
        await pilot.pause(0.3)
        app.resource_table().focus()
        await pilot.press("space")
        assert list(app.state.basket) == ["43"]
        app.action_next()
        await pilot.pause(0.3)
        assert app.state.selection == "44"
        for marked in (False, True):
            app.resource_table().focus()
            if marked:
                await pilot.press("space")
                assert list(app.state.basket) == ["43", "44"]
            await pilot.press("f2")
            await pilot.click("#menu-5")
            form = await wait(app, Form)
            form.query_one("#field-name", Input).value = "study"
            await pilot.click("#submit")
            confirm = await wait(app, Confirm)
            assert ("publication 43" in confirm.explanation) == marked
            assert "publication 44" in confirm.explanation
            if marked:
                assert confirm.explanation.index("publication 43") < confirm.explanation.index(
                    "publication 44"
                )
                scroll = confirm.query_one(VerticalScroll)
                scroll.focus()
                await pilot.press("pagedown")
                await pilot.pause(0.3)
                assert scroll.scroll_y > 0
            await pilot.press("escape")


@pytest.mark.asyncio
async def test_ambiguous_template(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from forge.lab.projects import templates

    app = workspace(tmp_path, monkeypatch)
    item = templates.inventory(app.context.paths, None)[0]
    monkeypatch.setattr(templates, "inventory", Mock(return_value=[item, item]))
    async with app.run_test() as pilot:
        await pilot.pause(0.3)
        app.resource_table().focus()
        await pilot.press("f2")
        await pilot.click("#menu-5")
        await wait(app, EntityPicker)
        await pilot.pause()
        await pilot.press("enter", "down", "enter")
        await pilot.click("#entity-use")
        error = await wait(app, Detail)
        assert "ambiguous" in error.value_text.lower()


@pytest.mark.asyncio
async def test_stale_after_confirmation(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    app = workspace(tmp_path, monkeypatch)
    paths = app.context.paths
    project = projects.resolve(paths, "trial")
    async with app.run_test() as pilot:
        await pilot.pause(0.3)
        app.resource_table().focus()
        await pilot.press("f2")
        await pilot.click("#menu-5")
        form = await wait(app, Form)
        form.query_one("#field-name", Input).value = "study"
        await pilot.click("#submit")
        await wait(app, Confirm)
        validate = handoff.validate

        async def changed(*args: Any, **kwargs: Any):
            checked = await validate(*args, **kwargs)
            with WorkspaceOwnership(paths):
                app.database_id = None
            return checked

        monkeypatch.setattr(handoff, "validate", changed)
        await pilot.click("#confirm")
        async with asyncio.timeout(3):
            while app.recipe_activation:
                await pilot.pause()
        assert app.screen is app.root_screen
        assert not projects.notebooks(project)
