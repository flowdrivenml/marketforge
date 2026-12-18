"""Verify one current trade plan, or look up exact observations without running peers."""

from pathlib import Path

from workshop.builder.artifact import build
from workshop.builder.compile import Profile
from workshop.builder.plan import Plan, Trades
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.observations import validate_mode
from workshop.conformance.trade_cases import Result, Session, Suite
from workshop.conformance.trade_driver import driver_path
from workshop.conformance.workers import run_owned
from workshop.registry.store import Connection


async def check(
    plan: Plan,
    session: Session,
    suite: Suite,
    adapter: str,
    *,
    reuse: bool,
    fill: bool = False,
    profile: Profile = "release",
    cases: tuple[str, ...] | None = None,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Result, ...]:
    if not __debug__:
        raise RuntimeError("Trade verification requires assertions")
    validate_mode(reuse=reuse, fill=fill)
    if (fill and cases is not None) or profile not in ("release", "thin-lto"):
        raise ValueError("Expected a portable profile and full coverage for completion")
    spec = plan.specification
    if not isinstance(spec, Trades) or session.suite is not suite:
        raise ValueError(f"Expected a {suite.layout} trade plan and session")
    _, supported = suite.fixture(spec)
    names = supported if cases is None else cases
    if not names or len(set(names)) != len(names) or not set(names) <= set(supported):
        raise ValueError(f"Expected distinct supported {suite.layout} scenarios")
    a = await build(plan, profile=profile, store=store, db=db, catalog=catalog)
    driver = await run_owned(driver_path)

    async def recheck() -> None:
        current = await build(plan, profile=profile, store=store, db=db, catalog=catalog)
        if (
            not current.reused
            or current.assessment != a.assessment
            or current.executable != a.executable
            or await run_owned(driver_path) != driver
        ):
            raise ValueError("Trade verification inputs changed")

    return await session.evaluate(
        a, profile, names, driver, adapter, __file__, reuse=reuse, fill=fill, recheck=recheck
    )
