"""Audit E08 composition trials and optionally archive the verified matrix."""

import argparse
import asyncio
import hashlib
import json
from collections import defaultdict
from math import ceil, sqrt
from pathlib import Path
from statistics import mean, stdev
from tempfile import TemporaryDirectory
from typing import Literal, Protocol, Self
from uuid import UUID

from psycopg import AsyncConnection
from psycopg.rows import TupleRow
from pydantic import BaseModel, ConfigDict, Field, NonNegativeInt, PositiveInt, model_validator

from forge.shared.database.testing import testing_connection, testing_dsn
from workshop.benchmarking.composition.build import SPECS, project
from workshop.benchmarking.composition.run import TRADE, eligible, rates, workload
from workshop.benchmarking.evidence import Artifacts, Measurement, attach, read_sample
from workshop.benchmarking.verify_cents import revision
from workshop.builder.compile import Recipe, sources
from workshop.builder.depth_peers import frame
from workshop.builder.inputs import file_digest
from workshop.conformance.evidence import Build, Outcome, Scope, Sha256, canonical, record
from workshop.conformance.sources import regular_file
from workshop.registry.catalog import digest

DEPTH = ("bybit-observe", "bybit-book", "bybit-direct", "bybit-prefix", "okx-reset")
ARMS = ("hand", "generated")
RUNS = (1, 2, 3)
type Cell = tuple[str, str, int]


class Evidence(BaseModel):
    model_config = ConfigDict(strict=True, frozen=True, str_min_length=1)


class Identity(Evidence):
    case: str
    arm: Literal["hand", "generated"]


class Binary(Identity):
    plan: Sha256
    binary: str
    binary_sha256: Sha256
    recipe: Sha256
    graph: Sha256
    compiler: Sha256
    binding: Sha256
    conformance: Sha256


class Experiment(Identity):
    rate: PositiveInt
    run: PositiveInt
    workload: Sha256

    @property
    def cell(self) -> Cell:
        return self.case, self.arm, self.rate


class Trial(Experiment):
    file: str
    sha256: Sha256


class Manifest(Evidence):
    revision: str
    host: str
    flags: str
    builds: list[Binary]
    trials: list[Trial]


class Accounting(Evidence):
    offered: PositiveInt
    admitted: PositiveInt
    committed: PositiveInt
    refused: NonNegativeInt
    unfinished: NonNegativeInt

    def complete(self, count: int) -> bool:
        return (
            self.offered == self.admitted == self.committed == count
            and self.refused == self.unfinished == 0
        )


class Result(Accounting):
    terminal: Literal["ok"]
    expected: Sha256
    actual: Sha256
    invalidated: NonNegativeInt
    diagnostic: str = Field(min_length=0)
    cold_ns: PositiveInt
    upgrade_ns: PositiveInt
    subscription_ns: PositiveInt
    observer_ns: NonNegativeInt
    clock_ns: NonNegativeInt
    warmup_ns: PositiveInt
    allocations: NonNegativeInt
    peak: NonNegativeInt
    retained: NonNegativeInt

    @model_validator(mode="after")
    def valid_memory(self) -> Self:
        if self.retained > self.peak:
            raise ValueError("Retained bytes exceed the measured peak")
        return self


class Control(Result):
    mode: Literal["delay", "close", "error", "reset"]
    workload: Sha256
    rows: list[tuple[int, int, int, int, int]] = Field(min_length=32, max_length=32)


class Oracle(Result):
    binding: Sha256
    binary_sha256: Sha256


class Cancellation(Evidence):
    terminated: bool
    admitted: NonNegativeInt
    committed: NonNegativeInt


class Preflight(Oracle):
    mode: Literal["check"]
    workload: Sha256
    delay: Control
    close: Control
    error: Control
    cancel: Cancellation
    reset: Control | None = None


class Trace(Oracle, Experiment):
    mode: Literal["sample"]
    rows: list[tuple[int, int, int, int, int]] = Field(max_length=32768)


def frame_counts(case: str) -> tuple[int, int]:
    return (1024, 32768) if case in TRADE else (256, 4096)


class ProcessTrace(Protocol):
    rows: list[tuple[int, int, int, int, int]]
    warmup_ns: int
    cold_ns: int
    upgrade_ns: int
    subscription_ns: int


def warmup_start(trace: ProcessTrace, warm: int, rate: int) -> int:
    # The peer schedules one continuous series of absolute 16-frame bursts.
    due, _, receipt, _, _ = trace.rows[0]
    epoch = due - warm * 10**9 // rate
    earliest = (warm - 16) * 10**9 // rate
    if epoch <= 0 or not earliest <= trace.warmup_ns <= receipt - epoch:
        raise ValueError("Invalid warmup timing")
    return epoch


def check_launch(trace: ProcessTrace, warm: int, rate: int, previous: int) -> None:
    # run.trial records all three intervals before the acknowledgement send.
    # The peer then adds 2 ms to its clock to schedule the first warmup burst.
    epoch = warmup_start(trace, warm, rate)
    startup = trace.cold_ns + trace.upgrade_ns + trace.subscription_ns + 2_000_000
    if epoch - startup <= previous:
        raise ValueError("Overlapping or reused process runs")


def control_reference(case: str, reset: bool) -> tuple[str, str]:
    ack, frames, values = workload(case, 48)
    if reset:
        frames[-1] = frame(
            '{"arg":{"channel":"books","instId":"X"},"action":"update","data":[{"asks":[],"bids":[["10","5","0","3"]],"ts":"57","seqId":3,"prevSeqId":56}]}'
        )
    checksum = hashlib.sha256(ack + b"".join(frames)).hexdigest()
    return digest([checksum, 50000, 16, 32, 16]), digest(values)


def verify_controls(case: str, proof: Preflight, previous: int = 0) -> int:
    if not proof.cancel.terminated or proof.cancel.admitted or proof.cancel.committed:
        raise ValueError("Invalid cancellation evidence")
    for mode, c in (
        ("delay", proof.delay),
        ("close", proof.close),
        ("error", proof.error),
        ("reset", proof.reset),
    ):
        if c is None:
            continue
        fixture, expected = control_reference(case, mode == "reset")
        diagnostic = ""
        if mode == "close" and case not in TRADE:
            diagnostic = "Error: Transport(Closed)\n"
        if mode == "error":
            diagnostic = (
                'Error: Decode(Json(Error("EOF while parsing an object", line: 1, column: 1)))\n'
                if case in TRADE or case == "bybit-observe"
                else "Error: Integrity(Decode)\n"
            )
        if (
            c.mode != mode
            or c.workload != fixture
            or c.expected != expected
            or c.actual != expected
            or not c.complete(32)
            or c.invalidated != proof.invalidated
            or c.diagnostic != diagnostic
        ):
            raise ValueError(f"Invalid {mode} outcome")
        validate_rows(c.rows, 50000)
        check_launch(c, 16, 50000, previous)
        previous = c.rows[-1][-1]
        if mode == "delay" and c.rows[0][4] - c.rows[0][3] < 10000000:
            raise ValueError("Missing consumer delay")
    return previous


def project_sources(folder: Path, case: str, arm: str) -> dict[str, str]:
    spec = SPECS[case]
    for name, data in sources(spec).items():
        target = folder / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    project(folder, spec, arm)
    return {str(f.relative_to(folder)): file_digest(f) for f in folder.rglob("*") if f.is_file()}


def distribution(values: list[int]) -> dict[str, int | float]:
    values.sort()
    size = len(values)
    return {
        "min": values[0],
        "mean": mean(values),
        "p50": values[ceil(size * 0.5) - 1],
        "p99": values[ceil(size * 0.99) - 1],
        "p999": values[ceil(size * 0.999) - 1],
        "max": values[-1],
    }


class Summary(Accounting):
    cold_ns: PositiveInt
    upgrade_ns: PositiveInt
    subscription_ns: PositiveInt
    observer_ns: NonNegativeInt
    clock_ns: NonNegativeInt
    first: int
    last: int
    throughput: float
    warmup_ns: int
    count: int
    allocations: int
    peak: int
    retained: NonNegativeInt
    ns: dict[str, dict[str, int | float]]

    def completion_p99(self) -> int:
        value = self.ns["completion"]["p99"]
        if not isinstance(value, int):
            raise ValueError("Expected integer completion p99")
        return value


def validate_rows(rows: list[tuple[int, int, int, int, int]], rate: int) -> dict[str, list[int]]:
    first = rows[0][0]
    previous_commit = previous_source = 0
    times: dict[str, list[int]] = defaultdict(list)
    for i, (due, source, receipt, start, commit) in enumerate(rows):
        if (
            due != first + i // 16 * 16 * 10**9 // rate
            or not 0 <= due <= source <= receipt <= start <= commit < 2**64
            or (i % 16 != 0 and source != previous_source)
            or source < previous_source
            or receipt < previous_commit
        ):
            raise ValueError(f"Invalid schedule or receipt at {i}")
        previous_source, previous_commit = source, commit
        times["lateness"].append(source - due)
        times["receipt"].append(receipt - source)
        times["processing"].append(start - receipt)
        times["consumer"].append(commit - start)
        times["completion"].append(commit - due)
    if previous_commit <= first:
        raise ValueError("Invalid trial duration")
    return times


def summarize(trace: Trace, trial: Trial, oracle: Oracle) -> Summary:
    if (
        trace.cell != trial.cell
        or trace.run != trial.run
        or trace.workload != trial.workload
        or trace.actual != trace.expected
        or trace.actual != oracle.actual
        or trace.invalidated != oracle.invalidated
        or trace.binding != oracle.binding
        or trace.binary_sha256 != oracle.binary_sha256
    ):
        raise ValueError(f"Unmatched trial {trial.file}")
    _, count = frame_counts(trace.case)
    if len(trace.rows) != count or trace.diagnostic or not trace.complete(count):
        raise ValueError("Incomplete frame count")
    first = trace.rows[0][0]
    previous_commit = trace.rows[-1][-1]
    times = validate_rows(trace.rows, trace.rate)
    return Summary(
        cold_ns=trace.cold_ns,
        upgrade_ns=trace.upgrade_ns,
        subscription_ns=trace.subscription_ns,
        observer_ns=trace.observer_ns,
        offered=trace.offered,
        admitted=trace.admitted,
        committed=trace.committed,
        refused=trace.refused,
        unfinished=trace.unfinished,
        clock_ns=trace.clock_ns,
        first=first,
        last=previous_commit,
        throughput=count * 1e9 / (previous_commit - first),
        count=count,
        warmup_ns=trace.warmup_ns,
        allocations=trace.allocations,
        peak=trace.peak,
        retained=trace.retained,
        ns={key: distribution(values) for key, values in times.items()},
    )


def direction(
    pairs: tuple[tuple[int, int], ...],
) -> Literal["higher", "lower", "inconclusive"]:
    if len(pairs) != 3 or any(min(a, b) <= 0 for a, b in pairs):
        raise ValueError("Expected three positive paired completion times")
    if all(b * 10 > a * 11 for a, b in pairs):
        return "higher"
    if all(b * 10 < a * 9 for a, b in pairs):
        return "lower"
    return "inconclusive"


def paired(left: list[Summary], right: list[Summary]) -> dict[str, object]:
    """The experimental units are paired process runs. Keep all three contrasts."""
    if len(left) != 3 or len(right) != 3:
        raise ValueError("Incomplete runs")
    pairs = tuple(
        (a.completion_p99(), b.completion_p99()) for a, b in zip(left, right, strict=True)
    )
    signal = direction(pairs)
    p99 = [
        100 * (b.ns["completion"]["p99"] / a.ns["completion"]["p99"] - 1)
        for a, b in zip(left, right, strict=True)
    ]
    throughput = [100 * (b.throughput / a.throughput - 1) for a, b in zip(left, right, strict=True)]
    return {
        "p99_percent": p99,
        "throughput_percent": throughput,
        "p99_signal": signal,
    }


def evidence_path(root: Path, file: str) -> Path:
    path = (root / file).resolve()
    if Path(file).is_absolute() or not path.is_relative_to(root):
        raise ValueError("Invalid evidence path")
    return path


def retained_bytes(root: Path, file: str) -> bytes:
    with regular_file(evidence_path(root, file)) as source:
        return source.read()


def recheck(root: Path, retained: dict[str, str]) -> None:
    """Revalidate the complete set of files used to establish campaign identity."""
    for name, expected in retained.items():
        if file_digest(evidence_path(root, name)) != expected:
            raise ValueError(f"Invalid artifact {name}")
    eligible(root)


def checked(root: Path, file: str, expected: str) -> bytes:
    data = retained_bytes(root, file)
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"Invalid artifact {file}")
    return data


def reference(case: str) -> tuple[str, str]:
    warm, count = frame_counts(case)
    ack, frames, values = workload(case, warm + count)
    return hashlib.sha256(ack + b"".join(frames)).hexdigest(), digest(values)


def schedule(case: str, checksum: str, rate: int) -> str:
    warm, count = frame_counts(case)
    return digest([checksum, rate, warm, count, 16])


type Samples = dict[Cell, tuple[Scope, Measurement]]


def measurement(
    root: Path,
    m: Manifest,
    b: Binary,
    trials: list[Trial],
    runs: list[Summary],
    manifest_hash: str,
    recipe_hash: str,
    campaign_hash: str,
    observations: tuple[str, ...],
) -> tuple[Scope, Measurement]:
    trial = trials[0]
    build = Build(
        role="verification",
        target=b.binary,
        common_settings_sha256=b.recipe,
        executable_sha256=b.binary_sha256,
        component_sha256=b.binary_sha256,
        component_profile={"profile": "release", "flags": m.flags},
        component_features=(b.binding,),
    )
    scope = Scope(
        implementation=f"e08.{b.case}.{b.arm}",
        revision=m.revision,
        contract="public.live.composition",
        contract_revision="1",
        requirement="E08",
        configuration={
            "binding": b.binding,
            "rate": trial.rate,
            "burst": 16,
            "frames": runs[0].count,
            "warmup_frames": 1024 if b.case in TRADE else 256,
        },
        representation=b.case,
        case=b.case,
        suite="e08.synthetic.v1",
        fixture=trial.workload,
        provenance=b.conformance,
        dependencies=b.graph,
        features=b.binding,
        toolchain=b.compiler,
        environment=m.host,
        verification_build=build,
    )
    files = {
        "manifest.json": manifest_hash,
        b.binary: b.binary_sha256,
        b.binary + ".recipe": recipe_hash,
        b.binary + ".check": b.conformance,
        **{t.file: t.sha256 for t in trials},
    }
    # Two-sided Student t(2), under independent approximately normal run means.
    # This exploratory interval never drives a decision or ranks individual frames.
    values = [run.throughput for run in runs]
    center = mean(values)
    radius = 4.302652729696142 * stdev(values) / sqrt(3)
    sample = Measurement(
        scope_sha256=scope.digest(),
        benchmark_build=build.model_copy(update={"role": "benchmark"}),
        benchmark_settings_sha256=b.recipe,
        artifacts=Artifacts(
            run=UUID(root.name),
            sha256=files,
            campaign_sha256=campaign_hash,
            trial_sha256=observations,
        ),
        workload=trial.workload,
        backend="e08.clock_monotonic.v1",
        boundary="first scheduled burst to final commit; mean elapsed warmup rounded to ms",
        warmup_ms=round(mean(run.warmup_ns for run in runs) / 1e6),
        samples=3,
        unit="frames/s",
        mean=center,
        lower=max(0, center - radius),
        upper=center + radius,
        confidence=0.95,
    )
    sample.validate_evidence(scope)
    return scope, sample


def audit(
    root: Path,
    expected_revision: str,
    *,
    completion_p99: dict[Cell, tuple[int, ...]] | None = None,
    retained: dict[str, str] | None = None,
) -> tuple[Samples, dict[str, object]]:
    eligible(root)
    data = retained_bytes(root, "manifest.json")
    files = {"manifest.json": hashlib.sha256(data).hexdigest()}
    m = Manifest.model_validate_json(data)
    if m.revision != expected_revision:
        raise ValueError("Stale checkout")
    builds = {(b.case, b.arm): b for b in m.builds}
    if set(builds) != {(case, arm) for case in TRADE + DEPTH for arm in ARMS} or len(builds) != len(
        m.builds
    ):
        raise ValueError("Invalid build inventory")
    references = {case: reference(case) for case in TRADE + DEPTH}
    # Preflight and measurement are separate invocations. Compare monotonic
    # stamps only within the sequential launches of the same invocation.
    prior_control = 0
    oracles: dict[tuple[str, str], Oracle] = {}
    for key, b in builds.items():
        if b.binary != f"{b.case}-{b.arm}":
            raise ValueError("Invalid binary name")
        checked(root, b.binary, b.binary_sha256)
        files[b.binary] = b.binary_sha256
        recipe_data = retained_bytes(root, b.binary + ".recipe")
        recipe = Recipe.model_validate_json(recipe_data)
        files[b.binary + ".recipe"] = hashlib.sha256(recipe_data).hexdigest()
        if (
            recipe.identity != b.recipe
            or digest(recipe.graph) != b.graph
            or digest(recipe.compiler.model_dump()) != b.compiler
            or recipe.compiler.profile != "release"
            or digest(SPECS[b.case].model_dump(exclude={"analytics"})) != b.binding
        ):
            raise ValueError("Incompatible build identity")
        with TemporaryDirectory() as temporary:
            projected = project_sources(Path(temporary), b.case, b.arm)
            if set(recipe.files) != set(projected) | {"Cargo.lock"} or any(
                recipe.files[file] != sha for file, sha in projected.items()
            ):
                raise ValueError("Stale composition sources")
        for file, expected in recipe.files.items():
            name = b.binary + ".src/" + file
            checked(root, name, expected)
            files[name] = expected
        files[b.binary + ".check"] = b.conformance
        oracle = Preflight.model_validate_json(checked(root, b.binary + ".check", b.conformance))
        prior_control = verify_controls(b.case, oracle, prior_control)
        if (
            oracle.diagnostic
            or not oracle.complete(frame_counts(b.case)[1])
            or oracle.workload != schedule(b.case, references[b.case][0], 500000)
            or oracle.expected != references[b.case][1]
            or oracle.invalidated != int(b.case not in TRADE)
            or (oracle.reset is not None) != (b.case == "okx-reset")
            or oracle.binary_sha256 != b.binary_sha256
            or oracle.binding != b.binding
            or oracle.actual != oracle.expected
        ):
            raise ValueError("Failed correctness evidence")
        oracles[key] = oracle
    trials: dict[Cell, list[Trial]] = defaultdict(list)
    runs: dict[Cell, list[Summary]] = defaultdict(list)
    expected_order = [
        (b.case, b.arm, rate, run)
        for run in RUNS
        for b in (m.builds if run % 2 else reversed(m.builds))
        for rate in rates(b.case)
    ]
    if [(*t.cell, t.run) for t in m.trials] != expected_order:
        raise ValueError("Unexpected trial execution order")
    # Immutable observations identify the campaign independently of UUID,
    # serialization, paths and descriptive metadata.
    observations: list[str] = []
    previous = 0
    for t in m.trials:
        if (t.case, t.arm) not in builds or t.workload != schedule(
            t.case, references[t.case][0], t.rate
        ):
            raise ValueError("Invalid trial workload")
        trace = Trace.model_validate_json(checked(root, t.file, t.sha256))
        files[t.file] = t.sha256
        result = summarize(trace, t, oracles[t.case, t.arm])
        warm, _ = frame_counts(t.case)
        check_launch(trace, warm, t.rate, previous)
        observations.append(digest(trace.rows))
        previous = result.last
        trials[t.cell].append(t)
        runs[t.cell].append(result)
    cells = {(case, arm, rate) for case in TRADE + DEPTH for arm in ARMS for rate in rates(case)}
    if set(trials) != cells or any(
        tuple(t.run for t in group) != RUNS for group in trials.values()
    ):
        raise ValueError("Invalid trial inventory")
    campaign_hash = digest(observations)
    samples: Samples = {}
    report: dict[str, object] = {}
    for cell in sorted(cells):
        case, arm, rate = cell
        samples[cell] = measurement(
            root,
            m,
            builds[case, arm],
            trials[cell],
            runs[cell],
            files["manifest.json"],
            files[builds[case, arm].binary + ".recipe"],
            campaign_hash,
            tuple(observations),
        )
        report[f"{case}/{arm}/{rate}"] = [run.model_dump() for run in runs[cell]]

    def compare(a: Cell, b: Cell) -> None:
        left, right = builds[a[:2]], builds[b[:2]]
        if (
            left.compiler != right.compiler
            or (left.case == right.case and left.plan != right.plan)
            or left.binding != right.binding
            or oracles[a[:2]].expected != oracles[b[:2]].expected
            or len({t.workload for t in trials[a] + trials[b]}) != 1
            or left.binary_sha256 == right.binary_sha256
        ):
            raise ValueError(f"Unmatched workload or build {a}, {b}")
        report[f"{a} -> {b}"] = paired(runs[a], runs[b])

    for case in TRADE + DEPTH:
        for rate in rates(case):
            compare((case, "hand", rate), (case, "generated", rate))
    for arm in ARMS:
        for rate in rates("bybit-direct"):
            compare(("bybit-direct", arm, rate), ("bybit-prefix", arm, rate))
    if retained is not None:
        retained.update(files)
    if completion_p99 is not None:
        completion_p99.update(
            {cell: tuple(run.completion_p99() for run in group) for cell, group in runs.items()}
        )
    return samples, report


async def archive(
    connection: AsyncConnection[TupleRow], samples: Samples, root: Path
) -> dict[str, str]:
    """Serialize retries by campaign and reject duplicate or partial publication."""
    run = UUID(root.name)
    if not samples:
        raise ValueError("Empty campaign")
    retained: dict[str, str] = {}
    verified, _ = audit(root, next(iter(samples.values()))[0].revision, retained=retained)
    if verified != samples:
        raise ValueError("Incompatible campaign scope or incomplete samples")
    artifacts = next(iter(samples.values()))[1].artifacts
    if artifacts is None or artifacts.campaign_sha256 is None:
        raise ValueError("Missing canonical campaign identity")
    checksum = retained["manifest.json"]
    manifest = Manifest.model_validate_json(checked(root, "manifest.json", checksum))
    # Historical samples predate canonical campaign IDs. Preserve the raw
    # trace veto even if the manifest or its directory has been renamed.
    observations = sorted(artifacts.observations())
    traces = [trial.sha256 for trial in manifest.trials]
    async with connection.transaction():
        await connection.execute("SELECT pg_advisory_xact_lock(11008)")
        recheck(root, retained)
        cursor = await connection.execute(
            "SELECT 1 FROM workshop_benchmarking.samples WHERE measurement #>> '{artifacts,run}'=%s "
            "OR measurement #>> '{artifacts,sha256,manifest.json}'=%s "
            "OR measurement #>> '{artifacts,campaign_sha256}'=%s "
            "OR (measurement #> '{artifacts,trial_sha256}') ?| %s::text[] "
            "OR (measurement->>'backend'='e08.clock_monotonic.v1' AND EXISTS ("
            "SELECT 1 FROM jsonb_each_text(measurement #> '{artifacts,sha256}') "
            "WHERE value = ANY(%s))) LIMIT 1",
            (str(run), checksum, artifacts.campaign_sha256, observations, traces),
        )
        if await cursor.fetchone():
            raise ValueError("Campaign already published")
        ids: dict[str, str] = {}
        for cell, (scope, sample) in samples.items():
            if sample.artifacts is None or sample.artifacts.run != run:
                raise ValueError("Wrong campaign")
            failed = await connection.execute(
                "SELECT 1 FROM workshop_conformance.results WHERE scope=%s::jsonb AND outcome='failed' LIMIT 1",
                (scope.canonical(),),
            )
            if await failed.fetchone():
                raise ValueError("Existing failed correctness evidence")
            key = await record(connection, scope, Outcome.PASSED, scope.provenance)
            row = await attach(connection, key, scope, sample)
            stored, metrics = await read_sample(connection, row)
            if stored.canonical() != scope.canonical() or canonical(
                metrics.model_dump(mode="json")
            ) != canonical(sample.model_dump(mode="json")):
                raise ValueError("Evidence round trip failed")
            ids[str(cell)] = str(row)
        recheck(root, retained)
    return ids


async def publish(samples: Samples, root: Path) -> dict[str, str]:
    async with testing_connection(testing_dsn()) as connection:
        return await archive(connection, samples, root)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--publish", action="store_true")
    args = parser.parse_args()
    root = Path(args.directory).resolve()
    samples, report = audit(root, revision())
    if args.publish:
        report["samples"] = asyncio.run(publish(samples, root))
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
