"""Negative controls for scoped, local book evidence. No database or timing."""

from uuid import uuid4

import pytest

from workshop.benchmarking.evidence import Artifacts, Measurement
from workshop.benchmarking.verify_books import (
    Distribution,
    Latency,
    Memory,
    Result,
    Trace,
    Traffic,
    validate_repeat,
)
from workshop.conformance.evidence import Build, Outcome, Scope


def specimen(*, depth: int = 8, quantity: str = "i64") -> Result:
    trace = Trace(
        policy="tree",
        kind="Absolute",
        depth_per_side=depth,
        stride=1,
        span_ticks=depth * 2,
        min_tick=101 - depth,
        update_rows=1,
        representation=quantity,
        emit=False,
        capacity_per_side=None,
        operations=2,
    )
    verified = Build(
        target="test:book_traces:release",
        role="verification",
        executable_sha256="1" * 64,
        component_sha256="2" * 64,
        common_settings_sha256="3" * 64,
        component_features=(),
        component_profile={"opt_level": "3"},
    )
    scope = Scope(
        implementation="marketforge-books.btree",
        revision="current",
        contract="depth.book",
        contract_revision="1",
        requirement="D07.trace",
        case=f"tree-Absolute-d{depth}-s1-b1-{quantity}-false",
        configuration=trace.model_dump(),
        representation="price:i64,quantity:i64,metadata:()",
        suite="suite",
        fixture="synthetic",
        dependencies="example",
        features="conformance/books",
        toolchain="test",
        environment="test",
        provenance="test",
        verification_build=verified,
    )
    empty = Traffic(allocations=0, allocated_bytes=0, released_bytes=0, peak_extra_bytes=0)
    memory = Memory(
        id=scope.case,
        case=trace,
        initialization=Traffic(
            allocations=1, allocated_bytes=1, released_bytes=0, peak_extra_bytes=1
        ),
        warmup=empty,
        cycle=empty,
        retained_heap_bytes=1,
        inline_bytes=1,
    )
    latency = Latency(
        id=scope.case,
        case=trace,
        initialization=[Distribution(count=512, p50_ns=2, p99_ns=5)] * 3,
        distributions=[Distribution(count=512, p50_ns=1, p99_ns=2)] * 3,
    )
    sample = Measurement(
        scope_sha256=scope.digest(),
        benchmark_build=verified.model_copy(
            update={
                "target": "bench:books:bench",
                "role": "benchmark",
                "executable_sha256": "4" * 64,
            }
        ),
        benchmark_settings_sha256="5" * 64,
        workload="trace",
        backend="example",
        unit="ns/cycle",
        boundary="cycle",
        samples=10,
        warmup_ms=25,
        lower=1,
        mean=2,
        upper=3,
        confidence=0.95,
        artifacts=Artifacts(run=uuid4(), sha256={"sample.json": "a" * 64}),
    )
    return Result(
        scope=scope,
        outcome=Outcome.PASSED,
        memory=memory,
        latency=latency,
        measurement=sample,
        operations_per_second=1e9,
    )


def test_only_verified_repeats() -> None:
    a, b = specimen(), specimen()
    validate_repeat(a, b, "current")
    with pytest.raises(ValueError, match="Duplicate run"):
        validate_repeat(a, a, "current")
    with pytest.raises(ValueError, match="stale"):
        validate_repeat(a, b, "new")
    with pytest.raises(ValueError, match="stale"):
        validate_repeat(a, b.model_copy(update={"outcome": Outcome.FAILED}), "current")
    other = specimen(depth=16)
    with pytest.raises(ValueError, match="Non-equivalent"):
        validate_repeat(a, other, "current")
    with pytest.raises(ValueError, match="settings"):
        validate_repeat(a, b.model_copy(update={"memory": other.memory}), "current")
    with pytest.raises(ValueError, match="scope"):
        validate_repeat(a, other.model_copy(update={"measurement": a.measurement}), "current")
    probe = specimen(quantity="i32")
    with pytest.raises(ValueError, match="D06"):
        validate_repeat(probe, probe, "current")


def test_inconsistent_metrics_fail_closed() -> None:
    valid = specimen()
    for value in (float("inf"), -1.0, 1.0):
        with pytest.raises(ValueError, match="throughput"):
            validate_repeat(
                valid, valid.model_copy(update={"operations_per_second": value}), "current"
            )
    for patch in ({"allocations": -1}, {"peak_extra_bytes": 2}, {"released_bytes": 2}):
        phase = valid.memory.cycle.model_copy(update=patch)
        memory = valid.memory.model_copy(update={"cycle": phase})
        with pytest.raises(ValueError):
            validate_repeat(valid, valid.model_copy(update={"memory": memory}), "current")
    bad = Distribution(count=512, p50_ns=3, p99_ns=1)
    for key in ("initialization", "distributions"):
        latency = valid.latency.model_copy(update={key: [bad] * 3})
        with pytest.raises(ValueError, match="quantiles"):
            validate_repeat(valid, valid.model_copy(update={"latency": latency}), "current")
