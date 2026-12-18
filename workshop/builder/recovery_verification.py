"""Check two current release assessments before running or looking up recovery cases."""

from pathlib import Path

from workshop.builder.artifact import Artifact, build
from workshop.builder.plan import Plan
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.observations import Coverage
from workshop.conformance.recovery_cases import Case, Result, Session, select
from workshop.conformance.sources import LoadedSource
from workshop.registry.store import Connection

SOURCE = LoadedSource(__file__)


async def verify(
    direct: Plan,
    prefix: Plan,
    session: Session,
    *,
    reuse: bool,
    cases: tuple[str, ...] | None = None,
    queued: bool = False,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Result, ...]:
    return await _check(
        direct,
        prefix,
        session,
        reuse=reuse,
        cases=cases,
        queued=queued,
        store=store,
        db=db,
        catalog=catalog,
    )


async def complete(
    direct: Plan,
    prefix: Plan,
    session: Session,
    *,
    queued: bool = False,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Coverage[Case]:
    return Coverage(
        await _check(
            direct,
            prefix,
            session,
            reuse=False,
            fill=True,
            queued=queued,
            store=store,
            db=db,
            catalog=catalog,
        )
    )


async def _check(
    direct: Plan,
    prefix: Plan,
    session: Session,
    *,
    reuse: bool,
    fill: bool = False,
    cases: tuple[str, ...] | None = None,
    queued: bool = False,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Result, ...]:
    if not __debug__:
        raise RuntimeError("Recovery verification requires assertions")
    if type(reuse) is not bool:
        raise ValueError("Expected an explicit reuse choice")
    names = select(direct, prefix, cases, queued=queued)

    async def release(plan: Plan) -> Artifact:
        return await build(plan, profile="release", store=store, db=db, catalog=catalog)

    a, b = await release(direct), await release(prefix)

    async def recheck() -> None:
        for plan, original in ((direct, a), (prefix, b)):
            current = await release(plan)
            if (
                not current.reused
                or current.assessment != original.assessment
                or current.executable != original.executable
            ):
                raise ValueError("Recovery verification inputs changed")

    return await session.evaluate(
        a, b, names, SOURCE, reuse=reuse, fill=fill, queued=queued, recheck=recheck
    )
