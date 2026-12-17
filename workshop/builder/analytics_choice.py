"""Explicit choice of one analytics parameter for the E08 Bybit workload."""

from pathlib import Path
from typing import Literal, Self

from pydantic import ConfigDict, model_validator

from workshop.benchmarking.analytics import Contrast, Mode, Rate, contrast
from workshop.benchmarking.composition.specs import BYBIT_TOTALS
from workshop.builder.artifact import Artifact, build
from workshop.builder.compatibility import Limits
from workshop.builder.depth import Depth
from workshop.builder.plan import Plan, resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import Record
from workshop.registry.store import Connection


class Request(Record):
    model_config = ConfigDict(revalidate_instances="always")
    options: tuple[Mode, ...]
    baseline: Mode
    rate: Rate
    limits: Limits = Limits()
    require_verified: tuple[str, ...] = ()
    campaign: Path | None = None

    @model_validator(mode="after")
    def consistent(self) -> Self:
        if self.baseline not in self.options or len(set(self.options)) != len(self.options):
            raise ValueError("Expected distinct permissions including the baseline")
        return self

    def specification(self, mode: Mode) -> Depth:
        return BYBIT_TOTALS[mode].model_copy(
            update={
                "limits": self.limits,
                "require_verified": self.require_verified,
            }
        )


class Alternative(Record):
    option: Mode
    plan: Plan


class Decision(Record):
    request: Request
    alternatives: tuple[Alternative, ...]
    evidence: Contrast | None
    selected: Mode | None
    reason: Literal["incompatible", "unique", "measured", "absent", "inconclusive"]

    @property
    def plan(self) -> Plan | None:
        return next((a.plan for a in self.alternatives if a.option == self.selected), None)

    def snapshot(self) -> str:
        for alt in self.alternatives:
            alt.plan.snapshot()
        return canonical(self.model_dump(mode="json"))


async def choose(
    request: Request,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    imported: str | None = None,
) -> Decision:
    request = Request.model_validate(request, strict=True)
    request = request.model_copy(
        update={
            "options": tuple(sorted(request.options)),
            "campaign": request.campaign.resolve() if request.campaign else None,
        }
    )
    alternatives: list[Alternative] = []
    eligible: list[Mode] = []
    findings: dict[str, str] = {}
    for mode in request.options:
        spec = request.specification(mode)
        plan = await resolve(spec, db=db, catalog=catalog)
        if plan.specification != spec:
            raise ValueError("Unexpected analytics specification")
        if alternatives and alternatives[0].plan.inputs != plan.inputs:
            raise ValueError("Inputs changed during analytics selection")
        for node in plan.nodes.values():
            report = canonical(node.model_dump(mode="json"))
            if findings.setdefault(node.identity, report) != report:
                raise ValueError("Conflicting analytics evidence")
        alternatives.append(Alternative(option=mode, plan=plan))
        if plan.status == "experimental" and not plan.rejected:
            eligible.append(mode)
    evidence = contrast(request.campaign, request.rate) if request.campaign else None
    if not eligible:
        selected, reason = None, "incompatible"
    elif len(eligible) == 1:
        selected, reason = eligible[0], "unique"
    elif evidence is None:
        selected, reason = request.baseline, "absent"
    elif evidence.signal == "inconclusive":
        selected, reason = request.baseline, "inconclusive"
    else:
        selected, reason = (
            ("direct" if evidence.signal == "higher" else "prefix"),
            "measured",
        )
    decision = Decision(
        request=request,
        alternatives=tuple(alternatives),
        evidence=evidence,
        selected=selected,
        reason=reason,
    )
    if imported is not None and decision.snapshot() != imported:
        raise ValueError("Stale analytics decision")
    return decision


async def construct(
    decision: Decision,
    *,
    store: Path | None = None,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
) -> Artifact:
    fresh = await choose(decision.request, db=db, catalog=catalog, imported=decision.snapshot())
    if fresh.plan is None:
        raise ValueError("No compatible analytics plan")
    return await build(fresh.plan, profile="release", store=store, db=db, catalog=catalog)
