"""Exact C04 preparation, current B09 cases and real B08 reads. All writes roll back."""

import asyncio
from collections.abc import Iterator
from pathlib import Path
from typing import Literal
from uuid import UUID, uuid4

import pytest

from forge.shared.database.testing import testing_connection as guarded_connection
from forge.shared.database.testing import testing_dsn as guarded_dsn
from workshop.builder.artifact import build
from workshop.builder.depth import Depth
from workshop.builder.inputs import file_digest
from workshop.builder.plan import Subscription, Trades, resolve
from workshop.builder.test_depth import BASE as DEPTH
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import Outcome, record
from workshop.registry.catalog import Binding, Candidate, Inventory
from workshop.registry.evidence import associate
from workshop.registry.store import register

A = Subscription(symbol="BTCUSDT", revision=7, native="base")
B = Subscription(symbol="ETHUSDT", revision=7, native="base")
SPEC = Trades(feed="bitget", encoding="json", market="spot", subscriptions=(A,), frame_limit=1)


@pytest.mark.parametrize("encoding", ["json", "sbe"])
@pytest.mark.parametrize("symbols", [(A,), (A, B)])
@pytest.mark.asyncio
async def test_cli_and_fixed_peer(
    encoding: Literal["json", "sbe"], symbols: tuple[Subscription, ...]
) -> None:
    # Same venue, request, schema and Settings as the live_trades executable and peer checks.
    spec = SPEC.model_copy(
        update={"encoding": encoding, "subscriptions": symbols, "frame_limit": len(symbols)}
    )
    plan = await resolve(spec)
    assert plan.status == "experimental"
    assert ("classifier" in plan.nodes) == (encoding == "sbe")
    assert all(str(Path.cwd()) not in row for row in plan.inputs.graph)
    assert any("live-trades" in row for row in plan.inputs.graph)
    assert "diagnostics" in plan.entry
    assert plan.nodes["0.price"].candidate.binding.declaration.representation == "decimal"
    assert plan.nodes["0.quantity"].candidate.binding.configuration == {"domain": "signed"}
    assert plan.nodes["0.feed"].candidate.binding.capabilities == {
        "control": {"format": "json"},
        "template_id": 1003 if encoding == "sbe" else None,
    }
    req = plan.nodes["requests"].candidate.binding.configuration
    assert req["endpoint"] == "wss://ws.bitget.com/v3/ws/public" + (
        "/sbe" if encoding == "sbe" else ""
    )
    assert req["ack_timeout"] == {"secs": 10, "nanos": 0}
    assert plan.nodes["heartbeat"].candidate.binding.configuration[
        "application_interval_and_timeout"
    ] == [{"secs": 30, "nanos": 0}, {"secs": 5, "nanos": 0}]
    fixed = tuple(
        Subscription(
            symbol=s.symbol,
            revision=k,
            native="base",
            price_scale=k,
            quantity_scale=k + 1,
            signed_size=False,
        )
        for s, k in zip(symbols, (2, 4), strict=False)
    )
    typed = await resolve(spec.model_copy(update={"subscriptions": fixed}))
    for i, setting in enumerate(fixed):
        assert typed.nodes[f"{i}.price"].candidate.binding.configuration == {
            "domain": "non_negative",
            "scale": setting.price_scale,
        }
        assert typed.nodes[f"{i}.quantity"].candidate.binding.configuration == {
            "domain": "non_negative",
            "scale": setting.quantity_scale,
        }
    assert plan.identity != typed.identity
    assert plan.nodes["requests"].identity == typed.nodes["requests"].identity
    assert plan.nodes["projection"].revision == typed.nodes["projection"].revision
    assert plan.nodes["projection"].identity != typed.nodes["projection"].identity


@pytest.mark.asyncio
async def test_gate_native_units_and_control_selection() -> None:
    contract = Subscription(symbol="BTC_USDT", revision=23, native="contracts", price_scale=4)
    spec = Trades(feed="gate", encoding="sbe", market="linear", subscriptions=(contract,))
    plan = await resolve(spec)
    assert plan.nodes["0.feed"].candidate.binding.configuration["data"] == {
        "format": "sbe",
        "schema_id": 1,
        "version": 1,
    }
    assert plan.nodes["heartbeat"].candidate.binding.capabilities == {"application_probes": False}
    assert plan.nodes["projection"].candidate.binding.configuration["extension"] is None
    text = await resolve(spec.model_copy(update={"encoding": "json"}))
    assert (
        text.nodes["projection"].candidate.binding.configuration["extension"]
        == "X-Gate-Size-Decimal"
    )
    with pytest.raises(ValueError, match="signed size required"):
        await resolve(
            spec.model_copy(
                update={"subscriptions": (contract.model_copy(update={"signed_size": False}),)}
            )
        )


@pytest.mark.parametrize(
    ("spec", "reason"),
    [
        (SPEC.model_copy(update={"subscriptions": (A, A)}), "duplicate"),
        (
            SPEC.model_copy(update={"subscriptions": (A, B.model_copy(update={"price_scale": 2}))}),
            "specializations",
        ),
        (
            SPEC.model_copy(update={"subscriptions": (A.model_copy(update={"price_scale": 29}),)}),
            "scale",
        ),
        (SPEC.model_copy(update={"market": "inverse"}), "identity"),
        (SPEC.model_copy(update={"feed": "bybit", "encoding": "sbe"}), "encoding"),
        (SPEC.model_copy(update={"ack_ms": 0}), "invalid configuration"),
        (SPEC.model_copy(update={"frame_bytes": 4194305}), "socket frame requirement"),
    ],
)
@pytest.mark.asyncio
async def test_reject_incompatible(spec: Trades, reason: str) -> None:
    with pytest.raises(ValueError, match=reason):
        await resolve(spec)


@pytest.mark.asyncio
async def test_reordered_discovery_and_fresh_import(monkeypatch: pytest.MonkeyPatch) -> None:
    spec = SPEC.model_copy(update={"require_verified": ("C01.2", "unknown")})
    first = await resolve(spec)
    assert first.status == "incompatible" and len(first.rejected) == 3
    assert first.nodes["0.price"].requirements["C01.2"].status == "declared"
    original = Inventory.__iter__

    def reversed_rows(inventory: Inventory) -> Iterator[Binding]:
        return reversed(list(original(inventory)))

    monkeypatch.setattr(Inventory, "__iter__", reversed_rows)
    again = await resolve(spec, imported=first.snapshot())
    assert again.snapshot() == first.snapshot()
    with pytest.raises(ValueError, match="Imported"):
        await resolve(spec, imported=first.snapshot().replace('"revision":7', '"revision":8'))
    changed = await resolve(
        spec.model_copy(update={"subscriptions": (A.model_copy(update={"revision": 8}),)})
    )
    assert changed.nodes["projection"].identity != first.nodes["projection"].identity
    assert changed.nodes["socket"].identity == first.nodes["socket"].identity

    def duplicates(inventory: Inventory) -> Iterator[Binding]:
        yield from original(inventory)
        yield from (b for b in original(inventory) if b.declaration.contract == "heartbeat")

    monkeypatch.setattr(Inventory, "__iter__", duplicates)
    with pytest.raises(ValueError, match="heartbeat requires one exact binding"):
        await resolve(spec)
    binding = first.nodes["socket"].candidate
    inputs = first.inputs.model_copy(update={"lock": "new lock"})
    assert (
        binding.revision
        != Candidate(provenance=inputs.provenance, binding=binding.binding).revision
    )


def test_trade_inventory_for_registry_fixture() -> None:
    spec = SPEC.model_copy(update={"require_verified": ("B03.1",)})
    exports = Inventory(trades=spec.export(0))
    requests = [b for b in exports if b.declaration.contract == "subscription.requests"]
    assert len(requests) == 1
    assert requests[0].capabilities["fixed_count"] == 1


@pytest.mark.parametrize("selection", [SPEC, DEPTH], ids=["trades", "depth"])
@pytest.mark.database
@pytest.mark.asyncio
async def test_registry_required_cases_and_vetoes(
    tmp_path: Path, selection: Trades | Depth
) -> None:
    # Compile before opening the transaction. This selection lacks catalog proof.
    store = tmp_path / "builds"
    experimental = await build(await resolve(selection), store=store)
    original = experimental.assessment.read_bytes()
    receipts = set(store.glob("assessment-*.json"))

    # Positive rows are backed by both actual independent catalog tests.
    suite = await asyncio.to_thread(CatalogVerification)
    spec = selection.model_copy(update={"require_verified": ("B03.1",)})
    if isinstance(spec, Depth):
        exports = await asyncio.to_thread(
            Inventory, depth=spec.model_dump_json(exclude={"frame_limit", "require_verified"})
        )
    else:
        exports = await asyncio.to_thread(Inventory, trades=spec.export(0))
    async with guarded_connection(guarded_dsn()) as db, db.transaction(force_rollback=True):
        await db.execute("SET LOCAL lock_timeout='2s'")
        initial = await resolve(spec, db=db, catalog=suite)
        assert initial.status == "incompatible"
        assert initial.nodes["0.feed"].requirements["B03.1"].status == "unresolved"
        candidate = initial.nodes["0.feed"].candidate
        cases = await asyncio.to_thread(suite.required, candidate)
        for order in ("failure-first", "malformed-first", "malformed-only"):
            async with db.transaction(force_rollback=True):
                malformed = uuid4()
                failure = None
                if order == "failure-first":
                    failure = await record(db, cases[0], Outcome.FAILED, "current failure")
                await db.execute(
                    """INSERT INTO workshop_conformance.results(id, scope, outcome, detail)
                       VALUES (%s, %s::jsonb - 'toolchain', 'passed', 'invalid history')""",
                    (malformed, cases[0].canonical()),
                )
                if order == "malformed-first":
                    failure = await record(db, cases[0], Outcome.FAILED, "current failure")
                for registered in (False, True):
                    if registered:
                        await register(db, exports, candidate.provenance, candidate.binding)
                    for choice in (selection, spec):
                        blocked = await resolve(choice, db=db, catalog=suite)
                        assert blocked.status == "incompatible"
                        finding = blocked.nodes["0.feed"].requirements["B03.1"]
                        assert str(malformed) in finding.reason
                        if failure is not None:
                            assert finding.evidence[failure] == (cases[0].digest(), Outcome.FAILED)
                        for destination in (store, tmp_path / "fresh"):
                            with pytest.raises(ValueError, match="Requirements unsatisfied"):
                                await build(blocked, db=db, catalog=suite, store=destination)
                assert experimental.assessment.read_bytes() == original
                assert set(store.glob("assessment-*.json")) == receipts
                assert file_digest(experimental.executable) == experimental.sha256
                assert not (tmp_path / "fresh").exists() or not list((tmp_path / "fresh").iterdir())
        async with db.transaction(force_rollback=True):
            for case in cases:
                await record(db, case, Outcome.PASSED, "unlinked")
            await record(
                db, cases[0].model_copy(update={"fixture": "other"}), Outcome.FAILED, "other"
            )
            unlinked = await resolve(selection, db=db, catalog=suite)
            assert unlinked.status == "experimental"
            assert unlinked.nodes["0.feed"].requirements["B03.1"].status == "unresolved"
            veto = await record(db, cases[0], Outcome.FAILED, "before registration")
            with pytest.raises(ValueError, match="Imported plan"):
                await build(unlinked, db=db, catalog=suite, store=store)
            for registered in (False, True):
                if registered:
                    await register(db, exports, candidate.provenance, candidate.binding)
                rejected = await resolve(selection, db=db, catalog=suite)
                assert rejected.status == "incompatible"
                assert rejected.nodes["0.feed"].requirements["B03.1"].evidence == {
                    veto: (cases[0].digest(), Outcome.FAILED)
                }
                for destination in (store, tmp_path / "fresh"):
                    with pytest.raises(ValueError, match="Requirements unsatisfied"):
                        await build(rejected, db=db, catalog=suite, store=destination)
        assert await register(db, exports, candidate.provenance, candidate.binding) == candidate
        assert len(cases) == 2 and cases[0].digest() != cases[1].digest()
        old = cases[1].model_copy(update={"suite": "obsolete"})
        stale = await record(db, old, Outcome.FAILED, "synthetic stale contradiction")
        await associate(db, candidate.identity, stale, old)
        ids: list[UUID] = []
        for i, case in enumerate(cases):
            key = await record(db, case, Outcome.PASSED, "catalog verification")
            ids.append(key)
            await associate(db, candidate.identity, key, case)
            checked = await resolve(spec, db=db, catalog=suite)
            assert checked.identity == initial.identity
            finding = checked.nodes["0.feed"].requirements["B03.1"]
            assert finding.cases == cases and set(finding.evidence) == set(ids)
            assert finding.status == ("unresolved" if i == 0 else "verified")
            assert checked.status == ("incompatible" if i == 0 else "experimental")
            assert checked.composition == "unverified" and checked.native_support == "unverified"
        proven = await resolve(spec, db=db, catalog=suite)
        admitted = await build(proven, db=db, catalog=suite, store=store)
        assert admitted.reused and admitted.build == experimental.build
        assert admitted.sha256 == experimental.sha256
        assert admitted.assessment != experimental.assessment
        assert experimental.assessment.read_bytes() == original
        proof = admitted.assessment.read_bytes()
        assert admitted.plan.nodes["0.feed"].requirements["B03.1"].status == "verified"
        assert admitted.plan.composition == "unverified"
        # Removing the independent suite cannot carry the stronger finding forward.
        with pytest.raises(ValueError, match="Imported plan"):
            await build(proven, db=db, store=store)
        missing = await resolve(spec, db=db)
        with pytest.raises(ValueError, match="Requirements unsatisfied"):
            await build(missing, db=db, store=store)
        # Deliberately unlinked contradiction for the exact current build.
        failed = await record(db, cases[1], Outcome.FAILED, "synthetic contradiction")
        contrary = await resolve(selection, db=db, catalog=suite)
        assert contrary.status == "incompatible"
        assert contrary.nodes["0.feed"].requirements["B03.1"].evidence[failed] == (
            cases[1].digest(),
            Outcome.FAILED,
        )
        assert contrary.rejected == ("0.feed B03.1: failed current case",)
        with pytest.raises(ValueError, match="Imported plan"):
            await build(proven, db=db, catalog=suite, store=store)
        with pytest.raises(ValueError, match="Requirements unsatisfied"):
            await build(contrary, db=db, catalog=suite, store=store)
        assert admitted.assessment.read_bytes() == proof
        assert experimental.assessment.read_bytes() == original


@pytest.mark.asyncio
async def test_nested_edits_cannot_reuse_plan_identity_or_evidence() -> None:
    plan = await resolve(SPEC)
    price = plan.nodes["0.price"]
    price.candidate.binding.configuration["domain"] = "signed"
    assert price.identity != price.candidate.identity
    with pytest.raises(ValueError, match="modified"):
        _ = plan.identity
    with pytest.raises(ValueError, match="modified"):
        plan.snapshot()

    fresh = await resolve(SPEC)
    finding = fresh.nodes["0.feed"].requirements["B03.1"]
    finding.evidence[UUID(int=0)] = ("invented", Outcome.PASSED)
    with pytest.raises(ValueError, match="modified"):
        fresh.snapshot()
