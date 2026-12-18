"""Optional generated Live PGO experiment. Never promote an experimental binary."""

import asyncio
import hashlib
import json
import re
import socket
import struct
import subprocess
from collections.abc import Callable
from dataclasses import asdict, dataclass, replace
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Event

from workshop.builder import artifact, compile, depth_peers, invocations
from workshop.builder.inputs import ROOT, current
from workshop.builder.plan import Plan, Trades
from workshop.builder.profile_comparison import CASES
from workshop.conformance import observations, processes, trade_cases, trade_driver
from workshop.conformance.evidence import Outcome, canonical
from workshop.conformance.shared_trio_cases import SUITE
from workshop.conformance.sources import LoadedSource, file_digest, regular_file
from workshop.conformance.workers import run_cancellable
from workshop.registry.catalog import digest

SOURCE = LoadedSource(__file__)
COMPILER = LoadedSource(compile.__file__)
SYMBOLS = ("BTCUSDT", "ETHUSDT", "SOLUSDT")


@dataclass(frozen=True)
class Replay:
    """One bounded C04 session. Preserve frame order and native SBE bytes."""

    acquisition: str
    frames: tuple[bytes, bytes, bytes]

    def events(self) -> tuple[tuple[str, int, int], ...]:
        if (
            type(self.acquisition) is not str
            or not re.fullmatch("[a-f0-9]{64}", self.acquisition)
            or type(self.frames) is not tuple
            or len(self.frames) != 3
        ):
            raise ValueError("Expected provenance digest and three frames")
        events: list[tuple[str, int, int]] = []
        for data in self.frames:
            if type(data) is not bytes or not 28 <= len(data) <= 65535:
                raise ValueError("Expected bounded SBE bytes")
            if struct.unpack_from("<4H", data) != (16, 1003, 1, 5):
                raise ValueError("Expected Bitget spot SBE v5")
            width, count = struct.unpack_from("<HH", data, 24)
            offset = 28 + width * count
            if (
                width != 40
                or not count
                or offset >= len(data)
                or len(data) != offset + 1 + data[offset]
            ):
                raise ValueError("Invalid SBE group")
            symbol = data[offset + 1 :].decode("ascii")
            if symbol not in SYMBOLS:
                raise ValueError("Unexpected symbol")
            for pos in range(28, offset, 40):
                stamp, identifier = struct.unpack_from("<QQ", data, pos)
                events.append((symbol, identifier, stamp))
        return tuple(events)

    def metadata(self) -> dict[str, object]:
        return {
            "source": self.acquisition,
            "frames": [hashlib.sha256(b).hexdigest() for b in self.frames],
            "events": self.events(),
        }


def split(training: tuple[Replay, ...], holdout: tuple[Replay, ...]) -> None:
    seen: set[tuple[str, int]] = set()
    last = 0
    for group in (training, holdout):
        if type(group) is not tuple or not 1 <= len(group) <= 64:
            raise ValueError("Expected 1 to 64 sessions per population")
        floor = last
        for trace in group:
            for symbol, identifier, stamp in trace.events():
                key = (symbol, identifier)
                if key in seen or stamp <= floor:
                    raise ValueError("Overlapping, repeated or noncausal observations")
                seen.add(key)
                last = max(last, stamp)


def replay(binary: Path, trace: Replay, raw: Path | None = None) -> tuple[str, str]:
    env = {} if raw is None else {"LLVM_PROFILE_FILE": str(raw)}
    args = [{"instType": "spot", "topic": "publicTrade", "symbol": symbol} for symbol in SYMBOLS]
    with socket.create_server(("127.0.0.1", 0)) as listener:
        listener.settimeout(8)
        peer = f"127.0.0.1:{listener.getsockname()[1]}"
        with subprocess.Popen(
            [binary, peer, "10000", "3"],
            cwd="/",
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ) as proc:
            try:
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(8)
                    depth_peers.upgrade(ws, stream)
                    if json.loads(depth_peers.receive(stream, 1)) != {
                        "op": "subscribe",
                        "args": args,
                    }:
                        raise ValueError("Unexpected subscription")
                    for arg in reversed(args):
                        ws.sendall(depth_peers.frame(canonical({"event": "subscribe", "arg": arg})))
                    for data in trace.frames:
                        ws.sendall(depth_peers.frame(data))
                    if depth_peers.receive(stream, 8):
                        raise ValueError("Expected normal close")
                    ws.sendall(depth_peers.frame(b"", 8))
                    out, err = proc.communicate(timeout=10)
            finally:
                if proc.poll() is None:
                    proc.kill()
    lines = out.decode().splitlines()
    if (
        proc.returncode
        or err
        or len(lines) != 4
        or not re.fullmatch(rf"frames=3 rows={len(trace.events())} early=0 ns=\d+", lines[-1])
    ):
        raise ValueError(f"Invalid generated result: {err[-512:]!r}")
    # Discard only the non-deterministic receive clock. Compare all financial fields.
    normalized: list[str] = []
    for line in lines[:-1]:
        stable, n = re.subn(r"received_ns: Some\(\d+\)", "received", line)
        if n != 1:
            raise ValueError("Missing or repeated receipt")
        normalized.append(stable)
    return digest(normalized), lines[-1].rsplit("=", 1)[-1]


@dataclass(frozen=True)
class Comparison:
    profile: Path
    reused: bool
    report: Path
    baseline: Path
    candidate: Path


def tool_identity(path: Path, recipe: compile.Recipe) -> dict[str, str]:
    if not path.is_absolute() or not path.is_file():
        raise ValueError("Expected an absolute llvm-profdata path")
    version = processes.run([path, "merge", "--version"], env={}, timeout=10, check=True).stdout
    llvm = re.search(r"LLVM version: (\d+\.\d+\.\d+)", recipe.compiler.rustc)
    if not llvm or not re.search(rf"LLVM version {re.escape(llvm[1])}(?:\s|$)", version):
        raise ValueError("Incompatible LLVM versions")
    return {"version": version, "sha256": file_digest(path)}


def merge_profiles(tool: Path, directory: Path, count: int) -> dict[str, str]:
    if type(count) is not int or not 1 <= count <= 64:
        raise ValueError("Invalid LLVM profile count")
    inputs = [directory / f"{i}.profraw" for i in range(count)]
    if compile.workspace_files(directory) != {p.name for p in inputs} or any(
        not p.stat().st_size for p in inputs
    ):
        raise ValueError("Missing or unexpected LLVM profiles")
    pins = {p.name: file_digest(p) for p in inputs}
    merged = directory / "merged.profdata"
    processes.run(
        [tool, "merge", "--failure-mode=any", "-j", "1", "-o", merged, *inputs],
        env={},
        timeout=60,
        check=True,
    )
    if not merged.is_file() or not merged.stat().st_size:
        raise ValueError("Empty LLVM profile")
    result = {**pins, merged.name: file_digest(merged)}
    if _inventory(directory, count) != result:
        raise ValueError("LLVM profiles changed during merge")
    return result


def _inventory(folder: Path, count: int) -> dict[str, str]:
    files = {"merged.profdata", *(f"{i}.profraw" for i in range(count))}
    if compile.workspace_files(folder) != files:
        raise ValueError("Unexpected profile inventory")
    return {name: file_digest(folder / name) for name in sorted(files)}


def _profile(store: Path, inputs: object, inventory: object) -> Path:
    return store / f"{digest(inputs)}-{digest((inputs, inventory))}" / "merged.profdata"


def _build(
    source: Path, recipe: compile.Recipe, parent: Path, identity: str, mode: compile.Pgo
) -> tuple[Path, invocations.Commands]:
    """The immutable entry name pins the complete recording before any replay."""
    if parent.resolve() != parent:
        raise ValueError("Unexpected experimental build path")
    parent.mkdir(parents=True, exist_ok=True)
    found = list(parent.glob(f"{identity}-*"))
    if not found:
        with TemporaryDirectory(dir=parent) as tmp:
            stage = Path(tmp) / "build"
            commands = invocations.build(source, recipe, stage, mode)
            path = parent / f"{identity}-{digest(commands.model_dump())}"
            artifact.publish_new(stage, path)
    else:
        (path,) = found
        compile.verify_inputs(source, recipe)
    commands = invocations.verify(path, recipe, mode)
    pin = digest(commands.model_dump())
    if path.name != f"{identity}-{pin}" or file_digest(path / "commands.json") != pin:
        raise ValueError("Cached compiler receipt changed")
    return path, commands


def _outputs(
    baseline: Path,
    candidate: Path,
    controlled: observations.Subject,
    compiled: str,
    driver: Path,
    scopes: tuple[trade_cases.Case, ...],
    holdout: tuple[Replay, ...],
    gate: Callable[[], None],
) -> tuple[str, ...]:
    """Check both builds against C04 and each other without collecting profiles."""
    sections = processes.run(["/usr/bin/readelf", "-SW", candidate], env={}, timeout=10, check=True)
    if "__llvm_prf_" in sections.stdout or controlled.executable == compiled:
        raise ValueError("Recording instrumentation in profile-use binary")
    results: list[str] = []
    for control in scopes:
        for launch, binary in (
            (control, baseline),
            (replace(control, profile="pgo", subject=controlled), candidate),
        ):
            gate()
            checked = trade_cases.observe(launch, driver, binary)
            if checked.outcome != Outcome.PASSED:
                raise ValueError(f"PGO comparison failed: {checked.detail}")
    for trace in holdout:
        gate()
        expected, _ = replay(baseline, trace)
        gate()
        if replay(candidate, trace)[0] != expected:
            raise ValueError("Holdout differs from release")
        results.append(expected)
    return tuple(results)


def _compare(
    item: artifact.Artifact,
    training: tuple[Replay, ...],
    holdout: tuple[Replay, ...],
    tool: Path,
    store: Path,
    cancelled: Event,
) -> Comparison:
    def gate() -> None:
        if cancelled.is_set():
            raise asyncio.CancelledError

    source = item.executable.parent / "source"
    recipe = compile.Recipe.model_validate(
        json.loads((source.parent / "manifest.json").read_bytes())["recipe"]
    )
    if (
        recipe.identity != item.build
        or artifact.validate_contents(source.parent, recipe) != item.sha256
    ):
        raise ValueError("Invalid release input")
    driver = trade_driver.driver_path()
    scopes = SUITE.scopes(item, "release", CASES, driver, SOURCE)

    def inputs() -> dict[str, object]:
        return {
            "recipe": recipe.identity,
            "subject": asdict(observations.subject(item)),
            "tool": tool_identity(tool, recipe),
            "training": [r.metadata() for r in training],
            "adapter": observations.harness_digest(
                SOURCE, COMPILER, depth_peers.SOURCE, invocations.SOURCE
            ),
            "generate": "-Cprofile-generate",
            "merge": "--failure-mode=any -j 1",
        }

    config = inputs()
    cache = store / "checked-builds" / invocations.SOURCE.checked_digest()
    gate()
    generate, recording = _build(source, recipe, cache / "generate", recipe.identity, "generate")
    instrumented = generate / recipe.binary
    compiled = recording.executable
    config["generate_commands"] = file_digest(generate / "commands.json")
    config["instrumented"] = compiled
    key = digest(config)
    paths = list(store.glob(f"{key}-*"))
    if len(paths) > 1:
        raise ValueError("Ambiguous cached profiles")
    if paths:
        folder = paths[0]
        inventory = _inventory(folder, len(training))
        if folder != _profile(store, config, inventory).parent:
            raise ValueError("Corrupt or incompatible cached profiles")
    else:
        with TemporaryDirectory(dir=store) as tmp:
            stage = Path(tmp) / "profiles"
            stage.mkdir()
            for i, trace in enumerate(training):
                gate()
                expected, _ = replay(item.executable, trace)
                gate()
                if replay(instrumented, trace, stage / f"{i}.profraw")[0] != expected:
                    raise ValueError("Instrumented output differs from release")
            gate()
            inventory = merge_profiles(tool, stage, len(training))
            if (
                inputs()
                != {
                    k: v
                    for k, v in config.items()
                    if k not in ("instrumented", "generate_commands")
                }
                or file_digest(instrumented) != compiled
            ):
                raise ValueError("Profile inputs changed")
            gate()
            folder = _profile(store, config, inventory).parent
            artifact.publish_new(stage, folder)
    gate()
    profile = folder / "merged.profdata"
    consumption = {"profile": inventory, "inputs": config, "flag": "-Cprofile-use=merged.profdata"}
    identity = digest(consumption)
    target, consuming = _build(source, recipe, cache / "use", identity, profile)
    candidate = target / recipe.binary
    candidate_sha = consuming.executable
    use_commands = file_digest(target / "commands.json")
    controlled = observations.Subject(
        item.plan.identity, digest((config, identity, candidate_sha)), identity, candidate_sha
    )
    results = _outputs(
        item.executable, candidate, controlled, compiled, driver, scopes, holdout, gate
    )
    if (
        config
        != {
            **inputs(),
            "instrumented": file_digest(instrumented),
            "generate_commands": file_digest(generate / "commands.json"),
        }
        or invocations.verify(generate, recipe, "generate") != recording
        or invocations.verify(target, recipe, profile) != consuming
        or file_digest(target / "commands.json") != use_commands
        or inventory != _inventory(folder, len(training))
        or file_digest(candidate) != candidate_sha
        or artifact.validate_contents(source.parent, recipe) != item.sha256
        or compile.Compiler.host(source) != recipe.compiler
        or SUITE.scopes(item, "release", CASES, driver, SOURCE) != scopes
        or current() != item.plan.inputs
    ):
        raise ValueError("Compiler experiment inputs changed")
    record = {
        "schema": "pgo-control-v1",
        "baseline": recipe.model_dump(),
        "use": consumption,
        "use_commands": use_commands,
        "candidate": asdict(controlled),
        "driver": str(driver),
        "controls": [asdict(case) for case in scopes],
        "holdout": [r.metadata() for r in holdout],
        "outputs": results,
    }
    report = store / f"comparison-{digest(record)}.json"
    gate()
    if report.is_symlink() or report.exists():
        if (
            report.is_symlink()
            or not report.is_file()
            or report.read_bytes() != canonical(record).encode()
        ):
            raise ValueError("Invalid comparison record")
    else:
        with TemporaryDirectory(dir=store) as tmp:
            path = Path(tmp) / "comparison"
            path.write_text(canonical(record))
            artifact.publish_new(path, report)
    return Comparison(profile, bool(paths), report, item.executable, candidate)


async def compare(
    plan: Plan,
    *,
    training: tuple[Replay, ...],
    holdout: tuple[Replay, ...],
    profdata: Path,
    store: Path = ROOT / "target/workshop/pgo",
) -> Comparison:
    """Compare one fixed SBE trio. A profile hit never skips holdout or controls."""
    if not __debug__:
        raise RuntimeError("The loopback oracle requires assertions")
    spec = plan.specification
    if not isinstance(spec, Trades) or spec.encoding != "sbe" or SUITE.fixture(spec)[0] != "fixed3":
        raise ValueError("Expected the fixed SBE shared trio")
    split(training, holdout)
    item = await artifact.build(plan)
    store = ROOT / store
    async with artifact.store_writer(store):
        return await run_cancellable(
            lambda stop: _compare(item, training, holdout, profdata, store, stop)
        )


def _read(report: Path, pin: str) -> bytes:
    if (
        not re.fullmatch("[a-f0-9]{64}", pin)
        or report.name != f"comparison-{pin}.json"
        or report.resolve() != report
        or not report.is_file()
    ):
        raise ValueError("Invalid PGO control pin")
    with regular_file(report) as f:
        raw = f.read()
    if hashlib.sha256(raw).hexdigest() != pin:
        raise ValueError("Invalid PGO control pin")
    return raw


def review(
    control: Comparison,
    pin: str,
    training: tuple[Replay, ...],
    holdout: tuple[Replay, ...],
) -> tuple[str, ...]:
    """Inspect an independently pinned local control without compiling or replaying."""
    split(training, holdout)
    report = json.loads(_read(control.report, pin))
    use = report["use"]
    inputs = use["inputs"]
    subject = inputs["subject"]
    recipe = compile.Recipe.model_validate(report["baseline"])
    store = control.report.parent
    profile = control.profile
    cache = store / "checked-builds" / invocations.SOURCE.checked_digest()
    generate = cache / "generate" / f"{recipe.identity}-{inputs['generate_commands']}"
    target = cache / "use" / f"{digest(use)}-{report['use_commands']}"
    outputs = tuple(report["outputs"])
    if (
        digest(report) != pin
        or report["schema"] != "pgo-control-v1"
        or canonical(inputs["training"]) != canonical([t.metadata() for t in training])
        or canonical(report["holdout"]) != canonical([t.metadata() for t in holdout])
        or len(outputs) != len(holdout)
        or any(type(v) is not str or not re.fullmatch("[a-f0-9]{64}", v) for v in outputs)
        or [scope["name"] for scope in report["controls"]] != list(CASES)
        or recipe.identity != inputs["recipe"]
        or subject["build"] != recipe.identity
        or artifact.validate_contents(control.baseline.parent, recipe) != subject["executable"]
        or control.baseline.name != recipe.binary
        or file_digest(control.baseline.parent.parent / f"assessment-{subject['assessment']}.json")
        != subject["assessment"]
        or profile != _profile(store, inputs, use["profile"])
        or _inventory(profile.parent, len(training)) != use["profile"]
        or control.candidate != target / recipe.binary
        or file_digest(generate / "commands.json") != inputs["generate_commands"]
        or file_digest(target / "commands.json") != report["use_commands"]
        or invocations.verify(generate, recipe, "generate").executable != inputs["instrumented"]
        or invocations.verify(target, recipe, profile).executable
        != report["candidate"]["executable"]
        or report["candidate"]["build"] != digest(use)
        or report["candidate"]["selection"] != subject["selection"]
        or inputs["adapter"]
        != observations.harness_digest(SOURCE, COMPILER, depth_peers.SOURCE, invocations.SOURCE)
    ):
        raise ValueError("Unexpected or changed PGO control")
    compile.verify_inputs(control.baseline.parent / "source", recipe)
    return outputs


def recheck(
    plan: Plan,
    *,
    pin: str,
    training: tuple[Replay, ...],
    holdout: tuple[Replay, ...],
    profdata: Path,
) -> tuple[Comparison, tuple[str, ...]]:
    """Admit a retained comparison for a study. Never build, train or merge here."""
    if not __debug__:
        raise RuntimeError("The loopback oracle requires assertions")
    store = ROOT / "target/workshop/pgo"
    path = store / f"comparison-{pin}.json"
    report = json.loads(_read(path, pin))
    use = report["use"]
    inputs = use["inputs"]
    subject = observations.Subject(**inputs["subject"])
    if (
        plan.identity != subject.selection
        or not profdata.is_absolute()
        or file_digest(profdata) != inputs["tool"]["sha256"]
    ):
        raise ValueError("Changed PGO plan or merge tool")
    recipe = compile.Recipe.model_validate(report["baseline"])
    release = ROOT / "target/workshop/trades"
    baseline = release / f"{subject.build}-{subject.executable}" / recipe.binary
    cache = store / "checked-builds" / invocations.SOURCE.checked_digest()
    target = cache / "use" / f"{digest(use)}-{report['use_commands']}"
    control = Comparison(
        _profile(store, inputs, use["profile"]), True, path, baseline, target / recipe.binary
    )
    item = artifact.Artifact(
        plan,
        subject.build,
        baseline,
        subject.executable,
        release / f"assessment-{subject.assessment}.json",
        True,
    )
    driver = Path(report.get("driver", ""))
    if not driver.is_absolute():
        raise ValueError("Missing retained PGO control driver")
    scopes = SUITE.scopes(item, "release", CASES, driver, SOURCE)
    if canonical([asdict(scope) for scope in scopes]) != canonical(report["controls"]):
        raise ValueError("Changed PGO control scopes")
    expected = review(control, pin, training, holdout)
    if current() != plan.inputs or tool_identity(profdata, recipe) != inputs["tool"]:
        raise ValueError("Changed PGO control inputs")
    results = _outputs(
        baseline,
        control.candidate,
        observations.Subject(**report["candidate"]),
        inputs["instrumented"],
        driver,
        scopes,
        holdout,
        lambda: None,
    )
    if (
        results != expected
        or review(control, pin, training, holdout) != expected
        or file_digest(profdata) != inputs["tool"]["sha256"]
        or SUITE.scopes(item, "release", CASES, driver, SOURCE) != scopes
        or current() != plan.inputs
    ):
        raise ValueError("PGO control changed during replay")
    return control, expected
