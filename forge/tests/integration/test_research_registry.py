"""Transactional registration of a real published snapshot under the test guard."""

from decimal import Decimal
from pathlib import Path
from typing import LiteralString, cast
from uuid import UUID, uuid4

import psycopg
import pytest

from forge.lab import Research, projects
from forge.lab.tracking import Metric, prepare, publish, registry
from forge.shared.database.migrations import load_migrations
from forge.shared.paths import ProjectPaths


@pytest.mark.database
@pytest.mark.asyncio
async def test_registration(database: registry.Connection, tmp_path: Path) -> None:
    await database.execute("SET LOCAL lock_timeout='2s'")
    if await (await database.execute("SELECT to_regnamespace('research')")).fetchone() == (None,):
        sql = next(m.sql for m in load_migrations() if m.version == 28)
        await database.execute(cast(LiteralString, sql))
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    proj = projects.initialize(ProjectPaths.resolve(root=tmp_path), "liquidity")
    project = Research.open(proj.id, root=tmp_path)
    run = uuid4()
    source = tmp_path / "sample"
    source.write_text("test")
    prepared = prepare(
        project,
        run,
        metrics={"fee": Metric(value=Decimal("1.000"), unit="USD", meaning="Entry commission")},
        artifacts={"notes": source},
    )
    snapshot = publish(project, prepared)
    digest = snapshot.manifest["sha256"]
    with pytest.raises(ValueError, match="digest"):
        await project.register_result(database, run, digest="wrong")
    assert await registry.results(database, UUID(proj.id)) == []
    with pytest.raises(RuntimeError):
        async with database.transaction():
            await project.register_result(database, run, digest=digest)
            raise RuntimeError
    assert await registry.results(database, UUID(proj.id)) == []
    saved = await project.register_result(database, run, digest=digest)
    first = UUID(saved["result_id"])
    assert saved["payload"]["metrics"]["fee"]["value"] == dict(type="Decimal", value="1.000")
    assert await project.register_result(database, run, digest=digest) == saved
    with pytest.raises(ValueError, match="Conflicting"):
        await project.register_result(database, run, digest=digest, environment={"x": "2"})
    with pytest.raises(psycopg.errors.RaiseException):
        async with database.transaction():
            await database.execute("DELETE FROM research.results WHERE result_id=%s", (first,))
    (snapshot.directory / "artifacts/notes").write_text("different")
    with pytest.raises(ValueError, match="Corrupt"):
        await project.register_result(database, run, digest=digest)
    assert (await registry.detail(database, first))["payload"] == saved["payload"]
    other = uuid4()
    snapshot2 = publish(
        project,
        prepare(
            project,
            other,
            metrics={"fee": Metric(value=12, unit="EUR", meaning="Entry commission")},
        ),
    )
    second = await project.register_result(
        database, other, digest=snapshot2.manifest["sha256"], reproduced_from=first
    )
    assert len(await registry.results(database, UUID(proj.id), limit=1, offset=1)) == 1
    comparison = await registry.compare(database, first, UUID(second["result_id"]))
    assert not comparison["matching_metric_definitions"]
    assert comparison["differences"]["artifacts"] == ["notes"]
    assert not comparison["independently_verified"]
    assert "inputs" in comparison["missing_evidence"]
