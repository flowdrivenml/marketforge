"""One-generation Bybit REST replacement and pending-request retirement on the queued writer."""

import asyncio
from pathlib import Path
from unittest.mock import Mock, patch

import pytest

from workshop.builder import composition_history, recovery_verification
from workshop.builder.artifact import Artifact
from workshop.builder.plan import resolve
from workshop.conformance import bybit_reset, observations, recovery_cases, recovery_peer
from workshop.conformance.evidence import Outcome
from workshop.conformance.test_history import PAIR, Session, Store
from workshop.conformance.test_retirement import Gate, unchanged


@pytest.mark.asyncio
async def test_queued_lifecycle() -> None:
    direct = await resolve(bybit_reset.fixture("direct"))
    prefix = bybit_reset.fixture("prefix")
    writer = await resolve(prefix.model_copy(update={"placement": "writer"}))
    inline = await resolve(prefix)
    session = recovery_cases.Session(recording=True)
    with pytest.raises(ValueError, match="matching"):
        await recovery_verification.complete(direct, writer, session)

    # Each run checks sequence, generation/ordinal, bounded coverage, both exact sides
    # (bid quote 2000 then 5000, ask quote 4800), revocation, drain and process exit.
    with patch.object(recovery_peer, "run", wraps=recovery_peer.run) as peer:
        (reset,) = await recovery_verification.verify(
            direct, writer, session, cases=("reset",), queued=True, reuse=False
        )
        assert reset.outcome == Outcome.PASSED, reset.detail
        report = await recovery_verification.complete(direct, writer, session, queued=True)
        assert report.complete, [(r.scope.name, r.outcome, r.detail) for r in report.results]
        assert [(r.scope.name, r.reused) for r in report.results] == [
            ("reset", True),
            ("replacement_close", False),
        ]
        assert [(call.args[0].plan, call.args[1]) for call in peer.call_args_list] == [
            (direct, "reset"),
            (writer, "reset"),
            (direct, "replacement_close"),
            (writer, "replacement_close"),
        ]

    archive = Store()
    receipts = (
        *await session.archive_next(archive.connection),
        *await session.archive_next(archive.connection),
    )
    assert len(receipts) == 2
    with patch.object(recovery_peer, "run", side_effect=AssertionError("unexpected peer")) as peer:
        # Use a checked synthetic error on an actual inline obligation. It must remain
        # readable on its own path without attributing that outcome to the queued writer.
        old = await recovery_verification.verify(
            direct, inline, recovery_cases.Session(), cases=("reset",), reuse=True
        )
        legacy = Session(recording=True)
        await legacy.issue((old[0].scope,), Outcome.EXECUTION_ERROR)
        (old_receipt,) = await legacy.archive_next(archive.connection)
        supplied = (old_receipt, *receipts)
        rows = archive.rows.copy()
        with patch.object(archive, "execute", wraps=archive.execute) as io:
            checked = await composition_history.inspect_recovery(
                direct, writer, archive.connection, supplied, queued=True
            )
            previous = await composition_history.inspect_recovery(
                direct, inline, archive.connection, supplied
            )
            assert io.await_count and all(
                call.args[0].startswith("SELECT") for call in io.await_args_list
            )
        assert archive.rows == rows
        assert checked.outside == (old_receipt,) and previous.outside == receipts
        assert tuple(o.case for o in checked.obligations) == tuple(r.scope for r in report.results)
        for obligation, receipt in zip(checked.obligations, receipts, strict=True):
            (attempt,) = obligation.attempts
            assert attempt.receipt == receipt and attempt.observation.outcome == Outcome.PASSED
        (adverse,) = (a for o in previous.obligations for a in o.attempts)
        assert (
            adverse.receipt == old_receipt
            and adverse.observation.outcome == Outcome.EXECUTION_ERROR
        )
        fresh = await recovery_verification.verify(
            direct, writer, recovery_cases.Session(), queued=True, reuse=True
        )
        assert tuple(r.scope for r in fresh) == tuple(o.case for o in checked.obligations)
        assert all(r.outcome == Outcome.NOT_VERIFIED for r in fresh)
        warm = await recovery_verification.complete(direct, writer, session, queued=True)
        assert warm.complete and all(r.reused for r in warm.results)
        peer.assert_not_called()


@pytest.mark.asyncio
async def test_queued_retirement(tmp_path: Path) -> None:
    direct = Mock(spec=Artifact, plan=await resolve(bybit_reset.fixture("direct")))
    prefix = bybit_reset.fixture("prefix").model_copy(update={"placement": "writer"})
    writer = Mock(spec=Artifact, plan=await resolve(prefix))
    adapter = tmp_path / "adapter"
    adapter.write_text("original")
    args = direct, writer, ("replacement_close",), str(adapter)
    session = recovery_cases.Session(recording=True)

    async def drift() -> None:
        adapter.write_text("changed")

    with patch.object(observations, "subject", return_value=PAIR):
        gate = Gate()
        with patch.object(recovery_peer, "run", side_effect=gate.hold) as run:
            await gate.cancel(
                asyncio.create_task(
                    session.evaluate(*args, queued=True, reuse=False, recheck=unchanged)
                )
            )
            run.assert_called_once()
        with patch.object(recovery_peer, "run", return_value=()):
            with pytest.raises(ValueError, match="scope changed"):
                await session.evaluate(*args, queued=True, reuse=False, recheck=drift)
        adapter.write_text("original")
        (miss,) = await session.evaluate(*args, queued=True, reuse=True, recheck=unchanged)
        assert miss.outcome == Outcome.NOT_VERIFIED
        assert not await session.archive_next(Store().connection)
