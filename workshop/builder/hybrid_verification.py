"""Verify one current hybrid plan, or look up exact observations without running peers."""

import asyncio
from pathlib import Path

from workshop.builder.artifact import build
from workshop.builder.compile import Profile
from workshop.builder.plan import Plan, Trades
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.hybrid_cases import Result, Session, fixture
from workshop.conformance.trade_driver import driver_path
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
    if not __debug__:
        raise RuntimeError("Hybrid verification requires assertions")
    if type(reuse) is not bool or profile not in ("release", "thin-lto"):
        raise ValueError("Expected an explicit reuse choice and a portable profile")
    spec = plan.specification
    if not isinstance(spec, Trades):
        raise ValueError("Expected a hybrid trade plan")
    _, supported = fixture(spec)
    names = supported if cases is None else cases
    if not names or len(set(names)) != len(names) or not set(names) <= set(supported):
        raise ValueError("Expected distinct supported hybrid scenarios")
    a = await build(plan, profile=profile, store=store, db=db, catalog=catalog)
    driver = await asyncio.to_thread(driver_path)

    async def recheck() -> None:
        current = await build(plan, profile=profile, store=store, db=db, catalog=catalog)
        if (
            not current.reused
            or current.assessment != a.assessment
            or current.executable != a.executable
            or await asyncio.to_thread(driver_path) != driver
        ):
            raise ValueError("Hybrid verification inputs changed")

    return await session.evaluate(a, profile, names, driver, __file__, reuse=reuse, recheck=recheck)
