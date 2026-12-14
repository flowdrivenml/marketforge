"""Development-only requirement evidence. Obtain connections through Forge's testing guard."""

import hashlib
import json
from enum import StrEnum
from typing import Annotated, Literal
from uuid import UUID, uuid4

from psycopg import AsyncConnection
from psycopg.rows import TupleRow
from pydantic import BaseModel, ConfigDict, Field, JsonValue


def canonical(value: object) -> str:
    """Preserve bool, int and float distinctions across JSON and PostgreSQL."""
    return json.dumps(value, sort_keys=True, allow_nan=False, separators=(",", ":"))


class Outcome(StrEnum):
    PASSED = "passed"
    FAILED = "failed"
    NOT_VERIFIED = "not_verified"
    NOT_APPLICABLE = "not_applicable"
    EXECUTION_ERROR = "execution_error"


Sha256 = Annotated[str, Field(pattern=r"^[a-f0-9]{64}$")]


class Build(BaseModel, frozen=True):
    """Actual Cargo outputs and settings for one independently built target."""

    model_config = ConfigDict(extra="forbid", str_min_length=1)
    role: Literal["verification", "benchmark"]
    target: str
    common_settings_sha256: Sha256
    executable_sha256: Sha256
    component_sha256: Sha256
    component_features: tuple[str, ...]
    component_profile: dict[str, JsonValue]


class Scope(BaseModel, frozen=True):
    """Equality means the exact case and environment, never the entire contract."""

    model_config = ConfigDict(extra="forbid", str_min_length=1)
    implementation: str
    revision: str
    contract: str
    contract_revision: str
    requirement: str
    configuration: dict[str, JsonValue]
    representation: str
    case: str
    suite: str
    fixture: str
    provenance: str
    dependencies: str
    features: str
    toolchain: str
    environment: str
    verification_build: Build | None = None  # Older records lack build evidence.

    def canonical(self) -> str:
        return canonical(self.model_dump())

    def digest(self) -> str:
        return hashlib.sha256(self.canonical().encode()).hexdigest()


async def record(
    connection: AsyncConnection[TupleRow], scope: Scope, outcome: Outcome, detail: str
) -> UUID:
    """Append one case. A storage exception never becomes a verification outcome."""
    key = uuid4()
    await connection.execute(
        """INSERT INTO workshop_conformance.results(id, scope, outcome, detail)
           VALUES (%s, %s::jsonb, %s, %s)""",
        (key, scope.canonical(), outcome.value, detail),
    )
    return key


async def read_result(
    connection: AsyncConnection[TupleRow], key: UUID
) -> tuple[Scope, Outcome, str]:
    cursor = await connection.execute(
        """SELECT scope::text, outcome, detail FROM workshop_conformance.results
           WHERE id = %s""",
        (key,),
    )
    row = await cursor.fetchone()
    if row is None:
        raise LookupError("Unknown verification")
    return Scope.model_validate_json(row[0]), Outcome(row[1]), str(row[2])
