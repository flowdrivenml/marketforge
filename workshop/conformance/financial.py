"""Run only the bound financial examples and collect exact B09 evidence, offline."""

import re
from pathlib import Path

from workshop.benchmarking import verify_cents
from workshop.benchmarking.verify_cents import build_identity, cargo_build, environment
from workshop.conformance import processes
from workshop.conformance.evidence import Outcome, Scope
from workshop.conformance.sources import LoadedSource, file_digest
from workshop.registry import catalog
from workshop.registry.catalog import Inventory, Provenance, digest

_ROOT = Path(__file__).resolve().parents[2]
_SOURCES = (
    LoadedSource(__file__),
    LoadedSource(verify_cents.__file__),
    LoadedSource(catalog.__file__),
    processes.SOURCE,
)
_FIXTURE = Path("workshop/components/declarations/examples/registry/financial.rs")
_PACKAGE = ("-p", "marketforge-declarations", "--all-features")
_CASES = {
    "marketforge-spectra.bars": {"BAR.1": "close", "BAR.2": "order"},
    "marketforge-execution.direct": {"PAPER.1": "direct_fill", "PAPER.2": "direct_lost"},
    "marketforge-execution.reprice": {"PAPER.1": "reprice_fill", "PAPER.2": "reprice_lost"},
}


def _inputs() -> tuple[Provenance, str, str, str, str]:
    if Path.cwd() != _ROOT:
        raise ValueError("Run financial verification from the repository root")
    graph = processes.output(
        "cargo",
        "tree",
        "--frozen",
        *_PACKAGE,
        "-e",
        "normal,build,dev",
        "--prefix",
        "none",
        "--format",
        "{p} {f}",
    )
    # The registry example embeds the static trade adapter, and the paper
    # workload shares a decoder outside the execution package directory.
    paths = {
        Path("Cargo.toml"),
        Path("engine/src/live/live_trades.rs"),
        Path("engine/src/live/session.rs"),
        Path("workshop/components/parsing/workload.rs"),
    }
    for directory in re.findall(r"\((/[^)]+)\)", graph):
        root = Path(directory).relative_to(_ROOT)
        paths.add(root / "Cargo.toml")
        paths.update(root.rglob("*.rs"))
    if _FIXTURE not in paths:
        raise ValueError("Missing declarations dependency graph")
    compiler = processes.output("rustc", "-Vv")
    fixture = file_digest(_FIXTURE)
    return (
        Provenance(
            source=digest({str(p): file_digest(p) for p in paths}),
            dependencies=file_digest("Cargo.lock"),
            features=digest(
                [
                    graph.replace(str(_ROOT) + "/", ""),
                    processes.output("cargo", "-V"),
                    compiler,
                    build_identity(bench=False),
                ]
            ),
        ),
        compiler,
        environment(),
        fixture,
        digest([fixture, *(source.checked_digest() for source in _SOURCES)]),
    )


def case_outcome(lines: list[str], case: str) -> Outcome:
    """Accept one explicit libtest verdict for this exact test name."""
    matches = [line for line in lines if line.startswith(f"test {case} ... ")]
    if matches == [f"test {case} ... ok"]:
        return Outcome.PASSED
    if matches == [f"test {case} ... FAILED"]:
        return Outcome.FAILED
    raise ValueError(f"Missing or ambiguous verification for {case}")


def verify() -> tuple[Inventory, Provenance, tuple[tuple[Scope, Outcome], ...]]:
    """Construct the subjects afresh and run the complete case list before registration."""
    before = _inputs()
    provenance, toolchain, host, fixture, suite = before
    inventory = Inventory(financial=True)
    names = [f"financial::cases::{case}" for cases in _CASES.values() for case in cases.values()]
    result = processes.run(
        [
            "cargo",
            "test",
            "--frozen",
            "--message-format=json",
            *_PACKAGE,
            "--example",
            "registry",
            "--",
            "--test-threads=1",
            "--exact",
            *names,
        ],
        timeout=300,
    )
    lines = result.stdout.splitlines()
    if result.returncode not in {0, 101} or not any(
        line.startswith("test result: ") for line in lines
    ):
        raise ValueError("Financial test execution did not complete")
    observations: list[tuple[Scope, Outcome]] = []
    for binding in inventory:
        d = binding.declaration
        if d.implementation not in _CASES:
            continue
        cases = _CASES[d.implementation]
        if tuple(cases) != d.requirements:
            raise ValueError("Incomplete financial case list")
        build = cargo_build(
            lines,
            bench=False,
            target_name="registry",
            test_example=True,
            component_name=d.implementation.partition(".")[0].replace("-", "_"),
        )
        for requirement, suffix in cases.items():
            case = f"financial::cases::{suffix}"
            scope = Scope(
                implementation=d.implementation,
                revision=provenance.source,
                contract=d.contract,
                contract_revision=d.revision,
                requirement=requirement,
                configuration=binding.configuration,
                representation=d.representation,
                case=case,
                suite=suite,
                fixture=fixture,
                provenance="synthetic integer trades and spot quotes",
                dependencies=provenance.dependencies,
                features=provenance.features,
                toolchain=toolchain,
                environment=host,
                verification_build=build.model_copy(deep=True),
            )
            observations.append((scope, case_outcome(lines, case)))
    if sorted(scope.case for scope, _ in observations) != sorted(names):
        raise ValueError("Missing or duplicate financial subject")
    if bool(result.returncode) != any(outcome == Outcome.FAILED for _, outcome in observations):
        raise ValueError("Inconsistent financial test exit")
    if _inputs() != before:
        raise ValueError("Financial verification inputs changed")
    return inventory, provenance, tuple(observations)
