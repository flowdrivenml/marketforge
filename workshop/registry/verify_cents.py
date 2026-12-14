"""Reconcile an existing signed-cents B10 run with B07, B09 and Registry. Always roll back."""

import argparse
import asyncio
import hashlib
import re
import subprocess
from pathlib import Path
from uuid import UUID

from forge.shared.database.testing import testing_connection, testing_dsn
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import Binding, Inventory, Provenance
from workshop.registry.evidence import Manifest, assess, associate, measured
from workshop.registry.store import register


def reconcile(manifest: Manifest) -> tuple[Inventory, Provenance, Binding]:
    scope = manifest.scope
    if not re.fullmatch("[0-9a-f]{40}", scope.revision) or scope.case != "signed_fixed_cents":
        raise ValueError("Expected a signed cents Git revision")

    def historical(path: str) -> bytes:
        return subprocess.check_output(["git", "show", f"{scope.revision}:{path}"], timeout=15)

    def verify(path: str, expected: str) -> None:
        if hashlib.sha256(historical(path)).hexdigest() != expected:
            raise ValueError(f"Unmatched source digest for {path}")

    verify("Cargo.lock", scope.dependencies)
    verify("workshop/conformance/tests/cents.rs", scope.suite)
    verify("workshop/components/numerical/fixtures/common.rs", scope.fixture)
    verify("workshop/benchmarking/benches/fields.rs", manifest.measurement.workload)
    for path in (
        "workshop/components/declarations/src/numerical.rs",
        "workshop/sdk/development/src/lib.rs",
    ):
        if historical(path) != Path(path).read_bytes():
            raise ValueError("Use the original numerical declaration source")
    inventory = Inventory()
    binding = next(
        b
        for b in inventory
        if b.declaration.implementation == "marketforge-numerical.fixed"
        and canonical(b.configuration) == canonical({"domain": "signed", "scale": 2})
    )
    provenance = Provenance(
        source=scope.revision, dependencies=scope.dependencies, features=scope.features
    )
    return inventory, provenance, binding


async def check(path: Path, verification: UUID, sample: UUID) -> None:
    manifest = Manifest.model_validate_json(await asyncio.to_thread(path.read_bytes))
    inventory, provenance, binding = await asyncio.to_thread(reconcile, manifest)
    async with (
        testing_connection(testing_dsn()) as connection,
        connection.transaction(force_rollback=True),
    ):
        candidate = await register(connection, inventory, provenance, binding)
        await associate(connection, candidate.identity, verification, manifest.scope)
        status = await assess(connection, candidate.identity, (manifest.scope,))
        captured = await measured(
            connection,
            candidate.identity,
            sample,
            manifest.scope,
            manifest.measurement.workload,
            path.parent.parent,
        )
        if (
            status.verified != ("C01.1",)
            or status.eligible
            or canonical(captured.model_dump(mode="json"))
            != canonical(manifest.measurement.model_dump(mode="json"))
        ):
            raise ValueError("Unexpected historical evidence")
        print(status.model_dump_json())
        print("Validated sample", sample, "for historical binding", candidate.identity)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("verification", type=UUID)
    parser.add_argument("sample", type=UUID)
    args = parser.parse_args()
    asyncio.run(check(args.manifest, args.verification, args.sample))
