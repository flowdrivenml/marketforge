"""Request paired verification only for a freshly selected, supported fixture."""

from pathlib import Path

from workshop.builder.artifact import Artifact, build
from workshop.builder.choice import Decision, choose
from workshop.builder.compile import Profile
from workshop.builder.depth import DepthPair
from workshop.builder.plan import resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.observations import Coverage
from workshop.conformance.paired_cases import CASES, SUCCESS, Case, Result, Session
from workshop.conformance.paired_depth import paired
from workshop.conformance.sources import LoadedSource
from workshop.registry.store import Connection

SOURCE = LoadedSource(__file__)


async def verify(
    decision: Decision,
    session: Session,
    *,
    reuse: bool,
    profile: Profile = "release",
    store: Path | None = None,
    cases: tuple[str, ...] = CASES,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Result, ...]:
    return await _check(
        decision,
        session,
        profile=profile,
        reuse=reuse,
        cases=cases,
        store=store,
        db=db,
        catalog=catalog,
    )


async def complete(
    decision: Decision,
    session: Session,
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Coverage[Case]:
    return Coverage(
        await _check(
            decision,
            session,
            profile=profile,
            reuse=False,
            fill=True,
            store=store,
            db=db,
            catalog=catalog,
        )
    )


async def _check(
    decision: Decision,
    session: Session,
    *,
    reuse: bool,
    fill: bool = False,
    profile: Profile = "release",
    store: Path | None = None,
    cases: tuple[str, ...] = CASES,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Result, ...]:
    """Reassess and build through C06. Reuse mode never invokes a peer."""
    if not __debug__:
        raise RuntimeError("The paired oracle requires assertions")
    if type(reuse) is not bool:
        raise ValueError("Explicit run or reuse required")
    if profile not in ("release", "thin-lto"):
        raise ValueError("Expected a portable profile")
    if not cases or len(set(cases)) != len(cases) or not set(cases) <= set(CASES):
        raise ValueError("Expected distinct paired cases")
    snapshot = decision.snapshot()

    async def prepare() -> tuple[Artifact, ...]:
        fresh = await choose(decision.request, db=db, catalog=catalog, imported=snapshot)
        plan = fresh.plan
        if (
            plan is None
            or not isinstance(plan.specification, DepthPair)
            or plan.specification.reconnect is not None
            or plan.specification.rpi_store is not None
            or plan.specification.ordinary != paired("prefix").ordinary
        ):
            raise ValueError("Expected the selected OKX prefix pair")
        plans = [plan]
        if any(case in SUCCESS for case in cases):
            for member in plan.specification.members:
                plans.append(await resolve(member, db=db, catalog=catalog))
        return tuple(
            [await build(p, store=store, profile=profile, db=db, catalog=catalog) for p in plans]
        )

    artifacts = await prepare()

    async def recheck() -> None:
        current = await prepare()
        for prior, item in zip(artifacts, current, strict=True):
            if (
                not item.reused
                or item.assessment != prior.assessment
                or item.executable != prior.executable
            ):
                raise ValueError("Verification artifacts changed")

    return await session.evaluate(
        artifacts[0],
        artifacts[1:],
        profile,
        cases,
        SOURCE,
        reuse=reuse,
        fill=fill,
        recheck=recheck,
    )
