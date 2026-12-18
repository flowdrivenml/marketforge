"""Read-only projections over Workshop migrations 25–27. No build or discovery imports."""

import json
from contextlib import nullcontext
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import LiteralString, cast

from psycopg import AsyncConnection, sql
from psycopg.rows import TupleRow

from forge.shared.database.connection import (
    database_connection,
    database_dsn,
    database_environment,
    pinned_registry,
    registry_id,
)
from forge.shared.errors import MarketForgeError
from forge.shared.presentation.redaction import redact_fields
from forge.shared.presentation.runs import safe_text

HISTORY = "Recorded history only. Current eligibility and performance are not established."

# Only exact inspection requests transfer the evidence document. Preserve unlinked
# observations, including failed cases. Never associate by name or by time.
_PROJECTIONS: dict[str, LiteralString] = {
    "Components": """
        SELECT coalesce(b.id, r.id) AS id, r.recorded_at,
               r.declaration->>'implementation' AS implementation,
               r.declaration->>'contract' AS contract,
               CASE WHEN b.id IS NULL THEN 'unbound' ELSE 'registered' END AS state,
               concat_ws(' · ', r.declaration->>'version', r.declaration->>'family',
                         r.declaration->>'revision') AS summary,
               b.id AS binding, NULL::text AS verification, r.id AS revision,
               CASE WHEN %(inspect)s THEN jsonb_build_object(
                   'revision', r, 'binding', b) END AS evidence
          FROM workshop_registry.revisions r
          LEFT JOIN workshop_registry.bindings b ON b.revision = r.id
    """,
    "Validation": """
        SELECT c.id::text AS id, c.recorded_at,
               c.scope->>'implementation' AS implementation, c.scope->>'contract' AS contract,
               c.outcome AS state, concat_ws(' · ', c.scope->>'requirement',
                         c.scope->>'suite', c.scope->>'case') AS summary,
               v.binding, c.id::text AS verification, b.revision,
               CASE WHEN %(inspect)s THEN jsonb_build_object('result', c) END AS evidence
          FROM workshop_conformance.results c
          LEFT JOIN workshop_registry.verifications v ON v.verification = c.id
          LEFT JOIN workshop_registry.bindings b ON b.id = v.binding
    """,
    "Benchmarks": """
        SELECT s.id::text AS id, s.recorded_at,
               c.scope->>'implementation' AS implementation, c.scope->>'contract' AS contract,
               'recorded' AS state, concat_ws(' · ', s.measurement->>'workload',
                         s.measurement->>'backend', s.measurement->>'boundary',
                         s.measurement->>'mean', s.measurement->>'unit') AS summary,
               v.binding, c.id::text AS verification, b.revision,
               CASE WHEN %(inspect)s THEN jsonb_build_object(
                   'sample', s, 'result', c) END AS evidence
          FROM workshop_benchmarking.samples s
          JOIN workshop_conformance.results c ON c.id = s.verification
          LEFT JOIN workshop_registry.verifications v ON v.verification = c.id
          LEFT JOIN workshop_registry.bindings b ON b.id = v.binding
    """,
}
VIEWS = tuple(_PROJECTIONS)
_QUERY = sql.SQL("""
    SELECT id, recorded_at, left(implementation, 256), left(contract, 256), state,
           left(summary, 512), binding, verification, revision,
           left(jsonb_pretty(evidence), 65537)
      FROM ({}) AS records
     WHERE (NOT %(inspect)s OR id = %(identity)s)
       AND (%(search)s = '' OR strpos(lower(concat_ws(' ', id, implementation, contract,
                  state, summary, binding, verification, revision)), lower(%(search)s)) > 0)
     ORDER BY recorded_at DESC, id COLLATE "C"
     LIMIT %(limit)s OFFSET %(offset)s
""")


@dataclass(frozen=True)
class Record:
    id: str
    recorded_at: str
    implementation: str
    contract: str
    state: str
    summary: str
    binding: str | None
    verification: str | None
    revision: str | None
    evidence: str | None


@dataclass(frozen=True)
class Page:
    registry: str
    records: tuple[Record, ...]
    more: bool


def _record(row: TupleRow) -> Record:
    identity, stamp, implementation, contract, state, summary, binding, check, revision, text = row
    assert isinstance(stamp, datetime)
    if text is not None:
        # Never render an unparseable prefix. A sensitive value can cross the SQL limit.
        if len(text) > 65536:
            text = "[evidence omitted, exceeds 65,536 characters]"
        else:
            try:
                payload = json.loads(text)
                if not isinstance(payload, dict):
                    raise ValueError
                text = safe_text(
                    json.dumps(
                        redact_fields(cast(dict[str, object], payload)),
                        ensure_ascii=False,
                        indent=2,
                        allow_nan=False,
                    ),
                    multiline=True,
                )
                if len(text) > 65536:
                    text = "[evidence omitted, exceeds 65,536 characters]"
            except (ValueError, RecursionError):
                text = "[evidence omitted, invalid document]"
    return Record(
        identity,
        stamp.astimezone(UTC).isoformat(),
        safe_text(implementation or "—"),
        safe_text(contract or "—"),
        state,
        safe_text(summary),
        binding,
        check,
        revision,
        text,
    )


async def query(
    connection: AsyncConnection[TupleRow],
    view: str,
    *,
    search: str = "",
    offset: int = 0,
    limit: int = 25,
    identity: str | None = None,
) -> Page:
    """Read one bounded page from an already verified connection."""
    if view not in _PROJECTIONS:
        raise MarketForgeError("Unknown Workshop view.")
    if not 1 <= limit <= 100 or not 0 <= offset < 2**63:
        raise MarketForgeError("Use a limit from 1 to 100 and a nonnegative 64-bit offset.")
    if identity is not None and (not identity or offset or search):
        raise MarketForgeError("Specify a record ID without search or offset.")
    if "\x00" in search or "\x00" in (identity or ""):
        raise MarketForgeError("Workshop filters cannot contain NUL.")
    registry = await registry_id(connection)
    cursor = await connection.execute(
        _QUERY.format(sql.SQL(_PROJECTIONS[view])),
        dict(
            inspect=identity is not None,
            identity=identity,
            search=search,
            limit=limit + 1,
            offset=offset,
        ),
    )
    rows = await cursor.fetchall()
    if identity is not None and not rows:
        raise MarketForgeError("Workshop record not found in this view. Refresh the inventory.")
    return Page(registry, tuple(map(_record, rows[:limit])), len(rows) > limit)


async def browse(
    root: Path,
    view: str,
    *,
    testing: bool,
    registry: str | None = None,
    search: str = "",
    offset: int = 0,
    limit: int = 25,
    identity: str | None = None,
) -> Page:
    pin = pinned_registry(registry) if registry is not None else nullcontext()
    with database_environment(testing=testing), pin:
        async with database_connection(database_dsn(root)) as connection:
            return await query(
                connection, view, search=search, offset=offset, limit=limit, identity=identity
            )
