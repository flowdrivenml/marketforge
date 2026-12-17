"""Resolve a caller-authorized set of reconstructed depth store alternatives."""

from pathlib import Path
from typing import Literal, Self

from pydantic import ConfigDict, Field, model_validator

from workshop.builder.artifact import Artifact, build
from workshop.builder.compile import Profile
from workshop.builder.depth import Depth, DepthPair
from workshop.builder.depth import Store as Store
from workshop.builder.plan import Plan, resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import Record
from workshop.registry.store import Connection


class StorePair(Record):
    """One indivisible permission in ordinary, RPI order."""

    model_config = ConfigDict(revalidate_instances="always")
    ordinary: Store
    rpi: Store

    def apply(self, base: Depth | DepthPair) -> DepthPair:
        if not isinstance(base, DepthPair):
            raise ValueError("Ordered stores require a depth pair")
        return DepthPair(
            ordinary=self.ordinary.single(base.ordinary),
            rpi_store=self.rpi,
            limits=base.limits,
            reconnect=base.reconnect,
        )


class PairRequest(Record):
    """Only listed ordered pairs may be chosen."""

    model_config = ConfigDict(revalidate_instances="always")
    base: DepthPair
    options: tuple[StorePair, ...] = Field(min_length=1)
    preference: tuple[StorePair, ...] = ()

    @model_validator(mode="after")
    def consistent(self) -> Self:
        _validate(self)
        return self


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
        _validate(self)
        return self


def _validate(request: BookRequest | PairRequest) -> None:
    if len(set(request.options)) != len(request.options):
        raise ValueError("Duplicate store")
    if len(set(request.preference)) != len(request.preference) or not set(
        request.preference
    ) <= set(request.options):
        raise ValueError("Preferences must be distinct permitted stores")
    for option in request.options:
        option.apply(request.base)


class Alternative(Record):
    option: Store | StorePair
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
    request: BookRequest | PairRequest
    alternatives: tuple[Alternative, ...]
    selected: Store | StorePair | None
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
    request: BookRequest | PairRequest,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    imported: str | None = None,
) -> Decision:
    request = (
        PairRequest.model_validate(request, strict=True)
        if isinstance(request, PairRequest)
        else BookRequest.model_validate(request, strict=True)
    )
    ordered = tuple(sorted(request.options, key=lambda o: canonical(o.model_dump())))
    request = request.model_copy(update={"options": ordered})
    alternatives: list[Alternative] = []
    eligible: list[Store | StorePair] = []
    findings: dict[str, str] = {}
    for option in ordered:
        # A discovery failure invalidates the comparison. Only a completed
        # resolution can say the requirements of this option were not met.
        spec = option.apply(request.base)
        plan = await resolve(spec, db=db, catalog=catalog)
        if plan.specification != spec:
            raise ValueError("Unexpected depth specification during discovery")
        if alternatives and plan.inputs != alternatives[0].plan.inputs:
            raise ValueError("Depth inputs changed across alternatives")
        for node in plan.nodes.values():
            report = canonical(node.model_dump(mode="json"))
            if findings.setdefault(node.identity, report) != report:
                raise ValueError("Conflicting depth evidence across alternatives")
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
