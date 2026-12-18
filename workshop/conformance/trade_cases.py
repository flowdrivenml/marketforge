"""Checked individual trade comparisons with the handwritten C04 oracle."""

import platform
import subprocess
import sys
import time
from collections.abc import Awaitable, Callable, Mapping
from dataclasses import dataclass
from pathlib import Path
from types import MappingProxyType
from typing import Literal

from workshop.builder.artifact import Artifact
from workshop.builder.inputs import ROOT, file_digest
from workshop.builder.plan import Hybrid, Trades
from workshop.conformance import observations, processes, trade_driver
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Ledger, Observation, Subject
from workshop.conformance.sources import LoadedSource
from workshop.registry.catalog import digest

SOURCE = LoadedSource(__file__)

WRITERS = MappingProxyType({"Closed": "broken pipe", "Stalled": "backpressure"})


@dataclass(frozen=True)
class Case:
    test: str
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


@dataclass(frozen=True)
class Suite:
    layout: Literal["hybrid", "trio", "shared_trio", "okx_pair"]
    test: str
    expected: Mapping[str, str]
    source: LoadedSource

    def __post_init__(self) -> None:
        # A caller retaining the constructor argument must not change another
        # session's full obligation set.
        object.__setattr__(self, "expected", MappingProxyType(dict(self.expected)))

    def fixture(self, spec: Trades) -> tuple[str, tuple[str, ...]]:
        fixed = spec.subscriptions[0].price_scale is not None
        if self.layout == "hybrid" and isinstance(spec.allocation, Hybrid):
            isolated = spec.allocation.isolated
            reference = trade_driver.selection(spec.encoding, fixed, 3, isolated=isolated)
            writers = isolated == 1
        elif self.layout == "trio" and spec.allocation == "dedicated_trio":
            reference = trade_driver.selection(spec.encoding, fixed, 3, isolated=1).model_copy(
                update={"allocation": "dedicated_trio"}
            )
            writers = True
        elif self.layout == "shared_trio" and spec.allocation == "shared_trio":
            reference = trade_driver.selection(spec.encoding, fixed, 3, isolated=1).model_copy(
                update={"allocation": "shared_trio", "frame_limit": 3}
            )
            writers = False
        else:
            raise ValueError(f"Expected a {self.layout} allocation")
        if spec != reference.model_copy(
            update={"limits": spec.limits, "require_verified": spec.require_verified}
        ):
            raise ValueError(
                f"Expected the exact {self.layout} fixture with limit {reference.frame_limit} and 10000 ms acknowledgement"
            )
        names = tuple(self.expected)
        if writers and spec.encoding == "json" and not fixed:
            names += tuple(WRITERS)
        return ("fixed3" if fixed else "decimal3", names)

    def frame_limit(self, spec: Trades, name: str) -> int | None:
        if name in WRITERS:
            return None
        return 1 if name == "PendingCap" else spec.frame_limit

    def scopes(
        self,
        a: Artifact,
        profile: str,
        names: tuple[str, ...],
        driver: Path,
        adapter: str | LoadedSource,
        helper: str | LoadedSource = SOURCE,
    ) -> tuple[Case, ...]:
        subject = observations.subject(a)
        spec = a.plan.specification
        if not isinstance(spec, Trades):
            raise ValueError("Expected trades")
        binding, supported = self.fixture(spec)
        if not names or len(set(names)) != len(names) or not set(names) <= set(supported):
            raise ValueError(f"Expected distinct supported {self.layout} scenarios")
        root = ROOT / "engine/src/live/tests"
        harness = observations.harness_digest(
            adapter,
            helper,
            self.source,
            SOURCE,
            trade_driver.SOURCE,
            processes.SOURCE,
            root / "live_trades.rs",
            root / "support/bitget.rs",
            root / "combined/generated.rs",
            root / "combined/dedicated.rs",
            *((root / f"combined/{self.layout}.rs",) if self.layout != "shared_trio" else ()),
        )
        environment = digest((platform.uname(), sys.version, self.test))
        binary = file_digest(driver)
        return tuple(
            Case(
                self.test,
                name,
                WRITERS[name] if name in WRITERS else self.expected[name],
                subject,
                profile,
                spec.groups,
                spec.encoding,
                binding,
                500 if name.startswith("Expire") else 10000,
                self.frame_limit(spec, name),
                binary,
                harness,
                environment,
            )
            for name in names
        )


def observe(case: Case, driver: Path, exe: Path) -> Result:
    if file_digest(driver) != case.driver or file_digest(exe) != case.subject.executable:
        raise ValueError("Trade driver or executable changed")
    try:
        result = processes.run(
            [driver, "--exact", case.test, "--ignored", "--show-output"],
            env={
                "MARKETFORGE_GENERATED_TRADES": str(exe),
                "C06_BINDING": case.binding,
                "C06_ENCODING": case.encoding,
                **(
                    {"C06_ISOLATED": str(case.groups[1][0])}
                    if len(case.groups) == 2 and len(case.groups[0]) == 2
                    else {}
                ),
                "C06_SCENARIO": case.name,
            },
            timeout=90,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return Result(case, Outcome.EXECUTION_ERROR, type(exc).__name__, time.time_ns())
    marker = f"verified {case.name} {case.ack_ms} {case.frame_limit or 'none'}"
    lines = result.stdout.splitlines()
    if result.returncode:
        outcome = (
            Outcome.FAILED if f"test {case.test} ... FAILED" in lines else Outcome.EXECUTION_ERROR
        )
        return Result(
            case,
            outcome,
            f"Driver exit {result.returncode}: {result.stdout[-480:]}",
            time.time_ns(),
        )
    if (
        lines.count("running 1 test") != 1
        or lines.count(f"test {case.test} ... ok") != 1
        or sum(line.startswith("test result: ok. 1 passed; 0 failed; 0 ignored;") for line in lines)
        != 1
        or [line for line in lines if line.startswith("verified ")] != [marker]
    ):
        return Result(
            case, Outcome.EXECUTION_ERROR, "Missing exact trade comparison", time.time_ns()
        )
    return Result(case, Outcome.PASSED, marker, time.time_ns())


class Session(Ledger[Case]):
    suite: Suite

    async def evaluate(
        self,
        a: Artifact,
        profile: str,
        names: tuple[str, ...],
        driver: Path,
        adapter: str | LoadedSource,
        helper: str | LoadedSource = SOURCE,
        *,
        reuse: bool,
        fill: bool = False,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Result, ...]:
        if not __debug__:
            raise RuntimeError("Trade verification requires assertions")
        return await self._check(
            lambda: self.suite.scopes(a, profile, names, driver, adapter, helper),
            lambda case, _: observe(case, driver, a.executable),
            reuse=reuse,
            fill=fill,
            recheck=recheck,
        )
