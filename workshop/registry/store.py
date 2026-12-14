"""Transactional registration and indexed candidate discovery. Use Forge's testing guard."""

from psycopg import AsyncConnection
from psycopg.rows import TupleRow

from workshop.conformance.evidence import canonical
from workshop.registry.catalog import (
    Binding,
    Candidate,
    Inventory,
    Provenance,
    Record,
    Values,
)

Connection = AsyncConnection[TupleRow]


class Query(Record):
    version: str | None = None
    family: str | None = None
    implementation: str | None = None
    contract: str | None = None
    revision: str | None = None
    representation: str | None = None
    execution: str | None = None
    os: str | None = None
    arch: str | None = None
    parameters: Values = {}
    capabilities: Values = {}


def _matches(values: Values, requested: Values) -> bool:
    # JSONB containment alone treats 2 and 2.0 as equal and arrays as sets.
    return all(k in values and canonical(values[k]) == canonical(v) for k, v in requested.items())


async def discover(
    connection: Connection, query: Query | None = None, *, identity: str | None = None
) -> list[Candidate]:
    query = query or Query()
    definition = query.model_dump(
        exclude={"parameters", "capabilities", "os", "arch"}, exclude_none=True
    )
    platform = query.model_dump(include={"os", "arch"}, exclude_none=True)
    cursor = await connection.execute(
        """SELECT b.id, r.id, r.source, r.dependencies, r.features,
                  jsonb_build_object('declaration',r.declaration,'compiler',b.compiler,
                    'configuration',b.configuration,'capabilities',b.capabilities)::text
           FROM workshop_registry.revisions r JOIN workshop_registry.bindings b ON b.revision=r.id
           WHERE r.declaration @> %s::jsonb AND b.configuration @> %s::jsonb
             AND b.capabilities @> %s::jsonb AND b.compiler @> %s::jsonb
             AND (%s::text IS NULL OR b.id = %s) ORDER BY b.id""",
        (
            canonical(definition),
            canonical(query.parameters),
            canonical(query.capabilities),
            canonical(platform),
            identity,
            identity,
        ),
    )
    candidates: list[Candidate] = []
    for key, revision, source, deps, features, raw in await cursor.fetchall():
        binding = Binding.model_validate_json(raw)
        candidate = Candidate(
            binding=binding,
            provenance=Provenance(source=source, dependencies=deps, features=features),
        )
        if candidate.identity != key or candidate.revision != revision:
            raise ValueError("Invalid persisted identity")
        if _matches(binding.configuration, query.parameters) and _matches(
            binding.capabilities, query.capabilities
        ):
            candidates.append(candidate)
    return candidates


async def register(
    connection: Connection, inventory: Inventory, provenance: Provenance, binding: Binding
) -> Candidate:
    candidate = Candidate(binding=inventory.validate(binding), provenance=provenance)
    b = candidate.binding
    async with connection.transaction():
        await connection.execute(
            """INSERT INTO workshop_registry.revisions(id,source,dependencies,features,declaration)
               VALUES (%s,%s,%s,%s,%s::jsonb) ON CONFLICT DO NOTHING""",
            (
                candidate.revision,
                provenance.source,
                provenance.dependencies,
                provenance.features,
                canonical(b.declaration.model_dump()),
            ),
        )
        if not await (
            await connection.execute(
                "SELECT 1 FROM workshop_registry.revisions WHERE id=%s", (candidate.revision,)
            )
        ).fetchone():
            raise ValueError("Conflicting declaration at this source and dependency identity")
        await connection.execute(
            """INSERT INTO workshop_registry.bindings(id,revision,compiler,configuration,capabilities)
               VALUES (%s,%s,%s::jsonb,%s::jsonb,%s::jsonb) ON CONFLICT DO NOTHING""",
            (
                candidate.identity,
                candidate.revision,
                canonical(b.compiler.model_dump()),
                canonical(b.configuration),
                canonical(b.capabilities),
            ),
        )
        stored = await discover(connection, identity=candidate.identity)
        if len(stored) != 1 or canonical(stored[0].model_dump()) != canonical(
            candidate.model_dump()
        ):
            raise ValueError("Conflicting binding")
    return candidate
