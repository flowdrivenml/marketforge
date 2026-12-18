"""Synthetic inventory and evidence confined to the verified rollback-only test fixture."""

import json
from typing import LiteralString, cast
from uuid import uuid4

import pytest
from psycopg import AsyncConnection
from psycopg.rows import TupleRow

from forge.orchestration.workshop import query
from forge.shared.database.migrations import load_migrations
from forge.shared.errors import MarketForgeError


@pytest.mark.database
@pytest.mark.asyncio
async def test_history(database: AsyncConnection[TupleRow]) -> None:
    await database.execute("SET LOCAL lock_timeout='2s'")
    # Test registries can predate Workshop. Install absent schemas only inside
    # the fixture's forced rollback, without writing the migration ledger.
    schemas = {25: "workshop_conformance", 26: "workshop_benchmarking", 27: "workshop_registry"}
    for migration in load_migrations():
        if schema := schemas.get(migration.version):
            cursor = await database.execute("SELECT to_regnamespace(%s)", (schema,))
            if await cursor.fetchone() == (None,):
                await database.execute(cast(LiteralString, migration.sql))
    revision, binding = uuid4().hex * 2, uuid4().hex * 2
    name = f"synthetic-%_{uuid4()}"
    declaration = dict(
        implementation=name,
        version="1",
        contract="synthetic",
        revision="v1",
        representation="test",
        requirements=[],
        family="test",
        constructor="test",
    )
    await database.execute(
        """INSERT INTO workshop_registry.revisions (id,source,dependencies,features,declaration)
           VALUES (%s,'test','test','test',%s::jsonb)""",
        (revision, json.dumps(declaration)),
    )
    unbound = await query(database, "Components", identity=revision)
    assert unbound.records[0].state == "unbound"
    await database.execute(
        """INSERT INTO workshop_registry.bindings (id,revision,compiler,configuration,capabilities)
           VALUES (%s,%s,'{"target":"test"}','{}','{}')""",
        (binding, revision),
    )
    (record,) = (await query(database, "Components", identity=binding)).records
    assert record.revision == revision and record.evidence and "target" in record.evidence
    outcomes = ("failed", "not_verified", "execution_error", "not_applicable", "passed")
    checks = {uuid4(): outcome for outcome in outcomes}
    scope = dict(
        implementation=name,
        revision="v1",
        contract="synthetic",
        contract_revision="v1",
        requirement="correctness",
        configuration={
            "nested": [{"api_token": "do-not-expose", "db_password": 'prefix"do-not-expose'}],
            "database_dsn": "do-not-expose",
        },
        case="test",
        suite="test",
        fixture="test",
    )
    for identity, outcome in checks.items():
        await database.execute(
            """INSERT INTO workshop_conformance.results (id, recorded_at, scope, outcome, detail)
               VALUES (%s, transaction_timestamp(), %s::jsonb, %s, %s)""",
            (identity, json.dumps(scope), outcome, "token=do-not-expose"),
        )
    verified = next(key for key, outcome in checks.items() if outcome == "passed")
    await database.execute(
        "INSERT INTO workshop_registry.verifications (verification,binding) VALUES (%s,%s)",
        (verified, binding),
    )
    first = await query(database, "Validation", search=name.upper(), limit=2)
    last = await query(database, "Validation", search=name, offset=2, limit=3)
    assert first.more and not last.more and len(first.records) == 2
    records = first.records + last.records
    assert [r.id for r in records] == sorted(map(str, checks))
    assert {r.state for r in records} == set(outcomes)
    assert all(r.evidence is None for r in records)
    assert all(r.binding == (binding if r.id == str(verified) else None) for r in records)
    assert not (await query(database, "Validation", search=name.replace("%", "X"))).records
    sample = uuid4()
    await database.execute(
        """INSERT INTO workshop_benchmarking.samples (id,verification,measurement)
           VALUES (%s,%s,'{"workload":"fixture","backend":"test","samples":1,
                          "boundary":"synthetic","unit":"test-unit","mean":1}')""",
        (sample, verified),
    )
    (result,) = (await query(database, "Benchmarks", search=binding)).records
    assert result.id == str(sample) and result.verification == str(verified)
    assert "test-unit" in result.summary and result.revision == revision
    (inspected,) = (await query(database, "Benchmarks", identity=str(sample))).records
    assert inspected.evidence and "synthetic" in inspected.evidence
    assert "do-not-expose" not in inspected.evidence
    assert "prefix" not in inspected.evidence and "[redacted]" in inspected.evidence
    assert "correctness" in inspected.evidence and "test-unit" in inspected.evidence
    with pytest.raises(MarketForgeError, match="not found"):
        await query(database, "Validation", identity=str(sample))
