"""Link measurements to their exact correctness evidence outside measured operations."""

from uuid import UUID, uuid4

from psycopg import AsyncConnection
from psycopg.rows import TupleRow
from pydantic import BaseModel, ConfigDict, Field

from workshop.conformance.evidence import Outcome, Scope, read_result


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


async def attach(
    connection: AsyncConnection[TupleRow], verification: UUID, scope: Scope, result: Measurement
) -> UUID:
    actual, outcome, _ = await read_result(connection, verification)
    if actual.canonical() != scope.canonical() or outcome != Outcome.PASSED:
        raise ValueError("Missing or incompatible correctness evidence")
    if not result.lower <= result.mean <= result.upper:
        raise ValueError("Invalid confidence interval")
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
    metrics = {"mean", "lower", "upper"}
    if scope.canonical() != other.canonical() or a.model_dump(exclude=metrics) != b.model_dump(
        exclude=metrics
    ):
        raise ValueError("Non-equivalent experiments")
    return a, b
