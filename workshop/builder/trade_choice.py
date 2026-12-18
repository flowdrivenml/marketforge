"""Resolve only explicitly authorized spot connection layouts."""

from pathlib import Path
from typing import Literal, Self

from pydantic import ConfigDict, Field, StrictInt, field_validator, model_validator

from workshop.builder.artifact import Artifact, build
from workshop.builder.compile import Profile
from workshop.builder.plan import Hybrid, Layout, Plan, Trades, mixed_endpoints, resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import Record, digest
from workshop.registry.store import Connection

type PositionPairs = tuple[tuple[StrictInt, StrictInt], ...]


class TradeRequest(Record):
    """Base fixes all settings except allocation. Positions refer to logical subscriptions."""

    model_config = ConfigDict(revalidate_instances="always")
    base: Trades
    options: tuple[Layout, ...] = Field(min_length=1)
    max_request_bytes: StrictInt | None = Field(default=None, ge=0, exclude_if=lambda v: v is None)
    require_isolated: tuple[StrictInt, ...] = ()
    same_owner: PositionPairs = Field(default=(), exclude_if=lambda pairs: not pairs)
    different_owner: PositionPairs = Field(default=(), exclude_if=lambda pairs: not pairs)
    preference: tuple[Layout, ...] = ()

    @field_validator("same_owner", "different_owner")
    @classmethod
    def normalize_pairs(cls, pairs: PositionPairs) -> PositionPairs:
        ordered = tuple(sorted((min(a, b), max(a, b)) for a, b in pairs))
        if len(set(ordered)) != len(ordered):
            raise ValueError("Duplicate owner relation")
        return ordered

    @model_validator(mode="after")
    def consistent(self) -> Self:
        subs = self.base.subscriptions
        if (
            (self.base.feed != "bitget" and not self.base.okx_pair)
            or self.base.market != "spot"
            or len(subs) not in (2, 3)
            or any(s.native != "base" for s in subs)
        ):
            raise ValueError(
                "Expected two or three Bitget spot base subscriptions or two OKX spot JSON trades"
            )
        if len(set(self.options)) != len(self.options):
            raise ValueError("Duplicate trade layout")
        if len(set(self.preference)) != len(self.preference) or not set(self.preference) <= set(
            self.options
        ):
            raise ValueError("Preferences must be distinct permitted layouts")
        positions = self.require_isolated
        if len(set(positions)) != len(positions) or any(not 0 <= i < len(subs) for i in positions):
            raise ValueError("Expected distinct logical subscription positions")
        if any(not 0 <= a < b < len(subs) for a, b in (*self.same_owner, *self.different_owner)):
            raise ValueError("Owner relations require two distinct logical subscription positions")
        if set(self.same_owner).intersection(self.different_owner):
            raise ValueError("Conflicting owner relations")
        for layout in self.options:
            if (isinstance(layout, Hybrid) or layout in ("dedicated_trio", "shared_trio")) != (
                len(subs) == 3
            ):
                raise ValueError("Layout incompatible with subscription count")
        return self


class Owner(Record):
    """One allowance across all positions on this socket, with a local acknowledgment clock."""

    positions: tuple[int, ...]
    frame_limit: int | None
    ack_ms: int


class Alternative(Record):
    option: Layout
    plan: Plan
    owners: tuple[Owner, ...]
    isolated: tuple[int, ...]
    rejected: tuple[str, ...]

    @property
    def sockets(self) -> int:
        return self.plan.compatibility.sockets


class EndpointConflict(Record):
    """Two individually prepared native subscriptions cannot share a socket."""

    endpoints: tuple[str, str]
    preparation: str


class Decision(Record):
    request: TradeRequest
    alternatives: tuple[Alternative, ...]
    selected: Layout | None
    reason: Literal["unique", "preferred", "ambiguous", "incompatible"]
    shared_refusal: EndpointConflict | None = Field(default=None, exclude_if=lambda v: v is None)

    @property
    def plan(self) -> Plan | None:
        return next((a.plan for a in self.alternatives if a.option == self.selected), None)

    def snapshot(self) -> str:
        for alternative in self.alternatives:
            alternative.plan.snapshot()
        return canonical(self.model_dump(mode="json"))


def _payload_refusals(plan: Plan, spec: Trades, ceiling: int | None) -> tuple[str, ...]:
    if ceiling is None:
        return ()
    reasons: list[str] = []
    report = plan.compatibility
    for owner in range(len(spec.groups)):
        role = spec.connection_role(owner, "requests")
        node = report.occurrences[role].node
        if node is None:
            raise ValueError(f"{role}: expected subscription request binding")
        payloads = node.candidate.binding.configuration.get("requests_at_epoch")
        if not isinstance(payloads, list) or not payloads:
            raise ValueError(f"{role}: expected native subscribe payloads")
        largest = 0
        for payload in payloads:
            if not isinstance(payload, str) or not payload:
                raise ValueError(f"{role}: expected a native subscribe text payload")
            largest = max(largest, len(payload.encode("utf-8")))
        if largest > ceiling:
            reasons.append(f"owner {owner}: subscribe payload {largest} bytes exceeds {ceiling}")
    return tuple(reasons)


async def choose(
    request: TradeRequest,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    imported: str | None = None,
) -> Decision:
    request = TradeRequest.model_validate(request, strict=True)
    ordered = tuple(
        sorted(request.options, key=lambda o: str(o.isolated) if isinstance(o, Hybrid) else o)
    )
    positions = tuple(sorted(request.require_isolated))
    request = request.model_copy(update={"options": ordered, "require_isolated": positions})
    alternatives: list[Alternative] = []
    eligible: list[Layout] = []
    evidence: dict[str, str] = {}
    shared_refusal = None
    prepared = None
    if request.base.second_feed is not None and "one_connection" in ordered:
        # A mixed group has no C04 plan. Keep the two native endpoint bindings
        # as the witness even when dedicated construction was not permitted.
        prepared = await resolve(request.base, db=db, catalog=catalog)
        if prepared.specification != request.base:
            raise ValueError("Unexpected mixed trade specification during discovery")
        shared_refusal = EndpointConflict(
            endpoints=mixed_endpoints(prepared.nodes), preparation=digest(prepared.snapshot())
        )
    for option in ordered:
        if option == "one_connection" and shared_refusal is not None:
            continue
        spec = Trades.model_validate(
            request.base.model_copy(update={"allocation": option}), strict=True
        )
        plan = prepared if prepared is not None else await resolve(spec, db=db, catalog=catalog)
        if plan.specification != spec:
            raise ValueError("Unexpected trade specification during discovery")
        if alternatives and plan.inputs != alternatives[0].plan.inputs:
            raise ValueError("Trade inputs changed across alternatives")
        # A binding identity alone does not cover capabilities or evidence.
        for node in plan.nodes.values():
            report = canonical(node.model_dump(mode="json"))
            if evidence.setdefault(node.identity, report) != report:
                raise ValueError("Conflicting trade evidence across alternatives")
        owners = tuple(
            Owner(positions=group, frame_limit=spec.frame_limit, ack_ms=spec.ack_ms)
            for group in spec.groups
        )
        isolated = tuple(group[0] for group in spec.groups if len(group) == 1)
        owner_index = {i: owner for owner, group in enumerate(spec.groups) for i in group}
        rejected = (
            plan.rejected
            + tuple(
                f"subscriptions {a}, {b}: require the same owner"
                for a, b in request.same_owner
                if owner_index[a] != owner_index[b]
            )
            + tuple(
                f"subscriptions {a}, {b}: require different owners"
                for a, b in request.different_owner
                if owner_index[a] == owner_index[b]
            )
            + _payload_refusals(plan, spec, request.max_request_bytes)
            + tuple(
                f"subscription {i}: requires an isolated socket"
                for i in positions
                if i not in isolated
            )
        )
        alternatives.append(
            Alternative(
                option=option, plan=plan, owners=owners, isolated=isolated, rejected=rejected
            )
        )
        if plan.status == "experimental" and not rejected:
            eligible.append(option)

    selected: Layout | None = next((o for o in request.preference if o in eligible), None)
    if not eligible:
        reason = "incompatible"
    elif len(eligible) == 1:
        selected, reason = eligible[0], "unique"
    elif selected is not None:
        reason = "preferred"
    else:
        reason = "ambiguous"
    decision = Decision(
        request=request,
        alternatives=tuple(alternatives),
        selected=selected,
        reason=reason,
        shared_refusal=shared_refusal,
    )
    if imported is not None and decision.snapshot() != imported:
        raise ValueError("Stale trade decision")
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
        raise ValueError(f"No selected layout: {fresh.reason}")
    return await build(plan, profile=profile, store=store, db=db, catalog=catalog)
