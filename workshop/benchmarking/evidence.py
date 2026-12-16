"""Link measurements to their exact correctness evidence outside measured operations."""

import hashlib
from pathlib import Path
from uuid import UUID, uuid4

from psycopg import AsyncConnection
from psycopg.rows import TupleRow
from pydantic import BaseModel, ConfigDict, Field

from workshop.conformance.evidence import Build, Outcome, Scope, Sha256, canonical, read_result


class Artifacts(BaseModel, frozen=True):
    """Paths are relative to the run UUID under a portable evidence root."""

    run: UUID
    campaign_sha256: Sha256 | None = None
    # Ordered campaign-wide identities, including trials from other cells.
    trial_sha256: tuple[Sha256, ...] | None = Field(default=None, min_length=1, max_length=96)
    sha256: dict[str, Sha256] = Field(min_length=1)

    def observations(self) -> set[str]:
        values = self.trial_sha256
        if (
            not values
            or len(set(values)) != len(values)
            or (
                hashlib.sha256(canonical(list(values)).encode()).hexdigest() != self.campaign_sha256
            )
        ):
            raise ValueError("Missing or invalid independent trial evidence")
        return set(values)

    def verify(self, root: Path) -> None:
        directory = (root / str(self.run)).resolve()
        for name, expected in self.sha256.items():
            path = (directory / name).resolve()
            if (
                not path.is_relative_to(directory)
                or hashlib.sha256(path.read_bytes()).hexdigest() != expected
            ):
                raise ValueError(f"Invalid artifact: {name}")


class Measurement(BaseModel, frozen=True):
    model_config = ConfigDict(extra="forbid", allow_inf_nan=False, str_min_length=1)
    workload: str
    backend: str
    boundary: str
    warmup_ms: int = Field(gt=0)
    samples: int = Field(gt=1)
    unit: str
    mean: float = Field(gt=0)
    lower: float = Field(ge=0)
    upper: float = Field(gt=0)
    confidence: float = Field(gt=0, lt=1)

    # Retain read access to historical rows without granting eligibility.
    scope_sha256: Sha256 | None = None
    benchmark_build: Build | None = None
    benchmark_settings_sha256: Sha256 | None = None
    artifacts: Artifacts | None = None

    def validate_evidence(self, scope: Scope) -> None:
        verified = scope.verification_build
        measured = self.benchmark_build
        if (
            verified is None
            or measured is None
            or verified.role != "verification"
            or measured.role != "benchmark"
            or self.benchmark_settings_sha256 is None
            or verified.common_settings_sha256 != measured.common_settings_sha256
            or verified.component_features != measured.component_features
            or canonical(verified.component_profile) != canonical(measured.component_profile)
        ):
            raise ValueError("Missing or incompatible build evidence")
        if self.scope_sha256 != scope.digest():
            raise ValueError("Measurement belongs to a different verification scope")
        if self.artifacts is None:
            raise ValueError("Missing benchmark artifacts")
        if not self.lower <= self.mean <= self.upper:
            raise ValueError("Invalid confidence interval")


async def attach(
    connection: AsyncConnection[TupleRow], verification: UUID, scope: Scope, result: Measurement
) -> UUID:
    actual, outcome, _ = await read_result(connection, verification)
    if actual.canonical() != scope.canonical() or outcome != Outcome.PASSED:
        raise ValueError("Missing or incompatible correctness evidence")
    result.validate_evidence(scope)
    key = uuid4()
    await connection.execute(
        """INSERT INTO workshop_benchmarking.samples(id, verification, measurement)
           VALUES (%s, %s, %s::jsonb)""",
        (key, verification, result.model_dump_json()),
    )
    return key


async def read_sample(
    connection: AsyncConnection[TupleRow], key: UUID
) -> tuple[Scope, Measurement]:
    cursor = await connection.execute(
        """SELECT r.scope::text, s.measurement::text
           FROM workshop_benchmarking.samples s
           JOIN workshop_conformance.results r ON s.verification = r.id
           WHERE s.id = %s""",
        (key,),
    )
    row = await cursor.fetchone()
    if row is None:
        raise LookupError("Unknown benchmark")
    return Scope.model_validate_json(row[0]), Measurement.model_validate_json(row[1])


async def comparable(
    connection: AsyncConnection[TupleRow], left: UUID, right: UUID
) -> tuple[Measurement, Measurement]:
    """Accept only repeated observations of the same experiment here."""
    scope, a = await read_sample(connection, left)
    other, b = await read_sample(connection, right)
    a.validate_evidence(scope)
    b.validate_evidence(other)
    metrics = {"mean", "lower", "upper", "artifacts"}
    if scope.canonical() != other.canonical() or canonical(
        a.model_dump(exclude=metrics)
    ) != canonical(b.model_dump(exclude=metrics)):
        raise ValueError("Non-equivalent experiments")
    if (
        left == right
        or a.artifacts is None
        or b.artifacts is None
        or a.artifacts.run == b.artifacts.run
    ):
        raise ValueError("Repeats require independent benchmark runs")
    if a.backend == "e08.clock_monotonic.v1":
        if a.artifacts.observations() & b.artifacts.observations():
            raise ValueError("Overlapping observations cannot establish independent repeats")
    return a, b
