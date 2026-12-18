"""Reopen a reviewed inventory selection through the rollback-only test registry."""

import json
from collections.abc import AsyncGenerator
from contextlib import asynccontextmanager
from pathlib import Path
from uuid import uuid4

import pytest
from psycopg import AsyncConnection
from psycopg.rows import TupleRow

from docs.content.examples.notebooks import dataset_fixtures as data
from forge.datasets import MarketData, workspace_inventory
from forge.datasets.registration import merged_file_memberships, register_files
from forge.historical.engine.managed import checksum
from forge.lab import handoff
from forge.lab.research import open_source, select_rows
from forge.shared.database import connection
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths

pytestmark = [pytest.mark.integration, pytest.mark.database]
ROOT = Path(__file__).resolve().parents[4]


@pytest.mark.asyncio
async def test_registered_merge_to_research(
    database: AsyncConnection[TupleRow], tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pytest.importorskip("pyarrow")
    paths = ProjectPaths.resolve(root=ROOT, data_root=tmp_path)
    data.build(tmp_path)
    root = tmp_path / "datasets/merged/501"
    path = root / "manifest.json"
    manifest = json.loads(path.read_bytes())
    registry = await connection.registry_id(database)

    @asynccontextmanager
    async def borrow(_: str) -> AsyncGenerator[AsyncConnection[TupleRow]]:
        # Keep the real read-only transactions on the connection that sees the fixture.
        assert connection.is_testing()
        yield database

    monkeypatch.setattr(connection, "database_connection", borrow)
    monkeypatch.setattr(workspace_inventory, "database_connection", borrow)
    async with database.transaction(force_rollback=True):
        registered = await register_files(
            database,
            {
                "instrument_namespace": uuid4().hex,
                "engine_dataset_id": str(manifest["job_id"]),
                "path": str(root),
                "operation": "merge",
                "content_type": manifest["mode"],
                "manifest": manifest,
                "manifest_path": str(path),
                "manifest_sha256": checksum(path),
                "resolved_job": {"job_id": manifest["job_id"]},
                "inventory_sha256": {
                    item["path"]: checksum(root / item["path"]) for item in manifest["files"]
                },
                "file_memberships": merged_file_memberships(root, manifest, []),
            },
        )
        publication = registered["publication_id"]
        page, _ = await workspace_inventory.stage_page(paths, "Merged", 0, str(publication))
        (row,) = (item for item in page if item["publication"] == publication)
        (choices,) = await handoff.choices(paths, "Merged", [row], registry=registry, testing=True)
        assert {group.members[0].request.kind for group in choices} == {"trades", "depth"}
        (trade,) = (group for group in choices if group.members[0].request.kind == "trades")
        selection = trade.interval(
            start=data.START, end=data.START + 2, time_field="event_timestamp_ns"
        )
        checked = await handoff.validate(paths, (selection,))
        (member,) = checked.selection.groups[0].members
        assert member.source.publication_id == publication
        assert member.request.instrument_id == data.ID_BASE
        market = MarketData(root=paths.root, data_root=tmp_path)
        rows = select_rows(await open_source(market, member.source), member.request)
        assert [
            event["trade"]["price"]
            for batch in rows.batches(columns=["trade"])
            for event in batch.to_pylist()
        ] == [data.PRICE]

        path.write_bytes(path.read_bytes() + b"\n")
        with pytest.raises(ValueError, match="registry fingerprint"):
            await handoff.validate(paths, (selection,))

    with pytest.raises(MarketForgeError, match=f"No publication {publication}"):
        await handoff.validate(paths, (selection,))
