"""A loaded oracle cannot certify a different on-disk implementation."""

import asyncio
import importlib.util
import sys
from pathlib import Path
from unittest.mock import Mock, patch

import pytest

from workshop.builder.artifact import Artifact
from workshop.conformance import observations, paired_cases, paired_depth
from workshop.conformance.evidence import Outcome
from workshop.conformance.sources import LoadedSource


@pytest.mark.asyncio
async def test_loaded_oracle(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = tmp_path / "copied_oracle.py"
    original = await asyncio.to_thread(Path(paired_depth.__file__).read_bytes)
    source.write_bytes(original)
    spec = importlib.util.spec_from_file_location("copied_oracle", source)
    assert spec and spec.loader
    oracle = importlib.util.module_from_spec(spec)
    monkeypatch.setitem(sys.modules, spec.name, oracle)
    spec.loader.exec_module(oracle)
    monkeypatch.setattr(paired_cases, "paired_depth", oracle)

    def revise() -> None:
        source.write_bytes(original + b"\nACK_MS = 9999\n")

    async def unchanged() -> None:
        pass

    async def drift() -> None:
        revise()

    session = paired_cases.Session(recording=True)
    artifact = Mock(spec=Artifact)
    subject = observations.Subject("selection", "assessment", "build", "executable")
    args = artifact, (), "release", ("wrong-ack",), __file__
    with (
        patch.object(observations, "subject", return_value=subject),
        patch.object(oracle, "run") as peer,
    ):
        revise()
        with pytest.raises(ValueError, match="source changed"):
            await session.evaluate(*args, reuse=False, recheck=unchanged)
        peer.assert_not_called()
        source.write_bytes(original)
        with pytest.raises(ValueError, match="source changed"):
            await session.evaluate(*args, reuse=False, recheck=drift)
        peer.assert_called_once()
        source.write_bytes(original)
        (missing,) = await session.evaluate(*args, reuse=True, recheck=unchanged)
        assert missing.outcome == Outcome.NOT_VERIFIED
        assert await session.archive_next(Mock()) == ()
        (passed,) = await session.evaluate(*args, reuse=False, recheck=unchanged)
        assert passed.outcome == Outcome.PASSED
        revise()
        with pytest.raises(ValueError, match="source changed"):
            await session.evaluate(*args, reuse=True, recheck=unchanged)
        assert peer.call_count == 2


def test_harness_uses_loaded_helper(tmp_path: Path) -> None:
    helper = tmp_path / "helper.py"
    helper.write_text("LIMIT = 1")
    loaded = LoadedSource(str(helper))
    # A caller-supplied fixture path is refreshed normally. The imported
    # helper also has to agree with the code retained by this interpreter.
    assert observations.harness_digest(helper) == observations.harness_digest(loaded)
    helper.write_text("LIMIT = 2")
    with pytest.raises(ValueError, match="source changed"):
        observations.harness_digest(loaded)
    assert observations.harness_digest(helper) == observations.harness_digest(
        LoadedSource(str(helper))
    )


def test_fixed_obligations() -> None:
    from collections.abc import MutableMapping
    from typing import cast

    from workshop.conformance import (
        bybit_reset,
        hybrid_cases,
        okx_pair_cases,
        recovery_peer,
        shared_trio_cases,
        trade_cases,
        trade_driver,
        trio_cases,
    )

    first, second = shared_trio_cases.Session(), shared_trio_cases.Session()
    spec = trade_driver.selection("json", False, 3, isolated=1).model_copy(
        update={"allocation": "shared_trio", "frame_limit": 3}
    )
    before = second.suite.fixture(spec)
    assert len(before[1]) == 6 and "Short" in before[1]
    for inventory in (
        first.suite.expected,
        hybrid_cases.SUITE.expected,
        trio_cases.SUITE.expected,
        okx_pair_cases.SUITE.expected,
        trade_cases.WRITERS,
        recovery_peer.SCRIPTS,
        recovery_peer.INITIAL,
        bybit_reset.SCRIPTS,
        bybit_reset.HANDOFF,
        paired_depth.FAILURES,
    ):
        with pytest.raises(TypeError):
            del cast(MutableMapping[str, object], inventory)[next(iter(inventory))]
    assert second.suite.fixture(spec) == before
    caller = dict(first.suite.expected)
    suite = trade_cases.Suite("shared_trio", first.suite.test, caller, first.suite.source)
    del caller["Short"]
    assert suite.fixture(spec) == before
