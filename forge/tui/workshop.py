"""Paginated Workshop history in the verified registry of the active workspace."""

from collections.abc import Callable
from typing import TYPE_CHECKING

from textual.widgets import Input

from forge.orchestration import workshop
from forge.shared.errors import MarketForgeError
from forge.tui.clipboard import copy_text
from forge.tui.presentation import Cell
from forge.tui.resources import Row
from forge.tui.screens import Detail

if TYPE_CHECKING:
    from forge.tui.app import ForgeApp


async def page(
    app: "ForgeApp", view: str, search: str, offset: int, size: int
) -> tuple[list[Row], bool, tuple[str, ...]]:
    context = app.context
    if app.database_id is None:
        pending = next(
            (
                worker
                for worker in app.workers
                if worker.group == "workspace-registry" and worker.is_running
            ),
            None,
        )
        await (pending or app.check_registry()).wait()
    registry = app.database_id
    if not registry or context is not app.context:
        raise MarketForgeError("Verify the database identity before browsing Workshop.")
    result = await workshop.browse(
        context.paths.root,
        view,
        testing=context.testing,
        registry=registry,
        search=search,
        offset=offset,
        limit=size,
    )
    if app.context is not context or registry != app.database_id or result.registry != registry:
        raise MarketForgeError("The Workshop registry changed. Refresh the inventory.")
    rows = [
        Row(item.id, item.implementation, view, item.state, item, registry)
        for item in result.records
    ]
    return rows, result.more, ()


def columns(row: Row) -> tuple[Cell, ...]:
    item = row.value
    assert isinstance(item, workshop.Record)
    return (
        Cell("Implementation", item.implementation, 26),
        Cell("History", item.state, 16),
        Cell("Contract", item.contract, 24),
        Cell("Recorded UTC", item.recorded_at[:19], 19, priority=1),
        Cell("Summary", item.summary, 36, priority=1),
        Cell("ID", item.id, 16, priority=2),
    )


def _current(app: "ForgeApp", row: Row) -> bool:
    return (
        app.area == "Workshop"
        and row.kind == app.view
        and app.local_page_version == app.version
        and app.database_id == row.reference
        and app.state.rows.get(row.id) is row
        and app.state.selection == row.id
        and app.screen is app.root_screen
    )


def _command(app: "ForgeApp", row: Row) -> str:
    environment = "--testing" if app.context.testing else "--production"
    return f"mf workshop {row.kind.lower()} --id {row.id} {environment}"


async def inspect(app: "ForgeApp", row: Row) -> None:
    context, version, registry = app.context, app.version, app.database_id
    if not registry or not _current(app, row):
        return
    app.local_detail_version += 1
    request = app.local_detail_version
    try:
        result = await workshop.browse(
            context.paths.root,
            row.kind,
            testing=context.testing,
            registry=registry,
            identity=row.id,
        )
        if result.registry != registry:
            raise MarketForgeError("The Workshop registry changed. Refresh the inventory.")
        item = result.records[0]
        message = "\n".join(
            (
                workshop.HISTORY,
                _command(app, row),
                f"Registry  {registry}",
                f"Record  {item.id}",
                f"Recorded  {item.recorded_at}",
                f"State  {item.state}",
                f"Binding  {item.binding or '—'}",
                f"Revision  {item.revision or '—'}",
                f"Verification  {item.verification or '—'}",
                "",
                item.evidence or "",
            )
        )
        failed = False
    except MarketForgeError as error:
        message, failed = str(error), True
    if (
        app.context is context
        and version == app.version
        and _current(app, row)
        and request == app.local_detail_version
    ):
        app.push_screen(Detail(f"Workshop · {row.kind}", message, raw=True, error=failed))


async def _search(app: "ForgeApp", row: Row, target: str, identity: str) -> None:
    if not _current(app, row):
        return
    await app.switch("Workshop", target)
    if app.area == "Workshop" and app.view == target and app.database_id == row.reference:
        app.state.offset = 0
        app.state.filter = identity
        app.query_one("#filter", Input).value = identity
        app.request_query()


def actions(app: "ForgeApp", row: Row | None) -> dict[str, Callable[[], object]]:
    if row is None or not isinstance(row.value, workshop.Record):
        return {}
    command = _command(app, row)
    menu: dict[str, Callable[[], object]] = {
        "Inspect recorded details": lambda: app.run_worker(inspect(app, row)),
        "Copy CLI command": lambda: (
            app.run_worker(copy_text(app, command)) if _current(app, row) else None
        ),
    }
    binding, check = row.value.binding, row.value.verification
    if row.kind == "Components" and binding:
        menu["Search validation by binding"] = lambda: app.run_worker(
            _search(app, row, "Validation", binding)
        )
        menu["Search benchmarks by binding"] = lambda: app.run_worker(
            _search(app, row, "Benchmarks", binding)
        )
    elif check:
        if binding:
            menu["Search components by binding"] = lambda: app.run_worker(
                _search(app, row, "Components", binding)
            )
        target = "Validation" if row.kind == "Benchmarks" else "Benchmarks"
        menu[f"Search {target.lower()} by verification"] = lambda: app.run_worker(
            _search(app, row, target, check)
        )
    return menu
