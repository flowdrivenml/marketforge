"""Run typed Rust subjects through the same bounded API as notebook and CLI consumers."""

import asyncio
import hashlib
import json
import os
import shutil
from decimal import Decimal
from pathlib import Path
from unittest.mock import patch

import pytest

from docs.content.examples.notebooks import dataset_fixtures
from forge.cli.main import main
from forge.features import workloads
from forge.features.trades import individual_trades
from forge.historical.engine import managed, process
from forge.lab import Research, StreamRequest, projects
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths

ROOT = Path(__file__).resolve().parents[4]


def install(paths: ProjectPaths, name: str, *, program: str | None = None) -> Path:
    (target,) = managed.select(name)
    paths.bin_dir.mkdir(exist_ok=True)
    path = paths.bin_dir / target.installed_filename
    if program is not None:
        path.write_text("#!/bin/sh\n" + program)
        path.chmod(0o755)
    else:
        directory = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        source = directory / "debug" / target.binary
        if not source.exists():
            pytest.skip(f"Requires a local debug build of {target.binary}")
        shutil.copy2(source, path)
    (paths.bin_dir / "manifest.json").write_text(
        json.dumps({"schema_version": 1, "targets": {name: {"sha256": managed.checksum(path)}}})
    )
    return path


@pytest.mark.engine
def test_backtest_replay_cli(workspace: Path, capsys: pytest.CaptureFixture[str]) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    binary = install(paths, "paper")
    workload = ROOT / "workshop/components/execution/examples/paper.json"
    args = ["--project-root", str(workspace), "--json", "research", "replay", "paper"]
    assert main([*args, str(workload)]) == 0
    receipt = json.loads(capsys.readouterr().out)
    result = receipt["report"]
    assert receipt["executable_sha256"] == managed.checksum(binary)
    assert (result["filled"], result["spent"], result["fee_1e4"], result["reserved"]) == (
        10,
        997,
        9970,
        0,
    )
    request = json.loads(workload.read_bytes())
    request["mode"] = "paper"
    paper = asyncio.run(workloads.run(paths, "paper", request))
    assert paper["report"] == {**result, "mode": "paper"}
    assert paper["input_sha256"] != receipt["input_sha256"]
    request["events"][0]["time_ms"] = 3
    with pytest.raises(MarketForgeError, match="exit"):
        asyncio.run(workloads.run(paths, "paper", request))
    binary.write_text("changed")
    assert main([*args, str(workload)]) == 2
    assert "checksum_mismatch" in json.loads(capsys.readouterr().err)["error"]["message"]


@pytest.mark.engine
@pytest.mark.parametrize("relative", ["normalized/101", "merged/501"])
def test_scoped_spectra(workspace: Path, relative: str) -> None:
    pytest.importorskip("pyarrow")
    paths = ProjectPaths.resolve(root=workspace)
    projects.initialize(paths, "flow")
    project = Research.open("flow", root=workspace)
    install(paths, "spectra")
    with patch.object(dataset_fixtures, "PRICE", Decimal("3456.01")):
        dataset_fixtures.build(paths.data_root)
    request = StreamRequest(
        stream_id="binance.linear.perpetual.ETHUSDT.trades",
        kind="trades",
        instrument_id=dataset_fixtures.ID_BASE,
        instrument_namespace=dataset_fixtures.NAMESPACE,
        start=dataset_fixtures.START,
        end=dataset_fixtures.START + 1,
    )
    rows = project.select(paths.data_root / "datasets" / relative, request)
    with pytest.raises(ValueError, match="exactly"):
        individual_trades(rows, price_scale=1, quantity_scale=3, sampling="ticks", threshold=1)
    config = individual_trades(rows, price_scale=2, quantity_scale=3, sampling="ticks", threshold=1)
    receipt = asyncio.run(workloads.run(paths, "spectra", config))
    report = receipt["report"]
    assert report["stream"] == request.stream_id
    assert len(report["bars"]) == 1 and report["partial"] is None
    bar = report["bars"][0]
    assert bar["available_ns"] == request.start
    assert bar["delta"] == 125 and bar["notional"] == 345601 * 125
    assert (
        receipt["input_sha256"]
        == hashlib.sha256(
            json.dumps(config, separators=(",", ":"), sort_keys=True).encode()
        ).hexdigest()
    )


def test_refuse_ambiguous_request(workspace: Path) -> None:
    sample = workspace / "request.json"
    for value in (
        '{"version":1,"version":1}',
        '{"version":true}',
        '{"version":1,"x":1.2}',
        '{"version":1,"x":NaN}',
        '{"version":1,"x":[{"side":"buy","side":"sell"}]}',
    ):
        sample.write_text(value)
        with pytest.raises(MarketForgeError):
            workloads.read("spectra", sample)
    sample.unlink()
    os.mkfifo(sample)
    with pytest.raises(MarketForgeError, match="regular"):
        workloads.read("spectra", sample)


@pytest.mark.asyncio
async def test_failed_or_wrong_engine(workspace: Path) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    request = {"version": 1, "mode": "paper"}
    for program, detail in [
        ("exit 7", "exit 7"),
        ("echo hello", "engine report"),
        ('echo \'{"version":1,"mode":"replay"}\'', "does not match"),
        ("exec sleep 60", "timed out"),
    ]:
        install(paths, "paper", program=program)
        with pytest.raises(MarketForgeError, match=detail):
            await workloads.run(paths, "paper", request, deadline_seconds=0.25)
    assert not list(paths.root.glob("*.log"))


@pytest.mark.asyncio
@pytest.mark.engine
async def test_workspace_replay_and_cancellation(workspace: Path) -> None:
    from forge.tests.unit.tui.test_build_views import workspace as shell
    from forge.tui.actions import BY_KEY, Values
    from forge.tui.controller import document

    app = shell(workspace)
    paths = app.context.paths
    action = BY_KEY["research replay"]
    sample = ROOT / "workshop/components/execution/examples/paper.json"
    values: Values = {"target": "paper", "reference": str(sample)}
    assert action.arguments(values) == ["research", "replay", "paper", str(sample)]
    install(paths, "paper", program="exec sleep 60")
    track = process.track_until_exit
    started = asyncio.Event()
    tracked: list[asyncio.subprocess.Process] = []

    def observe_launch(child: asyncio.subprocess.Process, waiting: asyncio.Task[int]) -> None:
        track(child, waiting)
        tracked.append(child)
        started.set()

    with patch.object(process, "track_until_exit", side_effect=observe_launch):
        task = app.controller.launch(action, values)
        await asyncio.wait_for(started.wait(), 5)
        await app.controller.cancel()
    assert (await task).state == "interrupted"
    (child,) = tracked
    assert child.returncode is not None
    with pytest.raises(ProcessLookupError):
        os.kill(child.pid, 0)
    install(paths, "paper")
    result = await app.controller.launch(action, values)
    assert document(document(result.result).get("report"))["spent"] == 997


def test_unrequested_termination_is_a_cli_failure(
    workspace: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    workload = ROOT / "workshop/components/execution/examples/paper.json"
    for program, code in [("exit 130", 130), ("kill -TERM $$", -15)]:
        install(paths, "paper", program=program)
        assert (
            main(
                [
                    "--project-root",
                    str(workspace),
                    "--json",
                    "research",
                    "replay",
                    "paper",
                    str(workload),
                ]
            )
            == 2
        )
        assert f"exit {code}" in json.loads(capsys.readouterr().err)["error"]["message"]


@pytest.mark.asyncio
async def test_malformed_report_rows(workspace: Path) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    request = {"version": 1, "mode": "paper"}
    valid = dict(request, trace=[], filled=0, spent=0, reserved=0, fee_1e4=0, status="waiting")
    for field, value in (
        ("trace", [False]),
        ("filled", -1),
        ("spent", True),
        ("status", "rejected"),
        ("fee_1e4", 2**128),
    ):
        body = json.dumps({**valid, field: value})
        install(paths, "paper", program=f"echo '{body}'")
        with pytest.raises(MarketForgeError, match="v1 contract"):
            await workloads.run(paths, "paper", request)
    config = {
        "version": 1,
        "stream": "demo",
        "price_scale": 2,
        "quantity_scale": 2,
        "sampling": "ticks",
        "threshold": 2,
    }
    for bars, partial in (([{"delta": None}], None), ([], 3)):
        body = json.dumps(dict(config, bars=bars, partial=partial))
        install(paths, "spectra", program=f"echo '{body}'")
        with pytest.raises(MarketForgeError, match="v1 contract"):
            await workloads.run(paths, "spectra", config)


@pytest.mark.asyncio
@pytest.mark.engine
async def test_conserve_source_observations_and_execution_ledger(workspace: Path) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    ticks = [{"time_ns": i, "price": 13, "quantity": 2, "side": "sell"} for i in (1, 2, 4)]
    trades = {
        "version": 1,
        "stream": "example",
        "price_scale": 2,
        "quantity_scale": 3,
        "sampling": "time_ns",
        "threshold": 2,
        "trades": ticks,
    }
    install(paths, "spectra")
    bars = (await workloads.run(paths, "spectra", trades))["report"]
    assert bars["partial"]["ticks"] == 1 and bars["bars"][0]["available_ns"] == 4
    changed_bars: list[dict[str, object]] = [
        {"bars": []},
        {"partial": None},
        {"bars": [{**bars["bars"][0], "available_ns": 3}]},
    ]
    for changes in changed_bars:
        body = json.dumps({**bars, **changes})
        install(paths, "spectra", program=f"echo '{body}'")
        with pytest.raises(MarketForgeError, match="v1 contract"):
            await workloads.run(paths, "spectra", trades)
    offer = workloads.read("paper", ROOT / "workshop/components/execution/examples/paper.json")
    install(paths, "paper")
    order = (await workloads.run(paths, "paper", offer))["report"]
    install(paths, "paper", program=f"echo '{json.dumps(order)}'")
    with pytest.raises(MarketForgeError, match="v1 contract"):
        await workloads.run(paths, "paper", {**offer, "max_position": 9})
    lowered = [{**order["trace"][0], "price": 98}, *order["trace"][1:]]
    ledger_changes: list[dict[str, object]] = [
        {"spent": 995},
        {"fee_1e4": 1},
        {"reserved": 10},
        {"trace": []},
        {"filled": 9},
        {"trace": lowered},
    ]
    for change in ledger_changes:
        body = json.dumps({**order, **change})
        install(paths, "paper", program=f"echo '{body}'")
        with pytest.raises(MarketForgeError, match="v1 contract"):
            await workloads.run(paths, "paper", offer)

    zero = {**offer, "latency_ms": 0}
    immediate = [*order["trace"]]
    immediate[1] = {**immediate[1], "time_ms": 0, "available_ms": 0}
    zero["events"] = [{**offer["events"][0], "ask": 99, "size": 3}, *offer["events"][1:]]
    install(paths, "paper", program=f"echo '{json.dumps({**order, 'trace': immediate})}'")
    with pytest.raises(MarketForgeError, match="v1 contract"):
        await workloads.run(paths, "paper", zero)
    offer["events"][1]["signal"] = "gap"
    install(paths, "paper", program=f"echo '{json.dumps(order)}'")
    with pytest.raises(MarketForgeError, match="v1 contract"):
        await workloads.run(paths, "paper", offer)


@pytest.mark.asyncio
@pytest.mark.engine
@pytest.mark.parametrize(
    ("sampling", "threshold"),
    [
        ("ticks", 2),
        ("volume", 4),
        ("notional", 52),
        ("time_ns", 2),
        ("tick_imbalance", 2),
        ("volume_imbalance", 4),
        ("notional_imbalance", 52),
    ],
)
async def test_first_crossing_cannot_be_hidden_by_a_balanced_tail(
    workspace: Path, sampling: str, threshold: int
) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    ticks = [
        {"time_ns": i, "price": 13, "quantity": 2, "side": side}
        for i, side in enumerate(("sell", "sell", "buy", "buy"), 1)
    ]
    request = {
        "version": 1,
        "stream": "example",
        "price_scale": 2,
        "quantity_scale": 2,
        "sampling": sampling,
        "threshold": threshold,
        "trades": ticks,
    }
    install(paths, "spectra")
    report = (await workloads.run(paths, "spectra", request))["report"]
    assert report["bars"][0]["ticks"] == 2
    assert report["bars"][0]["available_ns"] == (3 if sampling == "time_ns" else 2)
    # Exact OHLC and every total agree even though a required closure is absent.
    unclosed = (await workloads.run(paths, "spectra", {**request, "threshold": 1000}))["report"]
    assert unclosed["partial"]["delta"] == 0
    body = json.dumps({**unclosed, "threshold": threshold})
    install(paths, "spectra", program=f"echo '{body}'")
    with pytest.raises(MarketForgeError, match="v1 contract"):
        await workloads.run(paths, "spectra", request)


@pytest.mark.asyncio
@pytest.mark.engine
async def test_paper_cancellation_and_terminal_evidence(workspace: Path) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    offer = workloads.read("paper", ROOT / "workshop/components/execution/examples/paper.json")
    events = offer["events"]
    stop = {**offer, "events": [events[0], {**events[1], "signal": "stop"}]}
    lost = {**offer, "events": [{**events[0], "signal": "lose_placement"}, *events[1:]]}
    resume = {
        **offer,
        "policy": "direct",
        "events": [
            events[0],
            {**events[1], "signal": "gap"},
            {**events[2], "signal": "resume"},
            events[3],
        ],
    }
    install(paths, "paper")
    stopped = (await workloads.run(paths, "paper", stop))["report"]
    uncertain = (await workloads.run(paths, "paper", lost))["report"]
    resumed = (await workloads.run(paths, "paper", resume))["report"]
    successful = (await workloads.run(paths, "paper", offer))["report"]
    assert uncertain["status"] == "uncertain" and uncertain["reserved"] == 10
    assert resumed["status"] == "working" and resumed["filled"] == 6
    place, action, cancel, closed = stopped["trace"]
    assert stopped["status"] == "stopped" and closed["reserved"] == 0
    for request, report in [
        (stop, {**stopped, "reserved": 10, "trace": [place]}),
        (stop, {**stopped, "trace": [place, action, closed]}),
        (stop, {**stopped, "trace": [place, action, cancel, {**closed, "order": 2}]}),
        (lost, successful),
        (resume, {**resumed, "status": "filled"}),
    ]:
        install(paths, "paper", program=f"echo '{json.dumps(report)}'")
        with pytest.raises(MarketForgeError, match="v1 contract"):
            await workloads.run(paths, "paper", request)


@pytest.mark.asyncio
@pytest.mark.engine
async def test_successful_process_does_not_override_native_admission(workspace: Path) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    offer = workloads.read("paper", ROOT / "workshop/components/execution/examples/paper.json")
    first = offer["events"][1]
    offer["events"] = [first]
    install(paths, "paper")
    order = (await workloads.run(paths, "paper", offer))["report"]
    install(paths, "paper", program=f"echo '{json.dumps(order)}'")
    for changes in (
        {"latency_ms": 2**64 - 1},
        {"events": [first, first]},
        {"policy": "unknown"},
        {"events": [{**first, "signal": "unknown"}]},
    ):
        with pytest.raises(workloads.ReplayError, match="v1 contract"):
            await workloads.run(paths, "paper", {**offer, **changes})
    volume = 2**63
    tick = {"time_ns": 1, "price": 1, "quantity": volume, "side": "buy"}
    bar = dict(
        first_ns=1,
        last_ns=1,
        available_ns=1,
        open=1,
        high=1,
        low=1,
        close=1,
        ticks=1,
        volume=volume,
        buy_volume=volume,
        sell_volume=0,
        delta=volume,
        notional=volume,
    )
    config = dict(
        version=1, stream="test", price_scale=1, quantity_scale=1, sampling="ticks", threshold=1
    )
    report = json.dumps(dict(config, bars=[bar], partial=None))
    install(paths, "spectra", program=f"echo '{report}'")
    with pytest.raises(workloads.ReplayError, match="v1 contract"):
        await workloads.run(paths, "spectra", dict(config, trades=[tick]))
