"""Resolve a caller-authorized set of reconstructed depth store alternatives."""

from pathlib import Path
from typing import Literal, Self

from pydantic import ConfigDict, Field, StrictInt, model_validator

from workshop.builder.artifact import Artifact, build
from workshop.builder.compile import Profile
from workshop.builder.depth import Depth, DepthPair
from workshop.builder.plan import Plan, resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import Record
from workshop.registry.store import Connection


class Store(Record):
    """An explicit permission, including the dense coordinate domain where applicable."""

    model_config = ConfigDict(revalidate_instances="always")
    storage: Literal["btree", "vec-linear", "vec-binary", "dense-linear", "dense-bitmap"]
    capacity: StrictInt = Field(gt=0)
    grid: tuple[StrictInt, StrictInt, StrictInt] | None = None

    def single(self, original: Depth) -> Depth:
        return Depth.model_validate(
            original.model_copy(
                update={
                    "storage": self.storage,
                    "capacity": self.capacity,
                    "grid": self.grid,
                }
            ),
            strict=True,
        )

    def apply(self, base: Depth | DepthPair) -> Depth | DepthPair:
        member = self.single(base.members[0])
        return (
            DepthPair(ordinary=member, limits=base.limits)
            if isinstance(base, DepthPair)
            else member
        )


class BookRequest(Record):
    """Base supplies all non-store settings. Only listed stores may be chosen."""

    model_config = ConfigDict(revalidate_instances="always")
    base: Depth | DepthPair
    options: tuple[Store, ...] = Field(min_length=1)
    preference: tuple[Store, ...] = ()

    @model_validator(mode="after")
    def consistent(self) -> Self:
        if self.base.members[0].storage == "none":
            raise ValueError("Expected a reconstructed book")
        if len(set(self.options)) != len(self.options):
            raise ValueError("Duplicate store")
        if len(set(self.preference)) != len(self.preference) or not set(self.preference) <= set(
            self.options
        ):
            raise ValueError("Preferences must be distinct permitted stores")
        for option in self.options:
            option.apply(self.base)
        return self


class Alternative(Record):
    option: Store
    plan: Plan


type Reason = Literal["unique", "preferred", "ambiguous", "incompatible"]


def select[T](eligible: list[T], preference: tuple[T, ...]) -> tuple[T | None, Reason]:
    if not eligible:
        return None, "incompatible"
    if len(eligible) == 1:
        return eligible[0], "unique"
    for option in preference:
        if option in eligible:
            return option, "preferred"
    return None, "ambiguous"


class Decision(Record):
    request: BookRequest
    alternatives: tuple[Alternative, ...]
    selected: Store | None
    reason: Reason

    @property
    def plan(self) -> Plan | None:
        return next((a.plan for a in self.alternatives if a.option == self.selected), None)

    def snapshot(self) -> str:
        # Validate even the losing candidates, including their mutable findings.
        for alternative in self.alternatives:
            alternative.plan.snapshot()
        return canonical(self.model_dump(mode="json"))


async def choose(
    request: BookRequest,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    imported: str | None = None,
) -> Decision:
    request = BookRequest.model_validate(request, strict=True)
    ordered = tuple(sorted(request.options, key=lambda o: canonical(o.model_dump())))
    request = request.model_copy(update={"options": ordered})
    alternatives: list[Alternative] = []
    eligible: list[Store] = []
    for option in ordered:
        # A discovery failure invalidates the comparison. Only a completed
        # resolution can say the requirements of this option were not met.
        plan = await resolve(option.apply(request.base), db=db, catalog=catalog)
        if alternatives and plan.inputs != alternatives[0].plan.inputs:
            raise ValueError("Depth inputs changed across alternatives")
        alternatives.append(Alternative(option=option, plan=plan))
        if plan.status == "experimental" and not plan.rejected:
            eligible.append(option)

    selected, reason = select(eligible, request.preference)
    decision = Decision(
        request=request,
        alternatives=tuple(alternatives),
        selected=selected,
        reason=reason,
    )
    if imported is not None and decision.snapshot() != imported:
        raise ValueError("Stale book decision")
    return decision


async def construct(
    decision: Decision,
    *,
    profile: Profile = "release",
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Artifact:
    fresh = await choose(decision.request, db=db, catalog=catalog, imported=decision.snapshot())
    plan = fresh.plan
    if plan is None:
        raise ValueError(f"No selected store: {fresh.reason}")
    return await build(plan, profile=profile, store=store, db=db, catalog=catalog)
