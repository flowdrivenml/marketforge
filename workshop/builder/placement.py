"""Constrain diagnostic I/O without moving book ownership off the session."""

from pathlib import Path
from typing import Self

from pydantic import ConfigDict, Field, StrictBool, StrictInt, model_validator

from workshop.builder import choice
from workshop.builder.artifact import Artifact, build
from workshop.builder.compatibility import Limits, output_cost
from workshop.builder.compile import Profile
from workshop.builder.depth import Depth, Placement
from workshop.builder.plan import Plan, resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import Record
from workshop.registry.store import Connection


class OutputLimits(Record):
    model_config = ConfigDict(revalidate_instances="always")
    nonwaiting: StrictBool = False
    max_threads: StrictInt | None = Field(default=None, ge=0)
    max_lines: StrictInt | None = Field(default=None, ge=0)


class OutputRequest(OutputLimits):
    options: tuple[Placement, ...] = Field(min_length=1)
    preference: tuple[Placement, ...] = ()

    @model_validator(mode="after")
    def consistent(self) -> Self:
        if len(set(self.options)) != len(self.options):
            raise ValueError("Duplicate placement")
        if len(set(self.preference)) != len(self.preference) or not set(self.preference) <= set(
            self.options
        ):
            raise ValueError("Preferences must be distinct permitted placements")
        return self


class Alternative(Record):
    placement: Placement
    threads: int
    lines: int
    rejected: tuple[str, ...]


def assess(
    request: OutputLimits,
    placement: Placement,
    limits: Limits | None = None,
    *,
    supports_writer: bool = True,
) -> Alternative:
    threads, lines = output_cost(queued=placement == "writer")
    reasons = list(limits.output_rejections(threads, lines)) if limits is not None else []
    if placement == "writer" and not supports_writer:
        reasons.append("writer unsupported for this store")
    if request.nonwaiting and placement == "inline":
        reasons.append("callback can wait on stdout")
    if request.max_threads is not None and threads > request.max_threads:
        reasons.append(f"request max_threads: {threads} exceeds {request.max_threads}")
    if request.max_lines is not None and lines > request.max_lines:
        reasons.append(f"request max_lines: {lines} exceeds {request.max_lines}")
    return Alternative(placement=placement, threads=threads, lines=lines, rejected=tuple(reasons))


class Decision(Record):
    book: choice.Decision
    request: OutputRequest
    alternatives: tuple[Alternative, ...]
    selected: Placement | None
    reason: str
    plan: Plan | None

    def snapshot(self) -> str:
        self.book.snapshot()
        if self.plan:
            self.plan.snapshot()
        return canonical(self.model_dump(mode="json"))


async def place(
    book: choice.Decision,
    request: OutputRequest,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    imported: str | None = None,
) -> Decision:
    request = OutputRequest.model_validate(request, strict=True)
    request = request.model_copy(update={"options": tuple(sorted(request.options))})
    fresh = await choice.choose(book.request, db=db, catalog=catalog, imported=book.snapshot())
    base = fresh.plan
    if (
        base is None
        or not isinstance(base.specification, Depth)
        or not base.specification.writer_fixture
        or base.specification.placement != "inline"
    ):
        raise ValueError("Expected an ordinary single prefix book decision with supported output")
    limits = base.specification.limits
    alternatives = tuple(
        assess(request, p, limits, supports_writer=base.specification.supports_writer)
        for p in request.options
    )
    eligible: list[Placement] = [a.placement for a in alternatives if not a.rejected]
    selected, reason = choice.select(eligible, request.preference)

    plan = base if selected == "inline" else None
    if selected == "writer":
        spec = base.specification.model_copy(update={"placement": selected})
        plan = await resolve(spec, db=db, catalog=catalog)
        if (
            canonical(plan.specification.model_dump(mode="json"))
            != canonical(spec.model_dump(mode="json"))
            or plan.status != "experimental"
            or plan.rejected
            or plan.inputs != base.inputs
            or canonical(plan.model_dump(mode="json", include={"nodes"}))
            != canonical(base.model_dump(mode="json", include={"nodes"}))
        ):
            raise ValueError("Book evidence changed during placement")
    decision = Decision(
        book=fresh,
        request=request,
        alternatives=alternatives,
        selected=selected,
        reason=reason,
        plan=plan,
    )
    if imported is not None and imported != decision.snapshot():
        raise ValueError("Stale output placement")
    return decision


async def construct(
    decision: Decision,
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Artifact:
    fresh = await place(
        decision.book, decision.request, db=db, catalog=catalog, imported=decision.snapshot()
    )
    if fresh.plan is None:
        raise ValueError(f"No selected placement: {fresh.reason}")
    return await build(fresh.plan, profile=profile, store=store, db=db, catalog=catalog)
