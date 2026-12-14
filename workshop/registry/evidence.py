"""Index B09 and B10 history. Reassess applicability against required scopes on every read."""

import asyncio
from pathlib import Path
from uuid import UUID

from workshop.benchmarking.evidence import Measurement, read_sample
from workshop.conformance.evidence import Outcome, Scope, canonical, read_result
from workshop.registry.catalog import Candidate, Record
from workshop.registry.store import Connection, Query, discover


def _check(candidate: Candidate, scope: Scope) -> None:
    binding = candidate.binding
    d = binding.declaration
    p = candidate.provenance
    if (
        scope.implementation != d.implementation
        or scope.contract != d.contract
        or scope.contract_revision != d.revision
        or scope.requirement not in d.requirements
        or scope.representation != d.representation
        or canonical(scope.configuration) != canonical(binding.configuration)
        or scope.revision != p.source
        or scope.dependencies != p.dependencies
        or scope.features != p.features
        or scope.verification_build is None
        or scope.verification_build.role != "verification"
    ):
        raise ValueError("Incompatible verification scope")


async def _candidate(connection: Connection, identity: str) -> Candidate:
    rows = await discover(connection, identity=identity)
    if not rows:
        raise LookupError("Unknown binding")
    candidate = rows[0]
    # B09 predates Registry and omits implementation version, declaration
    # digest and compiler target. Never guess which immutable binding it meant.
    binding = candidate.binding
    d = binding.declaration
    projection = Query(
        implementation=d.implementation,
        contract=d.contract,
        revision=d.revision,
        representation=d.representation,
        parameters=binding.configuration,
    )
    for other in await discover(connection, projection):
        if (
            other.identity != identity
            and other.provenance == candidate.provenance
            and canonical(other.binding.configuration)
            == canonical(binding.configuration)
        ):
            raise ValueError("Ambiguous historical verification identity")
    return candidate


async def associate(
    connection: Connection, identity: str, verification: UUID, expected: Scope
) -> None:
    """Link any current outcome, including failures. Do not copy or rewrite results."""
    async with connection.transaction():
        candidate = await _candidate(connection, identity)
        _check(candidate, expected)
        scope, _, _ = await read_result(connection, verification)
        if scope.canonical() != expected.canonical():
            raise ValueError("Stale verification scope")
        await connection.execute(
            """INSERT INTO workshop_registry.verifications (verification,binding)
               VALUES (%s,%s) ON CONFLICT DO NOTHING""",
            (verification, identity),
        )
        cursor = await connection.execute(
            "SELECT binding FROM workshop_registry.verifications WHERE verification=%s",
            (verification,),
        )
        if await cursor.fetchone() != (identity,):
            raise ValueError("Verification already associated with another binding")


class Assessment(Record):
    verified: tuple[str, ...]
    incomplete: tuple[str, ...]
    eligible: bool
    # Linked results for current cases only. Unlinked contrary outcomes still veto promotion.
    results: dict[UUID, Outcome]
    # Include exact case references and unlinked adverse results for diagnosis.
    references: dict[UUID, tuple[str, Outcome]] = {}


async def assess(
    connection: Connection, identity: str, required: tuple[Scope, ...]
) -> Assessment:
    """The trusted suite supplies current cases, never infer required coverage from stored passes."""
    candidate = await _candidate(connection, identity)
    requirements = candidate.binding.declaration.requirements
    if not required:
        return Assessment(
            verified=(), incomplete=requirements, eligible=False, results={}
        )
    build_fields = {"verification_build", "toolchain", "environment"}
    first = required[0]
    build = canonical(first.model_dump(include=build_fields))
    missing: dict[str, set[str]] = {key: set() for key in requirements}
    requested: set[str] = set()
    for case in required:
        _check(candidate, case)
        if canonical(case.model_dump(include=build_fields)) != build:
            raise ValueError("Incompatible builds or environments")
        missing[case.requirement].add(case.digest())
        requested.add(case.digest())
    results: dict[UUID, Outcome] = {}
    references: dict[UUID, tuple[str, Outcome]] = {}
    blocked = {key for key, cases in missing.items() if not cases}
    # Read all applicable outcomes in the same statement snapshot. An unlinked
    # contrary result for a required case cannot be hidden by choosing only passes.
    cursor = await connection.execute(
        """SELECT r.id, r.scope::text, r.outcome, v.binding
           FROM workshop_conformance.results r
           LEFT JOIN workshop_registry.verifications v ON v.verification = r.id
           WHERE r.scope->>'contract'=%s AND r.scope->>'requirement'=ANY(%s)
             AND r.scope->>'implementation'=%s AND r.scope->>'revision'=%s""",
        (first.contract, list(requirements), first.implementation, first.revision),
    )
    for result, raw, status, binding in await cursor.fetchall():
        scope = Scope.model_validate_json(raw)
        case_id = scope.digest()
        if case_id not in requested:
            continue
        if status != Outcome.PASSED or binding == identity:
            references[result] = case_id, Outcome(status)
        if status != Outcome.PASSED:
            blocked.add(scope.requirement)
        if binding == identity:
            results[result] = Outcome(status)
            missing[scope.requirement].discard(case_id)
    verified = tuple(
        key for key in requirements if not missing[key] and key not in blocked
    )
    incomplete = tuple(key for key in requirements if key not in verified)
    return Assessment(
        verified=verified,
        incomplete=incomplete,
        eligible=not incomplete,
        results=results,
        references=references,
    )


class Manifest(Record):
    scope: Scope
    measurement: Measurement
    outcome: Outcome


async def measured(
    connection: Connection,
    identity: str,
    sample: UUID,
    expected: Scope,
    workload: str,
    root: Path,
) -> Measurement:
    """Require the registered case, exact original B10 manifest and intact portable artifacts."""
    cursor = await connection.execute(
        "SELECT verification FROM workshop_registry.measurements WHERE binding=%s AND sample=%s",
        (identity, sample),
    )
    row = await cursor.fetchone()
    if row is None:
        raise LookupError("Unassociated sample")
    assessment = await assess(connection, identity, (expected,))
    if (
        expected.requirement not in assessment.verified
        or row[0] not in assessment.results
    ):
        raise ValueError("Missing or contradictory correctness evidence")
    scope, measurement = await read_sample(connection, sample)
    if scope.canonical() != expected.canonical() or measurement.workload != workload:
        raise ValueError("Stale measurement")
    measurement.validate_evidence(scope)
    await asyncio.to_thread(_verify_artifacts, root, scope, measurement)
    return measurement


def _verify_artifacts(root: Path, scope: Scope, measurement: Measurement) -> None:
    artifacts = measurement.artifacts
    if artifacts is None or any(
        Path(name).is_absolute() or ".." in Path(name).parts
        for name in artifacts.sha256
    ):
        raise ValueError("Invalid artifact reference")
    manifest = Manifest.model_validate_json(
        (root / str(artifacts.run) / "manifest.json").read_bytes()
    )
    if (
        manifest.outcome != Outcome.PASSED
        or manifest.scope.canonical() != scope.canonical()
        or canonical(manifest.measurement.model_dump(mode="json"))
        != canonical(measurement.model_dump(mode="json"))
    ):
        raise ValueError("Measurement differs from original manifest")
    artifacts.verify(root)
