"""Private target execution, reattachment and failure boundaries without a remote host."""

import asyncio
import json
import os
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest

from forge.deployment import canonical_json, runner
from forge.deployment.release import write
from forge.features import reports, workloads
from forge.historical.engine import managed, process
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import OwnershipConflictError, acquire_file_lock
from forge.shared.paths import ProjectPaths
from forge.tests.integration.cli.test_replay import ROOT, install

PAPER = ROOT / "workshop/components/execution/examples/paper.json"


def setup(
    tmp_path: Path, *, program: str | None = None, deadline: int = 5
) -> tuple[Path, runner.Attempt]:
    source = ProjectPaths(tmp_path, tmp_path / "data")
    binary = install(source, "paper", program=program)
    pins = runner.Inputs(
        target="paper", executable=managed.checksum(binary), workload=managed.checksum(PAPER)
    )
    root = tmp_path / "target"
    runner.initialize(root, runner.Limits(artifacts=2, attempts=4))
    runner.stage(root, source, PAPER, inputs=pins)
    trial = runner.Trial(id=uuid4(), inputs=pins, host=runner.Host.local(), fee_bps=20)
    job = runner.Attempt(id=uuid4(), trial=trial, deadline_seconds=deadline)
    return root, job


@pytest.mark.engine
def test_disconnected_clients_and_parameter_only_trials(tmp_path: Path) -> None:
    root, job = setup(tmp_path)
    # A submitting interpreter exits. Another explicitly authorized owner runs one job.
    prefix = """import asyncio, sys
from pathlib import Path
from forge.deployment import runner
root=Path(sys.argv[1])
job=runner.Attempt.model_validate_json(sys.argv[2])
"""
    for command in (
        "assert runner.submit(root,job).state=='queued'",
        "assert asyncio.run(runner.execute(root,job)).state=='completed'",
    ):
        subprocess.run(
            [sys.executable, "-c", prefix + command, root, canonical_json(job).decode()],
            check=True,
            timeout=12,
        )
    status = runner.status(root, job)
    assert status.result_sha256
    result = runner.result(root, job, expected=status.result_sha256)
    assert isinstance(result.report, reports.Paper)
    assert (result.report.spent, result.report.filled, result.report.fee_1e4) == (997, 10, 19940)
    assert runner.cancel(root, job) == runner.submit(root, job) == status
    assert asyncio.run(runner.execute(root, job)) == status
    with pytest.raises(ValueError, match="pin mismatch"):
        runner.result(root, job, expected="0" * 64)
    # No workstation artifacts or managed installation are needed for a cache hit.
    none = tmp_path / "unavailable"
    runner.stage(root, ProjectPaths(none, none), none, inputs=job.trial.inputs)
    assert not none.exists()
    other = job.trial.model_copy(update={"id": uuid4(), "fee_bps": 10})
    next_job = runner.Attempt(id=uuid4(), trial=other)
    runner.submit(root, next_job)
    assert asyncio.run(runner.execute(root, next_job)).state == "completed"
    next_result = runner.result(root, next_job)
    assert isinstance(next_result.report, reports.Paper) and next_result.report.fee_1e4 == 9970
    assert result.input_sha256 != next_result.input_sha256
    assert result.executable_sha256 == next_result.executable_sha256
    path = root / "attempts" / str(job.id) / "result.json"
    write(path, path.read_bytes().replace(b"19940", b"19941"), 0o400)
    with pytest.raises(ValueError, match="Invalid trial result"):
        runner.result(root, job)


@pytest.mark.engine
@pytest.mark.asyncio
async def test_spectra_trial(tmp_path: Path) -> None:
    source = ProjectPaths(tmp_path, tmp_path / "data")
    binary = install(source, "spectra")
    workload = tmp_path / "ticks.json"
    workload.write_text(
        json.dumps(
            {
                "version": 1,
                "stream": "test:spot:BTCUSD",
                "price_scale": 2,
                "quantity_scale": 3,
                "sampling": "ticks",
                "threshold": 2,
                "trades": [
                    {"time_ns": 1, "price": 10, "quantity": 3, "side": "buy"},
                    {"time_ns": 2, "price": 11, "quantity": 2, "side": "sell"},
                ],
            }
        )
    )
    target = tmp_path / "isolated"
    runner.initialize(target)
    inputs = runner.Inputs(
        target="spectra", executable=managed.checksum(binary), workload=managed.checksum(workload)
    )
    runner.stage(target, source, workload, inputs=inputs)
    job = runner.Attempt(
        id=uuid4(),
        trial=runner.Trial(id=uuid4(), inputs=inputs, host=runner.Host.local(), threshold=1),
    )
    runner.submit(target, job)
    assert (await runner.execute(target, job)).state == "completed"
    receipt = runner.result(target, job)
    assert isinstance(receipt.report, reports.Spectra)
    assert [(bar.available_ns, bar.notional, bar.delta) for bar in receipt.report.bars] == [
        (1, 30, 3),
        (2, 22, -2),
    ]
    with pytest.raises(ValueError, match="paper"):
        runner.Trial(id=uuid4(), inputs=inputs, host=runner.Host.local(), latency_ms=1)


def test_pins_capacity_and_retries(tmp_path: Path) -> None:
    root, job = setup(tmp_path, program="exit 9")
    assert runner.submit(root, job).state == "queued"
    assert runner.cancel(root, job).state == "cancelled"
    assert asyncio.run(runner.execute(root, job)).state == "cancelled"
    changed = job.trial.model_copy(update={"fee_bps": 12})
    with pytest.raises(ValueError, match="Attempt identity"):
        runner.submit(root, job.model_copy(update={"trial": changed}))
    with pytest.raises(ValueError, match="Retry changed"):
        runner.submit(root, runner.Attempt(id=uuid4(), trial=changed))
    other = tmp_path / "other.json"
    other.write_bytes(PAPER.read_bytes() + b"\n")
    with pytest.raises(ValueError, match="artifacts capacity"):
        runner.stage(
            root,
            ProjectPaths(tmp_path, tmp_path),
            other,
            inputs=job.trial.inputs.model_copy(update={"workload": managed.checksum(other)}),
        )
    retry = job.model_copy(update={"id": uuid4()})
    runner.submit(root, retry)
    assert asyncio.run(runner.execute(root, retry)).failure == "engine"
    assert runner.reconcile(root, retry).state == "failed"
    with pytest.raises(ValueError, match="No committed"):
        runner.result(root, retry)
    with pytest.raises(ValueError, match="Attempt identity"):
        runner.cancel(root, job.model_copy(update={"deadline_seconds": 1}))


def test_changed_artifacts_and_host_are_refused(tmp_path: Path) -> None:
    root, job = setup(tmp_path, program="exit 1")
    trial = job.trial
    drift = trial.host.model_copy(update={"node": "another-host"})
    with (
        patch.object(runner.Host, "local", return_value=drift),
        pytest.raises(ValueError, match="placement"),
    ):
        runner.submit(root, job)
    runner.submit(root, job)
    cached = root / "artifacts" / f"{trial.inputs.workload}.json"
    write(cached, cached.read_bytes() + b" ", 0o400)
    failed = asyncio.run(runner.execute(root, job))
    assert failed.failure == "configuration" and failed.cause == "invalid-input"
    assert failed.returncode is None
    write(cached, PAPER.read_bytes(), 0o400)
    executable = (
        root / "artifacts" / f"paper-{trial.inputs.executable}" / ".bin" / "marketforge-paper"
    )
    retry = job.model_copy(update={"id": uuid4()})
    runner.submit(root, retry)
    write(executable, b"changed", 0o500)
    with patch.object(workloads, "supervise", side_effect=AssertionError):
        failed = asyncio.run(runner.execute(root, retry))
    assert failed.failure == "configuration" and failed.cause == "executable"
    assert failed.returncode is None and failed == runner.status(root, retry)
    with pytest.raises(MarketForgeError, match="checksum_mismatch"):
        runner.submit(root, job.model_copy(update={"id": uuid4()}))


@pytest.mark.asyncio
@pytest.mark.parametrize("operation", ["cancel", "interrupt", "timeout"])
async def test_supervisor_retires_owned_process(tmp_path: Path, operation: str) -> None:
    root, job = setup(
        tmp_path, program="exec sleep 20", deadline=1 if operation == "timeout" else 10
    )
    runner.submit(root, job)
    started = asyncio.Event()
    tracked: list[asyncio.subprocess.Process] = []
    track = process.track_until_exit

    def on_launch(child: asyncio.subprocess.Process, waiting: asyncio.Task[int]) -> None:
        tracked.append(child)
        track(child, waiting)
        started.set()

    with patch.object(process, "track_until_exit", side_effect=on_launch):
        active = asyncio.create_task(runner.execute(root, job))
        await asyncio.wait_for(started.wait(), 5)
        assert runner.status(root, job).state == "running"
        with pytest.raises(OwnershipConflictError):
            runner.reconcile(root, job)
        if operation == "cancel":
            assert runner.cancel(root, job).state == "running"
            assert (await asyncio.wait_for(active, 5)).state == "cancelled"
        elif operation == "interrupt":
            active.cancel()
            with pytest.raises(asyncio.CancelledError):
                await asyncio.wait_for(active, 5)
            assert runner.status(root, job).state == "interrupted"
        else:
            failed = await asyncio.wait_for(active, 5)
            assert failed.failure == "timeout" and failed.cause == "deadline"
            assert failed.returncode == tracked[0].returncode is not None
    (child,) = tracked
    assert child.returncode is not None
    assert runner.status(root, job).returncode == child.returncode
    with pytest.raises(ProcessLookupError):
        os.kill(child.pid, 0)
    with acquire_file_lock(root / "owner.lock"):
        pass


@pytest.mark.asyncio
async def test_child_keeps_reservation_after_owner_loss(tmp_path: Path) -> None:
    source = ProjectPaths(tmp_path, tmp_path / "data")
    install(source, "paper", program="exec sleep 20")
    lock = tmp_path / "owner.lock"
    with acquire_file_lock(lock) as owner:
        started = asyncio.Event()

        def launched(*_: object) -> None:
            started.set()

        with patch.object(process, "track_until_exit", side_effect=launched):
            task = asyncio.create_task(
                workloads.run(source, "paper", {"version": 1}, owner_fd=owner.fileno())
            )
            await asyncio.wait_for(started.wait(), 5)
    try:
        with pytest.raises(OwnershipConflictError), acquire_file_lock(lock):
            pytest.fail("The engine outlived its reservation")
    finally:
        task.cancel()
        with pytest.raises(asyncio.CancelledError):
            await asyncio.wait_for(task, 5)
    with acquire_file_lock(lock):
        pass
    with pytest.raises(MarketForgeError, match="pin mismatch"):
        await workloads.run(source, "paper", {"version": 1}, expected_executable="0" * 64)


@pytest.mark.engine
@pytest.mark.asyncio
async def test_uncommitted_receipt_does_not_authorize_reexecution(tmp_path: Path) -> None:
    root, job = setup(tmp_path)
    runner.submit(root, job)

    def simulate_loss(path: Path, data: bytes, mode: int = 0o600) -> None:
        if path.name == "status.json" and b'"completed"' in data:
            raise OSError("lost approval")
        write(path, data, mode)

    with (
        patch.object(runner, "write", side_effect=simulate_loss),
        pytest.raises(OSError, match="lost approval"),
    ):
        await runner.execute(root, job)
    assert runner.status(root, job).state == "running"
    assert runner.reconcile(root, job).state == "interrupted"
    assert (await runner.execute(root, job)).state == "interrupted"
    with pytest.raises(ValueError, match="No committed"):
        runner.result(root, job)


def test_reject_incompatible_pins_without_changing_caches(tmp_path: Path) -> None:
    root = tmp_path / "target"
    runner.initialize(root)
    with pytest.raises(FileExistsError):
        runner.initialize(root)
    source = ProjectPaths(tmp_path, tmp_path / "data")
    binary = install(source, "paper", program="exit 9")
    pins = runner.Inputs(
        target="paper", executable=managed.checksum(binary), workload=managed.checksum(PAPER)
    )
    with pytest.raises(ValueError, match="Executable digest"):
        runner.stage(root, source, PAPER, inputs=pins.model_copy(update={"executable": "1" * 64}))
    assert not list((root / "artifacts").iterdir())
    wrong = pins.model_copy(update={"workload": "1" * 64})
    with pytest.raises(ValueError, match="Workload digest"):
        runner.stage(root, source, PAPER, inputs=wrong)
    assert not (root / "artifacts" / f"{wrong.workload}.json").exists()
    runner.stage(root, source, PAPER, inputs=pins)
    image = root / "artifacts" / f"{pins.target}-{pins.executable}"
    before = image.stat().st_ino
    (root / "artifacts" / f"{pins.workload}.json").unlink()
    (root / "artifacts" / f"{pins.workload}.json").symlink_to(PAPER)
    with pytest.raises(OSError):
        runner.stage(root, source, PAPER, inputs=pins)
    assert image.stat().st_ino == before


def test_reject_corrupt_cancellation_and_status(tmp_path: Path) -> None:
    root, job = setup(tmp_path, program="exit 9")
    runner.submit(root, job)
    folder = root / "attempts" / str(job.id)
    (folder / "cancel").write_text("0" * 64)
    with pytest.raises(ValueError, match="Cancellation"):
        asyncio.run(runner.execute(root, job))
    assert runner.status(root, job).state == "queued"
    state_path = folder / "status.json"
    state_path.write_bytes(state_path.read_bytes().replace(b'"queued"', b'"completed"'))
    with pytest.raises(ValueError, match="Inconsistent"):
        runner.status(root, job)


@pytest.mark.engine
@pytest.mark.asyncio
async def test_cache_retirement_preserves_private_attempt_evidence(tmp_path: Path) -> None:
    root, job = setup(tmp_path)
    pins = job.trial.inputs
    assert runner.cached(root, pins) == {"executable", "workload"}
    runner.submit(root, job)
    with pytest.raises(ValueError, match="pending"):
        runner.evict(root, pins, "executable")
    with pytest.raises(ValueError, match="pending"):
        runner.evict(root, pins, "workload")
    state = await runner.execute(root, job)
    assert state.result_sha256
    runner.evict(root, pins, "workload")
    assert runner.cached(root, pins) == {"executable"}
    runner.evict(root, pins, "executable")
    assert not runner.cached(root, pins)
    receipt = runner.result(root, job, expected=state.result_sha256)
    assert isinstance(receipt.report, reports.Paper) and receipt.report.filled == 10


@pytest.mark.engine
@pytest.mark.asyncio
async def test_relative_target_root(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.chdir(tmp_path)
    root, job = setup(Path("."))
    assert not root.is_absolute()
    assert runner.submit(root, job).state == "queued"
    state = await runner.execute(root, job)
    assert state.state == "completed", state
    assert runner.result(root, job).report == runner.result(tmp_path / root, job).report


@pytest.mark.parametrize(
    ("program", "failure", "cause", "code"),
    [
        ("echo private >&2; exit 7", "engine", "process-exit", 7),
        ("kill -TERM $$", "engine", "process-exit", -15),
        ("echo private", "correctness", "invalid-report", 0),
        ("""echo '{"version":1,"private":true}'""", "correctness", "invalid-report", 0),
    ],
)
def test_failure_diagnostics_survive_reattachment(
    tmp_path: Path, program: str, failure: str, cause: str, code: int
) -> None:
    root, job = setup(tmp_path, program=program)
    runner.submit(root, job)
    status = asyncio.run(runner.execute(root, job))
    assert status.state == "failed" and status.failure == failure
    assert status.cause == cause and status.returncode == code
    assert status.result_sha256 is None
    assert runner.status(root, job) == runner.submit(root, job) == status
    folder = root / "attempts" / str(job.id)
    data = (folder / "status.json").read_bytes()
    assert data == canonical_json(status) and len(data) < 512
    assert b"private" not in data and str(root).encode() not in data
    assert {file.name for file in folder.iterdir()} == {"status.json", "request.json"}
    with pytest.raises(ValueError, match="No committed"):
        runner.result(root, job)
    with pytest.raises(ValueError, match="return code"):
        runner.Status.model_validate({**status.model_dump(), "returncode": 0 if code else 1})
    with pytest.raises(ValueError, match="failure cause"):
        runner.Status.model_validate({**status.model_dump(), "cause": "invalid-input"})


def test_legacy_failure_remains_readable(tmp_path: Path) -> None:
    root, job = setup(tmp_path, program="exit 9")
    queued = runner.submit(root, job)
    legacy = {
        "attempt": job.pin,
        "failure": "engine",
        "input_sha256": queued.input_sha256,
        "result_sha256": None,
        "state": "failed",
    }
    raw = json.dumps(legacy, sort_keys=True, separators=(",", ":")).encode()
    write(root / "attempts" / str(job.id) / "status.json", raw)
    recovered = runner.status(root, job)
    assert recovered.cause is None and recovered.returncode is None
    assert canonical_json(recovered) == raw


def test_capture_limit_is_not_a_valid_report(tmp_path: Path) -> None:
    root, job = setup(tmp_path, program="echo abc")
    runner.submit(root, job)
    with patch.object(workloads, "_REPORT_LIMIT", 4):
        failed = asyncio.run(runner.execute(root, job))
    assert failed.failure == "resource" and failed.cause == "report-limit"
    assert failed.returncode == 0 and failed.result_sha256 is None


def test_wrong_receipt_envelope(tmp_path: Path) -> None:
    root, job = setup(tmp_path, program="exit 0")
    runner.submit(root, job)
    with patch.object(workloads, "run", return_value={"schema_version": 2}):
        failed = asyncio.run(runner.execute(root, job))
    assert failed.failure == "correctness" and failed.cause == "invalid-report"
    assert failed.returncode == 0 and failed.result_sha256 is None
