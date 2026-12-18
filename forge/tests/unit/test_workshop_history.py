"""Read-only CLI and workspace interactions over a retained historical snapshot."""

import argparse
import json
from dataclasses import replace
from pathlib import Path
from types import SimpleNamespace
from typing import cast
from unittest.mock import AsyncMock, Mock, patch

import pytest
from psycopg import AsyncConnection
from psycopg.rows import TupleRow

from forge.cli.commands import workshop as cli
from forge.orchestration import workshop
from forge.shared.errors import MarketForgeError
from forge.tests.unit.tui.test_build_views import workspace
from forge.tui import workshop as ui
from forge.tui.app import ForgeApp
from forge.tui.screens import Detail

ITEM = workshop.Record(
    "id", "2026-01-01", "synthetic", "contract", "failed", "case", None, "id", None, None
)
PAGE = workshop.Page("registry", (ITEM,), True)
DETAIL = workshop.Page("registry", (replace(ITEM, evidence="retained failure"),), False)


def test_cli(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    parser = argparse.ArgumentParser()
    parser.set_defaults(as_json=True)
    cli.configure(parser)
    args = parser.parse_args(
        ["validation", "--offset", "3", "--limit", "1", "--search", "case", "--testing"]
    )
    with patch.object(workshop, "browse", return_value=PAGE) as browse:
        assert args.service_handler(args, workspace(tmp_path).context) == 0
    browse.assert_awaited_once_with(
        tmp_path, "Validation", testing=True, search="case", offset=3, limit=1, identity=None
    )
    payload = json.loads(capsys.readouterr().out)
    assert payload["notice"] == workshop.HISTORY
    assert payload["records"][0]["state"] == "failed"
    assert payload["next_offset"] == 4 and payload["registry"] == "registry"
    args = parser.parse_args(["validation", "--id", "id"])
    args.as_json = False
    with patch.object(workshop, "browse", return_value=DETAIL):
        assert cli.run(args, workspace(tmp_path).context) == 0
    assert "retained failure" in capsys.readouterr().out


@pytest.mark.asyncio
async def test_invalid_queries() -> None:
    connection = cast(AsyncConnection[TupleRow], Mock())
    for limit, offset in ((0, 0), (101, 0), (1, -1), (1, 2**63)):
        with pytest.raises(MarketForgeError, match="limit"):
            await workshop.query(connection, "Components", limit=limit, offset=offset)
    with pytest.raises(MarketForgeError, match="record ID"):
        await workshop.query(connection, "Validation", identity="id", search="term")
    with pytest.raises(MarketForgeError, match="Unknown Workshop"):
        await workshop.query(connection, "Invalid")


@pytest.mark.asyncio
async def test_verified_workspace(tmp_path: Path) -> None:
    root = object()
    app = cast(
        ForgeApp,
        SimpleNamespace(
            area="Workshop",
            view="Validation",
            context=workspace(tmp_path).context,
            database_id=None,
            workers=(),
            check_registry=Mock(return_value=SimpleNamespace(wait=AsyncMock())),
            version=1,
            local_page_version=1,
            local_detail_version=0,
            screen=root,
            root_screen=root,
            push_screen=Mock(),
            state=SimpleNamespace(),
        ),
    )
    with patch.object(workshop, "browse", new_callable=AsyncMock) as browse:
        with pytest.raises(MarketForgeError, match="Verify"):
            await ui.page(app, "Validation", "", 0, 50)
        browse.assert_not_awaited()
        app.database_id = "registry"
        browse.return_value = PAGE
        rows, more, issues = await ui.page(app, "Validation", "case", 0, 50)
        browse.assert_awaited_once_with(
            tmp_path,
            "Validation",
            testing=True,
            registry="registry",
            search="case",
            offset=0,
            limit=50,
        )
        (row,) = rows
        assert more and not issues and ui.columns(row)[1].value == "failed"
        assert not ui.actions(app, None) and "Inspect recorded details" in ui.actions(app, row)
        app.state.rows = {row.id: row}
        app.state.selection = row.id
        browse.return_value = DETAIL
        await ui.inspect(app, row)
        (detail,) = cast(Mock, app.push_screen).call_args.args
        assert isinstance(detail, Detail)
        assert workshop.HISTORY in detail.value_text and "retained failure" in detail.value_text
        assert browse.await_args is not None
        assert browse.await_args.kwargs["registry"] == "registry"
        assert browse.await_args.kwargs["identity"] == row.id
        cast(Mock, app.push_screen).reset_mock()
        app.database_id = "changed"
        await ui.inspect(app, row)
        assert browse.await_count == 2
        app.database_id = "registry"

        def invalidate(*args: object, **kwargs: object) -> workshop.Page:
            app.version += 1
            return DETAIL

        browse.side_effect = invalidate
        await ui.inspect(app, row)
        assert browse.await_count == 3
        cast(Mock, app.push_screen).assert_not_called()


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (138, 40)])
async def test_history_navigation(tmp_path: Path, size: tuple[int, int]) -> None:
    from forge.tests.unit.tui.test_build_views import settled

    app = workspace(tmp_path)
    app.database_id = "registry"
    with (
        patch("forge.tui.app.selected_registry_id", return_value="registry"),
        patch.object(workshop, "browse", return_value=PAGE) as browse,
    ):
        async with app.run_test(size=size) as pilot:
            await app.switch("Workshop", "Validation")
            await settled(app)
            await pilot.pause()
            assert app.state.selection == ITEM.id
            assert app.local_page_version == app.version
            browse.return_value = DETAIL
            app.resource_table().focus()
            await pilot.press("enter")
            await pilot.pause()
            assert isinstance(app.screen, Detail)
            assert browse.await_args and browse.await_args.kwargs["identity"] == ITEM.id
            await pilot.press("escape", "f2")
            assert app.screen is not app.root_screen
            await pilot.press("escape")
            browse.side_effect = MarketForgeError("offline")
            await app.switch("Workshop", "Components")
            await settled(app)
            assert not app.state.rows
            browse.side_effect = None
            await pilot.press("ctrl+r")
            await settled(app)
            assert app.state.rows[ITEM.id].kind == "Components"


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "text", ['{"password": "do-not-expose', '{"detail":"do-not-expose' + "x" * 65536]
)
async def test_never_present_partial_evidence(text: str) -> None:
    from datetime import UTC, datetime

    connection = cast(AsyncConnection[TupleRow], AsyncMock())
    row = (
        "id",
        datetime.now(UTC),
        "test",
        "synthetic",
        "failed",
        "summary",
        None,
        None,
        None,
        text,
    )
    with (
        patch.object(workshop, "registry_id", return_value="test"),
        patch.object(
            connection,
            "execute",
            return_value=SimpleNamespace(fetchall=AsyncMock(return_value=[row])),
        ),
    ):
        page = await workshop.query(connection, "Validation", identity="id")
    (item,) = page.records
    assert item.id == "id" and item.evidence and "omitted" in item.evidence
    assert "do-not-expose" not in item.evidence
