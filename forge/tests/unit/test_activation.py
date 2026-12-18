"""Offline release lifecycle across CLI, notify child and durable activation records."""

import fcntl
import json
import os
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.deployment import Facts
from forge.deployment.local import FixtureService, create_fixture, run
from forge.shared.paths import ProjectPaths
from forge.tests.unit.test_deployment import paths as paths

type Subject = tuple[ProjectPaths, str, str, Path]


@pytest.fixture
def subject(paths: ProjectPaths) -> Subject:
    return paths, "demo", "live", paths.root / "host"


def test_rehearsal(subject: Subject) -> None:
    first = create_fixture(*subject)
    assert first == create_fixture(*subject)
    root = subject[-1] / "instances/live"
    before = {p: p.stat().st_mtime_ns for p in subject[-1].rglob("*")}
    plan = run(*subject, plan=True)
    assert plan.ok and plan.outcome == "planned" and plan.candidate == first
    assert {p: p.stat().st_mtime_ns for p in subject[-1].rglob("*")} == before
    assert run(*subject, expected=first).ready
    with patch.object(FixtureService, "start", side_effect=AssertionError):
        assert run(*subject).outcome == "unchanged"
    assert run(*subject, status=True).active == first
    collector = subject[0], "demo", "collector", subject[-1]
    create_fixture(*collector)
    recording = subject[-1] / "instances/collector/recording"
    recording.write_bytes(b"untouched")
    status = run(*collector)
    second = create_fixture(*subject, revision="v2")
    with pytest.raises(ValueError, match="changed"):
        run(*subject, expected=first)
    assert run(*subject).active == second != first
    assert run(*subject, rollback=first).active == first
    assert run(*collector, status=True).active == status.active
    assert recording.read_bytes() == b"untouched"
    assert os.readlink(root / "current") == f"releases/{first}"
    assert not list((root / "incoming").iterdir())


def test_unready(subject: Subject) -> None:
    create_fixture(*subject, ready=False)
    failure = run(*subject)
    assert not failure.ok and failure.rollback == "cleared" and failure.selected is None
    good = create_fixture(*subject)
    assert run(*subject).ready
    create_fixture(*subject, ready=False)
    failure = run(*subject)
    assert not failure.ok and failure.ready and failure.rollback == "restored"
    assert failure.active == failure.selected == good


@pytest.mark.parametrize("stage", ["first", "replacement", "restoring"])
def test_crash_recovery(subject: Subject, stage: str) -> None:
    good = None
    if stage != "first":
        good = create_fixture(*subject)
        assert run(*subject).ready
    bad = create_fixture(*subject, revision="v2")
    with (
        patch.object(
            FixtureService,
            "start",
            side_effect=(
                [OSError(), KeyboardInterrupt()] if stage == "restoring" else [KeyboardInterrupt()]
            ),
        ),
        pytest.raises(KeyboardInterrupt),
    ):
        run(*subject)
    pending = run(*subject, status=True)
    assert not pending.ready and pending.pending == bad
    assert pending.selected == (good if stage == "restoring" else bad)
    with patch.object(FixtureService, "start", side_effect=OSError()):
        failed = run(*subject)
        if good:
            assert failed.outcome == "recovery-failed" and failed.pending == bad
        else:
            assert failed.rollback == "cleared"
    create_fixture(*subject)
    retried = run(*subject)
    assert retried.ok and retried.ready and retried.pending is None
    if good:
        assert retried.active == good and retried.actions == ("recover",)


@pytest.mark.parametrize("corruption", ["truncated", "permissions", "file", "link", "config"])
def test_reject_damaged_rollback(subject: Subject, corruption: str) -> None:
    old = create_fixture(*subject)
    assert run(*subject).ready
    good = create_fixture(*subject, revision="v2")
    assert run(*subject).ready
    path = subject[-1] / "instances/live/releases" / old
    if corruption == "truncated":
        (path / "manifest.json").unlink()
    if corruption == "permissions":
        (path / "instance").chmod(0o644)
    if corruption == "file":
        (path / "unexpected").touch()
    if corruption == "link":
        (path / "instance").unlink()
        (path / "instance").symlink_to(path.parent / good / "instance")
    if corruption == "config":
        (path / "instance.json").unlink()
        (path / "instance.json").write_text('{"ready":true}')
    with (
        patch.object(FixtureService, "stop", side_effect=AssertionError),
        pytest.raises((OSError, ValueError)),
    ):
        run(*subject, rollback=old)
    assert run(*subject, status=True).active == good


def test_preconditions(subject: Subject) -> None:
    first = create_fixture(*subject)
    assert run(*subject).ok
    create_fixture(*subject, revision="v2", facts=Facts(writable=False))
    with patch.object(FixtureService, "stop", side_effect=AssertionError):
        refused = run(*subject)
        assert not refused.ok and "writable" in refused.reasons and refused.active == first
    root = subject[-1] / "instances/live"
    with (root / "deploy.lock").open() as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        with pytest.raises(BlockingIOError):
            run(*subject)
    with pytest.raises(ValueError):
        run(*subject, rollback="../release")
    with pytest.raises(ValueError):
        run(*subject, status=True, plan=True)
    (root / "current").unlink()
    (root / "current").symlink_to("../collector")
    with pytest.raises(ValueError, match="selection"):
        run(*subject)


def test_cli(subject: Subject, capsys: pytest.CaptureFixture[str]) -> None:
    create_fixture(*subject)
    from forge.cli.main import main

    args = [
        "--project-root",
        str(subject[0].root),
        "--json",
        "deploy",
        "demo",
        "live",
        "--fixture",
        str(subject[-1]),
    ]
    with pytest.raises(SystemExit):
        main([*args, "--plan", "--rollback", "release"])
    _ = capsys.readouterr()
    assert main(args) == 0
    original = json.loads(capsys.readouterr().out)["active"]
    second = create_fixture(*subject, revision="v2")
    assert main(args) == 0
    assert json.loads(capsys.readouterr().out)["active"] == second
    assert main([*args, "--rollback", original]) == 0
    restored = json.loads(capsys.readouterr().out)
    assert restored["mode"] == "fixture" and restored["active"] == original
    assert "stage" not in restored["actions"]
    assert main([*args, "--status"]) == 0
    status = json.loads(capsys.readouterr().out)
    assert status["ready"] and status["active"] == original


def test_workspace_history(paths: ProjectPaths) -> None:
    from forge.deployment.local import discover, history

    assert discover(paths) == ()
    create_fixture(paths, "demo", "book")
    ((target, instance, fixture),) = discover(paths)
    args = paths, target, instance, fixture
    assert fixture == paths.root / "workspace/deployments/demo"
    assert run(*args, plan=True).attempt is None and not history(*args)
    first, second = run(*args), run(*args)
    assert history(*args, limit=1) == (second,)
    assert history(*args, before=second.attempt) == (first,)
    with pytest.raises(ValueError):
        history(*args, limit=101)
    with pytest.raises(ValueError):
        history(*args, before="../escape")
    log = fixture / "instances/book/attempts"
    (log / f"{first.attempt}.json").replace(log / f"{second.attempt}.json")
    with pytest.raises(ValueError, match="Inconsistent"):
        history(*args)


def test_stale_review_and_rollback_plan(subject: Subject) -> None:
    first = create_fixture(*subject)
    assert run(*subject).ready
    create_fixture(*subject, revision="v2")
    plan = run(*subject, plan=True)
    assert run(*subject, reviewed=plan).ready
    with pytest.raises(ValueError, match="changed"):
        run(*subject, reviewed=plan)
    preview = run(*subject, plan=True, rollback=first)
    assert preview.ok and preview.candidate == first and preview.active == plan.candidate
    assert "stage" not in preview.actions
    assert run(*subject, reviewed=preview, rollback=first).active == first


def test_lost_readiness(subject: Subject) -> None:
    release = create_fixture(*subject)
    with patch.object(FixtureService, "running", side_effect=[None, release, None, None]):
        result = run(*subject)
        assert not result.ready and not result.ok and result.outcome == "readiness-lost"
        assert result.rollback == "cleared" and result.selected is None
    status = run(*subject, status=True)
    assert status.healthy is status.active is status.pending is None


def test_corrupt_state_and_partial_inventory(paths: ProjectPaths) -> None:
    from forge.deployment.local import inventory

    create_fixture(paths, "demo", "book")
    fixture = paths.root / "workspace/deployments/demo"
    (fixture.parent / "missing").mkdir()
    entries, issues = inventory(paths)
    assert entries == (("demo", "book", fixture),) and issues
    assert "limit" in inventory(paths, limit=1)[1][0]
    state = fixture / "instances/book/deployment.json"
    state.write_bytes(b'{"healthy":null,"pending":null,"pending":null}')
    with pytest.raises(ValueError, match="Malformed"):
        run(paths, "demo", "book", fixture)
    assert not (state.parent / "current").exists()


@pytest.mark.parametrize("fallback_lost", [False, True])
def test_replacement_acceptance_loss(subject: Subject, fallback_lost: bool) -> None:
    good = create_fixture(*subject)
    assert run(*subject).ready
    candidate = create_fixture(*subject, revision="v2")
    signals = (
        [good, candidate, None, good, None, None]
        if fallback_lost
        else [good, candidate, None, good, good]
    )
    with patch.object(FixtureService, "running", side_effect=signals):
        result = run(*subject)
    assert result.outcome == "readiness-lost" and not result.ok
    assert result.healthy == good and result.selected == good
    if fallback_lost:
        assert result.pending == candidate and not result.ready and result.rollback == "failed"
        assert run(*subject, status=True).pending == candidate
        create_fixture(*subject)
        assert run(*subject).active == good
    else:
        assert result.pending is None and result.rollback == "restored"
        assert run(*subject, status=True).active == good


def test_reject_changed_target_or_action(subject: Subject) -> None:
    first = create_fixture(*subject)
    assert run(*subject).ready
    review = run(*subject, plan=True)
    with pytest.raises(ValueError, match="changed"):
        run(*subject, rollback=first, reviewed=review)
    file = subject[0].config_dir / "targets/demo.toml"
    file.write_text(file.read_text().replace("lab-vm", "another-vm"))
    with pytest.raises(ValueError, match="changed"):
        run(*subject, reviewed=review)


def test_reject_changed_recovery_target(subject: Subject) -> None:
    first = create_fixture(*subject)
    assert run(*subject).ready
    create_fixture(*subject, revision="v2")
    assert run(*subject).ready
    create_fixture(*subject, revision="v3")
    with (
        patch.object(FixtureService, "start", side_effect=KeyboardInterrupt),
        pytest.raises(KeyboardInterrupt),
    ):
        run(*subject)
    review = run(*subject, plan=True)
    state = subject[-1] / "instances/live/deployment.json"
    assert review.healthy and review.healthy != first
    state.write_text(state.read_text().replace(review.healthy, first))
    with pytest.raises(ValueError, match="changed"):
        run(*subject, reviewed=review)


def test_preview_recovery_matches_pending_selection(subject: Subject) -> None:
    from forge.deployment.activation import REPORT, Activation

    create_fixture(*subject)
    assert run(*subject).ready
    unchanged = run(*subject, plan=True)
    with patch.object(Activation, "_reasons", return_value=("insufficient space",)):
        incompatible = run(*subject, plan=True)
    for preview in (unchanged, incompatible):
        assert not preview.pending and not preview.actions
        data = json.loads(REPORT.dump_json(preview))
        with pytest.raises(ValueError, match="deployment outcome"):
            REPORT.validate_json(json.dumps({**data, "actions": ["recover"]}), strict=True)

    candidate = create_fixture(*subject, revision="v2")
    with (
        patch.object(FixtureService, "start", side_effect=KeyboardInterrupt),
        pytest.raises(KeyboardInterrupt),
    ):
        run(*subject)
    with patch.object(Activation, "_reasons", return_value=("insufficient space",)):
        pending = run(*subject, plan=True)
    assert pending.pending == candidate and pending.actions == ("recover",)
    data = json.loads(REPORT.dump_json(pending))
    with pytest.raises(ValueError, match="deployment outcome"):
        REPORT.validate_json(json.dumps({**data, "actions": []}), strict=True)


@pytest.mark.parametrize("large_flag", [True, False])
def test_bounded_cli_rejection(
    subject: Subject, capsys: pytest.CaptureFixture[str], large_flag: bool
) -> None:
    from forge.cli.main import main
    from forge.deployment import compare, load_profile
    from forge.deployment.local import history
    from forge.deployment.release import Config, package

    paths, target, instance, fixture = subject
    profile_path = paths.config_dir / "targets/demo.toml"
    flags = ["x" * 64000] if large_flag else [f"missing_{i}" for i in range(20)]
    profile_path.write_text(profile_path.read_text().replace('["sse2"]', json.dumps(flags)))
    profile = load_profile(paths, target)
    cpus = tuple(range(1 if large_flag else 128))
    facts = Facts(online=cpus, processors={cpu: ("sse2",) for cpu in cpus})
    create_fixture(*subject, facts=facts)
    args = [
        "--project-root",
        str(paths.root),
        "--json",
        "deploy",
        target,
        instance,
        "--fixture",
        str(fixture),
    ]
    assert main(args) == 1
    result = json.loads(capsys.readouterr().out)
    (report,) = history(*subject)
    assert result["outcome"] == "incompatible" and result["attempt"] == report.attempt
    assert result["reasons"] == list(report.reasons)
    requirements = package(
        Config(instance=instance, revision="v1", ready=True)
    ).manifest.requirements
    differences = compare(profile, requirements, facts)
    count = len(cpus) * len(flags)
    assert len(differences.mismatches) == count
    visible = len(report.reasons) - len(differences.missing) - 1
    assert report.reasons == (
        *differences.missing,
        *differences.mismatches[:visible],
        f"{count - visible} missing processor flags omitted",
    )
