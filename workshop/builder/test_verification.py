"""Fresh selection, exact scope and independently checked paired comparisons."""

import asyncio
import json
import subprocess
import sys
from collections.abc import Awaitable, Callable
from dataclasses import replace
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.builder.artifact import Artifact, build
from workshop.builder.choice import BookRequest, Store, choose
from workshop.builder.compatibility import Limits
from workshop.builder.compile import Profile
from workshop.builder.depth import DepthPair
from workshop.builder.plan import Plan, resolve
from workshop.builder.verification import verify
from workshop.conformance import paired_depth
from workshop.conformance.evidence import Outcome, canonical
from workshop.conformance.paired_cases import CASES, Result, Session
from workshop.conformance.paired_depth import paired

TREE = Store(storage="btree", capacity=400)
DENSE = Store(storage="dense-linear", capacity=401, grid=(900, 1300, 1))


def request(slots: int) -> BookRequest:
    return BookRequest(
        base=DepthPair(ordinary=paired("prefix").ordinary, limits=Limits(book_slots=slots)),
        options=(TREE, DENSE),
    )


@pytest.mark.asyncio
async def test_exact_profiles() -> None:
    session = Session()
    selection = await choose(request(1600))
    profiles: tuple[Profile, ...] = ("release", "thin-lto")
    for profile in profiles:
        with patch.object(paired_depth, "run", wraps=paired_depth.run) as driver:
            empty = await verify(selection, session, reuse=True, profile=profile)
            assert all(r.outcome == Outcome.NOT_VERIFIED for r in empty)
            driver.assert_not_called()
            observed = await verify(selection, session, reuse=False, profile=profile)
            assert [r.scope.name for r in observed] == list(CASES)
            assert all(r.outcome == Outcome.PASSED and not r.reused for r in observed), observed
            assert [len(r.scope.controls) for r in observed] == [2, 2, 0, 0, 0]
            assert driver.call_count == 9
            hit = await verify(selection, session, reuse=True, profile=profile)
            assert [r.scope for r in hit] == [r.scope for r in observed]
            assert all(r.outcome == Outcome.PASSED and r.reused for r in hit)
            assert driver.call_count == 9
    changed = await choose(request(1601))
    miss = await verify(changed, session, reuse=True, cases=("gap",))
    assert miss[0].outcome == Outcome.NOT_VERIFIED
    assert (await verify(selection, session, reuse=True, cases=("gap",)))[0].reused


@pytest.mark.asyncio
async def test_unsupported_and_stale() -> None:
    session = Session()
    decision = await choose(request(1600))
    with pytest.raises(ValueError, match="Stale"):
        await verify(decision.model_copy(update={"request": request(1601)}), session, reuse=False)
    for spec in (request(1599), BookRequest(base=paired("direct"), options=(TREE,))):
        with pytest.raises(ValueError, match="prefix pair"):
            await verify(await choose(spec), session, reuse=False)


def test_optimized_python_refuses() -> None:
    answer = subprocess.run(
        [
            sys.executable,
            "-O",
            "-c",
            "from workshop.builder.verification import verify; import asyncio; asyncio.run(verify(None,None,reuse=False))",
        ],
        capture_output=True,
        timeout=15,
        text=True,
    )
    assert answer.returncode and "requires assertions" in answer.stderr


@pytest.mark.asyncio
async def test_session_boundaries(tmp_path: Path) -> None:
    spec = paired("prefix")
    pair = await build(await resolve(spec))
    singles = tuple([await build(await resolve(s)) for s in spec.members])
    ledger = Session()
    receipt = tmp_path / pair.assessment.name
    receipt.write_bytes(pair.assessment.read_bytes())
    pair = replace(pair, assessment=receipt)
    historical = receipt.parent / "case-existing.json"
    historical.write_text('{"passed":true}')
    driver = tmp_path / "driver.py"
    driver.write_text("original")
    prior = pair.assessment.read_bytes()

    async def unchanged() -> None:
        pass

    async def evaluate(
        names: tuple[str, ...],
        *,
        reuse: bool = True,
        controls: tuple[Artifact, ...] = singles,
        subject: Artifact = pair,
        recheck: Callable[[], Awaitable[None]] = unchanged,
    ) -> tuple[Result, ...]:
        return await ledger.evaluate(
            subject, controls, "release", names, str(driver), reuse=reuse, recheck=recheck
        )

    names = ("ordinary-first", "gap")
    assert all(r.outcome == Outcome.NOT_VERIFIED for r in await evaluate(names))
    assert all(r.outcome == Outcome.PASSED for r in await evaluate(names, reuse=False))
    with pytest.raises(ValueError, match="Both single"):
        await evaluate(names, controls=singles[:1])
    order = await evaluate(names, controls=singles[::-1])
    assert order[0].outcome == Outcome.NOT_VERIFIED and order[1].reused

    # Distinct recipe and updated evidence can each preserve executable bytes.
    revised = pair.plan.model_copy(deep=True)
    findings = next(n.requirements for n in revised.nodes.values() if n.requirements)
    key = next(iter(findings))
    findings[key] = findings[key].model_copy(update={"reason": "reassessed"})
    proof = Plan.model_validate(revised.model_dump())
    assert proof.identity == pair.plan.identity
    for changed in (replace(pair, build="a" * 64), replace(pair, plan=proof)):
        assessment = tmp_path / "other.json"
        record = json.loads(prior)
        record["artifact"] = f"{changed.build}-{changed.sha256}"
        record["plan"] = changed.plan.model_dump(mode="json")
        assessment.write_text(canonical(record))
        results = await evaluate(names, subject=replace(changed, assessment=assessment))
        assert all(r.outcome == Outcome.NOT_VERIFIED for r in results)

    driver.write_text("replacement")
    assert all(not r.reused for r in await evaluate(names))
    driver.write_text("original")
    with patch.object(paired_depth, "WAIT", 3):
        assert all(not r.reused for r in await evaluate(names))
    with patch.object(paired_depth, "run", side_effect=AssertionError("unexpected exit")):
        (failed,) = await evaluate(("gap",), reuse=False)
        assert failed.outcome == Outcome.FAILED
    rerun = await evaluate(("gap",), reuse=False)
    assert rerun[0].outcome == Outcome.FAILED
    first, gap = await evaluate(names)
    assert first.reused and gap.outcome == Outcome.FAILED and not gap.reused

    async def drift() -> None:
        driver.write_text("changed")

    async def cancel() -> None:
        raise asyncio.CancelledError

    with pytest.raises(asyncio.CancelledError):
        await evaluate(("checksum",), reuse=False, recheck=cancel)
    with pytest.raises(ValueError, match="scope changed"):
        await evaluate(("checksum",), reuse=False, recheck=drift)
    driver.write_text("original")
    assert (await evaluate(("checksum",)))[0].outcome == Outcome.NOT_VERIFIED
    with patch.object(paired_depth, "run", side_effect=TimeoutError):
        assert (await evaluate(("checksum",), reuse=False))[0].outcome == Outcome.EXECUTION_ERROR

    altered = tmp_path / "executable"
    altered.write_bytes(b"changed")
    with pytest.raises(ValueError, match="changed"):
        await evaluate(names, subject=replace(pair, executable=altered))
    assert pair.assessment.read_bytes() == prior
