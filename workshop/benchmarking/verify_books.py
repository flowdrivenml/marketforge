"""Verify deterministic book traces and retain unranked, local release measurements."""

import argparse
import hashlib
import json
import math
import os
import subprocess
import sys
from datetime import UTC, datetime
from pathlib import Path
from statistics import fmean
from uuid import UUID, uuid4

from pydantic import BaseModel, ConfigDict, Field, JsonValue

from workshop.benchmarking.evidence import Artifacts, Measurement
from workshop.benchmarking.verify_cents import (
    Estimate,
    Estimates,
    Samples,
    build_identity,
    cargo_build,
    digest,
    environment,
    output,
    revision,
)
from workshop.conformance.evidence import Build, Outcome, Scope, canonical

TRACE = Path("workshop/benchmarking/books/mod.rs")
DRIVER = Path("workshop/benchmarking/benches/books.rs")
VERIFY = Path("workshop/benchmarking/tests/book_traces.rs")
SUITE = Path("workshop/conformance/src/books.rs")


class Trace(BaseModel):
    model_config = ConfigDict(strict=True, extra="forbid")
    policy: str
    kind: str
    depth_per_side: int
    stride: int
    span_ticks: int
    min_tick: int
    update_rows: int
    representation: str
    emit: bool
    capacity_per_side: int | None
    operations: int = Field(gt=0)

    def implementation(self) -> str:
        family = {
            "tree": "btree",
            "dense": "dense",
            "bitmap": "dense",
            "linear": "sorted_vec",
            "binary": "sorted_vec",
        }
        return f"marketforge-books.{family[self.policy]}"


class Record(BaseModel):
    id: str = Field(pattern=r"^[a-zA-Z0-9-]+$")
    case: Trace


class Traffic(BaseModel):
    model_config = ConfigDict(strict=True, extra="forbid")
    allocations: int = Field(ge=0)
    allocated_bytes: int = Field(ge=0)
    released_bytes: int = Field(ge=0)
    peak_extra_bytes: int = Field(ge=0)


class Memory(Record):
    initialization: Traffic
    warmup: Traffic
    cycle: Traffic
    retained_heap_bytes: int = Field(ge=0)
    inline_bytes: int = Field(gt=0)


class Distribution(BaseModel):
    count: int = Field(ge=512, le=512)
    p50_ns: int = Field(ge=0)
    p99_ns: int = Field(ge=0, le=1_000_000_000)


class Latency(Record):
    initialization: list[Distribution] = Field(min_length=3, max_length=3)
    distributions: list[Distribution] = Field(min_length=3, max_length=3)


class Result(BaseModel):
    scope: Scope
    outcome: Outcome
    measurement: Measurement
    operations_per_second: float = Field(gt=0, allow_inf_nan=False)
    memory: Memory
    latency: Latency

    def validate_run(self, commit: str) -> None:
        if self.outcome != Outcome.PASSED or self.scope.revision != commit:
            raise ValueError("Missing or stale trace verification")
        if (
            self.memory.case != self.latency.case
            or self.memory.id != self.latency.id
            or self.scope.case != self.memory.id
            or self.scope.implementation != self.memory.case.implementation()
            or canonical(self.scope.configuration) != canonical(self.memory.case.model_dump())
        ):
            raise ValueError("Incompatible trace settings")
        self.measurement.validate_evidence(self.scope)
        # Recheck even copied models, which may have bypassed field validation.
        memory = Memory.model_validate(self.memory.model_dump())
        timing = Latency.model_validate(self.latency.model_dump())
        live = 0
        for phase in (memory.initialization, memory.warmup, memory.cycle):
            delta = phase.allocated_bytes - phase.released_bytes
            live += delta
            if (
                live < 0
                or not max(0, delta) <= phase.peak_extra_bytes <= phase.allocated_bytes
                or bool(phase.allocations) != bool(phase.allocated_bytes)
                or phase.allocations > phase.allocated_bytes
            ):
                raise ValueError("Invalid allocation traffic")
        if live != memory.retained_heap_bytes:
            raise ValueError("Retained heap mismatch")
        if memory.case.policy in {"dense", "bitmap"} and any(
            t.allocations for t in (memory.warmup, memory.cycle)
        ):
            raise ValueError("Dense storage allocated during mutation")
        if any(d.p50_ns > d.p99_ns for d in timing.initialization + timing.distributions):
            raise ValueError("Invalid latency quantiles")
        if (
            not math.isfinite(self.operations_per_second)
            or self.operations_per_second != memory.case.operations * 1e9 / self.measurement.mean
        ):
            raise ValueError("Invalid throughput")


def validate_repeat(left: Result, right: Result, commit: str) -> None:
    """Only repeat measurements of the same verified trace and policy are eligible."""
    left.validate_run(commit)
    right.validate_run(commit)
    if left.memory.case.representation != "i64" or right.memory.case.representation != "i64":
        raise ValueError("No matching D06 verification")
    if (
        left.measurement.artifacts is None
        or right.measurement.artifacts is None
        or left.measurement.artifacts.run == right.measurement.artifacts.run
    ):
        raise ValueError("Duplicate run cannot establish a repeat")
    metrics = {"mean", "lower", "upper", "artifacts"}
    if left.scope.canonical() != right.scope.canonical() or canonical(
        left.measurement.model_dump(exclude=metrics)
    ) != canonical(right.measurement.model_dump(exclude=metrics)):
        raise ValueError("Non-equivalent book workloads")


def run(
    directory: Path, *, bench: bool, comparison: bool = False, build_only: bool = False
) -> tuple[Build, list[str]]:
    target = "books" if bench else "book_traces"
    command = [
        "cargo",
        "bench" if bench else "test",
        "--locked",
        "--message-format=json",
        "-p",
        "marketforge-benchmarking",
    ]
    if bench:
        command.extend(["--bench", target])
    else:
        command.extend(
            ["--release", "--test", target, "--", "--exact", "verified_traces", "--nocapture"]
        )
    if build_only:
        command.insert(2, "--no-run")
    env = {**os.environ, "CRITERION_HOME": str(directory)}
    env.pop("MARKETFORGE_D11", None)
    if comparison:
        env["MARKETFORGE_D11"] = "1"
    result = subprocess.run(
        command,
        text=True,
        stdout=subprocess.PIPE,
        timeout=600,
        check=True,
        env=env,
    )
    lines = result.stdout.splitlines()
    build = cargo_build(lines, bench=bench, target_name=target, component_name="marketforge_books")
    if (
        not build_only
        and not bench
        and not any("test result: ok. 1 passed;" in line for line in lines)
    ):
        raise ValueError("Missing successful trace test")
    return build, lines


def records[T: Record](lines: list[str], prefix: str, model: type[T]) -> dict[str, T]:
    cases: dict[str, T] = {}
    for line in lines:
        if prefix in line and not line.startswith("{"):
            item = model.model_validate_json(line.split(prefix, 1)[1])
            if item.id in cases:
                raise ValueError("Duplicate case")
            cases[item.id] = item
    if not cases:
        raise ValueError("Missing trace records")
    return cases


def hash_sources(*paths: Path) -> str:
    return hashlib.sha256(canonical([digest(path) for path in paths]).encode()).hexdigest()


def criterion(path: Path, probe: Memory) -> Estimate:
    data = json.loads((path / "benchmark.json").read_bytes())
    if (
        data["full_id"] != f"books/{probe.id}"
        or data["group_id"] != "books"
        or data["function_id"] != probe.id
        or data["directory_name"] != data["full_id"]
        or canonical(data["throughput"]) != canonical({"Elements": probe.case.operations})
    ):
        raise ValueError("Unexpected Criterion trace")
    samples = Samples.model_validate_json((path / "sample.json").read_bytes())
    if (
        len(samples.times) != 10
        or len(samples.times) != len(samples.iters)
        or any(t <= 0 for t in samples.times + samples.iters)
        or any(not n.is_integer() for n in samples.iters)
    ):
        raise ValueError("Invalid book samples")
    mean = Estimates.model_validate_json((path / "estimates.json").read_bytes()).mean
    observed = fmean(t / n for t, n in zip(samples.times, samples.iters, strict=True))
    if not math.isclose(mean.point_estimate, observed, rel_tol=1e-12):
        raise ValueError("Criterion mean does not match raw times")
    return mean


def read_case(
    directory: Path, run_id: UUID, scope: Scope, build: Build, probe: Memory, timing: Latency
) -> Result:
    path = directory / "books" / probe.id / "new"
    mean = criterion(path, probe)
    interval = mean.confidence_interval
    evidence = path / "verification.json"
    with evidence.open("x") as stream:
        json.dump({"memory": probe.model_dump(), "latency": timing.model_dump()}, stream)
    artifacts = Artifacts(
        run=run_id,
        sha256={str(p.relative_to(directory)): digest(p) for p in path.glob("*.json")},
    )
    artifacts.verify(directory.parent)
    sample = Measurement(
        scope_sha256=scope.digest(),
        artifacts=artifacts,
        benchmark_build=build,
        benchmark_settings_sha256=build_identity(bench=True),
        workload=hash_sources(TRACE, DRIVER),
        backend="Criterion 0.8.2 and HdrHistogram 7.6.0",
        boundary=f"books/{probe.id}, two phases, full validation and commit",
        warmup_ms=25,
        samples=10,
        unit="ns/cycle",
        mean=mean.point_estimate,
        lower=interval.lower_bound,
        upper=interval.upper_bound,
        confidence=interval.confidence_level,
    )
    return Result(
        scope=scope,
        outcome=Outcome.PASSED,
        measurement=sample,
        operations_per_second=probe.case.operations * 1e9 / sample.mean,
        memory=probe,
        latency=timing,
    )


def host_identity(comparison: bool) -> str:
    host = environment()
    if comparison:
        host += f" affinity={sorted(os.sched_getaffinity(0))}"
    return host


def capture(root: Path, *, comparison: bool = False) -> Path:
    commit = revision()
    run_id = uuid4()
    directory = (root / str(run_id)).resolve()
    directory.mkdir(parents=True, exist_ok=False)
    started = datetime.now(UTC)
    verified, lines = run(directory, bench=False, comparison=comparison)
    memory = records(lines, "book_memory=", Memory)
    if revision() != commit:
        raise RuntimeError("Revision changed after verification")
    measured, lines = run(directory, bench=True, comparison=comparison)
    latency = records(lines, "book_latency=", Latency)
    if latency.keys() != memory.keys() or revision() != commit:
        raise ValueError("Verification and measurement inventories differ")
    results: list[Result] = []
    host, toolchain = host_identity(comparison), output("rustc", "-Vv")
    for identity, probe in memory.items():
        configuration: dict[str, JsonValue] = probe.case.model_dump(mode="json")
        scope = Scope(
            implementation=probe.case.implementation(),
            revision=commit,
            contract="depth.book",
            contract_revision="1",
            requirement="D07.trace",
            case=identity,
            configuration=configuration,
            representation=f"i64_price_{probe.case.representation}_quantity_no_level_metadata",
            suite=hash_sources(SUITE, VERIFY),
            fixture=digest(TRACE),
            provenance="synthetic full coverage in D06 UNITS, deterministic A-B-A",
            dependencies=digest("Cargo.lock"),
            features="conformance/books",
            toolchain=toolchain,
            environment=host,
            verification_build=verified,
        )
        result = read_case(directory, run_id, scope, measured, probe, latency[identity])
        result.validate_run(commit)
        results.append(result)
    if revision() != commit or verified.common_settings_sha256 != build_identity(bench=False):
        raise RuntimeError("Checkout or build settings changed")
    manifest = directory / "manifest.json"
    with manifest.open("x") as stream:
        json.dump(
            {"started": started.isoformat(), "cases": [r.model_dump(mode="json") for r in results]},
            stream,
            indent=2,
            sort_keys=True,
        )
    print(
        f"{len(results)} verified trace measurements at {manifest}",
        file=sys.stderr if comparison else sys.stdout,
    )
    return manifest


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--artifacts", type=Path, default=Path.home() / ".local/share/marketforge/benchmarks"
    )
    options = parser.parse_args()
    capture(options.artifacts)


if __name__ == "__main__":
    main()
