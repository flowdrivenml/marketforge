"""Check two current release assessments before running or looking up recovery cases."""

from pathlib import Path

from workshop.builder.artifact import Artifact, build
from workshop.builder.plan import Plan
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.recovery_cases import Result, Session, select
from workshop.registry.store import Connection


async def verify(
    direct: Plan,
    prefix: Plan,
    session: Session,
    *,
    reuse: bool,
    cases: tuple[str, ...] | None = None,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> tuple[Result, ...]:
    if not __debug__:
        raise RuntimeError("Recovery verification requires assertions")
    if type(reuse) is not bool:
        raise ValueError("Expected an explicit reuse choice")
    names = select(direct, prefix, cases)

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

    return await session.evaluate(a, b, names, __file__, reuse=reuse, recheck=recheck)
