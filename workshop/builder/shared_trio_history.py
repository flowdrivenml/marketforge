"""Inspect supplied B09 attempts against current shared-trio case obligations."""

from dataclasses import dataclass
from pathlib import Path

from workshop.builder import shared_trio_verification
from workshop.builder.compile import Profile
from workshop.builder.plan import Plan
from workshop.conformance import history, shared_trio_cases
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.observations import Observation
from workshop.registry.store import Connection

MAX_RECEIPTS = 256


@dataclass(frozen=True)
class Attempt:
    receipt: history.Receipt
    observation: Observation[history.Case]


@dataclass(frozen=True)
class Obligation:
    case: shared_trio_cases.Case
    attempts: tuple[Attempt, ...]


@dataclass(frozen=True)
class Inspection:
    obligations: tuple[Obligation, ...]
    outside: tuple[history.Receipt, ...]


async def inspect(
    plan: Plan,
    connection: Connection,
    receipts: tuple[history.Receipt, ...],
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Inspection:
    """Compare exact cases in suite order, preserving receipt order within each case."""
    if (
        type(receipts) is not tuple
        or len(receipts) > MAX_RECEIPTS
        or len({r.id for r in receipts}) != len(receipts)
    ):
        raise ValueError(f"Expected at most {MAX_RECEIPTS} distinct receipts")

    async def current() -> tuple[shared_trio_cases.Case, ...]:
        lookup = await shared_trio_verification.verify(
            plan,
            shared_trio_cases.Session(),
            reuse=True,
            profile=profile,
            store=store,
            db=db,
            catalog=catalog,
        )
        return tuple(item.scope for item in lookup)

    cases = await current()
    matches: dict[shared_trio_cases.Case, list[Attempt]] = {case: [] for case in cases}
    outside: list[history.Receipt] = []
    for receipt in receipts:
        item = await history.read_attempt(connection, receipt)
        if isinstance(item.scope, shared_trio_cases.Case) and item.scope in matches:
            matches[item.scope].append(Attempt(receipt, item))
        else:
            outside.append(receipt)
    if await current() != cases:
        raise ValueError("Shared trio obligations changed during archive inspection")
    return Inspection(
        tuple(Obligation(case, tuple(matches[case])) for case in cases), tuple(outside)
    )
