"""Loopback OKX depth peers with independent ordinary and RPI expectations."""

import asyncio
import os
import re
import tempfile
from unittest.mock import patch

import pytest

from workshop.builder import depth_peers
from workshop.builder.artifact import Artifact, build
from workshop.builder.depth import Depth, DepthPair
from workshop.builder.inputs import file_digest
from workshop.builder.plan import resolve
from workshop.conformance import paired_depth
from workshop.conformance.evidence import canonical
from workshop.conformance.paired_depth import ACK_MS as ACK_MS
from workshop.conformance.paired_depth import CHANNELS as CHANNELS
from workshop.conformance.paired_depth import FAILURES, writer_failure
from workshop.conformance.paired_depth import WAIT as WAIT
from workshop.conformance.paired_depth import Mode as Mode
from workshop.conformance.paired_depth import Peer as Peer
from workshop.conformance.paired_depth import Trace as Trace
from workshop.conformance.paired_depth import accept as accept
from workshop.conformance.paired_depth import ack as ack
from workshop.conformance.paired_depth import arg as arg
from workshop.conformance.paired_depth import check_publication as check_publication
from workshop.conformance.paired_depth import data as data
from workshop.conformance.paired_depth import paired as paired
from workshop.conformance.paired_depth import process as process
from workshop.conformance.paired_depth import run as run
from workshop.registry.catalog import digest


def evidence(a: Artifact, scenarios: list[str], controls: tuple[Artifact, ...] = ()) -> None:
    def identity(item: Artifact) -> dict[str, object]:
        assert file_digest(item.executable) == item.sha256
        return {
            "specification": item.plan.specification.model_dump(mode="json"),
            "plan": item.plan.identity,
            "assessment": file_digest(item.assessment),
            "build": item.build,
            "executable": item.sha256,
        }

    record = canonical(
        {
            "case": "paired-depth",
            "scenarios": scenarios,
            "driver": file_digest(paired_depth.__file__),
            "framing": file_digest(depth_peers.__file__),
            "pair": identity(a),
            "controls": [identity(c) for c in controls],
            "passed": True,
        }
    )
    print(record)
    with tempfile.NamedTemporaryFile(dir=a.assessment.parent, mode="w") as staging:
        staging.write(record)
        staging.flush()
        target = a.assessment.parent / f"case-{digest(record)}.json"
        try:
            os.link(staging.name, target)
        except FileExistsError:
            assert target.read_text() == record


def release(spec: Depth | DepthPair) -> Artifact:
    return asyncio.run(build(asyncio.run(resolve(spec))))


def test_paired_depth() -> None:
    prior = None
    modes: tuple[Mode, ...] = ("none", "direct", "prefix")
    for mode in modes:
        spec = paired(mode)
        pair = release(spec)
        singles = tuple(release(member) for member in spec.members)
        expected: Trace = {}
        for i, control in enumerate(singles):
            expected.update(run(control, "single", members=(i,), analytics=mode != "none"))
        scenarios = ["rpi-first", "ordinary-first"]
        for scenario in scenarios:
            assert run(pair, scenario, analytics=mode != "none") == expected
        if mode == "direct":
            prior = expected
        elif mode == "prefix":
            assert prior == expected
        evidence(pair, scenarios, singles)


@pytest.fixture(scope="module")
def prefix_pair() -> Artifact:
    return release(paired("prefix"))


def test_ordered_publication(prefix_pair: Artifact) -> None:
    # Pair and single controls use the same generator. Challenge the independent
    # oracle even if every generated control makes the same side-order mistake.
    with patch.object(paired_depth, "check_publication", wraps=check_publication) as checked:
        run(prefix_pair, "ordinary-first")
    assert checked.call_count == 4
    for call in checked.call_args_list:
        line, *args = call.args
        bid, ask = re.findall(r"Liquidity \{ .*?complete: false \}", line)
        for original, altered in (
            (f"({bid}, {ask})", f"({ask}, {bid})"),
            (f"({bid}, {ask})", f"({bid}, {ask}, {bid})"),
            ("exchange: Okx", "exchange: Bybit"),
            ("market: Spot", "market: Linear"),
            ("occupied: 1", "occupied: 2"),
            ("complete: false", "complete: true"),
            ("quote_scale: 2", "quote_scale: 3"),
            ("generation: 1, ordinal:", "generation: 2, ordinal:"),
        ):
            changed = line.replace(original, altered, 1)
            assert changed != line
            with pytest.raises(AssertionError):
                check_publication(changed, *args)


@pytest.mark.parametrize("scenario", FAILURES)
def test_depth_failure(scenario: str, prefix_pair: Artifact) -> None:
    pair = release(paired("prefix", ack_ms=500)) if scenario == "timeout" else prefix_pair
    run(pair, scenario)
    evidence(pair, [scenario])


@pytest.mark.parametrize("pipe", ["closed", "stalled"])
def test_depth_writer(pipe: str) -> None:
    pair = release(paired("prefix", limit=2048))
    writer_failure(pair, pipe)
    evidence(pair, [pipe])
