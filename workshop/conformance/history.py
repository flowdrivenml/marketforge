"""Append and inspect checked composition attempts in the B09 history."""

from collections.abc import Hashable
from dataclasses import asdict, dataclass
from uuid import UUID, uuid5

from pydantic import BaseModel, ConfigDict, JsonValue, TypeAdapter

from workshop.conformance import (
    evidence,
    paired_cases,
    reconnect_cases,
    recovery_cases,
    trade_cases,
)
from workshop.conformance.evidence import Outcome, Scope, canonical
from workshop.conformance.observations import Ledger, Observation
from workshop.registry.catalog import digest
from workshop.registry.store import Connection

type Case = paired_cases.Case | trade_cases.Case | recovery_cases.Case | reconnect_cases.Case


@dataclass(frozen=True)
class Receipt:
    id: UUID
    sha256: str


class Detail(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    batch: UUID
    position: int
    observed_ns: int
    detail: str


def _scope(case: Case) -> Scope:
    if isinstance(case, paired_cases.Case):
        family, subjects, harness = "paired", (case.pair, *case.controls), case.driver
    elif isinstance(case, reconnect_cases.Case):
        family, subjects, harness = "reconnect-v2", (case.subject,), case.harness
    elif isinstance(case, recovery_cases.Case):
        family, subjects, harness = "recovery", (case.direct, case.prefix), case.harness
    else:
        family, subjects, harness = case.test, (case.subject,), case.harness
    config = TypeAdapter(dict[str, JsonValue]).validate_json(canonical(asdict(case)))
    return Scope(
        implementation="marketforge.generated.composition",
        contract="composition.diagnostic",
        contract_revision="1",
        requirement="H05",
        representation="exact_composition_case",
        configuration=config,
        case=case.name,
        suite=family,
        fixture=digest(config),
        environment=case.environment,
        provenance=harness,
        revision=digest([s.assessment for s in subjects]),
        dependencies=digest([s.build for s in subjects]),
        features=digest([s.selection for s in subjects]),
        toolchain=digest([s.build for s in subjects]),
    )


def _checksum(key: UUID, scope: Scope, outcome: Outcome, detail: str) -> str:
    return digest([str(key), scope.canonical(), outcome.value, detail])


async def read_attempt(connection: Connection, receipt: Receipt) -> Observation[Case]:
    scope, outcome, raw = await evidence.read_result(connection, receipt.id)
    if _checksum(receipt.id, scope, outcome, raw) != receipt.sha256:
        raise ValueError("Archived attempt differs from receipt")
    detail = Detail.model_validate_json(raw)
    if detail.position < 0 or detail.observed_ns <= 0 or len(detail.detail) > 1024:
        raise ValueError("Invalid attempt details")
    # Legacy attempts used independent UUID4 keys. Newer UUID5 keys also
    # attest to the checked set and its original delivery order.
    if receipt.id.version != 4 and receipt.id != uuid5(detail.batch, str(detail.position)):
        raise ValueError("Archived attempt differs from delivery identity")
    # JSON strict mode retains numeric types while accepting JSON arrays for tuples.
    data = canonical(scope.configuration)
    case: Case
    if scope.suite == "paired":
        case = TypeAdapter(paired_cases.Case).validate_json(data, strict=True)
    elif scope.suite == "reconnect-v2":
        case = TypeAdapter(reconnect_cases.Case).validate_json(data, strict=True)
    elif scope.suite == "recovery":
        case = TypeAdapter(recovery_cases.Case).validate_json(data, strict=True)
    else:
        case = TypeAdapter(trade_cases.Case).validate_json(data, strict=True)
    if _scope(case).canonical() != scope.canonical() or outcome not in (
        Outcome.PASSED,
        Outcome.FAILED,
        Outcome.EXECUTION_ERROR,
    ):
        raise ValueError("Invalid composition scope or outcome")
    return Observation(case, outcome, detail.detail, detail.observed_ns)


async def archive_next[T: Hashable](
    connection: Connection, session: Ledger[T]
) -> tuple[Receipt, ...]:
    async def write(batch: UUID, items: tuple[Observation[T], ...]) -> tuple[Receipt, ...]:
        receipts: list[Receipt] = []
        async with connection.transaction():
            for position, item in enumerate(items):
                case = item.scope
                if (
                    not isinstance(
                        case,
                        (
                            paired_cases.Case,
                            recovery_cases.Case,
                            trade_cases.Case,
                            reconnect_cases.Case,
                        ),
                    )
                    or item.reused
                    or item.observed_ns is None
                ):
                    raise ValueError("Expected a checked composition attempt")
                scope = _scope(case)
                detail = Detail(
                    batch=batch,
                    position=position,
                    observed_ns=item.observed_ns,
                    detail=item.detail,
                ).model_dump_json()
                key = uuid5(batch, str(position))
                await connection.execute(
                    """INSERT INTO workshop_conformance.results(id, scope, outcome, detail)
                       VALUES (%s, %s::jsonb, %s, %s) ON CONFLICT (id) DO NOTHING""",
                    (key, scope.canonical(), item.outcome.value, detail),
                )
                receipt = Receipt(key, _checksum(key, scope, item.outcome, detail))
                await read_attempt(connection, receipt)
                receipts.append(receipt)
        return tuple(receipts)

    return await session.deliver_checked(write)
