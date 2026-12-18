"""Compare two actual generated executables under a fixed C04 oracle."""

from dataclasses import replace
from unittest.mock import Mock, patch

import pytest

from workshop.builder import profile_comparison as control
from workshop.builder.plan import resolve
from workshop.builder.test_shared_trio import trio
from workshop.conformance.evidence import Outcome
from workshop.conformance.shared_trio_cases import Case, Result, Session


@pytest.mark.asyncio
async def test_shared_profiles() -> None:
    plan = await resolve(trio("sbe", True))
    sessions = Session(), Session()
    cold = await control.compare(plan, *sessions, reuse=False)
    for arm in (cold.release, cold.thin_lto):
        assert arm.executable_bytes > 0
        assert [r.outcome for r in arm.observations] == [Outcome.PASSED] * 2
        print(arm.recipe.compiler.profile, arm.observations[0].scope.subject, arm.executable_bytes)
    warm = await control.compare(plan, *sessions, reuse=True)
    assert all(r.reused for arm in (warm.release, warm.thin_lto) for r in arm.observations)
    missing = await control.compare(plan, Session(), Session(), reuse=True)
    assert all(
        r.outcome == Outcome.NOT_VERIFIED
        for arm in (missing.release, missing.thin_lto)
        for r in arm.observations
    )

    a = await control.build(plan)
    b = await control.build(plan, profile="thin-lto")
    results = cold.release.observations, cold.thin_lto.observations
    with (
        patch.object(control.shared, "verify", side_effect=[*results, *results]),
        patch.object(control, "build", return_value=replace(a, assessment=b.assessment)),
        pytest.raises(ValueError, match="assessment changed"),
    ):
        await control.compare(plan, *sessions, reuse=True)
    with (
        patch.object(control.shared, "verify", side_effect=[*results, *results]),
        patch.object(control, "build", return_value=b),
        pytest.raises(ValueError, match="subject mismatch"),
    ):
        await control.compare(plan, *sessions, reuse=True)
    wrong = tuple(replace(r, scope=replace(r.scope, driver="foreign")) for r in results[1])
    for final, error in ((wrong, "differ beyond profile"), (results[1], "inputs changed")):
        with (
            patch.object(
                control.shared, "verify", side_effect=[results[0], wrong, results[0], final]
            ),
            patch.object(control, "build", side_effect=[a, b]),
            pytest.raises(ValueError, match=error),
        ):
            await control.compare(plan, *sessions, reuse=True)
    adverse = tuple(replace(r, outcome=Outcome.FAILED) for r in results[1])
    with (
        patch.object(control.shared, "verify", side_effect=[results[0], adverse] * 2),
        patch.object(control, "build", side_effect=[a, b]),
    ):
        report = await control.compare(plan, *sessions, reuse=True)
        assert all(r.outcome == Outcome.FAILED for r in report.thin_lto.observations)


@pytest.mark.asyncio
async def test_profile_verdict_drift() -> None:
    plan = Mock(specification=trio("sbe", True))
    case = Mock(spec=Case)
    original = Result(case, Outcome.PASSED, "checked", observed_ns=10)
    adverse = Result(case, Outcome.FAILED, "recheck failed", observed_ns=11)
    with (
        patch.object(control.shared, "verify", side_effect=[(original,), (original,), (adverse,)]),
        patch.object(control, "build", side_effect=AssertionError("stale comparison accepted")),
        pytest.raises(ValueError, match="inputs changed"),
    ):
        await control.compare(plan, Session(), Session(), reuse=True)
