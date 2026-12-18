"""Financial development candidates and scoped, offline evidence."""

from pathlib import Path
from unittest.mock import patch

import pytest

from forge.orchestration.workshop import query
from forge.shared.database.connection import database_environment
from workshop.conformance import financial
from workshop.conformance.evidence import Outcome, Scope, record
from workshop.registry.catalog import Inventory, Provenance
from workshop.registry.evidence import assess, associate
from workshop.registry.store import Connection, register
from workshop.registry.test_registry import db as db


def test_financial_declarations() -> None:
    with pytest.raises(ValueError, match="one declaration"):
        Inventory(trades="{}", financial=True)
    with pytest.raises(ValueError, match="one declaration"):
        Inventory(depth="{}", financial=True)
    inventory = Inventory(financial=True)
    rows = {
        row.declaration.implementation: row
        for row in inventory
        if row.declaration.family in {"paper", "spectra"}
    }
    bars = rows.pop("marketforge-spectra.bars")
    assert bars.configuration == {"sampling": "ticks", "threshold": 2}
    assert inventory.validate(bars) == bars
    assert set(rows) == {"marketforge-execution.direct", "marketforge-execution.reprice"}
    direct, reprice = rows["marketforge-execution.direct"], rows["marketforge-execution.reprice"]
    assert direct.configuration == reprice.configuration
    assert direct.declaration.requirements == reprice.declaration.requirements
    assert direct.declaration.constructor != reprice.declaration.constructor
    for binding, key, new in (
        (bars, "threshold", 3),
        (direct, "fee_bps", 0),
        (reprice, "latency_ms", 0),
    ):
        with pytest.raises(ValueError, match="trusted"):
            inventory.validate(
                binding.model_copy(update={"configuration": {**binding.configuration, key: new}})
            )


type Verification = tuple[Inventory, Provenance, tuple[tuple[Scope, Outcome], ...]]


@pytest.fixture(scope="module")
def subjects() -> Verification:
    return financial.verify()


def test_checked_cases(subjects: Verification) -> None:
    inventory, provenance, observations = subjects
    assert len(observations) == 6
    assert all(outcome == Outcome.PASSED for _, outcome in observations)
    for binding in inventory:
        d = binding.declaration
        if d.family not in {"paper", "spectra"}:
            continue
        cases = [scope for scope, _ in observations if scope.implementation == d.implementation]
        assert tuple(scope.requirement for scope in cases) == d.requirements
        for scope in cases:
            assert scope.revision == provenance.source
            assert scope.features == provenance.features
            assert scope.configuration == binding.configuration
            build = scope.verification_build
            assert build and build.target == "example:registry:test"
            assert ("paper" in build.component_features) == (d.family == "paper")


def test_complete_results_only() -> None:
    assert financial.case_outcome(["test x ... FAILED"], "x") == Outcome.FAILED
    for lines in ([], ["test x ... ignored"], ["test x ... ok", "test x ... ok"]):
        with pytest.raises(ValueError, match="verification"):
            financial.case_outcome(lines, "x")


@pytest.mark.parametrize(
    "included",
    [
        "engine/src/live/live_trades.rs",
        "engine/src/live/session.rs",
        "workshop/components/parsing/workload.rs",
    ],
)
def test_shared_rust_input_is_pinned(subjects: Verification, included: str) -> None:
    _, original, _ = subjects
    checked = financial.file_digest

    def change(path: str | Path) -> str:
        return "0" * 64 if Path(path) == Path(included) else checked(path)

    with patch.object(financial, "file_digest", side_effect=change):
        _, changed, _ = financial.verify()
    assert changed.source != original.source
    assert changed.dependencies == original.dependencies


def test_changed_verification_inputs() -> None:
    with (
        patch.object(financial, "environment", side_effect=["host-a", "host-b"]),
        pytest.raises(ValueError, match="inputs changed"),
    ):
        financial.verify()


@pytest.mark.database
@pytest.mark.asyncio
async def test_checked_history(subjects: Verification, db: Connection) -> None:
    with database_environment(testing=True):
        inventory, provenance, observations = subjects
        for binding in inventory:
            name = binding.declaration.implementation
            cases = tuple(scope for scope, _ in observations if scope.implementation == name)
            if not cases:
                continue
            candidate = await register(db, inventory, provenance, binding)
            (item,) = (await query(db, "Components", identity=candidate.identity)).records
            assert item.binding == candidate.identity and item.state == "registered"
            for scope, outcome in observations:
                if scope.implementation != name:
                    continue
                key = await record(db, scope, outcome, scope.case)
                await associate(db, candidate.identity, key, scope)
                (row,) = (await query(db, "Validation", identity=str(key))).records
                assert row.binding == candidate.identity and row.state == "passed"
            assert not (await assess(db, candidate.identity, cases[:1])).eligible
            assert (await assess(db, candidate.identity, cases)).eligible
