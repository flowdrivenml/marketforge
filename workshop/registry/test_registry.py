"""Use current typed exports plus a guarded, migrated testing database. Writes roll back or use a disposable schema."""

import hashlib
from collections.abc import AsyncIterator
from pathlib import Path
from typing import LiteralString, cast
from uuid import UUID, uuid4

import psycopg
import pytest
import pytest_asyncio
from psycopg.rows import TupleRow

from forge.shared.database.testing import testing_connection as guarded_connection
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.benchmarking.evidence import Artifacts, attach
from workshop.conformance.evidence import Outcome, Scope, canonical, record
from workshop.conformance.test_evidence import SAMPLE, SCOPE, VERIFIED
from workshop.registry.catalog import Binding, Inventory, Provenance
from workshop.registry.evidence import Manifest, assess, associate, measured
from workshop.registry.store import Connection, Query, discover, register


@pytest.fixture(scope="module")
def inventory() -> Inventory:
    return Inventory()


@pytest.fixture
def cents(inventory: Inventory) -> Binding:
    return next(
        b
        for b in inventory
        if b.declaration.implementation == SCOPE.implementation
        and b.configuration == SCOPE.configuration
    )


def test_discovery_and_typed_validation(inventory: Inventory, cents: Binding) -> None:
    assert {b.declaration.family for b in inventory} == {
        "numerical",
        "websocket",
        "http",
        "exchanges",
    }
    assert any(
        b.configuration.get("data") == {"format": "sbe", "schema_id": 1, "version": 5}
        for b in inventory
    )
    for delta in (
        {"configuration": {"scale": 29, "domain": "signed"}},
        {"configuration": {"scale": 2.0, "domain": "signed"}},
        {"capabilities": {"negative_inputs": 1}},
        {
            "declaration": cents.declaration.model_copy(
                update={"constructor": "different"}
            )
        },
    ):
        with pytest.raises(ValueError, match="trusted"):
            inventory.validate(cents.model_copy(update=delta))

    # A user producer supplies its own typed export for a known SDK contract.
    def producer(name: str, revision: str) -> str:
        d = cents.declaration.model_copy(
            update={"implementation": name, "revision": revision}
        )
        return canonical([cents.model_copy(update={"declaration": d}).model_dump()])

    user = Inventory(lambda: producer("example.cents", "1"))
    assert any(b.declaration.implementation == "example.cents" for b in user)
    with pytest.raises(ValueError, match="Conflicting"):
        Inventory(lambda: producer(SCOPE.implementation, "1"))
    shadow = cents.declaration.model_copy(
        update={"version": "2", "constructor": "different"}
    )
    with pytest.raises(ValueError, match="Conflicting"):
        Inventory(
            lambda: canonical(
                [cents.model_copy(update={"declaration": shadow}).model_dump()]
            )
        )
    with pytest.raises(ValueError, match="Unknown contract"):
        Inventory(lambda: producer("example.cents", "2"))


@pytest_asyncio.fixture
async def db() -> AsyncIterator[Connection]:
    async with (
        guarded_connection(guarded_dsn()) as connection,
        connection.transaction(force_rollback=True),
    ):
        await connection.execute("SET LOCAL lock_timeout='2s'")
        yield connection


@pytest.fixture
def provenance() -> Provenance:
    return Provenance(
        source=uuid4().hex, dependencies=SCOPE.dependencies, features=SCOPE.features
    )


@pytest.mark.database
@pytest.mark.asyncio
async def test_identity_and_structured_search(
    db: Connection, inventory: Inventory, cents: Binding, provenance: Provenance
) -> None:
    a = await register(db, inventory, provenance, cents)
    assert a == await register(db, inventory, provenance, cents)
    for family in ("websocket", "http", "exchanges"):
        selected = next(row for row in inventory if row.declaration.family == family)
        other = await register(db, inventory, provenance, selected)
        assert other in await discover(
            db, Query(family=family, parameters=selected.configuration)
        )
    unsigned = next(
        b
        for b in inventory
        if b.declaration == cents.declaration
        and b.configuration == {"scale": 2, "domain": "non_negative"}
    )
    b = await register(db, inventory, provenance, unsigned)
    assert a.revision == b.revision and a.identity != b.identity
    params = Query(
        family="numerical",
        contract="numerical.decode",
        revision="1",
        representation="fixed_i64",
        execution="stateless",
        os=cents.compiler.os,
        arch=cents.compiler.arch,
        parameters={"scale": 2},
        capabilities={"negative_inputs": True},
    )
    rows = await discover(db, params)
    assert a in rows and b not in rows
    for changes in (
        {"os": "unknown"},
        {"execution": "unknown"},
        {"parameters": {"scale": 2.0}},
        {"capabilities": {"negative_inputs": 1}},
        {"capabilities": {"unknown": False}},
    ):
        assert a not in await discover(db, params.model_copy(update=changes))
    for key in ("features", "source", "dependencies"):
        changed = provenance.model_copy(update={key: uuid4().hex})
        assert (await register(db, inventory, changed, cents)).revision != a.revision
    with pytest.raises(psycopg.errors.RaiseException, match="append-only"):
        async with db.transaction():
            await db.execute(
                "DELETE FROM workshop_registry.bindings WHERE id=%s", (a.identity,)
            )
    with pytest.raises(psycopg.errors.RaiseException, match="append-only"):
        async with db.transaction():
            await db.execute(
                "UPDATE workshop_registry.revisions SET features='unknown' WHERE id=%s",
                (a.revision,),
            )
    assert await discover(db, identity=a.identity) == [a]


@pytest.mark.database
@pytest.mark.asyncio
async def test_collision(
    db: Connection, cents: Binding, provenance: Provenance
) -> None:
    def alternative(constructor: str, enabled: bool) -> tuple[Inventory, Binding]:
        declaration = cents.declaration.model_copy(
            update={"implementation": "user.fixed", "constructor": constructor}
        )
        binding = cents.model_copy(
            update={
                "declaration": declaration,
                "capabilities": {"negative_inputs": enabled},
            }
        )
        return Inventory(lambda: canonical([binding.model_dump()])), binding

    inventory, binding = alternative("cents", True)
    candidate = await register(db, inventory, provenance, binding)
    for constructor, enabled in (("substitute", True), ("cents", False)):
        other, changed = alternative(constructor, enabled)
        with pytest.raises(ValueError, match="Conflicting"):
            await register(db, other, provenance, changed)
    assert await discover(db, identity=candidate.identity) == [candidate]


@pytest.mark.database
@pytest.mark.asyncio
async def test_contention_and_rollback(
    inventory: Inventory, cents: Binding, provenance: Provenance
) -> None:
    dsn = guarded_dsn()
    async with (
        guarded_connection(dsn) as first,
        guarded_connection(dsn) as second,
        second.transaction(force_rollback=True),
    ):
        await second.execute("SET LOCAL lock_timeout='250ms'")
        async with first.transaction(force_rollback=True):
            candidate = await register(first, inventory, provenance, cents)
            assert not await discover(second, identity=candidate.identity)
            with pytest.raises(psycopg.errors.LockNotAvailable):
                await register(second, inventory, provenance, cents)
        assert not await discover(second, identity=candidate.identity)
        assert await register(second, inventory, provenance, cents) == candidate


@pytest.mark.database
@pytest.mark.asyncio
async def test_promotion(
    db: Connection, inventory: Inventory, cents: Binding, provenance: Provenance
) -> None:
    candidate = await register(db, inventory, provenance, cents)
    identity = candidate.identity
    first = SCOPE.model_copy(update={"revision": provenance.source})
    scopes = tuple(
        first.model_copy(update={"requirement": r})
        for r in cents.declaration.requirements
    )
    assert not (await assess(db, identity, ())).eligible
    links: list[UUID] = []
    for case in scopes:
        verification = await record(db, case, Outcome.PASSED, "synthetic")
        links.append(verification)
        await associate(db, identity, verification, case)
        await associate(db, identity, verification, case)
    with pytest.raises(psycopg.errors.RaiseException, match="append-only"):
        async with db.transaction():
            await db.execute(
                "DELETE FROM workshop_registry.verifications WHERE binding=%s",
                (identity,),
            )
    assert (await assess(db, identity, scopes)).eligible
    for delta in (
        {"fixture": "changed"},
        {"suite": "changed"},
        {"case": "additional"},
        {
            "verification_build": VERIFIED.model_copy(
                update={"component_sha256": "a" * 64}
            )
        },
    ):
        stale = first.model_copy(update=delta)
        assert not (await assess(db, identity, (stale,))).verified
        with pytest.raises(ValueError, match="Stale"):
            await associate(db, identity, links[0], stale)
    for delta in (
        {"revision": "other"},
        {"dependencies": "new"},
        {"features": "new"},
        {"configuration": {"domain": "signed", "scale": 2.0}},
        {"verification_build": None},
    ):
        stale = first.model_copy(update=delta)
        with pytest.raises(ValueError, match="Incompatible"):
            await assess(db, identity, (stale,))
    extra = first.model_copy(update={"case": "more cases"})
    assert not (await assess(db, identity, (*scopes, extra))).eligible
    # A contrary result cannot be hidden by choosing only successful links.
    for outcome in Outcome:
        if outcome != Outcome.PASSED:
            async with db.transaction(force_rollback=True):
                key = await record(db, first, outcome, "negative")
                assert not (await assess(db, identity, scopes)).eligible
                await associate(db, identity, key, first)
                status = await assess(db, identity, scopes)
                assert status.incomplete == ("C01.1",)
                assert status.results[key] == outcome


@pytest.mark.database
@pytest.mark.asyncio
async def test_typed_build_assessment(
    db: Connection, inventory: Inventory, cents: Binding, provenance: Provenance
) -> None:
    candidate = await register(db, inventory, provenance, cents)
    required: list[Scope] = []
    for index, requirement in enumerate(cents.declaration.requirements):
        build = VERIFIED.model_copy(
            update={"component_profile": {"debug_assertions": 0 if index else False}}
        )
        scope = SCOPE.model_copy(
            update={
                "revision": provenance.source,
                "requirement": requirement,
                "verification_build": build,
            }
        )
        key = await record(db, scope, Outcome.PASSED, "typed build")
        await associate(db, candidate.identity, key, scope)
        required.append(scope)
    with pytest.raises(ValueError, match="builds"):
        await assess(db, candidate.identity, tuple(required))


@pytest.mark.database
@pytest.mark.asyncio
async def test_ambiguous_historical_projection(
    db: Connection, cents: Binding, provenance: Provenance
) -> None:
    def alternative(version: str, target: str) -> tuple[Inventory, Binding]:
        declaration = cents.declaration.model_copy(
            update={"implementation": "user.cents", "version": version}
        )
        compiler = cents.compiler.model_copy(update={"arch": target})
        binding = cents.model_copy(
            update={"declaration": declaration, "compiler": compiler}
        )
        return Inventory(lambda: canonical([binding.model_dump()])), binding

    inventory, binding = alternative("1", "x86_64")
    candidate = await register(db, inventory, provenance, binding)
    scope = SCOPE.model_copy(
        update={"revision": provenance.source, "implementation": "user.cents"}
    )
    original = await record(db, scope, Outcome.PASSED, "first")
    await associate(db, candidate.identity, original, scope)
    assert (await assess(db, candidate.identity, (scope,))).verified == ("C01.1",)
    later = await record(db, scope, Outcome.PASSED, "unlinked")
    for version, target in (("2", "x86_64"), ("1", "aarch64")):
        async with db.transaction(force_rollback=True):
            inventory, binding = alternative(version, target)
            other = await register(db, inventory, provenance, binding)
            for identity in (candidate.identity, other.identity):
                with pytest.raises(ValueError, match="Ambiguous"):
                    await associate(db, identity, later, scope)
                with pytest.raises(ValueError, match="Ambiguous"):
                    await assess(db, identity, (scope,))
    assert original in (await assess(db, candidate.identity, (scope,))).results


@pytest.mark.database
@pytest.mark.asyncio
async def test_measurement(
    db: Connection,
    inventory: Inventory,
    cents: Binding,
    provenance: Provenance,
    tmp_path: Path,
) -> None:
    scope = SCOPE.model_copy(update={"revision": provenance.source})
    key = await record(db, scope, Outcome.PASSED, "synthetic")
    run = uuid4()
    directory = tmp_path / str(run)
    directory.mkdir()
    raw = directory / "sample.json"
    raw.write_bytes(b"[]")
    artifacts = Artifacts(
        run=run, sha256={raw.name: hashlib.sha256(raw.read_bytes()).hexdigest()}
    )
    measurement = SAMPLE.model_copy(
        update={"artifacts": artifacts, "scope_sha256": scope.digest()}
    )
    sample = await attach(db, key, scope, measurement)
    manifest = Manifest(scope=scope, measurement=measurement, outcome=Outcome.PASSED)
    (directory / "manifest.json").write_text(manifest.model_dump_json())
    candidate = await register(db, inventory, provenance, cents)
    identity = candidate.identity
    with pytest.raises(LookupError):
        await measured(db, identity, sample, scope, measurement.workload, tmp_path)
    await associate(db, identity, key, scope)
    assert (
        await measured(db, identity, sample, scope, measurement.workload, tmp_path)
        == measurement
    )
    assert (await assess(db, identity, (scope,))).verified == ("C01.1",)
    with pytest.raises(ValueError, match="Stale"):
        await measured(db, identity, sample, scope, "different", tmp_path)
    altered = manifest.model_copy(
        update={"measurement": measurement.model_copy(update={"backend": "other"})}
    )
    (directory / "manifest.json").write_text(altered.model_dump_json())
    with pytest.raises(ValueError, match="manifest"):
        await measured(db, identity, sample, scope, measurement.workload, tmp_path)
    (directory / "manifest.json").write_text(manifest.model_dump_json())
    raw.write_bytes(b"[1]")
    with pytest.raises(ValueError, match="artifact"):
        await measured(db, identity, sample, scope, measurement.workload, tmp_path)


@pytest.mark.database
@pytest.mark.asyncio
@pytest.mark.parametrize("link", [False, True], ids=["assess", "associate"])
async def test_concurrent_pass_and_competitor(
    link: bool,
    cents: Binding,
    provenance: Provenance,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # The interleaving requires a real commit. Keep all four tables in a
    # disposable namespace so no append-only test history survives.
    schema = "race_" + uuid4().hex
    async with (
        guarded_connection(guarded_dsn()) as reader,
        guarded_connection(guarded_dsn()) as writer,
    ):
        execute = writer.execute
        await execute(cast(LiteralString, f"CREATE SCHEMA {schema}"))
        try:
            for table in (
                "registry.revisions",
                "registry.bindings",
                "registry.verifications",
                "conformance.results",
            ):
                name = table.split(".")[1]
                await execute(
                    cast(
                        LiteralString,
                        f"CREATE TABLE {schema}.{name} (LIKE workshop_{table} INCLUDING ALL)",
                    )
                )

            def redirect(connection: Connection) -> None:
                original = connection.execute

                async def run(
                    query: str, params: tuple[object, ...] | None = None
                ) -> psycopg.AsyncCursor[TupleRow]:
                    nonlocal raced
                    if (
                        connection is reader
                        and not raced
                        and "workshop_conformance.results" in query
                    ):
                        raced = True
                        async with writer.transaction():
                            result = await record(
                                writer, scope, Outcome.PASSED, "concurrent pass"
                            )
                            if not link:
                                await associate(
                                    writer, candidate.identity, result, scope
                                )
                            await register(writer, alternative, provenance, changed)
                    local = query.replace("workshop_registry.", schema + ".").replace(
                        "workshop_conformance.", schema + "."
                    )
                    return await original(cast(LiteralString, local), params)

                monkeypatch.setattr(connection, "execute", run)

            raced = False
            redirect(writer)
            redirect(reader)
            cents = cents.model_copy(
                update={
                    "declaration": cents.declaration.model_copy(
                        update={"implementation": "user.race"}
                    )
                }
            )
            inventory = Inventory(lambda: canonical([cents.model_dump()]))
            candidate = await register(writer, inventory, provenance, cents)
            scope = SCOPE.model_copy(
                update={"revision": provenance.source, "implementation": "user.race"}
            )
            changed = cents.model_copy(
                update={"compiler": cents.compiler.model_copy(update={"arch": "other"})}
            )
            alternative = Inventory(lambda: canonical([changed.model_dump()]))
            if link:
                # The UUID is known before the writer publishes the result.
                # No snapshot contains both the result and a unique candidate.
                key = uuid4()
                monkeypatch.setattr("workshop.conformance.evidence.uuid4", lambda: key)
                with pytest.raises(ValueError, match="Ambiguous"):
                    await associate(reader, candidate.identity, key, scope)
                assert raced
                cursor = await reader.execute(
                    "SELECT id, verification FROM workshop_conformance.results "
                    "LEFT JOIN workshop_registry.verifications ON verification = id"
                )
                assert await cursor.fetchall() == [(key, None)]
                return
            try:
                result = await assess(reader, candidate.identity, (scope,))
            except ValueError as exc:
                assert "Ambiguous" in str(exc)
            else:
                assert not result.verified
            assert raced
            with pytest.raises(ValueError, match="Ambiguous"):
                await assess(reader, candidate.identity, (scope,))
        finally:
            await execute(cast(LiteralString, f"DROP SCHEMA {schema} CASCADE"))
