"""Consume an existing E08 campaign for a single generated-arm comparison."""

import hashlib
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Literal
from uuid import UUID

from workshop.benchmarking.composition.specs import SPECS
from workshop.benchmarking.evidence import Artifacts
from workshop.benchmarking.verify_cents import revision
from workshop.builder.inputs import file_digest
from workshop.conformance.evidence import Scope
from workshop.registry.catalog import Record

type Rate = Literal[1000, 10000]
type Mode = Literal["direct", "prefix"]


class Arm(Record):
    scope: Scope
    artifacts: Artifacts
    trials: tuple[str, ...]


class Contrast(Record):
    campaign: UUID
    rate: Rate
    direct: Arm
    prefix: Arm
    p99_ns: tuple[tuple[int, int], ...]
    signal: Literal["lower", "higher", "inconclusive"]


def recipe_identity(case: str, arm: str) -> str:
    from workshop.benchmarking.composition.build import projected_recipe

    with TemporaryDirectory() as temp:
        return projected_recipe(Path(temp), SPECS[case], arm).identity


def contrast(directory: Path, rate: Rate) -> Contrast:
    from workshop.benchmarking import matched
    from workshop.benchmarking.composition.run import eligible, host_identity

    root = directory.resolve()
    commit = revision()
    manifest_file = root / "manifest.json"
    manifest_bytes = manifest_file.read_bytes()
    manifest_hash = hashlib.sha256(manifest_bytes).hexdigest()
    manifest = matched.Manifest.model_validate_json(manifest_bytes)
    if manifest.host != host_identity() or manifest.flags != "release locked offline":
        raise ValueError("Inapplicable E08 host or release settings")
    if rate not in (1000, 10000):
        raise ValueError("Unsupported E08 depth rate")
    completion_p99: dict[matched.Cell, tuple[int, ...]] = {}
    samples, _ = matched.audit(root, commit, completion_p99=completion_p99)
    for binary in manifest.builds:
        if recipe_identity(binary.case, binary.arm) != binary.recipe:
            raise ValueError(f"Inapplicable projected E08 recipe for {binary.binary}")
    arms: list[Arm] = []
    for case in ("bybit-direct", "bybit-prefix"):
        cell = (case, "generated", rate)
        scope, measurement = samples[cell]
        artifacts = measurement.artifacts
        if artifacts is None or artifacts.sha256["manifest.json"] != manifest_hash:
            raise ValueError("Campaign changed during audit")
        artifacts.observations()
        trials = tuple(t.sha256 for t in manifest.trials if t.cell == cell)
        arms.append(Arm(scope=scope, artifacts=artifacts, trials=trials))
    pairs = tuple(
        zip(
            completion_p99["bybit-direct", "generated", rate],
            completion_p99["bybit-prefix", "generated", rate],
            strict=True,
        )
    )
    eligible(root)
    if revision() != commit or file_digest(manifest_file) != manifest_hash:
        raise ValueError("Checkout or campaign changed during audit")
    return Contrast(
        campaign=UUID(root.name),
        rate=rate,
        direct=arms[0],
        prefix=arms[1],
        p99_ns=pairs,
        signal=matched.direction(pairs),
    )
