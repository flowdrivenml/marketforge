"""Offline release lifecycle across CLI, notify child and durable activation records."""

import argparse
import fcntl
import json
import os
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.cli.commands import deploy
from forge.deployment import Facts
from forge.deployment.local import FixtureService, create_fixture, run
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths
from forge.startup.context import build_context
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
    parser = argparse.ArgumentParser()
    parser.set_defaults(as_json=True)
    deploy.configure(parser)
    context = build_context(project_root=subject[0].root)
    args = ["demo", "live", "--fixture", str(subject[-1])]
    with pytest.raises(SystemExit):
        parser.parse_args([*args, "--plan", "--rollback", "release"])
    with pytest.raises(MarketForgeError, match="Remote deployment"):
        deploy.execute(parser.parse_args(args[:2]), context)
    for mode in ("--plan", "", "--status"):
        ns = parser.parse_args(args + ([mode] if mode else []))
        assert deploy.execute(ns, context) == 0
        data = json.loads(capsys.readouterr().out)
        assert data["mode"] == "fixture" and data["ready"] == (mode != "--plan")
    create_fixture(*subject, ready=False)
    assert deploy.execute(parser.parse_args(args), context) == 1
    assert json.loads(capsys.readouterr().out)["rollback"] == "restored"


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
    with patch.object(FixtureService, "running", side_effect=[None, release, None]):
        result = run(*subject)
        assert not result.ready and not result.ok and result.outcome == "readiness-lost"
