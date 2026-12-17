"""Verify one current shared trio plan, or look up exact observations without running peers."""

from pathlib import Path

from workshop.builder.compile import Profile
from workshop.builder.plan import Plan
from workshop.builder.trade_verification import check
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.observations import Coverage
from workshop.conformance.shared_trio_cases import SUITE, Case, Result, Session
from workshop.registry.store import Connection


async def verify(
    plan: Plan,
    session: Session,
    *,
    reuse: bool,
    profile: Profile = "release",
    cases: tuple[str, ...] | None = None,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Result, ...]:
    return await check(
        plan,
        session,
        SUITE,
        __file__,
        reuse=reuse,
        profile=profile,
        cases=cases,
        store=store,
        db=db,
        catalog=catalog,
    )


async def complete(
    plan: Plan,
    session: Session,
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Coverage[Case]:
    return Coverage(
        await check(
            plan,
            session,
            SUITE,
            __file__,
            reuse=False,
            fill=True,
            profile=profile,
            store=store,
            db=db,
            catalog=catalog,
        )
    )
