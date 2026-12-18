"""One checked Rust comparison per requested hybrid observation."""

import asyncio
import json
import subprocess
import sys
from dataclasses import replace
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.builder.artifact import build
from workshop.builder.compatibility import Limits
from workshop.builder.hybrid_verification import verify
from workshop.builder.plan import Plan, resolve
from workshop.conformance import hybrid_cases as h
from workshop.conformance import processes, trade_cases, trio_cases
from workshop.conformance.evidence import Outcome, canonical
from workshop.conformance.trade_driver import driver_path, selection


@pytest.mark.asyncio
async def test_exact_hybrid() -> None:
    session = h.Session()
    primary = selection("json", False, 3, isolated=1)
    first = await resolve(primary)
    with patch.object(trade_cases, "observe", wraps=h.observe) as observe:
        missing = await verify(first, session, reuse=True)
        assert len(missing) == 13 and all(x.outcome == Outcome.NOT_VERIFIED for x in missing)
        observe.assert_not_called()
        ran = await verify(first, session, reuse=False)
        assert len(ran) == 13 and all(x.outcome == Outcome.PASSED and not x.reused for x in ran), (
            ran
        )
        assert observe.call_count == 13
        settings = {r.scope.name: (r.scope.ack_ms, r.scope.frame_limit) for r in ran}
        assert settings["ExpireShared"] == (500, 2)
        assert settings["PendingCap"] == (10000, 1)
        assert settings["Closed"] == settings["Stalled"] == (10000, None)
        lookup = await verify(first, session, reuse=True)
        assert all(r.reused for r in lookup) and observe.call_count == 13
        changed = await resolve(primary.model_copy(update={"limits": Limits(sockets=2)}))
        assert not (await verify(changed, session, reuse=True, cases=("Burst",)))[0].reused
        third = await resolve(selection("sbe", True, 3, isolated=2))
        middle = ("RejectShared", "ExpireShared")
        ran = await verify(third, session, reuse=False, cases=middle)
        assert all(r.outcome == Outcome.PASSED and r.scope.groups == ((0, 1), (2,)) for r in ran), (
            ran
        )
        subset = await verify(third, session, reuse=True, cases=(*middle, "Short"))
        assert [x.reused for x in subset] == [True, True, False]
        assert observe.call_count == 15
        for cases in ((), ("invalid",), ("Burst", "Burst"), ("Stalled",)):
            with pytest.raises(ValueError, match="supported"):
                await verify(third, session, reuse=False, cases=cases)
        other = await resolve(selection("json", True, 3, isolated=0))
        report = await verify(other, session, reuse=False, profile="thin-lto", cases=("Partial",))
        assert report[0].outcome == Outcome.PASSED, report
        assert (await verify(other, session, reuse=True, profile="thin-lto", cases=("Partial",)))[
            0
        ].reused
        assert not (await verify(other, session, reuse=True, cases=("Partial",)))[0].reused
        assert observe.call_count == 16


@pytest.mark.asyncio
async def test_invalid_fixtures() -> None:
    session = h.Session()
    primary = selection("json", True, 3, isolated=0)
    for spec in (
        selection("json", True, 2),
        primary.model_copy(update={"frame_limit": 3}),
        primary.model_copy(update={"ack_ms": 500}),
    ):
        with pytest.raises(ValueError, match="hybrid"):
            await verify(await resolve(spec), session, reuse=False)
    plan = await resolve(primary)
    with pytest.raises(ValueError, match="portable"):
        await verify(plan, session, reuse=False, profile="x86-64-v2")
    with pytest.raises(ValueError, match="modified"):
        await verify(plan.model_copy(update={"rejected": ("new refusal",)}), session, reuse=False)


def test_refuse_optimized_oracle() -> None:
    result = subprocess.run(
        [
            sys.executable,
            "-O",
            "-c",
            "from workshop.builder.hybrid_verification import verify; import asyncio; asyncio.run(verify(None,None,reuse=False))",
        ],
        capture_output=True,
        text=True,
        timeout=15,
    )
    assert result.returncode and "requires assertions" in result.stderr


@pytest.mark.asyncio
@pytest.mark.parametrize("trio", [False, True], ids=["hybrid", "trio"])
async def test_integrity(tmp_path: Path, trio: bool) -> None:
    base = selection("json", False, 3, isolated=1)
    if trio:
        base = base.model_copy(update={"allocation": "dedicated_trio"})
    artifact = await build(await resolve(base))
    prior = artifact.assessment.read_bytes()
    driver = await asyncio.to_thread(driver_path)
    local = tmp_path / artifact.assessment.name
    local.write_bytes(prior)
    artifact = replace(artifact, assessment=local)
    (tmp_path / "case-existing.json").write_text('{"passed":true}')
    snapshot = tmp_path / "driver.py"
    snapshot.write_text("before")
    session = trio_cases.Session() if trio else h.Session()

    async def unchanged() -> None:
        pass

    async def drift() -> None:
        snapshot.write_text("changed")

    async def cancel() -> None:
        raise asyncio.CancelledError

    names = ("Burst",)
    args = (artifact, "release", names, driver, str(snapshot))
    (missing,) = await session.evaluate(*args, reuse=True, recheck=unchanged)
    assert missing.outcome == Outcome.NOT_VERIFIED
    (first,) = await session.evaluate(*args, reuse=False, recheck=unchanged)
    assert first.outcome == Outcome.PASSED
    assert (await session.evaluate(*args, reuse=True, recheck=unchanged))[0].reused
    # Change evidence without changing the concrete selection or executable.
    revised = artifact.plan.model_copy(deep=True)
    findings = next(n.requirements for n in revised.nodes.values() if n.requirements)
    key = next(iter(findings))
    findings[key] = findings[key].model_copy(update={"reason": "reassessed"})
    proof = Plan.model_validate(revised.model_dump())
    assert proof.identity == artifact.plan.identity
    for changed in (replace(artifact, build="a" * 64), replace(artifact, plan=proof)):
        assessment = tmp_path / "reassessed.json"
        record = json.loads(prior)
        record["artifact"] = f"{changed.build}-{changed.sha256}"
        record["plan"] = changed.plan.model_dump(mode="json")
        assessment.write_text(canonical(record))
        (miss,) = await session.evaluate(
            replace(changed, assessment=assessment),
            "release",
            names,
            driver,
            str(snapshot),
            reuse=True,
            recheck=unchanged,
        )
        assert miss.outcome == Outcome.NOT_VERIFIED
    # A different Rust driver cannot authorize peer reuse.
    other = tmp_path / "other"
    other.write_text("unrelated")
    assert (
        await session.evaluate(
            artifact, "release", names, other, str(snapshot), reuse=True, recheck=unchanged
        )
    )[0].outcome == Outcome.NOT_VERIFIED
    with patch.object(processes, "run", side_effect=subprocess.TimeoutExpired("driver", 90)):
        (timeout,) = await session.evaluate(*args, reuse=False, recheck=unchanged)
    assert timeout.outcome == Outcome.EXECUTION_ERROR
    assert not (await session.evaluate(*args, reuse=True, recheck=unchanged))[0].reused
    prefix = f"running 1 test\ntest {session.suite.test} ... ok\n"
    summary = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;"
    for status, stdout, expected in [
        (0, prefix + "verified Short 10000 2\n" + summary, Outcome.EXECUTION_ERROR),
        (0, prefix + "verified Burst 500 2\n" + summary, Outcome.EXECUTION_ERROR),
        (0, prefix + "verified Burst 10000 2\n", Outcome.EXECUTION_ERROR),
        (0, prefix + summary, Outcome.EXECUTION_ERROR),
        (0, "running 0 tests", Outcome.EXECUTION_ERROR),
        (-9, "", Outcome.EXECUTION_ERROR),
        (101, f"test {session.suite.test} ... FAILED", Outcome.FAILED),
    ]:
        with patch.object(
            processes, "run", return_value=subprocess.CompletedProcess([], status, stdout, "")
        ):
            (rerun,) = await session.evaluate(*args, reuse=False, recheck=unchanged)
        assert rerun.outcome == expected
    assert (await session.evaluate(*args, reuse=False, recheck=unchanged))[
        0
    ].outcome == Outcome.FAILED
    assert not (await session.evaluate(*args, reuse=True, recheck=unchanged))[0].reused
    more = (artifact, "release", ("Short",), driver, str(snapshot))
    with pytest.raises(asyncio.CancelledError):
        await session.evaluate(*more, reuse=False, recheck=cancel)
    with pytest.raises(ValueError, match="scope changed"):
        await session.evaluate(*more, reuse=False, recheck=drift)
    snapshot.write_text("before")
    assert (await session.evaluate(*more, reuse=True, recheck=unchanged))[
        0
    ].outcome == Outcome.NOT_VERIFIED
    with pytest.raises(ValueError, match="changed"):
        session.suite.scopes(
            replace(artifact, executable=other), "release", names, driver, str(snapshot)
        )
    assert artifact.assessment.read_bytes() == prior
