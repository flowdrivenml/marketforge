"""Opt-in integration tests. All writes, including pending Workshop DDL, roll back."""

from uuid import uuid4

import psycopg
import pytest

from forge.shared.database.migrations import load_migrations
from forge.shared.database.testing import testing_connection as guarded_connection
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.benchmarking.evidence import Measurement, attach, comparable, read_sample
from workshop.benchmarking.verify_cents import build_identity
from workshop.conformance.evidence import Outcome, Scope, read_result, record

SCOPE = Scope(
    implementation="marketforge-numerical.fixed",
    revision="test-revision",
    contract="numerical.decode",
    contract_revision="1",
    requirement="C01.1",
    configuration={"scale": 2, "domain": "signed"},
    representation="fixed_i64",
    case="exact_cents",
    suite="test-suite-1",
    fixture="test-cents",
    provenance="synthetic",
    dependencies="fixture-lock",
    features="numerical",
    toolchain="test-toolchain",
    environment="synthetic",
)
SAMPLE = Measurement(
    workload="fixture",
    backend="synthetic",
    boundary="10 tokens",
    warmup_ms=100,
    samples=20,
    unit="ns/batch",
    mean=12,
    lower=11,
    upper=13,
    confidence=0.95,
)


def test_build_identity(monkeypatch: pytest.MonkeyPatch) -> None:
    initial = build_identity()
    monkeypatch.setenv("CARGO_PROFILE_BENCH_LTO", "test-only-setting")
    altered = build_identity()
    assert altered != initial
    monkeypatch.setenv("RUSTFLAGS", "test-only-flags")
    assert build_identity() != altered


def test_typed_scope() -> None:
    def key(value: bool | int | float) -> str:
        return SCOPE.model_copy(update={"configuration": {"scale": value}}).canonical()

    assert len({key(True), key(1), key(1.0)}) == 3
    with pytest.raises(ValueError):
        key(float("nan"))
    assert (
        SCOPE.canonical()
        == SCOPE.model_copy(update={"configuration": {"domain": "signed", "scale": 2}}).canonical()
    )


@pytest.mark.database
@pytest.mark.asyncio
async def test_guarded_history_and_comparison() -> None:
    async with (
        guarded_connection(guarded_dsn()) as connection,
        connection.transaction(force_rollback=True),
    ):
        # Exercise pending migrations without applying unrelated migrations or
        # committing any schema or fixture during an isolated test run.
        for migration in load_migrations()[24:26]:
            cursor = await connection.execute(
                "SELECT checksum FROM forge_meta.schema_migrations WHERE stream='core' AND version=%s",
                (migration.version,),
            )
            previous = await cursor.fetchone()
            if previous is None:
                await connection.execute(migration.sql.encode(), prepare=False)
            else:
                assert previous == (migration.checksum,)
        for outcome in Outcome:
            key = await record(connection, SCOPE, outcome, "synthetic history")
            assert await read_result(connection, key) == (SCOPE, outcome, "synthetic history")
            if outcome != Outcome.PASSED:
                with pytest.raises(ValueError, match="correctness"):
                    await attach(connection, key, SCOPE, SAMPLE)

        first = await record(connection, SCOPE, Outcome.PASSED, "first")
        second = await record(connection, SCOPE, Outcome.PASSED, "second")
        assert first != second
        assert (await read_result(connection, first))[2] == "first"
        assert (await read_result(connection, second))[2] == "second"
        for changed in (
            SCOPE.model_copy(update={"fixture": "other"}),
            SCOPE.model_copy(update={"features": "different-build"}),
            SCOPE.model_copy(update={"configuration": {"domain": "signed", "scale": 2.0}}),
            SCOPE.model_copy(update={"configuration": {"scale": 3, "domain": "signed"}}),
            SCOPE.model_copy(update={"requirement": "C01.2"}),
            SCOPE.model_copy(update={"revision": "other"}),
        ):
            with pytest.raises(ValueError, match="correctness"):
                await attach(connection, first, changed, SAMPLE)
        with pytest.raises(LookupError):
            await attach(connection, uuid4(), SCOPE, SAMPLE)

        a = await attach(connection, first, SCOPE, SAMPLE)
        b = await attach(connection, second, SCOPE, SAMPLE)
        c = await attach(connection, second, SCOPE, SAMPLE.model_copy(update={"workload": "other"}))
        assert await comparable(connection, a, b) == (SAMPLE, SAMPLE)
        with pytest.raises(ValueError, match="Non-equivalent"):
            await comparable(connection, a, c)

        with pytest.raises(psycopg.errors.RaiseException, match="append-only"):
            async with connection.transaction():
                await connection.execute(
                    "UPDATE workshop_conformance.results SET detail='changed' WHERE id=%s", (first,)
                )
        with pytest.raises(psycopg.errors.RaiseException, match="append-only"):
            async with connection.transaction():
                await connection.execute(
                    "DELETE FROM workshop_benchmarking.samples WHERE id=%s", (a,)
                )
        assert await read_sample(connection, a) == (SCOPE, SAMPLE)
