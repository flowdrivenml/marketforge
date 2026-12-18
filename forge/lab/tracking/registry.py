"""Explicit append-only registration and inspection on a verified Forge connection."""

import asyncio
import hashlib
import json
from collections.abc import Mapping
from typing import Any
from uuid import UUID, uuid4

from psycopg import AsyncConnection
from psycopg.rows import TupleRow

from forge.lab import Research
from forge.lab.optimization import Selection
from forge.lab.tracking import inspect

type Connection = AsyncConnection[TupleRow]


def _encode(data: object) -> bytes:
    return json.dumps(data, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def _summary(row: TupleRow) -> dict[str, Any]:
    result, project, run, registered, digest = row[:5]
    return dict(
        result_id=str(result),
        project_id=str(project),
        run_id=str(run),
        registered_at=registered.isoformat(),
        digest=digest,
    )


async def results(
    connection: Connection, project_id: UUID, *, limit: int = 25, offset: int = 0
) -> list[dict[str, Any]]:
    """Page through registered identities. Use detail for the full evidence."""
    if type(offset) is not int or offset < 0 or type(limit) is not int or not 1 <= limit <= 100:
        raise ValueError("Invalid result page.")
    cursor = await connection.execute(
        """SELECT result_id, project_id, run_id, registered_at, digest FROM research.results
        WHERE project_id = %s ORDER BY registered_at DESC, result_id LIMIT %s OFFSET %s""",
        (project_id, limit, offset),
    )
    return [_summary(row) for row in await cursor.fetchall()]


async def detail(connection: Connection, result_id: UUID) -> dict[str, Any]:
    cursor = await connection.execute(
        """SELECT result_id, project_id, run_id, registered_at, digest, payload
        FROM research.results WHERE result_id = %s""",
        (result_id,),
    )
    row = await cursor.fetchone()
    if row is None:
        raise ValueError("Unknown registered result.")
    record = _summary(row)
    raw: bytes = row[5]
    payload = json.loads(raw)
    if (
        hashlib.sha256(raw).hexdigest() != record["digest"]
        or payload["project_id"] != record["project_id"]
        or payload["run_id"] != record["run_id"]
        or payload["registration_version"] != 1
    ):
        raise ValueError("Invalid registered result identity.")
    return record | {"payload": payload}


async def register(
    connection: Connection,
    project: Research,
    run_id: UUID,
    *,
    digest: str,
    environment: Mapping[str, str] | None,
    selection: Selection | None,
    reproduced_from: UUID | None,
) -> dict[str, Any]:
    """The snapshot is already durable. Retries reuse its original evidence."""
    versions = dict(environment or {})
    if any(type(s) is not str or not s.strip() for pair in versions.items() for s in pair):
        raise ValueError("Expected named software versions.")
    project_id = UUID(project.project.id)
    chosen = None
    if selection is not None:
        checked = Selection.model_validate(selection)
        if checked.definition.project_id != project_id:
            raise ValueError("Trial belongs to another project.")
        chosen = checked.model_dump(mode="json")
    if reproduced_from is not None:
        previous = await detail(connection, reproduced_from)
        if previous["project_id"] != str(project_id) or previous["run_id"] == str(run_id):
            raise ValueError("Reproduction needs a different run in this project.")
    snapshot = await asyncio.to_thread(inspect, project, run_id)
    if snapshot.manifest["sha256"] != digest:
        raise ValueError("Snapshot digest mismatch.")
    payload = _encode(
        dict(
            **snapshot.manifest["result"],
            registration_version=1,
            snapshot_digest=digest,
            created_ns=snapshot.manifest["created_ns"],
            environment=versions,
            selection=chosen,
            reproduced_from=str(reproduced_from) if reproduced_from else None,
        )
    )
    if len(payload) > 8 * 1024 * 1024:
        raise ValueError("Oversized registration.")
    identity = hashlib.sha256(payload).hexdigest()
    async with connection.transaction():
        await connection.execute(
            "INSERT INTO research.projects(project_id) VALUES (%s) ON CONFLICT DO NOTHING",
            (project_id,),
        )
        await connection.execute(
            """INSERT INTO research.results(result_id, project_id, run_id, payload, digest)
            VALUES (%s,%s,%s,%s,%s) ON CONFLICT (project_id,run_id) DO NOTHING""",
            (uuid4(), project_id, run_id, payload, identity),
        )
        cursor = await connection.execute(
            "SELECT result_id, digest FROM research.results WHERE project_id=%s AND run_id=%s",
            (project_id, run_id),
        )
        row = await cursor.fetchone()
        if row is None or row[1] != identity:
            raise ValueError("Conflicting immutable registration.")
        saved = await detail(connection, row[0])
    # Current external changes describe this inspection, never part of retry identity.
    return saved | {"evidence_changes": list(snapshot.changes)}


async def compare(connection: Connection, left: UUID, right: UUID) -> dict[str, Any]:
    """Describe compatibility independently of current workspace or optimizer state."""
    before, after = await detail(connection, left), await detail(connection, right)
    a, b = before["payload"], after["payload"]

    def selected(item: dict[str, Any], key: str) -> dict[str, Any]:
        return item["selection"][key] if item["selection"] else {}

    def definition(item: dict[str, Any]) -> dict[str, Any]:
        return selected(item, "definition")

    def metrics(item: dict[str, Any]) -> dict[str, tuple[str, str]]:
        return {key: (value["meaning"], value["unit"]) for key, value in item["metrics"].items()}

    def inputs(item: dict[str, Any]) -> dict[str, Any]:
        fingerprints = {
            key: value
            for key, value in item["evidence_at_preparation"].items()
            if not key.startswith("project/")
        }
        return dict(
            inputs=item["inputs"],
            fingerprints=fingerprints,
            study_inputs=definition(item).get("inputs"),
        )

    def changes(first: dict[str, Any], second: dict[str, Any]) -> list[str]:
        # Preserve recorded scalar types and distinguish missing from explicit null.
        return sorted(
            k
            for k in first.keys() | second.keys()
            if k not in first or k not in second or _encode(first[k]) != _encode(second[k])
        )

    comparable = bool(a["inputs"]) and inputs(a) == inputs(b)
    same_metrics = bool(metrics(a)) and metrics(a) == metrics(b)
    same_method = all(
        definition(a).get(key) == definition(b).get(key)
        for key in ("partitions", "evaluation", "objectives")
    )
    missing = [
        field for field in ("environment", "inputs", "metrics") if not a[field] or not b[field]
    ]
    if any(
        not any(
            k.startswith(("project/notebooks/", "project/src/"))
            for k in item["evidence_at_preparation"]
        )
        for item in (a, b)
    ):
        missing.append("source")
    repeated = b["reproduced_from"] == str(left) or a["reproduced_from"] == str(right)
    return dict(
        left=before,
        right=after,
        matching_inputs=comparable,
        matching_metric_definitions=same_metrics,
        matching_evaluation=same_method if definition(a) or definition(b) else None,
        differences={
            "study_definition": changes(definition(a), definition(b)),
            "trial_parameters": changes(
                selected(a, "parameters"),
                selected(b, "parameters"),
            ),
            "trial_constraints": changes(
                selected(a, "constraints"),
                selected(b, "constraints"),
            ),
        }
        | {
            field: changes(a[field], b[field])
            for field in (
                "parameters",
                "metrics",
                "artifacts",
                "environment",
                "evidence_at_preparation",
            )
        },
        missing_evidence=missing,
        reproducibility="declared reproduction" if repeated else "interactive",
        independently_verified=False,
    )
