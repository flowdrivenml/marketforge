"""Run one scoped correctness case before a fresh benchmark on the same checkout."""

import argparse
import asyncio
import hashlib
import json
import os
import platform
import subprocess
import tempfile
from pathlib import Path
from uuid import UUID

from pydantic import BaseModel, JsonValue

from forge.shared.database.testing import testing_connection, testing_dsn
from workshop.benchmarking.evidence import Measurement, attach, read_sample
from workshop.conformance.evidence import Outcome, Scope, read_result, record


class Declaration(BaseModel):
    implementation: str
    contract: str
    revision: str
    representation: str
    requirements: list[str]
    configuration: dict[str, JsonValue]


class Interval(BaseModel):
    confidence_level: float
    lower_bound: float
    upper_bound: float


class Estimate(BaseModel):
    point_estimate: float
    confidence_interval: Interval


class Estimates(BaseModel):
    mean: Estimate


class Samples(BaseModel):
    times: list[float]
    iters: list[float]


def output(*args: str) -> str:
    return subprocess.check_output(args, text=True, timeout=300).strip()


def revision() -> str:
    if output("git", "status", "--porcelain"):
        raise ValueError("Evidence requires a clean checkout")
    return output("git", "rev-parse", "HEAD")


def digest(path: str) -> str:
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def build_identity() -> str:
    # Preserve identity without disclosing environment values or private paths.
    settings = {
        key: value
        for key, value in os.environ.items()
        if key.startswith(("CARGO_PROFILE_", "CARGO_TARGET_", "CARGO_BUILD_", "RUSTC"))
        or key in {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTUP_TOOLCHAIN"}
    }
    directories = [p / ".cargo" for p in (Path.cwd(), *Path.cwd().parents)]
    directories.append(Path(os.getenv("CARGO_HOME", Path.home() / ".cargo")))
    for directory in directories:
        for filename in ("config", "config.toml"):
            path = directory / filename
            if path.is_file():
                settings[str(path)] = digest(str(path))
    identity = hashlib.sha256(json.dumps(settings, sort_keys=True).encode()).hexdigest()
    return f"release+bench, declarations/numerical, default numerical, build={identity}"


def environment() -> str:
    cpu = platform.processor()
    path = Path("/proc/cpuinfo")
    if path.is_file():
        cpu = next(
            (
                line.split(":", 1)[1].strip()
                for line in path.read_text().splitlines()
                if line.startswith("model name")
            ),
            cpu,
        )
    if not cpu:
        raise RuntimeError("CPU model unavailable")
    return f"{platform.platform()} {cpu} {os.cpu_count()} CPUs"


def verify() -> tuple[Scope, Outcome]:
    commit = revision()
    result = subprocess.run(
        [
            "cargo",
            "test",
            "--release",
            "--locked",
            "-p",
            "marketforge-conformance",
            "--test",
            "cents",
            "--",
            "--exact",
            "signed_fixed_cents",
            "--nocapture",
        ],
        text=True,
        stdout=subprocess.PIPE,
        timeout=300,
        check=False,
    )
    lines = result.stdout.splitlines()
    declarations = [
        line.removeprefix("declaration=") for line in lines if line.startswith("declaration=")
    ]
    if len(declarations) != 1 or revision() != commit:
        raise RuntimeError("Missing or ambiguous verification scope")
    declaration = Declaration.model_validate_json(declarations[0])
    if (
        declaration.implementation != "marketforge-numerical.fixed"
        or declaration.configuration != {"scale": 2, "domain": "signed"}
        or "C01.1" not in declaration.requirements
    ):
        raise ValueError("Incompatible workload declaration")
    scope = Scope(
        implementation=declaration.implementation,
        revision=commit,
        contract=declaration.contract,
        contract_revision=declaration.revision,
        requirement="C01.1",
        configuration=declaration.configuration,
        representation=declaration.representation,
        case="signed_fixed_cents",
        suite=digest("workshop/conformance/tests/cents.rs"),
        fixture=digest("workshop/components/numerical/fixtures/common.rs"),
        provenance="synthetic exact cents",
        dependencies=digest("Cargo.lock"),
        features=build_identity(),
        toolchain=output("rustc", "-Vv"),
        environment=environment(),
    )
    if result.returncode == 0 and "test signed_fixed_cents ... ok" in lines:
        return scope, Outcome.PASSED
    if result.returncode != 0 and "test signed_fixed_cents ... FAILED" in lines:
        return scope, Outcome.FAILED
    return scope, Outcome.EXECUTION_ERROR


def measure(directory: Path) -> Measurement:
    subprocess.run(
        ["cargo", "bench", "--locked", "-p", "marketforge-benchmarking", "--bench", "fields"],
        check=True,
        timeout=300,
        env={**os.environ, "CRITERION_HOME": str(directory)},
    )
    run = directory / "cents/fixed/new"
    samples = Samples.model_validate_json((run / "sample.json").read_bytes())
    if len(samples.times) != len(samples.iters) or any(
        t <= 0 for t in samples.times + samples.iters
    ):
        raise ValueError("Invalid benchmark samples")
    mean = Estimates.model_validate_json((run / "estimates.json").read_bytes()).mean
    interval = mean.confidence_interval
    return Measurement(
        workload=digest("workshop/benchmarking/benches/fields.rs"),
        backend="criterion 0.8.2",
        boundary="cents/fixed, one traversal of ten valid text tokens",
        warmup_ms=100,
        samples=len(samples.times),
        unit="ns/batch",
        mean=mean.point_estimate,
        lower=interval.lower_bound,
        upper=interval.upper_bound,
        confidence=interval.confidence_level,
    )


async def save_case(scope: Scope, outcome: Outcome) -> UUID:
    async with testing_connection(testing_dsn()) as connection:
        key = await record(
            connection, scope, outcome, "cargo test --release --test cents signed_fixed_cents"
        )
        saved, status, _ = await read_result(connection, key)
        if saved.canonical() != scope.canonical() or status != outcome:
            raise RuntimeError("Verification round trip failed")
        return key


async def save_measurement(key: UUID, scope: Scope, sample: Measurement) -> None:
    async with testing_connection(testing_dsn()) as connection:
        sample_id = await attach(connection, key, scope, sample)
        saved, metrics = await read_sample(connection, sample_id)
        if saved.canonical() != scope.canonical() or metrics != sample:
            raise RuntimeError("Measurement round trip failed")
        print("Saved verification", key, "and measurement", sample_id)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--persist-test", action="store_true", help="append to the guarded testing database"
    )
    options = parser.parse_args()
    scope, outcome = verify()
    print(scope.model_dump_json(), outcome.value)
    key = asyncio.run(save_case(scope, outcome)) if options.persist_test else None
    if outcome != Outcome.PASSED:
        raise RuntimeError("No matching successful verification")
    with tempfile.TemporaryDirectory() as root:
        sample = measure(Path(root))
    if revision() != scope.revision or build_identity() != scope.features:
        raise RuntimeError("Checkout changed during measurement")
    print(sample.model_dump_json())
    if key is not None:
        asyncio.run(save_measurement(key, scope, sample))


if __name__ == "__main__":
    main()
