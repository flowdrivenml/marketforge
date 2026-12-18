"""E08 policy checks with a reduced synthetic campaign and ordinary release plans."""

import asyncio
import json
from collections.abc import Sequence
from pathlib import Path
from threading import Event, get_ident
from unittest.mock import AsyncMock, patch

import pytest

from workshop.benchmarking import analytics, matched
from workshop.benchmarking.composition import run as runner
from workshop.benchmarking.test_matched import campaign as campaign
from workshop.benchmarking.test_matched import write
from workshop.builder import analytics_choice as choice
from workshop.builder.analytics_choice import Request, choose, construct
from workshop.builder.artifact import build
from workshop.builder.compatibility import Limits
from workshop.builder.depth_peers import run_peer
from workshop.builder.plan import Plan, resolve


@pytest.fixture(scope="module")
def plan_ids() -> dict[str, str]:
    return {
        f"bybit-{mode}": asyncio.run(resolve(spec)).identity
        for mode, spec in choice.BYBIT_TOTALS.items()
    }


@pytest.fixture
def synthetic(campaign: Path, monkeypatch: pytest.MonkeyPatch, plan_ids: dict[str, str]) -> Path:
    """Supply the fixture's independent checkout, host and reference build identities."""
    path = campaign / "manifest.json"
    manifest = matched.Manifest.model_validate_json(path.read_bytes())
    recipes = {(b.case, b.arm): b.recipe for b in manifest.builds}
    for i, binary in enumerate(manifest.builds):
        manifest.builds[i] = binary.model_copy(update={"plan": plan_ids[binary.case]})
    monkeypatch.setattr(analytics, "revision", lambda: "local")
    monkeypatch.setattr(runner, "host_identity", lambda: "test")

    def projected(case: str, arm: str) -> str:
        return recipes[case, arm]

    monkeypatch.setattr(analytics, "recipe_identity", projected)
    path.write_text(
        manifest.model_copy(update={"flags": "release locked offline"}).model_dump_json()
    )
    return campaign


def slow(root: Path, case: str, rate: int) -> None:
    path = root / "manifest.json"
    manifest = matched.Manifest.model_validate_json(path.read_bytes())
    for i, t in enumerate(manifest.trials):
        if t.cell != (case, "generated", rate):
            continue
        data = json.loads((root / t.file).read_bytes())
        data["rows"] = [
            [due, *(due + (stamp - due) * 2 for stamp in stamps)] for due, *stamps in data["rows"]
        ]
        manifest.trials[i] = t.model_copy(update={"sha256": write(root, t.file, data)})
    path.write_text(manifest.model_dump_json())


def request(campaign: Path | None = None, /, **settings: object) -> Request:
    return Request.model_validate(
        dict(
            options=("direct", "prefix"),
            baseline="direct",
            rate=1000,
            campaign=campaign,
        )
        | settings
    )


@pytest.mark.parametrize(
    ("right", "expected"),
    [
        ((111, 111, 111), "higher"),
        ((89, 89, 89), "lower"),
        ((110, 110, 110), "inconclusive"),
        ((90, 90, 90), "inconclusive"),
        ((89, 89, 91), "inconclusive"),
        ((111, 111, 89), "inconclusive"),
    ],
)
def test_raw_boundaries(right: tuple[int, ...], expected: str) -> None:
    def summaries(times: Sequence[int]) -> list[matched.Summary]:
        return [
            matched.Summary.model_construct(ns={"completion": {"p99": t}}, throughput=1)
            for t in times
        ]

    assert matched.paired(summaries([100] * 3), summaries(right))["p99_signal"] == expected
    with pytest.raises(ValueError, match="positive"):
        matched.paired(summaries([0] * 3), summaries(right))


@pytest.mark.asyncio
async def test_absence_permissions_and_proof() -> None:
    result = await choose(request(baseline="prefix"))
    assert (result.reason, result.selected) == ("absent", "prefix")
    pinned = await choose(request(options=("direct",)))
    assert (pinned.reason, pinned.selected) == ("unique", "direct")
    for q in (
        request(limits=Limits(book_slots=0)),
        request(require_verified=("D13.1",)),
    ):
        decision = await choose(q)
        assert decision.reason == "incompatible" and all(
            a.plan.rejected for a in decision.alternatives
        )
    for settings in (
        dict(rate=1001),
        dict(options=("prefix",)),
        dict(options=("direct", "direct")),
    ):
        with pytest.raises(ValueError):
            request(**settings)


@pytest.mark.asyncio
async def test_one_rate_only(synthetic: Path) -> None:
    slow(synthetic, "bybit-prefix", 10000)
    decision = await choose(request(synthetic, baseline="prefix", rate=10000))
    assert (decision.selected, decision.reason) == ("direct", "measured")
    direct, prefix = [a.plan for a in decision.alternatives]
    refused = Plan.model_validate(
        {
            **direct.model_dump(),
            "status": "incompatible",
            "rejected": ("failed current direct case",),
        }
    )
    with patch.object(choice, "resolve", AsyncMock(side_effect=[refused, prefix])):
        unique = await choose(request(synthetic, rate=10000))
        assert (unique.selected, unique.reason) == ("prefix", "unique")
        assert unique.alternatives[0].plan.rejected == refused.rejected

    other = await choose(request(synthetic, baseline="prefix", rate=1000))
    assert (other.selected, other.reason) == ("prefix", "inconclusive")
    proof = await choose(request(synthetic, rate=10000, require_verified=("D13.1",)))
    assert proof.plan is None and proof.evidence and proof.evidence.signal == "higher"
    pinned = await choose(request(synthetic, options=("prefix",), baseline="prefix", rate=10000))
    assert (pinned.selected, pinned.reason) == ("prefix", "unique")


@pytest.mark.asyncio
async def test_retire_campaign_audit(tmp_path: Path) -> None:
    q = request(tmp_path, options=("direct",))
    plan = Plan.model_construct(
        specification=q.specification("direct"), nodes={}, status="experimental", rejected=()
    )
    loop = asyncio.get_running_loop()
    owner = get_ident()
    started = asyncio.Event()
    release, retired = Event(), Event()

    def audit(*_: object, **__: object) -> tuple[()]:
        loop.call_soon_threadsafe(started.set)
        if get_ident() == owner:
            return ()  # Detect a synchronous call without deadlocking the event loop.
        try:
            assert release.wait(5)
            raise ValueError("late audit failure")
        finally:
            retired.set()

    with (
        patch.object(choice, "resolve", return_value=plan),
        patch.object(choice, "contrasts", side_effect=audit) as projected,
    ):
        task = asyncio.create_task(choose(q))
        try:
            await asyncio.wait_for(started.wait(), 2)
            assert not task.done()
            for _ in range(2):
                task.cancel()
                await asyncio.sleep(0)
                assert not task.done()
        finally:
            release.set()
        with pytest.raises(asyncio.CancelledError):
            await task
        assert retired.is_set()
        projected.assert_called_once_with(tmp_path, (1000,), plans={"bybit-direct": plan.identity})


@pytest.mark.asyncio
async def test_campaign_plan_binding(synthetic: Path) -> None:
    q = request(synthetic, limits=Limits(book_slots=100))
    decision = await choose(q)
    assert decision.selected == "direct"
    path = synthetic / "manifest.json"
    manifest = matched.Manifest.model_validate_json(path.read_bytes())
    # Both arms agree with one another, yet reference the wrong concrete plan.
    for i, binary in enumerate(manifest.builds):
        if binary.case == "bybit-prefix":
            manifest.builds[i] = binary.model_copy(update={"plan": "0" * 64})
    path.write_text(manifest.model_dump_json())
    with patch.object(choice, "build") as build_spy:
        with pytest.raises(ValueError, match="Inapplicable E08 plan"):
            await choose(q)
        with pytest.raises(ValueError, match="Inapplicable E08 plan"):
            await construct(decision)
        build_spy.assert_not_called()


def changed_recipe(case: str, arm: str) -> str:
    return "changed"


@pytest.mark.parametrize(
    "fault",
    [
        "host",
        "flags",
        "revision",
        "recipe",
        "failed",
        "arm",
        "missing",
        "overlap",
        "control",
    ],
)
def test_applicability(synthetic: Path, fault: str, monkeypatch: pytest.MonkeyPatch) -> None:
    path = synthetic / "manifest.json"
    manifest = json.loads(path.read_bytes())
    if fault in ("host", "flags", "revision"):
        manifest[fault] = "changed"
    elif fault == "failed":
        (synthetic / "attempt.failed").touch()
    elif fault == "recipe":
        monkeypatch.setattr(analytics, "recipe_identity", changed_recipe)
    elif fault == "arm":
        manifest["builds"][0]["arm"] = "generated"
    elif fault == "missing":
        manifest["trials"].pop()
    elif fault == "overlap":
        trial = manifest["trials"][1]
        trace = json.loads((synthetic / trial["file"]).read_bytes())
        trace["rows"] = [[stamp - 10**10 for stamp in row] for row in trace["rows"]]
        trial["sha256"] = write(synthetic, trial["file"], trace)
    else:
        (synthetic / "bybit-prefix-hand.check").write_bytes(b"changed")
    path.write_text(json.dumps(manifest))
    with pytest.raises(ValueError):
        analytics.contrast(synthetic, 1000)


@pytest.mark.parametrize(
    "change",
    [
        ("bybit-direct", "generated", 1000),
        ("bybit-direct", "hand", 1000),
        ("bybit-prefix", "generated", 10000),
        "bybit-prefix-generated.src/src/main.rs",
        "bybit-direct-hand.src/Cargo.lock",
        "bybit-direct-generated.recipe",
    ],
)
def test_campaign_drift_during_projection(synthetic: Path, change: matched.Cell | str) -> None:
    manifest = matched.Manifest.model_validate_json((synthetic / "manifest.json").read_bytes())
    name = (
        change
        if isinstance(change, str)
        else next(t.file for t in manifest.trials if t.cell == change)
    )
    original = analytics.recipe_identity

    def change_trial(case: str, arm: str) -> str:
        (synthetic / name).write_bytes(b"replaced")
        return original(case, arm)

    with (
        patch.object(analytics, "recipe_identity", side_effect=change_trial),
        pytest.raises(ValueError, match="Invalid artifact"),
    ):
        analytics.contrast(synthetic, 1000)


@pytest.mark.asyncio
async def test_combined_measured_prefix(synthetic: Path) -> None:
    slow(synthetic, "bybit-direct", 1000)
    q = request(synthetic)
    decision = await choose(q)
    assert (decision.selected, decision.reason) == ("prefix", "measured")
    spec = q.specification("prefix")
    assert (spec.ack_ms, spec.frame_limit) == (10000, 1)
    pinned = await resolve(spec)
    assert pinned == decision.plan
    assert decision.plan is not None
    links = [e for e in decision.plan.compatibility.edges if e.consumer == "consumer"]
    assert [(e.provider, e.owner, e.kind, e.uses) for e in links] == [
        (
            "session",
            0,
            "data",
            {"best": "committed_book", "prefix": "versioned_totals_with_coverage"},
        ),
        ("session", 0, "lifecycle", {"best": "revocation", "prefix": "revocation"}),
    ]
    assert decision.evidence and all(b * 10 < a * 9 for a, b in decision.evidence.p99_ns)
    artifact = await construct(decision)
    explicit = await build(pinned)
    assert explicit.reused
    assert (
        artifact.plan,
        artifact.build,
        artifact.executable,
        artifact.assessment,
        artifact.sha256,
    ) == (
        explicit.plan,
        explicit.build,
        explicit.executable,
        explicit.assessment,
        explicit.sha256,
    )
    # The restart peer supplies 3000 ms and two publications separately from E08.
    lines = run_peer(artifact.executable, "bybit-restart")
    assert [line.split()[0] for line in lines] == [
        "published",
        "invalidated",
        "unverified",
        "published",
        "invalidated",
    ]
    assert "ordinal: 1 " in lines[0] and "quote: 2000," in lines[0]
    assert "ordinal: 2 " in lines[3] and "quote: 5400," in lines[3] and "last: Some(1)" in lines[3]

    loser, winner = [a.plan for a in decision.alternatives]
    altered = loser.model_copy(deep=True)
    shared = altered.nodes["0.feed"]
    shared.candidate.binding.capabilities["changed"] = True
    with (
        patch.object(choice, "resolve", AsyncMock(side_effect=[altered, winner])),
        patch.object(choice, "build") as cached,
    ):
        with pytest.raises(ValueError, match="Conflicting"):
            await construct(decision)
        cached.assert_not_called()
    # A conflict-free change in the losing session alone expires a warm decision.
    altered = loser.model_copy(deep=True)
    session = altered.nodes["session"]
    assert session.identity != winner.nodes["session"].identity
    session.candidate.binding.capabilities["changed"] = True
    changed = Plan.model_validate(altered.model_dump())
    with (
        patch.object(choice, "resolve", AsyncMock(side_effect=[changed, winner])),
        patch.object(choice, "build") as cached,
    ):
        with pytest.raises(ValueError, match="Stale"):
            await construct(decision)
        cached.assert_not_called()
    (synthetic / "bybit-direct-generated").write_bytes(b"changed")
    with patch.object(choice, "build") as cached:
        with pytest.raises(ValueError, match="Invalid artifact"):
            await construct(decision)
        with pytest.raises(ValueError, match="Invalid artifact"):
            await choose(request(synthetic, options=("direct",)))
        cached.assert_not_called()


@pytest.mark.asyncio
async def test_two_rate_construction(synthetic: Path) -> None:
    q = request(synthetic, rate="both")
    for rate in (1000, 10000):
        slow(synthetic, "bybit-direct", rate)
    with patch.object(matched, "audit", wraps=matched.audit) as audited:
        decision = await choose(q)
        audited.assert_called_once()
    assert (decision.selected, decision.reason) == ("prefix", "measured")
    low, high = decision.evidence, decision.second_rate_evidence
    assert low and high and low.rate == 1000 and high.rate == 10000
    assert low.signal == high.signal == "lower" and low.campaign == high.campaign
    assert "below 90%" in low.reason and high.reason == low.reason
    assert not set(low.direct.trials) & set(high.direct.trials)
    pinned = await build(await resolve(q.specification("prefix")))
    actual = await construct(decision)
    assert actual.reused and actual.assessment == pinned.assessment and actual.build == pinned.build
    assert actual.plan.compatibility == pinned.plan.compatibility

    slow(synthetic, "bybit-direct", 10000)
    assert (await choose(q)).selected == decision.selected
    with patch.object(choice, "build") as cached:
        with pytest.raises(ValueError, match="Stale"):
            await construct(decision)
        cached.assert_not_called()
    for _ in range(2):
        slow(synthetic, "bybit-prefix", 10000)
    result = await choose(q)
    assert (result.selected, result.reason) == ("direct", "inconclusive")
    assert result.second_rate_evidence and result.second_rate_evidence.signal == "inconclusive"
    with pytest.raises(ValueError, match="Stale"):
        await choose(q, imported=decision.snapshot())
    slow(synthetic, "bybit-prefix", 10000)
    split = await choose(q)
    assert split.second_rate_evidence and split.second_rate_evidence.signal == "higher"
    assert (split.selected, split.reason) == ("direct", "inconclusive")
    for _ in range(2):
        slow(synthetic, "bybit-prefix", 1000)
    direct = await choose(q)
    assert (direct.selected, direct.reason) == ("direct", "measured")
    single = await choose(request(synthetic))
    assert "second_rate_evidence" not in single.snapshot()
