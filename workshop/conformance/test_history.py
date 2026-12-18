"""Checked publication and append-only B09 composition history controls."""

import asyncio
from collections.abc import AsyncGenerator
from contextlib import asynccontextmanager
from dataclasses import replace
from threading import Event
from typing import cast
from unittest.mock import patch
from uuid import UUID, uuid4, uuid5

import pytest
from pydantic import JsonValue

from forge.shared.database.testing import testing_connection as guarded_connection
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.builder import recovery_verification
from workshop.builder.artifact import Artifact
from workshop.builder.plan import resolve
from workshop.conformance import (
    evidence,
    history,
    hybrid_cases,
    paired_cases,
    recovery_cases,
    recovery_peer,
    trade_cases,
    trio_cases,
)
from workshop.conformance.evidence import Outcome
from workshop.conformance.history import Case, Detail, read_attempt
from workshop.conformance.observations import Ledger, Observation, Subject
from workshop.conformance.test_retirement import Gate, unchanged
from workshop.registry.catalog import digest
from workshop.registry.store import Connection


class Cursor:
    def __init__(self, row: tuple[str, str, str] | None = None) -> None:
        self.row = row

    async def fetchone(self) -> tuple[str, str, str] | None:
        return self.row


class Store:
    """Transaction double at the connection boundary, below the B09 adapter."""

    def __init__(self) -> None:
        self.rows: dict[UUID, tuple[str, str, str]] = {}
        self.fail_at: int | None = None
        self.cancel = False
        self.lose_ack = False

    @property
    def connection(self) -> Connection:
        return cast(Connection, cast(object, self))

    @asynccontextmanager
    async def transaction(self) -> AsyncGenerator[None]:
        before = self.rows.copy()
        try:
            yield
            if self.cancel:
                raise asyncio.CancelledError
        except BaseException:
            self.rows = before
            raise

        if self.lose_ack:
            self.lose_ack = False
            raise OSError("lost commit acknowledgement")

    async def execute(self, query: str, params: tuple[UUID, str, str, str] | tuple[UUID]) -> Cursor:
        if len(params) == 4:
            assert query.startswith("INSERT INTO workshop_conformance.results")
            if self.fail_at == len(self.rows):
                raise OSError("injected insert failure")
            key, scope, outcome, detail = params
            assert "ON CONFLICT (id) DO NOTHING" in query
            self.rows.setdefault(key, (scope, outcome, detail))
            return Cursor()
        assert query.startswith("SELECT scope::text, outcome, detail")
        return Cursor(self.rows.get(params[0]))


PAIR = Subject("pair", "assessment", "recipe", "binary")
FIRST = replace(PAIR, selection="single-0")
SECOND = replace(PAIR, selection="single-1")
SUCCESS = paired_cases.Case(
    "rpi-first",
    None,
    PAIR,
    (FIRST, SECOND),
    "release",
    "driver",
    "oracle",
    "framing",
    "environment",
)
FAIL = replace(SUCCESS, name="gap", expected=(1, "Gap"), controls=())
TRADE = trade_cases.Case(
    hybrid_cases.TEST,
    "Closed",
    "broken pipe",
    FIRST,
    "release",
    ((0, 2), (1,)),
    "json",
    "decimal3",
    10000,
    None,
    "driver",
    "harness",
    "environment",
)
TRIO = replace(
    TRADE, test=trio_cases.TEST, groups=((0,), (1,), (2,)), name="Stalled", expected="backpressure"
)
CASES: tuple[Case, ...] = (
    SUCCESS,
    FAIL,
    TRADE,
    TRIO,
    *(
        recovery_cases.Case(name, recovery_peer.script(name), FIRST, SECOND, "harness", "env")
        for name in ("early", "fresh", "reset")
    ),
)


class Session(Ledger[Case]):
    check = Ledger[Case]._check

    async def issue(
        self, cases: tuple[Case, ...], outcome: Outcome, *, reuse: bool = False
    ) -> tuple[Observation[Case], ...]:
        return await self.check(
            lambda: cases,
            lambda case, _: Observation(case, outcome, "checked", 123),
            reuse=reuse,
            recheck=unchanged,
        )


@pytest.mark.asyncio
async def test_exact_case_shapes() -> None:
    store, session = Store(), Session(recording=True)
    observed = await session.issue(CASES, Outcome.PASSED)
    receipts = await session.archive_next(store.connection)
    assert tuple([await read_attempt(store.connection, r) for r in receipts]) == observed
    rows = [await evidence.read_result(store.connection, r.id) for r in receipts]
    details = [Detail.model_validate_json(row[2]) for row in rows]
    assert [d.position for d in details] == list(range(len(CASES)))
    assert len({d.batch for d in details}) == 1
    assert all(row[0].verification_build is None for row in rows)
    first, second, *_ = receipts
    with pytest.raises(ValueError, match="receipt"):
        await read_attempt(store.connection, replace(first, id=second.id))
    with pytest.raises(LookupError):
        await read_attempt(store.connection, replace(first, id=uuid4()))
    scope, outcome, detail = rows[0]
    controls = scope.configuration["controls"]
    assert isinstance(controls, list)
    changes: tuple[dict[str, JsonValue], ...] = (
        {"controls": []},
        {"controls": list(reversed(controls))},
        {"extra": True},
        {"name": 1.0},
    )
    for config in changes:
        altered = scope.model_copy(update={"configuration": scope.configuration | config})
        store.rows[first.id] = (altered.canonical(), outcome.value, detail)
        with pytest.raises(ValueError, match="receipt"):
            await read_attempt(store.connection, first)


@pytest.mark.asyncio
async def test_strict_scope_and_outcome_before_commit() -> None:
    store = Store()
    for case, outcome in (
        (replace(TRADE, ack_ms=True), Outcome.PASSED),
        (TRADE, Outcome.NOT_VERIFIED),
    ):
        session = Session(recording=True)
        await session.issue((case,), outcome)
        with pytest.raises(ValueError):
            await session.archive_next(store.connection)
        assert not store.rows


@pytest.mark.asyncio
async def test_attempts_independent_of_verdict() -> None:
    store, session = Store(), Session(recording=True)
    case = (SUCCESS,)
    for actual in (Outcome.FAILED, Outcome.PASSED, Outcome.EXECUTION_ERROR, Outcome.PASSED):
        (reported,) = await session.issue(case, actual)
        assert reported.outcome == Outcome.FAILED
        (receipt,) = await session.archive_next(store.connection)
        assert (await read_attempt(store.connection, receipt)).outcome == actual
        await session.issue(case, actual, reuse=True)
        assert await session.archive_next(store.connection) == ()
    assert len(store.rows) == 4
    other = Session(recording=True)
    assert (await other.issue(case, Outcome.PASSED, reuse=True))[0].outcome == Outcome.NOT_VERIFIED
    assert await other.archive_next(store.connection) == ()
    await other.issue(case, Outcome.EXECUTION_ERROR)
    await other.issue(case, Outcome.EXECUTION_ERROR, reuse=True)
    await other.issue(case, Outcome.PASSED)
    failed, retried, warm = await asyncio.gather(
        *(other.archive_next(store.connection) for _ in range(3))
    )
    assert (await read_attempt(store.connection, failed[0])).outcome == Outcome.EXECUTION_ERROR
    assert (await read_attempt(store.connection, retried[0])).outcome == Outcome.PASSED
    assert not warm and len(store.rows) == 6
    with pytest.raises(ValueError, match="recording"):
        await Session().archive_next(store.connection)


@pytest.mark.asyncio
async def test_uncertain_commit() -> None:
    store, session = Store(), Session(recording=True)
    observed = await session.issue(CASES[:2], Outcome.PASSED)
    store.lose_ack = True
    with pytest.raises(OSError, match="lost commit"):
        await session.archive_next(store.connection)
    original = store.rows.copy()
    first, second = original
    scope, _, detail = original[second]
    del store.rows[first]
    store.rows[second] = (scope, Outcome.FAILED.value, detail)
    with pytest.raises(ValueError, match="receipt"):
        await session.archive_next(store.connection)
    assert list(store.rows) == [second]
    store.rows = original.copy()
    receipts, empty = await asyncio.gather(
        session.archive_next(store.connection), session.archive_next(store.connection)
    )
    assert not empty and store.rows == original
    assert [r.id for r in receipts] == [first, second]
    assert tuple([await read_attempt(store.connection, r) for r in receipts]) == observed
    await session.issue(CASES[:2], Outcome.PASSED)
    assert set(receipts).isdisjoint(await session.archive_next(store.connection))
    assert len(store.rows) == 4


@pytest.mark.asyncio
async def test_atomic_storage_and_retirement() -> None:
    store, session = Store(), Session(recording=True)
    cases = CASES[:2]
    await session.issue(cases, Outcome.PASSED)
    store.fail_at = 1
    with pytest.raises(OSError, match="injected"):
        await session.archive_next(store.connection)
    assert not store.rows
    store.fail_at = None
    store.cancel = True
    with pytest.raises(asyncio.CancelledError):
        await session.archive_next(store.connection)
    assert not store.rows
    assert all(i.reused for i in await session.issue(cases, Outcome.PASSED, reuse=True))
    store.cancel = False
    assert len(await session.archive_next(store.connection)) == len(cases)
    gate = Gate()

    def late(case: Case, _: Event) -> Observation[Case]:
        gate.hold()
        return Observation(case, Outcome.PASSED, "late", 2)

    await gate.cancel(
        asyncio.create_task(
            session.check(
                lambda: cases,
                late,
                reuse=False,
                recheck=unchanged,
            )
        )
    )
    assert await session.archive_next(store.connection) == ()

    async def drift() -> None:
        raise ValueError("drift")

    with pytest.raises(ValueError, match="drift"):
        await session.check(
            lambda: cases,
            lambda case, _: Observation(case, Outcome.PASSED, "drift", 3),
            reuse=False,
            recheck=drift,
        )
    assert await session.archive_next(store.connection) == ()


@pytest.mark.asyncio
async def test_bybit_fill() -> None:
    store, session = Store(), recovery_cases.Session(recording=True)
    plans = (
        await resolve(recovery_cases.bybit_fixture("direct")),
        await resolve(recovery_cases.bybit_fixture("prefix")),
    )
    with patch.object(recovery_peer, "run", wraps=recovery_peer.run) as peer:
        ran = await recovery_verification.verify(
            *plans, session, cases=("reset", "stale_reset"), reuse=False
        )
        receipts = await session.archive_next(store.connection)
        assert (
            len(receipts) == 2
            and tuple([await read_attempt(store.connection, r) for r in receipts]) == ran
        )
        gate = Gate()

        def hold(item: Artifact, name: str) -> tuple[str, ...]:
            result = peer(item, name)
            gate.hold()
            return result

        with patch.object(recovery_peer, "run", side_effect=hold):
            task = asyncio.create_task(recovery_verification.complete(*plans, session))
            try:
                assert await asyncio.to_thread(gate.started.wait, 30)
                task.cancel()
                await asyncio.sleep(0)
                assert not task.done()
            finally:
                gate.release.set()
            with pytest.raises(asyncio.CancelledError):
                await task
        assert gate.retired.is_set()
        assert await session.archive_next(store.connection) == ()
        lookup = await recovery_verification.verify(*plans, session, reuse=True)
        assert lookup[-1].outcome == Outcome.NOT_VERIFIED
        coverage = await recovery_verification.complete(*plans, session)
        assert coverage.complete and coverage.passed == coverage.required == 3
        (last,) = await session.archive_next(store.connection)
        assert await read_attempt(store.connection, last) == coverage.results[-1]
        assert coverage.results[-1].scope.name == "mismatched_delta"
        await recovery_verification.complete(*plans, session)
        await recovery_verification.verify(*plans, session, reuse=True)
        assert peer.call_count == 7 and await session.archive_next(store.connection) == ()


@pytest.mark.database
@pytest.mark.asyncio
async def test_guarded_archive_rollback() -> None:
    session = Session(recording=True)
    expected = await session.issue(CASES[:2], Outcome.PASSED)
    async with guarded_connection(guarded_dsn()) as connection:
        cursor = await connection.execute(
            "SELECT to_regclass('workshop_conformance.results') IS NOT NULL"
        )
        if await cursor.fetchone() != (True,):
            pytest.skip("B09 Conformance results migration unavailable")
        async with connection.transaction(force_rollback=True):
            receipts = await session.archive_next(connection)
            assert tuple([await read_attempt(connection, r) for r in receipts]) == expected
        for receipt in receipts:
            with pytest.raises(LookupError):
                await read_attempt(connection, receipt)


@pytest.mark.asyncio
async def test_delivery_key_and_legacy_receipt() -> None:
    store, session = Store(), Session(recording=True)
    (attempt,) = await session.issue((TRADE,), Outcome.PASSED)
    (original,) = await session.archive_next(store.connection)
    scope, outcome, detail = await evidence.read_result(store.connection, original.id)
    batch = Detail.model_validate_json(detail).batch

    def copy_row(key: UUID) -> history.Receipt:
        store.rows[key] = store.rows[original.id]
        return history.Receipt(key, digest([str(key), scope.canonical(), outcome.value, detail]))

    # Older independent result keys remain readable. A deterministic ID for
    # another delivery position must fail even with a matching row checksum.
    assert await read_attempt(store.connection, copy_row(uuid4())) == attempt
    with pytest.raises(ValueError, match="delivery identity"):
        await read_attempt(store.connection, copy_row(uuid5(batch, "1")))


@pytest.mark.asyncio
async def test_simultaneous_completion_records_once() -> None:
    store, session = Store(), Session(recording=True)
    entered, finish = asyncio.Event(), asyncio.Event()
    calls: list[Case] = []

    def observe(case: Case, _: Event) -> Observation[Case]:
        calls.append(case)
        return Observation(case, Outcome.PASSED, "checked", 123)

    async def hold() -> None:
        entered.set()
        await asyncio.wait_for(finish.wait(), 5)

    async def fill() -> tuple[Observation[Case], ...]:
        return await session.check(lambda: (TRADE,), observe, reuse=False, fill=True, recheck=hold)

    first = asyncio.create_task(fill())
    await asyncio.wait_for(entered.wait(), 5)
    second = asyncio.create_task(fill())
    await asyncio.sleep(0)
    finish.set()
    initial, concurrent = await asyncio.wait_for(asyncio.gather(first, second), 5)
    assert calls == [TRADE]
    assert not initial[0].reused and concurrent[0].reused
    assert len(await session.archive_next(store.connection)) == 1
    assert not await session.archive_next(store.connection)
