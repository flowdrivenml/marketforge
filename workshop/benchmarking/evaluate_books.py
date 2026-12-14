"""Audit Batch 05 or compare three independent D11 trials on a clean revision."""

import argparse
import hashlib
import json
import subprocess
from collections import defaultdict
from datetime import datetime
from itertools import combinations
from pathlib import Path
from statistics import median
from uuid import UUID

from pydantic import BaseModel

from workshop.benchmarking.verify_books import (
    DRIVER,
    SUITE,
    TRACE,
    VERIFY,
    Result,
    Trace,
    Traffic,
    capture,
    criterion,
    host_identity,
    run,
    validate_repeat,
)
from workshop.benchmarking.verify_cents import build_identity, digest, output, revision
from workshop.conformance.evidence import Build, canonical

HISTORICAL = "563b7d593f0aa58a7b795a9dc32b247d83a88e2e"
PIN = "64439836-4d51-4a0e-9b8c-03bbb7701df5:97f0ce949f8b5f1882c627ca2192c2d765879b4ddc19ac5f3e468672534b9f89"
DECLARATIONS = Path("workshop/components/declarations/src/books.rs")
POLICIES = ("tree", "dense", "bitmap", "linear", "binary")
FILES = ("benchmark", "estimates", "sample", "tukey", "verification")
type Trial = dict[str, Result]
type Builds = tuple[Build, Build]


class Manifest(BaseModel, extra="forbid"):
    started: datetime
    cases: list[Result]


def inventory(*, historical: bool = False) -> dict[str, Trace]:
    """Expected workload, independent of observed cases and surviving files."""
    traces: dict[str, Trace] = {}

    def add(
        depth: int, stride: int, batch: int, kinds: str, *, emit: bool = False, q: str = "i64"
    ) -> None:
        span = 2 * depth * stride
        for kind in kinds.split():
            rows = {"Lookup": 0, "Traversal": 0, "Mixed": 2, "Snapshot": 2 * depth}.get(kind, batch)
            for policy in POLICIES:
                identity = f"{policy}-{kind}-d{depth}-s{stride}-b{rows}-{q}-{str(emit).lower()}"
                traces[identity] = Trace(
                    policy=policy,
                    kind=kind,
                    depth_per_side=depth,
                    stride=stride,
                    span_ticks=span,
                    min_tick=max(1, 101 - span // 2),
                    update_rows=rows,
                    representation=q,
                    emit=emit,
                    capacity_per_side={"tree": None, "bitmap": span, "dense": span}.get(
                        policy, depth
                    ),
                    operations={"Lookup": 8, "Traversal": 12, "Mixed": 22}.get(kind, 2),
                )

    base = "Snapshot Absolute Relative Lookup Traversal"
    add(8, 1, 1, base)
    add(64, 3, 4, base + " Mixed")
    if historical:
        add(64, 3, 4, "Absolute Mixed", q="i32")
    else:
        for depth in (8, 16, 24, 32, 48, 96, 128):
            add(depth, 3, 1, "Absolute Lookup Traversal Mixed")
        for rows in (1, 2, 8, 16, 32, 64):
            add(64, 3, rows, "Absolute")
        add(64, 1, 1, "Lookup Traversal")
        for stride in (2, 4, 6, 12):
            add(64, stride, 1, "Traversal Mixed")
        add(16, 12, 1, "Traversal Mixed")
        add(32, 6, 1, "Traversal Mixed")
    add(64, 3, 4, "Snapshot Absolute", emit=True)
    return traces


def validate_pair(left: Result, right: Result, commit: str) -> tuple[str, str]:
    """Only policy, implementation and physical capacity may vary within a cell."""
    for r in (left, right):
        r.validate_run(commit)
        if r.memory.case.representation != "i64" or r.memory.case != CURRENT.get(r.scope.case):
            raise ValueError("Unverified configuration")
        if (
            r.measurement.boundary
            != f"books/{r.scope.case}, two phases, full validation and commit"
        ):
            raise ValueError("Wrong boundary")

    def common(r: Result) -> str:
        return canonical(
            [
                r.scope.model_dump(exclude={"case", "implementation", "configuration"}),
                r.memory.case.model_dump(exclude={"policy", "capacity_per_side"}),
                r.measurement.model_dump(
                    exclude={"boundary", "scope_sha256", "mean", "lower", "upper", "artifacts"}
                ),
            ]
        )

    if left.memory.case.policy == right.memory.case.policy or common(left) != common(right):
        raise ValueError("Incompatible policies or workloads")
    return left.scope.digest(), right.scope.digest()


CURRENT = inventory()


def verify_files(root: Path, identifier: UUID, result: Result) -> str:
    sample = result.measurement
    artifacts = sample.artifacts
    prefix = f"books/{result.scope.case}/new"
    if (
        artifacts is None
        or artifacts.run != identifier
        or artifacts.sha256.keys() != {f"{prefix}/{name}.json" for name in FILES}
    ):
        raise ValueError("Incomplete artifact inventory")
    artifacts.verify(root)
    directory = root / str(identifier) / prefix
    estimate = criterion(directory, result.memory)
    interval = estimate.confidence_interval
    if (sample.mean, sample.lower, sample.upper, sample.confidence) != (
        estimate.point_estimate,
        interval.lower_bound,
        interval.upper_bound,
        interval.confidence_level,
    ):
        raise ValueError("Incorrect estimates")
    sidecar = json.loads((directory / "verification.json").read_bytes())
    if canonical(sidecar) != canonical(result.model_dump(include={"latency", "memory"})):
        raise ValueError("Inconsistent verification file")
    return artifacts.sha256[f"{prefix}/sample.json"]


def source(commit: str, *paths: Path) -> str:
    hashes = [
        hashlib.sha256(
            subprocess.check_output(["git", "show", f"{commit}:{p}"], timeout=30)
        ).hexdigest()
        for p in paths
    ]
    return hashes[0] if len(paths) == 1 else hashlib.sha256(canonical(hashes).encode()).hexdigest()


def audit(root: Path, pin: str, commit: str, builds: Builds | None, seen: set[str]) -> Trial:
    run_id, expected = pin.split(":")
    identifier = UUID(run_id)
    path = root / str(identifier) / "manifest.json"
    if digest(path) != expected:
        raise ValueError("Manifest hash mismatch")
    manifest = Manifest.model_validate_json(path.read_bytes())
    historical = commit == HISTORICAL and pin == PIN
    matrix = inventory(historical=True) if historical else CURRENT
    trial = {r.scope.case: r for r in manifest.cases}
    if list(trial) != list(matrix) or len(trial) != len(manifest.cases):
        raise ValueError("Duplicate or incomplete workload inventory")
    if (
        source(commit, DECLARATIONS)
        != "58022c1129e36f6595c2b57700b2b82d6621ac6aa749cb849ce095905623c738"
    ):
        raise ValueError("Reconcile modified declaration mapping")
    suite, fixture = source(commit, SUITE, VERIFY), source(commit, TRACE)
    workload, lock = source(commit, TRACE, DRIVER), source(commit, Path("Cargo.lock"))
    first = manifest.cases[0]
    if historical:
        # The Batch 05 report pins both original build records via its manifest digest.
        verify, bench = first.scope.verification_build, first.measurement.benchmark_build
        if verify is None or bench is None:
            raise ValueError("Missing historical builds")
        builds = verify, bench
    if builds is None:
        raise ValueError("No current builds")
    test, timing = builds
    if (
        test.target != "test:book_traces:release"
        or timing.target != "bench:books:bench"
        or test.executable_sha256 == timing.executable_sha256
        or test.component_features
        or test.component_profile.get("opt_level") != "3"
    ):
        raise ValueError("Invalid book build")
    compiler = output("rustc", "-Vv")
    host = host_identity(not historical)
    settings = timing.common_settings_sha256 if historical else build_identity(bench=True)
    for name, r in trial.items():
        r.validate_run(commit)
        c = matrix[name]
        s, m = r.scope, r.measurement
        if (
            c != r.memory.case
            or s.contract != "depth.book"
            or s.contract_revision != "1"
            or s.requirement != "D07.trace"
            or s.features != "conformance/books"
            or s.representation != f"i64_price_{c.representation}_quantity_no_level_metadata"
            or s.provenance != "synthetic full coverage in D06 UNITS, deterministic A-B-A"
            or s.suite != suite
            or s.fixture != fixture
            or s.dependencies != lock
            or s.environment != host
            or s.toolchain != compiler
            or s.verification_build is None
            or m.benchmark_build is None
            or canonical(s.verification_build.model_dump()) != canonical(test.model_dump())
            or canonical(m.benchmark_build.model_dump()) != canonical(timing.model_dump())
            or m.benchmark_settings_sha256 != settings
            or m.workload != workload
            or m.boundary != f"books/{name}, two phases, full validation and commit"
            or m.backend != "Criterion 0.8.2 and HdrHistogram 7.6.0"
            or (m.warmup_ms, m.samples, m.unit, m.confidence) != (25, 10, "ns/cycle", 0.95)
        ):
            raise ValueError(f"Stale or incompatible evidence for {name}")
        fingerprint = verify_files(root, identifier, r)
        if fingerprint in seen:
            raise ValueError("Repeated raw sample")
        seen.add(fingerprint)
    return trial


def eligible(trials: list[Trial], commit: str) -> dict[str, list[Result]]:
    """One full block per independent process. Validate before summarizing."""
    if len(trials) != 3 or any(t.keys() != CURRENT.keys() for t in trials):
        raise ValueError("Incomplete matrix")
    cells: dict[str, list[Result]] = {}
    for name in CURRENT:
        repeats = [t[name] for t in trials]
        for a, b in combinations(repeats, 2):
            validate_repeat(a, b, commit)
            if a.memory != b.memory:
                raise ValueError("Inconsistent allocation probe")
        if name.startswith("tree-"):
            for trial in trials:
                for p in POLICIES[1:]:
                    validate_pair(trial[name], trial[name.replace("tree-", p + "-")], commit)
        cells[name] = repeats
    return cells


def envelope(rows: list[Result]) -> tuple[float, float]:
    return min(r.measurement.lower for r in rows), max(r.measurement.upper for r in rows)


def reversals(points: list[tuple[int, str]]) -> str:
    """Bracket only between separated observations. Never impute a winner at overlaps."""
    previous = ""
    last = 0
    switches: list[str] = []
    uncertain: list[str] = []
    for value, leader in sorted(points):
        if not leader:
            uncertain.append(str(value))
            continue
        if previous and previous != leader:
            switches.append(f"{last}–{value} {previous}→{leader}")
        last, previous = value, leader
    summary = ", ".join(switches) or (f"none observed ({previous})" if previous else "inconclusive")
    if uncertain and previous:
        summary += " / overlap at " + ", ".join(uncertain)
    return summary


def sweeps(cells: dict[str, list[Result]]) -> dict[str, list[tuple[int, str]]]:
    axes: dict[str, list[tuple[int, str]]] = defaultdict(list)
    for name, case in CURRENT.items():
        if case.policy != "tree" or case.emit or case.kind in {"Snapshot", "Relative"}:
            continue
        key = name.removeprefix("tree-")
        depth, stride, batch = case.depth_per_side, case.stride, case.update_rows
        for a, b in combinations(POLICIES, 2):
            al, ah = envelope(cells[f"{a}-{key}"])
            bl, bh = envelope(cells[f"{b}-{key}"])
            lead = a if ah < bl else b if bh < al else ""
            label = f"{case.kind} {a}/{b}"
            if stride == 3 and (case.kind != "Absolute" or batch == 1):
                axes[f"Depth, stride 3 · {label}"].append((depth, lead))
            if depth == 64 and case.kind in {"Traversal", "Mixed", "Lookup"}:
                axes[f"Stride, depth 64 · {label}"].append((stride, lead))
            if case.span_ticks == 384 and case.kind in {"Traversal", "Mixed"}:
                axes[f"Depth, span 384 · {label}"].append((depth, lead))
            if depth == 64 and stride == 3 and case.kind == "Absolute":
                axes[f"Batch, depth 64, stride 3 · {label}"].append((batch, lead))
    return axes


def allocations(phase: Traffic) -> str:
    return f"{phase.allocations}/{phase.allocated_bytes}/{phase.released_bytes}/{phase.peak_extra_bytes}"


def report(cells: dict[str, list[Result]], pins: list[str]) -> None:
    first = next(iter(cells.values()))[0]
    print("# D11 local order-book evaluation\n")
    print(f"Revision `{first.scope.revision}` on {first.scope.environment}.")
    print(
        first.scope.toolchain.splitlines()[0], "with locked dependencies", first.scope.dependencies
    )
    print(
        "\nRun UUID and SHA-256 of each `<UUID>/manifest.json` under the selected artifact root. "
        "Each manifest pins all five per-case JSON files and both builds.\n"
    )
    for pin in pins:
        print(f"- `{pin}`")
    print(
        "\nThree serial process trials with 305 exact i64 configurations each. "
        "Full tick-grid coverage in D06 base units with no level metadata. "
        "Ten legacy i32 probes excluded for lack of matching D06 verification. "
        "Batch 05 contributes no timing samples."
    )
    print("\n## Brackets for warmed cycle means\n")
    print(
        "A policy leads only when its entire interval envelope lies below its peer’s. "
        "Arrows show a change of leader between tested points. Overlap remains inconclusive. "
        "These exploratory brackets do not estimate crossing points or correct for multiple comparisons. "
        "Depth varies span at fixed stride. Stride changes span and occupancy at fixed depth. "
        "At fixed span, depth and occupancy move together. Absolute depth sweeps use single edits. "
        "Snapshots and relative edits have no independent sweep.\n"
    )
    print("| Axis and pair | Observed brackets or limitations |\n|---|---|")
    for key, points in sorted(sweeps(cells).items()):
        print(f"| {key} | {reversals(points)} |")
    print("\n## Exact cases\n")
    print(
        "d = levels per side, s = stride in ticks, b = rows per batch, final Boolean = change emission. "
        "Span = 2ds ticks. Each side occupies d of those addresses. "
        "Capacity is per-side dense slots, vector levels or dynamic tree. "
        "Mops/s counts millions of complete batch applications or query calls per second. "
        "Compare policies within a row suffix only.\n"
    )
    print(
        "Criterion median of trial means in ns/cycle with the outer limits of their individual "
        "95% intervals in brackets. These limits are descriptive. HDR p50 and p99 in ns "
        "are medians over nine sets of 512 observations with min–max across sets. "
        "Init includes construction and first snapshot. Separate allocation counts "
        "show requests / bytes allocated / bytes released / peak extra live bytes. "
        "Heap includes scratch. Closed-loop timing includes clock costs in HDR. "
        "Fixed case order, host activity and scheduler jitter can bias these short trials. "
        "No queueing, network processing, integrity policy or recovery measured.\n"
    )
    print(
        "| Case | ns/cycle | Mops/s | Init p50 | Init p99 | Cycle p50 | Cycle p99 | Heap B | Inline B | Capacity | Init allocations | Warm allocations | Cycle allocations |"
    )
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for name, rows in cells.items():
        low, high = envelope(rows)
        ns = median(r.measurement.mean for r in rows)
        memory = rows[0].memory
        quantiles: list[str] = []
        for init in (True, False):
            sets = [
                d
                for r in rows
                for d in (r.latency.initialization if init else r.latency.distributions)
            ]
            for values in ([d.p50_ns for d in sets], [d.p99_ns for d in sets]):
                quantiles.append(f"{median(values)} [{min(values)}–{max(values)}]")
        print(
            f"| {name} | {ns:.2f} [{low:.2f}–{high:.2f}] | {memory.case.operations * 1e3 / ns:.4g} | "
            f"{' | '.join(quantiles)} | {memory.retained_heap_bytes} | {memory.inline_bytes} | "
            f"{memory.case.capacity_per_side or 'dynamic'} | {allocations(memory.initialization)} | "
            f"{allocations(memory.warmup)} | {allocations(memory.cycle)} |"
        )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument(
        "--audit", action="store_true", help="verify the pinned prior Batch 05 run only"
    )
    mode.add_argument("--run", action="store_true", help="capture three new trials in isolation")
    mode.add_argument("--replay", nargs=3, metavar="UUID:SHA256", help="check pinned trials again")
    parser.add_argument(
        "--artifacts", type=Path, default=Path.home() / ".local/share/marketforge/benchmarks"
    )
    args = parser.parse_args()
    root = Path(args.artifacts).resolve()
    seen: set[str] = set()
    if args.audit:
        audit(root, PIN, HISTORICAL, None, seen)
        print(f"Batch 05 historical only. 75 cases and {len(seen) * 5} artifacts verified.")
        return
    commit = revision()
    builds: Builds = (
        run(root, bench=False, build_only=True)[0],
        run(root, bench=True, build_only=True)[0],
    )
    pins: list[str] = []
    if args.run:
        for _ in range(3):
            path = capture(root, comparison=True)
            pins.append(f"{path.parent.name}:{digest(path)}")
    else:
        pins = args.replay
    trials = [audit(root, pin, commit, builds, seen) for pin in pins]
    cells = eligible(trials, commit)
    if revision() != commit:
        raise ValueError("Checkout changed")
    report(cells, pins)


if __name__ == "__main__":
    main()
