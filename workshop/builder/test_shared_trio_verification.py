"""Case-level controls for the single Bitget owner with three bindings."""

import subprocess
from pathlib import Path
from typing import Literal
from unittest.mock import Mock, patch

import pytest

from workshop.builder import shared_trio_verification as shared
from workshop.builder import trade_verification
from workshop.builder.inputs import file_digest
from workshop.builder.plan import resolve
from workshop.builder.test_shared_trio import trio
from workshop.conformance import hybrid_cases, processes, shared_trio_cases, trade_cases, trio_cases
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Subject


@pytest.mark.asyncio
@pytest.mark.parametrize(("wire", "fixed"), [("json", False), ("sbe", True)])
async def test_exact_shared(wire: Literal["json", "sbe"], fixed: bool) -> None:
    plan = await resolve(trio(wire, fixed))
    session = shared_trio_cases.Session()
    with patch.object(trade_cases, "observe", wraps=trade_cases.observe) as peer:
        (first,) = await shared.verify(plan, session, cases=("Exhausted",), reuse=False)
        assert first.outcome == Outcome.PASSED, first
        report = await shared.complete(plan, session)
        assert report.complete and report.required == 6, report
        assert tuple(r.scope.name for r in report.results) == tuple(shared_trio_cases.EXPECTED)
        for result in report.results:
            assert result.reused == (result.scope.name == "Exhausted")
            assert result.scope.groups == ((0, 1, 2),)
            assert result.scope.frame_limit == 3 and result.scope.ack_ms == 10000
        assert all(r.reused for r in (await shared.complete(plan, session)).results)
        assert peer.call_count == 6


@pytest.mark.asyncio
async def test_shared_boundaries() -> None:
    spec = trio("json", False)
    session = shared_trio_cases.Session()
    with patch.object(trade_verification, "build") as build:
        for update in (
            {"ack_ms": 500},
            {"frame_limit": 2},
            {"allocation": "dedicated_trio"},
            {"subscriptions": spec.subscriptions[::-1]},
            {"subscriptions": spec.subscriptions[:2]},
        ):
            with pytest.raises(ValueError):
                await shared.complete(Mock(specification=spec.model_copy(update=update)), session)
        for names in (("Exhausted", "Exhausted"), ("Stalled",), ()):
            with pytest.raises(ValueError):
                await shared.verify(Mock(specification=spec), session, reuse=False, cases=names)
        with pytest.raises(ValueError):
            await shared.complete(Mock(specification=spec), Mock(suite=trio_cases.SUITE))
        for suite in (hybrid_cases.SUITE, trio_cases.SUITE):
            with pytest.raises(ValueError):
                suite.fixture(spec)
        build.assert_not_called()


def test_shared_driver_protocol(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    driver = tmp_path / "driver"
    driver.write_bytes(b"fixture")
    fingerprint = file_digest(driver)
    case = shared_trio_cases.Case(
        shared_trio_cases.TEST,
        "Short",
        shared_trio_cases.EXPECTED["Short"],
        Subject("plan", "assessment", "build", fingerprint),
        "release",
        ((0, 1, 2),),
        "json",
        "decimal3",
        10000,
        3,
        fingerprint,
        "harness",
        "environment",
    )
    monkeypatch.setenv("C06_ISOLATED", "1")
    monkeypatch.setenv("C06_SCENARIO", "Exhausted")
    marker = "verified Short 10000 3"
    for markers, expected in (
        ([], Outcome.EXECUTION_ERROR),
        ([marker], Outcome.PASSED),
        ([marker, marker], Outcome.EXECUTION_ERROR),
    ):
        stdout = "\n".join(
            (
                "running 1 test",
                f"test {case.test} ... ok",
                *markers,
                "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;",
            )
        )
        with patch.object(
            processes, "run", return_value=subprocess.CompletedProcess([], 0, stdout)
        ) as run:
            assert trade_cases.observe(case, driver, driver).outcome == expected
            assert run.call_args.args[0] == [
                driver,
                "--exact",
                case.test,
                "--ignored",
                "--show-output",
            ]
            assert run.call_args.kwargs["env"] == {
                "MARKETFORGE_GENERATED_TRADES": str(driver),
                "C06_BINDING": "decimal3",
                "C06_ENCODING": "json",
                "C06_SCENARIO": "Short",
            }
