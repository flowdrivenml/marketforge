"""Local explicit plan sources. Load Builder only on inspection."""

from typing import TYPE_CHECKING

from forge.historical.archives.storage.files import disk
from forge.orchestration import build_plans as plans
from forge.shared.errors import MarketForgeError
from forge.tui.presentation import Cell
from forge.tui.resources import Row
from forge.tui.screens import Detail

if TYPE_CHECKING:
    from forge.tui.app import ForgeApp


async def page(
    app: "ForgeApp", search: str, offset: int, size: int
) -> tuple[list[Row], bool, tuple[str, ...]]:
    files, more, issues = await disk(plans.inventory, app.context.paths.root, search, offset, size)
    rows = [
        Row(item.name, item.name, "Plan", "Uninspected" if item.digest else "Unreadable", item)
        for item in files
    ]
    return rows, more, issues


def columns(row: Row) -> tuple[Cell, ...]:
    assert isinstance(row.value, plans.Source)
    return (
        Cell("Plan source", row.name, 28),
        Cell("Status", row.state, 14),
        Cell("Snapshot digest", row.value.digest or "—", 32, priority=1),
    )


async def inspect(app: "ForgeApp", row: Row) -> None:
    if not app.current_build(row) or not isinstance(row.value, plans.Source):
        return
    version = app.version
    app.local_detail_version += 1
    request = app.local_detail_version
    try:
        result = await disk(plans.inspect, app.context.paths.root, row.name, row.value.digest)
        message, failed = plans.describe(result), result.decision == "incompatible"
    except MarketForgeError as error:
        message, failed = str(error), True
    if (
        version == app.version
        and request == app.local_detail_version
        and app.current_build(row)
        and app.screen is app.root_screen
    ):
        app.push_screen(Detail("Pre-build compatibility", message, raw=True, error=failed))
