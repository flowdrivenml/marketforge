"""Choose an explicitly permitted store and output for one supported prefix book."""

from pathlib import Path
from typing import Literal, Self

from pydantic import ConfigDict, Field, model_validator

from workshop.builder import placement
from workshop.builder.artifact import Artifact, build
from workshop.builder.choice import Reason, Store, select
from workshop.builder.compile import Profile
from workshop.builder.depth import Depth, Placement
from workshop.builder.plan import Plan, resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import Record, digest
from workshop.registry.store import Connection

type Resource = Literal["book_slots", "writer_threads", "queue_lines"]


class Pair(Record):
    model_config = ConfigDict(revalidate_instances="always")
    store: Store
    placement: Placement


class JointRequest(placement.OutputLimits):
    """The base fixes non-store settings. Each dense grid guarantees range and alignment."""

    base: Depth
    options: tuple[Pair, ...] = Field(min_length=1)
    preference: tuple[Pair, ...] = ()

    objective: tuple[Resource, ...] = Field(default=(), exclude_if=lambda value: not value)

    @model_validator(mode="after")
    def consistent(self) -> Self:
        # Check the fixture independently of whether a writer is authorized.
        if self.base.placement != "inline" or not self.base.writer_fixture:
            raise ValueError("Expected a supported single prefix fixture")
        if len(set(self.options)) != len(self.options):
            raise ValueError("Duplicate store and placement pair")
        if len(set(self.preference)) != len(self.preference) or not set(self.preference) <= set(
            self.options
        ):
            raise ValueError("Preferences must be distinct permitted pairs")
        if len(set(self.objective)) != len(self.objective):
            raise ValueError("Objective dimensions must be distinct")
        for option in self.options:
            option.store.single(self.base)
        return self


class Alternative(Record):
    option: Pair
    output: placement.Alternative
    # For an unsupported writer only the ordinary store can supply evidence.
    evidence: Plan
    rejected: tuple[str, ...]


class Decision(Record):
    request: JointRequest
    alternatives: tuple[Alternative, ...]
    selected: Pair | None
    reason: Reason | Literal["objective"]
    _resolved_digest: str = ""

    def model_post_init(self, context: object) -> None:
        self._resolved_digest = digest(self.model_dump(mode="json"))

    @property
    def plan(self) -> Plan | None:
        return next(
            (a.evidence for a in self.alternatives if a.option == self.selected and not a.rejected),
            None,
        )

    def snapshot(self) -> str:
        data = self.model_dump(mode="json")
        if digest(data) != self._resolved_digest:
            raise ValueError("Joint decision modified after discovery")
        return canonical(data)


async def choose(
    request: JointRequest,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    imported: str | None = None,
) -> Decision:
    request = JointRequest.model_validate(request, strict=True)
    ordered = tuple(sorted(request.options, key=lambda o: canonical(o.model_dump())))
    request = request.model_copy(update={"options": ordered})
    alternatives: list[Alternative] = []
    eligible: list[Pair] = []
    costs: dict[Pair, tuple[int, ...]] = {}
    findings: dict[str, str] = {}
    resolved: dict[Depth, Plan] = {}
    for option in ordered:
        spec = option.store.single(request.base)
        output = placement.assess(request, option.placement)
        restrictions: tuple[str, ...] = ()
        if option.placement == "writer":
            if spec.supports_writer:
                spec = spec.model_copy(update={"placement": "writer"})
            else:
                # Inline evidence cannot report the requested writer's aggregate cost.
                restrictions = (
                    "writer unsupported for this store",
                    *spec.limits.output_rejections(output.threads, output.lines),
                )

        # A refused writer and an explicit inline option can share one discovery.
        plan = resolved.get(spec)
        if plan is None:
            plan = await resolve(spec, db=db, catalog=catalog)
            if plan.specification != spec:
                raise ValueError("Unexpected depth specification during discovery")
            resolved[spec] = plan
        if alternatives and plan.inputs != alternatives[0].evidence.inputs:
            raise ValueError("Depth inputs changed across alternatives")
        for node in plan.nodes.values():
            report = canonical(node.model_dump(mode="json"))
            if findings.setdefault(node.identity, report) != report:
                raise ValueError("Conflicting depth evidence across alternatives")
        rejected = plan.rejected + output.rejected + restrictions
        alternatives.append(
            Alternative(option=option, output=output, evidence=plan, rejected=rejected)
        )
        if plan.status == "experimental" and not rejected:
            eligible.append(option)

            if request.objective:
                graph = plan.compatibility
                counts = {
                    "book_slots": graph.book_slots,
                    "writer_threads": graph.writer_threads,
                    "queue_lines": graph.queue_lines,
                }
                costs[option] = tuple(counts[key] for key in request.objective)

    ranked = eligible
    if costs:
        best = min(costs.values())
        ranked = [option for option in eligible if costs[option] == best]

    selected, reason = select(ranked, request.preference)
    decision = Decision(
        request=request,
        alternatives=tuple(alternatives),
        selected=selected,
        reason="objective" if len(ranked) == 1 and len(eligible) > 1 else reason,
    )
    if imported is not None and decision.snapshot() != imported:
        raise ValueError("Stale joint decision")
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
        raise ValueError(f"No selected pair: {fresh.reason}")
    return await build(plan, profile=profile, store=store, db=db, catalog=catalog)
