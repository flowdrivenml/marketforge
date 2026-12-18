"""Independently pinned B03.1 cases from the conformance index. Offline, no writes."""

from dataclasses import dataclass
from pathlib import Path

from workshop.benchmarking.verify_cents import (
    build_identity,
    cargo_build,
    digest,
    environment,
)
from workshop.conformance.evidence import Build, Scope
from workshop.conformance.processes import output
from workshop.registry.catalog import Candidate
from workshop.registry.catalog import digest as fingerprint

CASES = (
    "all_variants_round_trip_without_substitution",
    "binary_families_require_the_documented_schema",
)
ROOT = Path("workshop/components/connectivity/exchanges")


def _inputs() -> tuple[str, str, str, str, str, str]:
    fixture = fingerprint({str(p): digest(p) for p in (ROOT / "src").rglob("*.rs")})
    suite = digest(ROOT / "tests/inventory.rs")
    return (
        fixture,
        suite,
        build_identity(bench=False),
        output("rustc", "-Vv"),
        environment(),
        fingerprint([digest(x) for x in ("Cargo.lock", "Cargo.toml", ROOT / "Cargo.toml")]),
    )


@dataclass(frozen=True, slots=True, eq=False)
class CatalogVerification:
    """A trusted local suite run for the current catalog. No imported build descriptors."""

    _inputs: tuple[str, str, str, str, str, str]
    _build_json: str

    def __init__(self) -> None:
        inputs = _inputs()
        lines = output(
            "cargo",
            "test",
            "--release",
            "--message-format=json",
            "--offline",
            "--locked",
            "-p",
            "marketforge-exchanges",
            "--test",
            "inventory",
            "--",
            "--exact",
            *CASES,
        ).splitlines()
        if any(lines.count(f"test {case} ... ok") != 1 for case in CASES):
            raise ValueError("Missing B03.1 test result")
        build = cargo_build(
            lines, bench=False, target_name="inventory", component_name="marketforge_exchanges"
        )
        if _inputs() != inputs or build.component_features:
            raise ValueError("Catalog verification inputs changed")
        # Build is frozen but contains mutable, possibly nested profile data.
        # Keep a snapshot and restore an independent copy per required case.
        object.__setattr__(self, "_inputs", inputs)
        object.__setattr__(self, "_build_json", build.model_dump_json())

    def required(self, candidate: Candidate) -> tuple[Scope, ...]:
        d = candidate.binding.declaration
        fixture, suite, _, toolchain, host, _ = self._inputs
        if _inputs() != self._inputs:
            raise ValueError("Stale catalog verification inputs")
        if (d.implementation, d.version, d.contract, d.revision, d.requirements) != (
            "marketforge-exchanges",
            "1",
            "exchanges.websocket",
            "1",
            ("B03.1",),
        ):
            raise ValueError("Incompatible catalog declaration")
        return tuple(
            Scope(
                implementation=d.implementation,
                revision=candidate.provenance.source,
                contract=d.contract,
                contract_revision=d.revision,
                requirement="B03.1",
                configuration=candidate.binding.configuration,
                representation=d.representation,
                case=case,
                suite=suite,
                fixture=fixture,
                provenance="compiled experimental catalog",
                dependencies=candidate.provenance.dependencies,
                features=candidate.provenance.features,
                toolchain=toolchain,
                environment=host,
                verification_build=Build.model_validate_json(self._build_json),
            )
            for case in CASES
        )
