"""Local project browsing and explicit notebook actions."""

from dataclasses import dataclass
from shlex import join
from typing import TYPE_CHECKING

from textual.widgets import Input

from forge.historical.archives.storage.files import disk
from forge.lab import projects
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import WorkspaceOwnership
from forge.shared.paths import ProjectPaths
from forge.shared.terminal.window import GhosttyWindow
from forge.tui.actions import Action, Field
from forge.tui.presentation import Cell
from forge.tui.resources import Row
from forge.tui.screens import Confirm, Detail, Form

if TYPE_CHECKING:
    from forge.tui.app import ForgeApp


@dataclass(frozen=True)
class Page:
    rows: list[Row]
    more: bool
    project: projects.Project | None
    issues: tuple[str, ...] = ()


def page(
    paths: ProjectPaths, view: str, selected: str | None, query: str, offset: int, size: int
) -> Page:
    inventory = projects.discover(paths, limit=4096)
    invalid = {issue.directory for issue in inventory.issues}
    valid = [item for item in inventory.projects if item.directory not in invalid]
    project = next((p for p in valid if p.id == selected), None)
    if view == "Projects":
        rows = [Row(p.id, p.name, "Project", "Available", p) for p in valid]
        rows.extend(
            Row(f"issue:{i.directory.name}", i.directory.name, "Issue", i.reason, i)
            for i in inventory.issues
        )
    elif project:
        rows = [
            Row(f"{project.id}:{name}", name, "Notebook", project.name, project)
            for name in projects.notebooks(project)
        ]
    else:
        return Page([], False, None, ("Select a project in Lab → Projects first.",))
    matches = [r for r in rows if query.casefold() in f"{r.name} {r.id} {r.state}".casefold()]
    return Page(matches[offset : offset + size], len(matches) > offset + size, project)


def columns(row: Row) -> tuple[Cell, ...]:
    return (
        Cell(row.kind if row.kind == "Notebook" else "Project", row.name, 28),
        Cell("Status / project", row.state, 28),
        Cell("Identity", row.id, 38, priority=1),
    )


def current(paths: ProjectPaths, project: projects.Project) -> projects.Project:
    if projects.resolve(paths, project.id) != project:
        raise MarketForgeError("The project moved or changed. Refresh before continuing.")
    return project


def publish(paths: ProjectPaths, project: projects.Project | None, name: str) -> str:
    with WorkspaceOwnership(paths):
        if project is None:
            return projects.initialize(paths, name).id
        current(paths, project)
        item = projects.notebook(paths, project.id, name)
        return f"{project.id}:{item.name}"


async def create(app: "ForgeApp") -> None:
    version, paths = app.version, app.context.paths
    notebook = app.view == "Notebooks"
    title = "New notebook" if notebook else "New project"
    if notebook and not app.lab_project:
        app.notify("Choose a project first.", severity="warning")
        return
    values = await app.push_screen_wait(
        Form(
            Action(title, "Lab", (Field("name", "Name", required=True),)),
            local=True,
            submit_label="Preview",
        )
    )
    if not values or version != app.version:
        return
    name = str(values["name"])
    try:
        projects.validate_name(name)
        project = (
            await disk(projects.resolve, paths, app.lab_project)
            if notebook and app.lab_project
            else None
        )
        target = (
            project.directory / "notebooks" / f"{name}.ipynb"
            if project
            else paths.root / "workspace/research" / name
        )
        if version != app.version or not await app.push_screen_wait(
            Confirm(title, str(target), confirm_label="Create")
        ):
            return
        if version != app.version or paths != app.context.paths:
            return
        identity = await disk(publish, paths, project, name)
        if app.version == version:
            app.state.filter = identity
            app.query_one("#filter", Input).value = identity
            app.state.offset = 0
            app.state.selection = identity
            app.request_query()
        app.notify(f"Created {target.name}")
    except (MarketForgeError, OSError) as exc:
        if version == app.version:
            app.push_screen(Detail(title, str(exc), raw=True, error=True))


async def inspect(app: "ForgeApp", row: Row, *, details: bool = False) -> None:
    version, paths = app.version, app.context.paths
    project = row.value
    if isinstance(project, projects.Issue):
        app.push_screen(
            Detail("Project issue", f"{project.directory}\n{project.reason}", raw=True, error=True)
        )
        return
    if not isinstance(project, projects.Project):
        return

    def describe() -> str:
        current(paths, project)
        location = project.directory
        if row.kind == "Notebook":
            if row.name not in projects.notebooks(project):
                raise MarketForgeError("Notebook no longer available.")
            location = location / "notebooks" / row.name
        return f"{project.name}\n{project.id}\n{location}"

    try:
        message = await disk(describe)
    except (MarketForgeError, OSError) as error:
        if version == app.version:
            app.request_query()
            app.notify(str(error), severity="error")
        return
    if (
        version != app.version
        or paths != app.context.paths
        or app.state.selection != row.id
        or app.screen != app.root_screen
    ):
        return
    if details or row.kind == "Notebook":
        app.push_screen(Detail(row.kind, message, raw=True))
    else:
        app.select_lab(project.id)
        await app.switch("Lab", "Notebooks")


async def launch(app: "ForgeApp", project: projects.Project) -> None:
    version, paths = app.version, app.context.paths
    if not await app.push_screen_wait(
        Confirm(
            "Open JupyterLab",
            f"{project.name}\n{project.directory}\nOpen an independent terminal?",
            confirm_label="Open",
        )
    ):
        return
    try:
        window = await disk(GhosttyWindow.detect)
        fresh, argv = await disk(projects.lab_command, paths, project.id)
        if version != app.version or paths != app.context.paths or fresh != project:
            raise MarketForgeError("The project changed. Refresh before retrying.")
        await window.launch_command(
            argv, cwd=project.directory, title="JupyterLab", detached_lifetime=True
        )
        app.notify("Terminal launch requested. Check that window for server status.")
    except (MarketForgeError, OSError) as exc:
        if version == app.version:
            command = join(
                ["mf", "--project-root", str(paths.root), "research", "open", project.id]
            )
            app.push_screen(
                Detail(
                    "JupyterLab unavailable",
                    f"{exc}\nRetry from F2 or run in a Lab environment:\n{command}",
                    raw=True,
                    error=True,
                )
            )
