"""Checked individual Bitget hybrid comparisons with the handwritten C04 oracle."""

import platform
import subprocess
import sys
import time
from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from pathlib import Path

from workshop.builder.artifact import Artifact
from workshop.builder.inputs import ROOT, file_digest
from workshop.builder.plan import Hybrid, Trades
from workshop.conformance import observations, trade_driver
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Ledger, Observation, Subject
from workshop.registry.catalog import digest

EXPECTED = {
    "Partial": "partial acknowledgement",
    "Burst": "shared burst",
    "Short": "early close",
    "PendingCap": "incomplete at cap",
    "PendingClose": "incomplete on close",
    "RejectShared": "second shared rejection",
    "RejectIsolated": "isolated rejection",
    "ExpireShared": "second shared expiry",
    "ForeignReply": "correlation refusal",
    "ForeignTrade": "isolated decode refusal",
    "BadTail": "shared decode refusal",
}
WRITERS = {"Closed": "broken pipe", "Stalled": "backpressure"}
TEST = "generated::hybrid_case"


@dataclass(frozen=True)
class Case:
    name: str
    expected: str
    subject: Subject
    profile: str
    groups: tuple[tuple[int, ...], ...]
    encoding: str
    binding: str
    ack_ms: int
    frame_limit: int | None
    driver: str
    harness: str
    environment: str


Result = Observation[Case]


def fixture(spec: Trades) -> tuple[str, tuple[str, ...]]:
    if not isinstance(spec.allocation, Hybrid):
        raise ValueError("Expected a hybrid allocation")
    isolated = spec.allocation.isolated
    fixed = spec.subscriptions[0].price_scale is not None
    reference = trade_driver.selection(spec.encoding, fixed, 3, isolated=isolated)
    if spec != reference.model_copy(
        update={"limits": spec.limits, "require_verified": spec.require_verified}
    ):
        raise ValueError(
            "Expected the exact hybrid fixture with limit 2 and 10000 ms acknowledgement"
        )
    writers = spec.encoding == "json" and not fixed and isolated == 1
    return (
        "fixed3" if fixed else "decimal3",
        tuple(EXPECTED) + (tuple(WRITERS) if writers else ()),
    )


def scopes(
    a: Artifact, profile: str, names: tuple[str, ...], driver: Path, adapter: str
) -> tuple[Case, ...]:
    subject = observations.subject(a)
    spec = a.plan.specification
    if not isinstance(spec, Trades):
        raise ValueError("Expected trades")
    binding, supported = fixture(spec)
    if not names or len(set(names)) != len(names) or not set(names) <= set(supported):
        raise ValueError("Expected distinct supported hybrid scenarios")
    root = ROOT / "engine/src/live/tests"
    harness = digest(
        tuple(
            file_digest(p)
            for p in (
                adapter,
                __file__,
                observations.__file__,
                trade_driver.__file__,
                root / "live_trades.rs",
                root / "support/bitget.rs",
                root / "combined/generated.rs",
                root / "combined/dedicated.rs",
                root / "combined/hybrid.rs",
            )
        )
    )
    environment = digest((platform.uname(), sys.version, TEST))
    binary = file_digest(driver)
    return tuple(
        Case(
            name,
            (EXPECTED | WRITERS)[name],
            subject,
            profile,
            spec.groups,
            spec.encoding,
            binding,
            500 if name == "ExpireShared" else 10000,
            None if name in WRITERS else 1 if name == "PendingCap" else 2,
            binary,
            harness,
            environment,
        )
        for name in names
    )


def observe(case: Case, driver: Path, exe: Path) -> Result:
    if file_digest(driver) != case.driver or file_digest(exe) != case.subject.executable:
        raise ValueError("Hybrid driver or executable changed")
    try:
        result = subprocess.run(
            [driver, "--exact", TEST, "--ignored", "--show-output"],
            env={
                "MARKETFORGE_GENERATED_TRADES": str(exe),
                "C06_BINDING": case.binding,
                "C06_ENCODING": case.encoding,
                "C06_ISOLATED": str(case.groups[1][0]),
                "C06_SCENARIO": case.name,
            },
            capture_output=True,
            text=True,
            timeout=90,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return Result(case, Outcome.EXECUTION_ERROR, type(exc).__name__, time.time_ns())
    marker = f"verified {case.name} {case.ack_ms} {case.frame_limit or 'none'}"
    lines = result.stdout.splitlines()
    if result.returncode:
        outcome = Outcome.FAILED if f"test {TEST} ... FAILED" in lines else Outcome.EXECUTION_ERROR
        return Result(
            case,
            outcome,
            f"Driver exit {result.returncode}: {result.stdout[-480:]}",
            time.time_ns(),
        )
    if (
        lines.count(f"test {TEST} ... ok") != 1
        or "1 passed; 0 failed" not in result.stdout
        or [line for line in lines if line.startswith("verified ")] != [marker]
    ):
        return Result(
            case, Outcome.EXECUTION_ERROR, "Missing exact hybrid comparison", time.time_ns()
        )
    return Result(case, Outcome.PASSED, marker, time.time_ns())


class Session(Ledger[Case]):
    async def evaluate(
        self,
        a: Artifact,
        profile: str,
        names: tuple[str, ...],
        driver: Path,
        adapter: str,
        *,
        reuse: bool,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Result, ...]:
        if not __debug__:
            raise RuntimeError("Hybrid verification requires assertions")
        return await self._check(
            lambda: scopes(a, profile, names, driver, adapter),
            lambda case: observe(case, driver, a.executable),
            reuse=reuse,
            recheck=recheck,
        )
