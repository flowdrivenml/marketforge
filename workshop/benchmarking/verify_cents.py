"""Run one scoped correctness case before a fresh benchmark on the same checkout."""

import argparse
import asyncio
import hashlib
import json
import os
import platform
import subprocess
from pathlib import Path
from uuid import UUID, uuid4

from pydantic import BaseModel, JsonValue

from forge.shared.database.testing import testing_connection, testing_dsn
from workshop.benchmarking.evidence import Artifacts, Measurement, attach, read_sample
from workshop.conformance.evidence import Build, Outcome, Scope, canonical, read_result, record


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


class Samples(BaseModel, allow_inf_nan=False):
    times: list[float]
    iters: list[float]


def output(*args: str) -> str:
    return subprocess.check_output(args, text=True, timeout=300).strip()


def revision() -> str:
    if output("git", "status", "--porcelain"):
        raise ValueError("Evidence requires a clean checkout")
    return output("git", "rev-parse", "HEAD")


def digest(path: str | Path) -> str:
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def build_identity(*, bench: bool) -> str:
    # Preserve identity without disclosing environment values or private paths.
    settings = {
        key: value
        for key, value in os.environ.items()
        if (bench or not key.startswith("CARGO_PROFILE_BENCH_"))
        and (
            key.startswith(("CARGO_PROFILE_", "CARGO_TARGET_", "CARGO_BUILD_", "RUSTC"))
            or key in {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTUP_TOOLCHAIN"}
        )
    }
    directories = [p / ".cargo" for p in (Path.cwd(), *Path.cwd().parents)]
    directories.append(Path(os.getenv("CARGO_HOME", Path.home() / ".cargo")))
    for directory in directories:
        for filename in ("config", "config.toml"):
            path = directory / filename
            if path.is_file():
                settings[str(path)] = digest(str(path))
    return hashlib.sha256(json.dumps(settings, sort_keys=True).encode()).hexdigest()


class CargoTarget(BaseModel):
    name: str
    kind: list[str] | None = None


class CargoArtifact(BaseModel):
    target: CargoTarget
    features: list[str]
    profile: dict[str, JsonValue]
    filenames: list[Path]
    executable: Path | None


def cargo_build(
    lines: list[str],
    *,
    bench: bool,
    target_name: str | None = None,
    component_name: str = "marketforge_numerical",
    test_example: bool = False,
) -> Build:
    artifacts: list[CargoArtifact] = []
    for line in lines:
        if line.startswith("{"):
            message = json.loads(line)
            if message.get("reason") == "compiler-artifact":
                artifacts.append(CargoArtifact.model_validate(message))
    name = target_name or ("fields" if bench else "cents")
    (target,) = (a for a in artifacts if a.target.name == name and a.executable)
    (component,) = (a for a in artifacts if a.target.name == component_name)
    (library,) = (p for p in component.filenames if p.suffix == ".rlib")
    assert target.executable is not None
    label = f"bench:{name}:bench" if bench else f"test:{name}:release"
    if test_example:
        if bench or target.target.kind != ["example"] or target.profile.get("test") is not True:
            raise ValueError("Expected an example test artifact")
        label = f"example:{name}:test"
    return Build(
        target=label,
        role="benchmark" if bench else "verification",
        common_settings_sha256=build_identity(bench=False),
        executable_sha256=digest(target.executable),
        component_sha256=digest(library),
        component_features=tuple(sorted(component.features)),
        component_profile=component.profile,
    )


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
            "--message-format=json",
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
        or canonical(declaration.configuration) != canonical({"scale": 2, "domain": "signed"})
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
        features="declarations/numerical, default numerical",
        verification_build=cargo_build(lines, bench=False),
        toolchain=output("rustc", "-Vv"),
        environment=environment(),
    )
    if result.returncode == 0 and "test signed_fixed_cents ... ok" in lines:
        return scope, Outcome.PASSED
    if result.returncode != 0 and "test signed_fixed_cents ... FAILED" in lines:
        return scope, Outcome.FAILED
    return scope, Outcome.EXECUTION_ERROR


def measure(root: Path, scope: Scope) -> Measurement:
    run_id = uuid4()
    directory = (root / str(run_id)).resolve()
    directory.mkdir(parents=True, exist_ok=False)
    result = subprocess.run(
        [
            "cargo",
            "bench",
            "--locked",
            "-p",
            "marketforge-benchmarking",
            "--bench",
            "fields",
            "--message-format=json",
        ],
        text=True,
        stdout=subprocess.PIPE,
        check=True,
        timeout=300,
        env={**os.environ, "CRITERION_HOME": str(directory)},
    )
    run = directory / "cents/fixed/new"
    artifacts = Artifacts(
        run=run_id,
        sha256={
            str(path.relative_to(directory)): digest(path)
            for path in directory.glob("cents/*/new/*.json")
        },
    )
    description = json.loads((run / "benchmark.json").read_bytes())
    if description["full_id"] != "cents/fixed" or description["throughput"] != {"Elements": 10}:
        raise ValueError("Unexpected Criterion workload")
    samples = Samples.model_validate_json((run / "sample.json").read_bytes())
    if (
        len(samples.times) != 20
        or len(samples.times) != len(samples.iters)
        or any(t <= 0 for t in samples.times + samples.iters)
    ):
        raise ValueError("Invalid benchmark samples")
    mean = Estimates.model_validate_json((run / "estimates.json").read_bytes()).mean
    interval = mean.confidence_interval
    return Measurement(
        scope_sha256=scope.digest(),
        artifacts=artifacts,
        benchmark_settings_sha256=build_identity(bench=True),
        benchmark_build=cargo_build(result.stdout.splitlines(), bench=True),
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
        if saved.canonical() != scope.canonical() or canonical(
            metrics.model_dump(mode="json")
        ) != canonical(sample.model_dump(mode="json")):
            raise RuntimeError("Measurement round trip failed")
        print("Saved verification", key, "and measurement", sample_id)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--persist-test", action="store_true", help="append to the guarded testing database"
    )
    parser.add_argument(
        "--artifacts", type=Path, default=Path.home() / ".local/share/marketforge/benchmarks"
    )
    options = parser.parse_args()
    scope, outcome = verify()
    print(scope.model_dump_json(), outcome.value)
    key = asyncio.run(save_case(scope, outcome)) if options.persist_test else None
    if outcome != Outcome.PASSED:
        raise RuntimeError("No matching successful verification")
    root = Path(options.artifacts).resolve()
    sample = measure(root, scope)
    sample.validate_evidence(scope)
    if (
        revision() != scope.revision
        or scope.verification_build is None
        or build_identity(bench=False) != scope.verification_build.common_settings_sha256
    ):
        raise RuntimeError("Checkout changed during measurement")
    assert sample.artifacts is not None
    sample.artifacts.verify(root)
    manifest = root / str(sample.artifacts.run) / "manifest.json"
    with manifest.open("x") as stream:
        json.dump(
            {
                "scope": scope.model_dump(mode="json"),
                "outcome": outcome.value,
                "measurement": sample.model_dump(mode="json"),
            },
            stream,
            indent=2,
            sort_keys=True,
        )
    print("Evidence manifest", manifest)
    print(sample.model_dump_json())
    if key is not None:
        asyncio.run(save_measurement(key, scope, sample))


if __name__ == "__main__":
    main()
