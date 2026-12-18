"""Check the current native-v2 paired release before running or looking up recovery cases."""

from pathlib import Path

from workshop.builder.artifact import Artifact, build
from workshop.builder.plan import Plan
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.observations import Coverage, Observation
from workshop.conformance.reconnect_cases import Case, Session, select_cases
from workshop.conformance.sources import LoadedSource
from workshop.registry.store import Connection

SOURCE = LoadedSource(__file__)


async def verify(
    plan: Plan,
    session: Session,
    *,
    reuse: bool,
    cases: tuple[str, ...] | None = None,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Observation[Case], ...]:
    return await _check(
        plan, session, reuse=reuse, cases=cases, store=store, db=db, catalog=catalog
    )


async def complete(
    plan: Plan,
    session: Session,
    *,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Coverage[Case]:
    return Coverage(
        await _check(plan, session, reuse=False, fill=True, store=store, db=db, catalog=catalog)
    )


async def _check(
    plan: Plan,
    session: Session,
    *,
    reuse: bool,
    fill: bool = False,
    cases: tuple[str, ...] | None = None,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Observation[Case], ...]:
    if not __debug__:
        raise RuntimeError("Recovery verification requires assertions")
    if type(reuse) is not bool:
        raise ValueError("Expected an explicit reuse choice")
    names = select_cases(plan, cases)

    async def release(plan: Plan) -> Artifact:
        return await build(plan, profile="release", store=store, db=db, catalog=catalog)

    original = await release(plan)

    async def recheck() -> None:
        current = await release(plan)
        if (
            not current.reused
            or current.assessment != original.assessment
            or current.executable != original.executable
        ):
            raise ValueError("Recovery verification inputs changed")

    return await session.evaluate(original, names, SOURCE, reuse=reuse, fill=fill, recheck=recheck)
