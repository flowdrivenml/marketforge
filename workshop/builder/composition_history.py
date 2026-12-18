"""Inspect supplied B09 attempts against current exact case obligations."""

from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from pathlib import Path

from workshop.builder import (
    hybrid_verification,
    okx_pair_verification,
    reconnect_verification,
    recovery_verification,
    shared_trio_verification,
    trio_verification,
    verification,
)
from workshop.builder.choice import Decision
from workshop.builder.compile import Profile
from workshop.builder.plan import Plan
from workshop.conformance import (
    history,
    hybrid_cases,
    okx_pair_cases,
    paired_cases,
    reconnect_cases,
    recovery_cases,
    shared_trio_cases,
    trade_cases,
    trio_cases,
)
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.observations import Observation
from workshop.registry.store import Connection

MAX_RECEIPTS = 256


@dataclass(frozen=True)
class Attempt:
    receipt: history.Receipt
    observation: Observation[history.Case]


@dataclass(frozen=True)
class Obligation[T: history.Case]:
    case: T
    attempts: tuple[Attempt, ...]


@dataclass(frozen=True)
class Inspection[T: history.Case]:
    obligations: tuple[Obligation[T], ...]
    outside: tuple[history.Receipt, ...]


async def _inspect[T: history.Case](
    lookup: Callable[[], Awaitable[tuple[Observation[T], ...]]],
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
) -> Inspection[T]:
    """Compare exact cases in suite order, preserving receipt order within each case."""
    if (
        type(receipts) is not tuple
        or len(receipts) > MAX_RECEIPTS
        or len({r.id for r in receipts}) != len(receipts)
    ):
        raise ValueError(f"Expected at most {MAX_RECEIPTS} distinct receipts")

    cases = tuple(item.scope for item in await lookup())
    matches: dict[history.Case, list[Attempt]] = {case: [] for case in cases}
    outside: list[history.Receipt] = []
    for receipt in receipts:
        item = await history.read_attempt(connection, receipt)
        if item.scope in matches:
            matches[item.scope].append(Attempt(receipt, item))
        else:
            outside.append(receipt)
    if tuple(item.scope for item in await lookup()) != cases:
        raise ValueError("Verification obligations changed during archive inspection")
    return Inspection(
        tuple(Obligation(case, tuple(matches[case])) for case in cases), tuple(outside)
    )


async def inspect_shared_trio(
    plan: Plan,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection[trade_cases.Case]:
    return await _inspect(
        lambda: shared_trio_verification.verify(
            plan,
            shared_trio_cases.Session(),
            reuse=True,
            profile=profile,
            store=store,
            db=db,
            catalog=catalog,
        ),
        connection,
        receipts,
    )


async def inspect_okx_pair(
    plan: Plan,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection[trade_cases.Case]:
    return await _inspect(
        lambda: okx_pair_verification.verify(
            plan,
            okx_pair_cases.Session(),
            reuse=True,
            profile=profile,
            store=store,
            db=db,
            catalog=catalog,
        ),
        connection,
        receipts,
    )


async def inspect_hybrid(
    plan: Plan,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection[trade_cases.Case]:
    return await _inspect(
        lambda: hybrid_verification.verify(
            plan,
            hybrid_cases.Session(),
            reuse=True,
            profile=profile,
            store=store,
            db=db,
            catalog=catalog,
        ),
        connection,
        receipts,
    )


async def inspect_trio(
    plan: Plan,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection[trade_cases.Case]:
    return await _inspect(
        lambda: trio_verification.verify(
            plan,
            trio_cases.Session(),
            reuse=True,
            profile=profile,
            store=store,
            db=db,
            catalog=catalog,
        ),
        connection,
        receipts,
    )


async def inspect_paired(
    decision: Decision,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection[paired_cases.Case]:
    return await _inspect(
        lambda: verification.verify(
            decision,
            paired_cases.Session(),
            reuse=True,
            profile=profile,
            store=store,
            db=db,
            catalog=catalog,
        ),
        connection,
        receipts,
    )


async def inspect_recovery(
    direct: Plan,
    prefix: Plan,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    queued: bool = False,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection[recovery_cases.Case]:
    return await _inspect(
        lambda: recovery_verification.verify(
            direct,
            prefix,
            recovery_cases.Session(),
            reuse=True,
            queued=queued,
            store=store,
            db=db,
            catalog=catalog,
        ),
        connection,
        receipts,
    )


async def inspect_reconnect(
    plan: Plan,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection[reconnect_cases.Case]:
    return await _inspect(
        lambda: reconnect_verification.verify(
            plan,
            reconnect_cases.Session(),
            reuse=True,
            store=store,
            db=db,
            catalog=catalog,
        ),
        connection,
        receipts,
    )
