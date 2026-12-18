"""Local project browsing and explicit notebook actions."""

import json
from collections.abc import Callable
from dataclasses import dataclass
from datetime import UTC, datetime
from shlex import join
from typing import TYPE_CHECKING, cast
from uuid import UUID

from pydantic import ValidationError
from textual.widgets import Input

from forge.historical.archives.storage.files import disk
from forge.lab import Research, projects, tracking
from forge.lab.optimization import baselines
from forge.lab.projects import bundles, templates
from forge.lab.tracking import registry
from forge.shared.database.connection import (
    database_connection,
    database_dsn,
    database_environment,
    pinned_registry,
    registry_id,
)
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import WorkspaceOwnership
from forge.shared.paths import ProjectPaths
from forge.shared.presentation.redaction import redact_fields
from forge.shared.presentation.template import requirements
from forge.shared.terminal.window import GhosttyWindow
from forge.tui.actions import Action, Field
from forge.tui.clipboard import safe_text, sensitive_field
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
    elif project and view == "Snapshots":
        return snapshots(paths, project, query, offset, size)
    elif project:
        rows = [
            Row(f"{project.id}:{name}", name, "Notebook", project.name, project)
            for name in projects.notebooks(project)
        ]
    else:
        return Page([], False, None, ("Select a project in Lab → Projects first.",))
    matches = [r for r in rows if query.casefold() in f"{r.name} {r.id} {r.state}".casefold()]
    return Page(matches[offset : offset + size], len(matches) > offset + size, project)


def snapshots(
    paths: ProjectPaths, project: projects.Project, query: str, offset: int, size: int
) -> Page:
    current_project = Research.open(project.id, root=paths.root, data_root=paths.data_root)
    found = tracking.discover(current_project, offset=offset, limit=size)
    rows = [
        Row(f"{project.id}:{s.run_id}", str(s.run_id), "Snapshot", s.status, s)
        for s in found.summaries
    ]
    rows.extend(
        Row(
            f"{project.id}:issue:{issue.entry!r}",
            safe_text(ascii(issue.entry)),
            "Run issue",
            issue.reason,
            issue,
        )
        for issue in found.issues
    )
    matches = [r for r in rows if query.casefold() in f"{r.name} {r.state}".casefold()]
    warnings = ("Partial scan · some entries omitted",) if found.truncated else ()
    return Page(matches, found.next_offset is not None, current_project.project, warnings)


def columns(row: Row) -> tuple[Cell, ...]:
    if isinstance(row.value, History):
        return (
            Cell("Result UUID" if row.value.registry else "Study UUID", row.name, 36),
            Cell("Status", row.state, 26),
            Cell("Digest", row.value.digest, 20, priority=1),
        )
    if isinstance(row.value, (tracking.Summary, tracking.Issue)):
        summary = row.value
        return (
            Cell("Run UUID / issue", row.name, 36),
            Cell("Status", row.state, 25),
            Cell(
                "Metrics",
                str(summary.metrics) if isinstance(summary, tracking.Summary) else "—",
                8,
                priority=1,
            ),
            Cell(
                "Artifacts",
                str(summary.artifacts) if isinstance(summary, tracking.Summary) else "—",
                9,
                priority=1,
            ),
        )

    return (
        Cell(row.kind if row.kind == "Notebook" else "Project", row.name, 28),
        Cell("Status / project", row.state, 28),
        Cell("Identity", row.id, 38, priority=1),
    )


def current(paths: ProjectPaths, project: projects.Project) -> projects.Project:
    if projects.resolve(paths, project.id) != project:
        raise MarketForgeError("The project moved or changed. Refresh before continuing.")
    return project


def _parameters(text: str) -> dict[str, object]:
    def unique(items: list[tuple[str, object]]) -> dict[str, object]:
        values = dict(items)
        if len(values) != len(items):
            raise MarketForgeError("Duplicate template parameters.")
        return values

    try:
        values = json.loads(text or "{}", object_pairs_hook=unique)
    except (ValueError, RecursionError):
        values = None
    if not isinstance(values, dict):
        raise MarketForgeError("Enter template parameters as a JSON object.")
    return cast(dict[str, object], values)


def publish(
    paths: ProjectPaths,
    project: projects.Project | None,
    name: str,
    reference: str,
    inputs: dict[str, object],
    confirmation: str | None,
) -> str:
    with WorkspaceOwnership(paths):
        if project is None:
            if not reference:
                return projects.initialize(paths, name).id
            result = bundles.generate(paths, name, reference, inputs, confirmation)
            assert result.project is not None
            return result.project.id
        current(paths, project)
        if reference:
            item = templates.generate(
                paths, project.id, name, reference, inputs, confirmation
            ).notebook
        else:
            item = projects.notebook(paths, project.id, name)
        return f"{project.id}:{item.name}"


async def create(app: "ForgeApp") -> None:
    if app.area != "Lab" or app.view not in {"Projects", "Notebooks"}:
        return
    version, paths = app.version, app.context.paths
    notebook = app.view == "Notebooks"
    title = "New notebook" if notebook else "New project"
    if notebook and not app.lab_project:
        app.notify("Choose a project first.", severity="warning")
        return
    values = await app.push_screen_wait(
        Form(
            Action(
                title,
                "Lab",
                (
                    Field("name", "Name", required=True),
                    Field(
                        "template",
                        "Template (optional)",
                        placeholder="Reference from mf template list",
                    ),
                    Field("parameters", "Parameters (JSON object)", placeholder="{}"),
                ),
            ),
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
        scope = str(target)
        reference = str(values.get("template") or "")
        inputs = _parameters(str(values.get("parameters") or ""))
        confirmation = None
        if reference:
            if project:
                preview = await disk(templates.generate, paths, project.id, name, reference, inputs)
                summary = f"{preview.cells} cells"
            else:
                preview = await disk(bundles.generate, paths, name, reference, inputs)
                summary = "\n".join(preview.files)
            confirmation = preview.preview
            scope += "\n" + requirements(preview.parameters, preview.dependencies)
            scope += f"\n{preview.reference}\n{summary}\nFingerprint {preview.fingerprint}"
        elif inputs:
            raise MarketForgeError("Choose a template before supplying parameters.")
        if version != app.version or not await app.push_screen_wait(
            Confirm(title, scope, confirm_label="Create")
        ):
            return
        if version != app.version or paths != app.context.paths:
            return
        identity = await disk(publish, paths, project, name, reference, inputs, confirmation)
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


def verify(paths: ProjectPaths, identity: str, summary: tracking.Summary) -> str:
    research = Research.open(identity, root=paths.root, data_root=paths.data_root)
    try:
        snapshot = tracking.inspect(research, summary.run_id)
    except ValidationError as error:
        # Validation diagnostics can include the unredacted input value.
        raise ValueError("Invalid snapshot manifest.") from error
    if snapshot.manifest["sha256"] != summary.digest:
        raise ValueError("The snapshot changed since listing. Refresh before continuing.")
    result = snapshot.manifest["result"]
    lines = [
        f"Project  {identity}",
        f"Run  {summary.run_id}",
        f"Manifest  {summary.digest}",
        f"Created (ns)  {summary.created_ns}",
        "Local integrity verified · unregistered",
        "",
        "External evidence",
        *(snapshot.changes or ("No changes detected",)),
    ]
    for section in ("parameters", "metrics", "inputs", "artifacts", "evidence_at_preparation"):
        entries = result[section]
        if section in ("parameters", "metrics"):
            entries = {
                name: "[redacted]" if sensitive_field(name) else value
                for name, value in entries.items()
            }
        lines.extend(
            (
                "",
                section.replace("_", " ").capitalize(),
                json.dumps(entries, indent=2, ensure_ascii=False),
            )
        )
    return "\n".join(lines)


async def inspect_snapshot(app: "ForgeApp", row: Row) -> None:
    version, paths, identity = app.version, app.context.paths, app.lab_project
    if (
        not identity
        or paths != app.lab_paths
        or version != app.local_page_version
        or app.state.rows.get(row.id) is not row
    ):
        return
    if isinstance(row.value, tracking.Issue):
        app.push_screen(Detail("Snapshot issue", f"{row.name}\n{row.state}", raw=True, error=True))
        return
    if not isinstance(row.value, tracking.Summary):
        return
    app.local_detail_version += 1
    request = app.local_detail_version
    try:
        message = await disk(verify, paths, identity, row.value)
        failed = False
    except (MarketForgeError, OSError, ValueError) as error:
        message = f"Cannot verify snapshot {row.name}\n{error}\nRefresh with Ctrl+R."
        failed = True
    if (
        version == app.version
        and paths == app.context.paths
        and identity == app.lab_project
        and request == app.local_detail_version
        and app.state.selection == row.id
        and app.state.rows.get(row.id) is row
        and app.screen == app.root_screen
    ):
        app.push_screen(Detail("Local snapshot", message, raw=True, error=failed))


async def inspect(app: "ForgeApp", row: Row, *, details: bool = False) -> None:
    version, paths = app.version, app.context.paths
    if app.view in {"Results", "Studies"}:
        await inspect_history(app, row)
        return
    if app.view == "Snapshots":
        await inspect_snapshot(app, row)
        return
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
    if app.area != "Lab" or app.view not in {"Projects", "Notebooks"}:
        return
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


@dataclass(frozen=True)
class History:
    project: str
    digest: str
    registry: str | None = None
    backend: bool = False
    testing: bool | None = None


def _studies(research: Research, offset: int, size: int) -> Page:
    found = baselines.discover(research, offset=offset, limit=size)
    selected = research.project
    rows: list[Row] = []
    for study in found["studies"]:
        key = study["study_id"]
        state = "Declaration only"
        if study["backend"]:
            state = (
                f"Ceiling {study['trial_ceiling']}"
                if study["trial_ceiling"]
                else "Storage unavailable"
            )
        rows.append(
            Row(
                f"{selected.id}:{key}",
                key,
                "Study",
                state,
                History(selected.id, study["digest"], backend=study["backend"]),
            )
        )
    warnings: list[str] = []
    if found["issues"]:
        warnings.append(f"{len(found['issues'])} unavailable · check Lab support and study storage")
    if found["truncated"]:
        warnings.append("Study scan truncated")
    return Page(rows, found["next_offset"] is not None, selected, tuple(warnings))


async def history_page(
    app: "ForgeApp", view: str, selected: str | None, search: str, offset: int, size: int
) -> Page:
    context, expected, version = app.context, app.database_id, app.version
    paths = context.paths
    if not selected:
        return Page([], False, None, ("Select a project in Lab → Projects first.",))
    research = await disk(Research.open, selected, root=paths.root, data_root=paths.data_root)
    if view == "Studies":
        records = await disk(_studies, research, offset, size)
    elif view == "Results":

        def fresh() -> bool:
            return (
                app.context is context
                and app.version == version
                and app.area == "Lab"
                and app.view == view
                and app.lab_project == selected
            )

        try:
            with database_environment(testing=context.testing), pinned_registry(expected):
                async with database_connection(await disk(database_dsn, paths.root)) as connection:
                    identity = await registry_id(connection)
                    if expected is not None and expected != identity:
                        raise MarketForgeError("The selected registry changed.")
                    summaries = await registry.results(
                        connection, UUID(selected), limit=size + 1, offset=offset
                    )
            if not fresh() or app.database_id not in (None, identity):
                raise MarketForgeError("The selected registry changed.")
            app.database_id = app.controller.registry_identity = identity
            app.database_indicator = "connected"
            app.registry_checked = datetime.now(UTC)
            app.refresh_monitor()
            rows = [
                Row(
                    f"{identity}:{selected}:{s['result_id']}",
                    s["result_id"],
                    "Result",
                    s["registered_at"][:19],
                    History(selected, s["digest"], identity, testing=context.testing),
                )
                for s in summaries[:size]
            ]
            records = Page(rows, len(summaries) > size, research.project)
        except MarketForgeError:
            if fresh():
                app.database_indicator = "disconnected"
                app.registry_checked = datetime.now(UTC)
                app.refresh_monitor()
            return Page(
                [],
                False,
                research.project,
                ("Results unavailable · check registry and schema · Ctrl+R to retry",),
            )
    else:
        raise ValueError("Unknown history view.")
    matches = [
        r for r in records.rows if search.casefold() in f"{r.name} {r.state} {r.id}".casefold()
    ]
    return Page(matches, records.more, records.project, records.issues)


def _render(value: object) -> str:
    return json.dumps(redact_fields(value), indent=2, ensure_ascii=False)


def _study_text(project: Research, key: UUID, item: History, offset: int) -> tuple[str, bool]:
    definition = baselines.reopen(project, key, digest=item.digest)
    declaration = _render(definition.model_dump(mode="json"))
    if not item.backend:
        return "Declaration only\n" + declaration, False
    from forge.lab.optimization.sessions import history

    page = history(project, key, digest=item.digest, offset=offset, limit=10)
    return _render(page) + "\n\nDeclaration\n" + declaration, page["next_offset"] is not None


def _valid(app: "ForgeApp", row: Row) -> bool:
    item = row.value
    return (
        isinstance(item, History)
        and app.area == "Lab"
        and app.view == ("Results" if item.registry else "Studies")
        and app.version == app.local_page_version
        and app.lab_project == item.project
        and app.lab_paths == app.context.paths
        and app.state.selection == row.id
        and app.state.rows.get(row.id) is row
        and (
            not item.registry
            or (app.database_id == item.registry and app.context.testing == item.testing)
        )
    )


async def inspect_history(
    app: "ForgeApp", row: Row, *, offset: int = 0, compare: bool = False
) -> None:
    if not _valid(app, row) or not isinstance(row.value, History):
        return
    item = row.value
    context, version, baseline = app.context, app.version, app.lab_baseline
    app.local_detail_version += 1
    request = app.local_detail_version
    paths = context.paths
    actions: dict[str, Callable[[], object]] = {}
    title = "Registered comparison" if compare else row.kind
    failed = False
    try:
        project = await disk(
            Research.open, item.project, root=paths.root, data_root=paths.data_root
        )
        if item.registry:
            with database_environment(testing=context.testing), pinned_registry(item.registry):
                async with database_connection(await disk(database_dsn, paths.root)) as connection:
                    if compare:
                        if (
                            not baseline
                            or baseline[:2] != (item.project, item.registry)
                            or baseline[2] == row.name
                        ):
                            raise ValueError("Choose a different baseline.")
                        data = await registry.compare(connection, UUID(baseline[2]), UUID(row.name))
                        if data["left"]["project_id"] != item.project:
                            raise ValueError("Mismatched baseline.")
                        selected = data["right"]
                    else:
                        data = selected = await registry.detail(connection, UUID(row.name))
                    if selected["project_id"] != item.project or selected["digest"] != item.digest:
                        raise ValueError("Result changed.")
            if compare:
                data = {k: v for k, v in data.items() if k not in {"left", "right"}} | {
                    "left": data["left"],
                    "right": data["right"],
                }
            from forge.tui import run_sources

            actions.update(run_sources.trial_links(app, row, selected, lambda: _valid(app, row)))
            message = "Registry " + item.registry + "\n" + await disk(_render, data)
        else:
            message, more = await disk(_study_text, project, UUID(row.name), item, offset)
            if offset:
                actions["Previous trials"] = lambda: app.run_worker(
                    inspect_history(app, row, offset=offset - 10)
                )
            if more:
                actions["Next trials"] = lambda: app.run_worker(
                    inspect_history(app, row, offset=offset + 10)
                )
    except (MarketForgeError, OSError, ValueError, ImportError):
        failed = True
        message = "Cannot reopen this history. Check the registry or local Lab storage and refresh with Ctrl+R."
    if (
        app.context is context
        and app.version == version
        and request == app.local_detail_version
        and (not compare or baseline == app.lab_baseline)
        and _valid(app, row)
        and app.screen == app.root_screen
    ):
        if len(message) > 64000:
            message = message[:64000] + "\nDisplay truncated. Inspect full values with the Lab API."
        app.push_screen(Detail(title, message, raw=True, error=failed, actions=actions))


def history_actions(app: "ForgeApp", row: Row | None) -> dict[str, Callable[[], object]]:
    actions: dict[str, Callable[[], object]] = {}
    if row is not None and _valid(app, row) and isinstance(row.value, History):
        actions["Inspect history"] = lambda: app.run_worker(inspect_history(app, row))
        if row.value.registry:
            key = row.value.project, row.value.registry, row.name

            def pin() -> None:
                if _valid(app, row):
                    app.lab_baseline = key
                    app.notify(f"Pinned {row.name}")

            actions["Pin result"] = pin
            if app.lab_baseline and app.lab_baseline[:2] == key[:2] and app.lab_baseline != key:
                actions["Compare with pinned"] = lambda: app.run_worker(
                    inspect_history(app, row, compare=True)
                )
    if app.view == "Results" and app.lab_baseline:

        def clear() -> None:
            app.lab_baseline = None
            app.notify("Cleared comparison baseline")

        actions["Clear baseline"] = clear
    return actions
