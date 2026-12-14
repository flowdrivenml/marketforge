"""Small synthetic evidence checks independent of local campaigns."""

import json
from pathlib import Path
from uuid import uuid4

import pytest

from workshop.benchmarking.evaluate_books import (
    CURRENT,
    FILES,
    eligible,
    inventory,
    reversals,
    sweeps,
    validate_pair,
    verify_files,
)
from workshop.benchmarking.evidence import Artifacts
from workshop.benchmarking.test_books import specimen
from workshop.benchmarking.verify_books import Result
from workshop.benchmarking.verify_cents import digest


def case(name: str) -> Result:
    base = specimen()
    trace = CURRENT[name]
    updates = {"case": trace, "id": name}
    scope = base.scope.model_copy(
        update={
            "case": name,
            "configuration": trace.model_dump(),
            "implementation": trace.implementation(),
        }
    )
    sample = base.measurement.model_copy(
        update={
            "scope_sha256": scope.digest(),
            "boundary": f"books/{name}, two phases, full validation and commit",
        }
    )
    return Result(
        scope=scope,
        outcome=base.outcome,
        measurement=sample,
        operations_per_second=trace.operations * 1e9 / sample.mean,
        memory=base.memory.model_copy(update=updates),
        latency=base.latency.model_copy(update=updates),
    )


def test_matched_financial_work_only() -> None:
    a = case("tree-Absolute-d64-s3-b4-i64-false")
    b = case("bitmap-Absolute-d64-s3-b4-i64-false")
    assert validate_pair(a, b, "current") == (a.scope.digest(), b.scope.digest())
    for different in (
        "bitmap-Absolute-d64-s3-b4-i64-true",
        "bitmap-Absolute-d64-s3-b8-i64-false",
        "bitmap-Relative-d64-s3-b4-i64-false",
        "bitmap-Absolute-d32-s3-b1-i64-false",
    ):
        with pytest.raises(ValueError, match="Incompatible"):
            validate_pair(a, case(different), "current")
    with pytest.raises(ValueError, match="stale"):
        validate_pair(a, b, "next")
    with pytest.raises(ValueError, match="Wrong boundary"):
        validate_pair(
            a,
            b.model_copy(
                update={"measurement": b.measurement.model_copy(update={"boundary": "reads only"})}
            ),
            "current",
        )
    with pytest.raises(ValueError, match="Incompatible"):
        validate_pair(
            a,
            b.model_copy(
                update={"measurement": b.measurement.model_copy(update={"warmup_ms": 42})}
            ),
            "current",
        )


def test_complete_configuration_matrix() -> None:
    prior = inventory(historical=True)
    assert len(prior) == 75 and len(CURRENT) == 305
    assert {name for name in prior if name not in CURRENT} == {
        name for name, c in prior.items() if c.representation == "i32"
    }
    assert len(prior.keys() - CURRENT.keys()) == 10
    with pytest.raises(ValueError, match="Incomplete matrix"):
        eligible([{}, {}, {}], "current")


def test_verify_files_and_recompute_mean(tmp_path: Path) -> None:
    r = case("tree-Absolute-d8-s1-b1-i64-false")
    identifier = uuid4()
    root = tmp_path / str(identifier)
    directory = root / "books" / r.scope.case / "new"
    directory.mkdir(parents=True)

    def write(name: str, data: object) -> None:
        (directory / f"{name}.json").write_text(json.dumps(data))

    def refresh() -> Result:
        artifacts = Artifacts(
            run=identifier,
            sha256={str(p.relative_to(root)): digest(p) for p in directory.glob("*.json")},
        )
        return r.model_copy(
            update={"measurement": r.measurement.model_copy(update={"artifacts": artifacts})}
        )

    write(
        "benchmark",
        {
            "full_id": f"books/{r.scope.case}",
            "directory_name": f"books/{r.scope.case}",
            "function_id": r.scope.case,
            "group_id": "books",
            "throughput": {"Elements": 2},
        },
    )
    write("sample", {"times": [4] * 10, "iters": [2] * 10})
    write(
        "estimates",
        {
            "mean": {
                "point_estimate": 2,
                "confidence_interval": {
                    "lower_bound": 1,
                    "upper_bound": 3,
                    "confidence_level": 0.95,
                },
            }
        },
    )
    write("verification", r.model_dump(include={"latency", "memory"}))
    with pytest.raises(ValueError, match="Incomplete artifact"):
        verify_files(tmp_path, identifier, refresh())
    write("tukey", [])
    assert len(list(directory.glob("*.json"))) == len(FILES)
    pinned = refresh()
    assert verify_files(tmp_path, identifier, pinned) == digest(directory / "sample.json")
    write("verification", {})
    with pytest.raises(ValueError, match="Invalid artifact"):
        verify_files(tmp_path, identifier, pinned)
    with pytest.raises(ValueError, match="Inconsistent verification"):
        verify_files(tmp_path, identifier, refresh())
    write("sample", {"times": [8] * 10, "iters": [2] * 10})
    with pytest.raises(ValueError, match="Criterion mean"):
        verify_files(tmp_path, identifier, refresh())


def test_overlaps_never_imply_crossing() -> None:
    assert reversals([(8, ""), (16, "")]) == "inconclusive"
    assert reversals([(8, "tree"), (16, ""), (32, "tree")]).startswith("none observed")
    assert reversals([(8, "tree"), (16, ""), (32, "dense")]) == "8–32 tree→dense / overlap at 16"


def test_full_sweeps_and_repeated_run() -> None:
    trials = [{name: case(name) for name in CURRENT} for _ in range(3)]
    with pytest.raises(ValueError, match="Duplicate run"):
        eligible([trials[0], trials[1], trials[1]], "current")
    axes = sweeps(eligible(trials, "current"))
    assert len(axes) == 100
    assert sorted(x for x, _ in axes["Depth, span 384 · Mixed tree/dense"]) == [16, 32, 64]
    assert sorted(x for x, _ in axes["Batch, depth 64, stride 3 · Absolute linear/binary"]) == [
        1,
        2,
        4,
        8,
        16,
        32,
        64,
    ]
