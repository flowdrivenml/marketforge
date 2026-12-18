"""Explicit append-only registration and inspection on a verified Forge connection."""

import asyncio
import hashlib
import json
from collections.abc import Mapping
from typing import Any, Literal, cast
from uuid import UUID, uuid4

from psycopg import AsyncConnection
from psycopg.rows import TupleRow
from pydantic import BaseModel, ConfigDict, Field

from forge.lab import Research
from forge.lab.optimization import Selection
from forge.lab.tracking import inspect, verify_snapshot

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


class _Observation(BaseModel):
    model_config = ConfigDict(strict=True, extra="forbid")
    status: Literal["observed", "unavailable"]
    completed: int | None
    baseline_digest: str | None


class _Registration(BaseModel):
    model_config = ConfigDict(strict=True, extra="forbid")
    registration_version: Literal[1]
    created_ns: int
    snapshot_digest: str
    environment: dict[str, str]
    reproduced_from: UUID | None
    selection: Selection | None
    trial_observation: _Observation | None = Field(
        default=None, exclude_if=lambda value: value is None
    )


def _decode(record: dict[str, Any], raw: bytes) -> dict[str, Any]:
    if len(raw) > 8 * 1024 * 1024 or hashlib.sha256(raw).hexdigest() != record["digest"]:
        raise ValueError("Invalid registered result digest.")
    decoded: object = json.loads(raw)
    if raw != _encode(decoded) or not isinstance(decoded, dict):
        raise ValueError("Expected canonical registered evidence.")
    payload = cast(dict[str, Any], decoded)
    result = payload.copy()
    fields = {k: result.pop(k) for k in _Registration.model_fields if k in result}
    registration = _Registration.model_validate_json(_encode(fields))
    if (
        _encode(registration.model_dump(mode="json")) != _encode(fields)
        or result.get("project_id") != record["project_id"]
        or result.get("run_id") != record["run_id"]
        or str(registration.reproduced_from) == record["result_id"]
        or any(not k.strip() or not v.strip() for k, v in registration.environment.items())
    ):
        raise ValueError("Invalid registration metadata.")
    verify_snapshot(result, registration.created_ns, registration.snapshot_digest)
    selection, observation = registration.selection, registration.trial_observation
    if selection and str(selection.definition.project_id) != record["project_id"]:
        raise ValueError("Mismatched selection project.")
    if observation:
        if selection is None:
            raise ValueError("Observation without selected trial.")
        persistent = selection.definition.storage == "sequential@1"
        expected = (
            (selection.baseline_digest or selection.definition.digest) if persistent else None
        )
        if (
            observation.baseline_digest != expected
            or (observation.completed is not None) != (observation.status == "observed")
            or observation.completed is not None
            and (not persistent or observation.completed < selection.completed)
        ):
            raise ValueError("Inconsistent trial observation.")
    return payload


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
    if record["result_id"] != str(result_id):
        raise ValueError("Mismatched result identity.")
    try:
        payload = _decode(record, row[5])
    except (ValueError, TypeError, RecursionError, OverflowError) as exc:
        raise ValueError("Invalid registered result evidence.") from exc
    return record | {"payload": payload}


def observe_trial(
    project: Research, selection: Selection, *, count_completed: bool = True
) -> dict[str, Any]:
    """Record only what registration can establish from independent local history."""
    if selection.definition.storage != "sequential@1":
        return dict(status="unavailable", completed=None, baseline_digest=None)
    try:
        from forge.lab.optimization.sessions import observe

        return observe(project, selection, count_completed=count_completed)
    except (ImportError, OSError):
        return dict(
            status="unavailable",
            completed=None,
            baseline_digest=selection.baseline_digest or selection.definition.digest,
        )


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
    checked = Selection.model_validate(selection) if selection is not None else None
    chosen = None
    if checked is not None:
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
    declared = dict(
        **snapshot.manifest["result"],
        registration_version=1,
        snapshot_digest=digest,
        created_ns=snapshot.manifest["created_ns"],
        environment=versions,
        selection=chosen,
        reproduced_from=str(reproduced_from) if reproduced_from else None,
    )

    async def existing() -> dict[str, Any] | None:
        cursor = await connection.execute(
            "SELECT result_id FROM research.results WHERE project_id=%s AND run_id=%s",
            (project_id, run_id),
        )
        row = await cursor.fetchone()
        if row is None:
            return None
        record = await detail(connection, row[0])
        # Only the winning publication owns the registration-time observation.
        expected = declared.copy()
        if checked is not None and "trial_observation" in record["payload"]:
            expected["trial_observation"] = record["payload"]["trial_observation"]
        if hashlib.sha256(_encode(expected)).hexdigest() != record["digest"]:
            raise ValueError("Conflicting immutable registration.")
        return record | {"evidence_changes": list(snapshot.changes)}

    evidence = declared.copy()
    if checked is not None:
        if prior := await existing():
            return prior
        evidence["trial_observation"] = await asyncio.to_thread(observe_trial, project, checked)
    payload = _encode(evidence)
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
        saved = await existing()
        if saved is None:
            raise ValueError("Missing registration.")
    return saved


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
    if any(
        item["selection"] and item.get("trial_observation", {}).get("completed") is None
        for item in (a, b)
    ):
        missing.append("trial_observation")
    origins = {"left": a["reproduced_from"], "right": b["reproduced_from"]}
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
        reproduced_from=origins,
        directly_related=repeated,
        reproducibility="declared reproduction"
        if repeated
        else ("separate reproduction history" if any(origins.values()) else "interactive"),
        independently_verified=False,
    )
