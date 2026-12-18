"""Structural checks for claimed proof on deserialized provider graphs."""

from uuid import NAMESPACE_URL, UUID, uuid5

import pytest

from workshop.builder.compatibility import Finding
from workshop.builder.depth import DepthPair
from workshop.builder.plan import Plan, Trades, resolve
from workshop.conformance.evidence import Outcome
from workshop.conformance.paired_depth import paired
from workshop.conformance.test_evidence import SCOPE
from workshop.conformance.trade_driver import selection
from workshop.registry.catalog import Candidate


def verified(candidate: Candidate, requirement: str) -> Finding:
    d = candidate.binding.declaration
    p = candidate.provenance
    case = SCOPE.model_copy(
        update={
            "implementation": d.implementation,
            "contract": d.contract,
            "contract_revision": d.revision,
            "configuration": candidate.binding.configuration,
            "representation": d.representation,
            "requirement": requirement,
            "revision": p.source,
            "dependencies": p.dependencies,
            "features": p.features,
        }
    )
    return Finding(
        status="verified",
        reason="synthetic exact pass",
        cases=(case,),
        evidence={uuid5(NAMESPACE_URL, case.digest()): (case.digest(), Outcome.PASSED)},
    )


@pytest.mark.asyncio
@pytest.mark.parametrize("spec", [selection("json", True, 2), paired("prefix")])
async def test_verified_finding(spec: Trades | DepthPair) -> None:
    plan = await resolve(spec)
    node = plan.nodes["0.feed"]
    requirement = "B03.1"
    ok = verified(node.candidate, requirement)
    node.requirements[requirement] = ok
    assert not Plan.model_validate(plan.model_dump()).compatibility.rejected
    (case,) = ok.cases
    (key,) = ok.evidence
    for changes in (
        {"cases": ()},
        {"evidence": dict[UUID, tuple[str, Outcome]]()},
        {"evidence": {key: ("foreign", Outcome.PASSED)}},
        {"evidence": {key: (case.digest(), Outcome.FAILED)}},
        {"evidence": {key: (case.digest(), Outcome.EXECUTION_ERROR)}},
        {"cases": (case, case.model_copy(update={"case": "uncovered"}))},
    ):
        node.requirements[requirement] = ok.model_copy(update=changes)
        with pytest.raises(ValueError, match=r"0.feed B03.1"):
            _ = Plan.model_validate(plan.model_dump()).compatibility
    for field in ("implementation", "contract_revision", "dependencies", "requirement"):
        foreign = case.model_copy(update={field: "different"})
        node.requirements[requirement] = ok.model_copy(
            update={"cases": (foreign,), "evidence": {key: (foreign.digest(), Outcome.PASSED)}}
        )
        with pytest.raises(ValueError, match=r"0.feed B03.1"):
            _ = Plan.model_validate(plan.model_dump()).compatibility
