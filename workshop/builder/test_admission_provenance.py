"""Rehydration, cancellation and evidence drift on checked discovery paths."""

import asyncio
from unittest.mock import Mock, patch

import pytest

from workshop.builder import plan
from workshop.builder.depth import DepthPair
from workshop.builder.plan import Finding, Plan, Trades, resolve
from workshop.builder.test_proof import verified
from workshop.conformance.evidence import Outcome
from workshop.conformance.paired_depth import paired
from workshop.conformance.test_retirement import Gate
from workshop.conformance.trade_driver import selection
from workshop.registry.catalog import Candidate
from workshop.registry.store import Connection


@pytest.mark.asyncio
async def test_binding_claims() -> None:
    source = await resolve(paired("prefix"))
    original = source.snapshot()
    repeated = Plan.model_validate_json(original)
    first, second = (repeated.nodes[f"{i}.socket"] for i in range(2))
    assert first.identity == second.identity
    key = next(iter(second.requirements))
    second.requirements[key] = second.requirements[key].model_copy(update={"reason": "other"})
    with pytest.raises(ValueError, match="conflicting claims"):
        _ = Plan.model_validate(repeated.model_dump()).compatibility

    stale = source.inputs.model_copy(update={"source": "other"})
    with pytest.raises(ValueError, match="provider provenance"):
        _ = Plan.model_validate({**source.model_dump(), "inputs": stale}).compatibility

    crossing = Plan.model_validate_json(original)
    a, b = crossing.nodes["0.feed"], crossing.nodes["1.feed"]
    proof = verified(a.candidate, "B03.1")
    other = verified(b.candidate, "B03.1")
    (result,) = proof.evidence
    (foreign,) = other.evidence.values()
    a.requirements["B03.1"] = proof
    b.requirements["B03.1"] = other.model_copy(update={"evidence": {result: foreign}})
    with pytest.raises(ValueError, match=r"1.feed B03.1.*conflicting result"):
        _ = Plan.model_validate(crossing.model_dump()).compatibility

    a.requirements["B03.1"] = proof.model_copy(
        update={
            "status": "unresolved",
            "evidence": {result: (proof.cases[0].digest(), Outcome.FAILED)},
        }
    )
    with pytest.raises(ValueError, match=r"0.feed B03.1.*failed result"):
        _ = Plan.model_validate(crossing.model_dump()).compatibility


@pytest.mark.asyncio
async def test_execution_and_requirement_displays() -> None:
    base = paired("prefix")
    original = await resolve(base)
    assert original.execution_summary == original.execution
    pair = base.model_copy(update={"reconnect": "native-v2"})
    checked = await resolve(pair)
    assert "generation 2" in checked.execution_summary
    assert "RPI stays in generation 1" in checked.execution_summary
    assert "2 publications per owner across attempts" in checked.execution_summary
    assert "execution_summary" not in checked.snapshot()
    assert "generation 2" in Plan.model_validate_json(checked.snapshot()).execution_summary

    request = pair.ordinary.model_copy(update={"require_verified": ("D13.1",)})
    rejected = await resolve(pair.model_copy(update={"ordinary": request}))
    report = rejected.compatibility
    assert report.rejected
    table = report.table()
    for role in ("0.session", "1.session"):
        binding = rejected.nodes[role].identity
        assert (
            f"{role}\t{binding[:12]}\tD13.1\tyes\tdeclared\tRegistry evidence not requested"
            in table
        )


@pytest.mark.asyncio
@pytest.mark.parametrize("spec", [selection("json", True, 1), paired("prefix")])
async def test_evidence_drift(spec: Trades | DepthPair) -> None:
    original = await resolve(spec)
    stale = original.inputs.model_copy(update={"source": "different"})
    bindings = {role: node.candidate.binding for role, node in original.nodes.items()}
    inspector = "_inspect" if isinstance(spec, Trades) else "inspect_depth"

    def findings(candidate: Candidate, *_: object) -> dict[str, Finding]:
        return next(n.requirements for n in original.nodes.values() if n.candidate == candidate)

    with (
        patch.object(plan, inspector, return_value=(original.inputs, bindings)),
        patch.object(plan, "_findings", side_effect=findings),
        patch.object(plan, "current", return_value=stale),
    ):
        with pytest.raises(ValueError, match="changed during evidence"):
            await resolve(spec, db=Mock(spec=Connection))


@pytest.mark.asyncio
async def test_discovery_cancellation() -> None:
    gate = Gate()
    with patch.object(plan, "_inspect", side_effect=gate.hold):
        await gate.cancel(asyncio.create_task(resolve(selection("json", True, 1))))
