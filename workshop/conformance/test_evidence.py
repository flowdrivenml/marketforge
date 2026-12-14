"""Opt-in integration tests. All writes, including pending Workshop DDL, roll back."""

from pathlib import Path
from uuid import uuid4

import psycopg
import pytest

from forge.shared.database.migrations import load_migrations
from forge.shared.database.testing import testing_connection as guarded_connection
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.benchmarking.evidence import Artifacts, Measurement, attach, comparable, read_sample
from workshop.benchmarking.verify_cents import build_identity, digest
from workshop.conformance.evidence import Build, Outcome, Scope, read_result, record

VERIFIED = Build(
    role="verification",
    target="test:cents:release",
    common_settings_sha256="a" * 64,
    executable_sha256="b" * 64,
    component_sha256="c" * 64,
    component_profile={"opt_level": "3"},
    component_features=(),
)
MEASURED = VERIFIED.model_copy(
    update={
        "role": "benchmark",
        "target": "bench:fields:bench",
        "executable_sha256": "d" * 64,
        "component_sha256": "e" * 64,
    }
)
SCOPE = Scope(
    verification_build=VERIFIED,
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
    scope_sha256=SCOPE.digest(),
    benchmark_build=MEASURED,
    benchmark_settings_sha256="f" * 64,
    artifacts=Artifacts(run=uuid4(), sha256={"sample.json": "a" * 64}),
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
    common = build_identity(bench=False)
    initial = build_identity(bench=True)
    monkeypatch.setenv("CARGO_PROFILE_BENCH_LTO", "test-only-setting")
    assert build_identity(bench=False) == common
    altered = build_identity(bench=True)
    assert altered != initial
    monkeypatch.setenv("RUSTFLAGS", "test-only-flags")
    assert build_identity(bench=True) != altered
    assert build_identity(bench=False) != common


def test_artifact_integrity(tmp_path: Path) -> None:
    run = uuid4()
    path = tmp_path / str(run) / "sample.json"
    path.parent.mkdir()
    path.write_text("original")
    artifacts = Artifacts(run=run, sha256={"sample.json": digest(path)})
    saved = Artifacts.model_validate_json(artifacts.model_dump_json())
    saved.verify(tmp_path)
    path.write_text("changed")
    with pytest.raises(ValueError, match="Invalid artifact"):
        saved.verify(tmp_path)
    path.unlink()
    with pytest.raises(FileNotFoundError):
        saved.verify(tmp_path)


def test_build_compatibility() -> None:
    SAMPLE.validate_evidence(SCOPE)
    for build in (
        None,
        VERIFIED,
        MEASURED.model_copy(update={"component_features": ("different",)}),
        MEASURED.model_copy(update={"component_profile": {"opt_level": "1"}}),
        MEASURED.model_copy(update={"common_settings_sha256": "1" * 64}),
    ):
        with pytest.raises(ValueError, match="build"):
            SAMPLE.model_copy(update={"benchmark_build": build}).validate_evidence(SCOPE)
    with pytest.raises(ValueError, match="artifacts"):
        SAMPLE.model_copy(update={"artifacts": None}).validate_evidence(SCOPE)
    old = Scope.model_validate(SCOPE.model_dump(exclude={"verification_build"}))
    with pytest.raises(ValueError, match="build"):
        SAMPLE.validate_evidence(old)


def test_profile_types_cannot_cross_builds() -> None:
    verified = VERIFIED.model_copy(update={"component_profile": {"debug_assertions": False}})
    scope = SCOPE.model_copy(update={"verification_build": verified})
    measured = MEASURED.model_copy(update={"component_profile": {"debug_assertions": 0}})
    sample = SAMPLE.model_copy(update={"scope_sha256": scope.digest(), "benchmark_build": measured})
    with pytest.raises(ValueError, match="build"):
        sample.validate_evidence(scope)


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
            other = await record(connection, changed, Outcome.PASSED, "another case")
            with pytest.raises(ValueError, match="scope"):
                await attach(connection, other, changed, SAMPLE)
        with pytest.raises(LookupError):
            await attach(connection, uuid4(), SCOPE, SAMPLE)

        a = await attach(connection, first, SCOPE, SAMPLE)
        repeat = SAMPLE.model_copy(
            update={"artifacts": Artifacts(run=uuid4(), sha256={"sample.json": "2" * 64})}
        )
        b = await attach(connection, second, SCOPE, repeat)
        rebuilt = SAMPLE.model_copy(
            update={"benchmark_build": MEASURED.model_copy(update={"executable_sha256": "3" * 64})}
        )
        d = await attach(connection, second, SCOPE, rebuilt)
        with pytest.raises(ValueError, match="Non-equivalent"):
            await comparable(connection, a, d)
        c = await attach(connection, second, SCOPE, SAMPLE.model_copy(update={"workload": "other"}))
        assert await comparable(connection, a, b) == (SAMPLE, repeat)
        duplicate = await attach(connection, second, SCOPE, SAMPLE)
        assert duplicate != a
        for same in (a, duplicate):
            with pytest.raises(ValueError, match="independent"):
                await comparable(connection, a, same)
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
