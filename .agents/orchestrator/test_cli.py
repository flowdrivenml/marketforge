"""End-to-end tests use disposable repositories and fake provider binaries only."""

import json
import os
import shutil
import subprocess
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

from .process import Stop
from .repository import attachment, git, ownership, revision

ROOT = Path(__file__).resolve().parents[2]
FAKE = """#!/usr/bin/env python3
import sys,json,subprocess
from pathlib import Path
base=Path(__file__).parent
mode=(base/"mode").read_text()
if sys.argv[1]=="login":
    print("Logged in using ChatGPT" if mode!="key" else "Logged in using API key")
    sys.exit()
if sys.argv[1]=="auth":
    print(json.dumps(dict(loggedIn=True,authMethod="claude.ai",apiProvider="firstParty",subscriptionType="max")))
    sys.exit()
task=json.loads(sys.stdin.readline())
role=task["role"]
claude=sys.argv[1]=="-p"
if claude:
    assert "--json-schema" in sys.argv and "Bash" not in sys.argv[sys.argv.index("--tools")+1]
else:
    assert "--output-schema" in sys.argv and "--ephemeral" in sys.argv
with (base/"calls").open("a") as out:
    print(role,sys.argv[1],task["id"],file=out)
if mode=="quota" and not claude:
    print(json.dumps(dict(type="error",message="usage_limit_reached")))
    sys.exit(1)
if mode=="interrupt":
    import os,signal
    os.kill(os.getppid(),signal.SIGINT)
    signal.pause()
if mode=="throttle":
    print(json.dumps(dict(type="error",message="rate_limit_error")))
    sys.exit(1)
if mode=="bad":
    print("broken")
    sys.exit()
if role=="reviewer":
    assert ("Read,Glob,Grep" in sys.argv if claude else "read-only" in sys.argv)
    assert (Path(task["source"]).parent/"CHANGES.diff").is_file()
    fix=mode=="repeat" or mode=="correct" and Path("code").read_text()=="worker"
    result=dict(verdict="CORRECTIONS REQUIRED" if fix else "INCONCLUSIVE" if mode=="gap" else "ACCEPTABLE",
        commit="0"*40 if mode=="stale" else task["candidate"],evidence="inspected source",checks_passed=mode!="failed",
        findings=[dict(id="D1",defect="wrong value",evidence="line 1",kind="confirmed in scope")] if fix else [],limitations=[])
else:
    if role=="planner":
        path=Path(task["source"])
        plan="# "+task["id"]+" — specification\\n## Dependencies\\nNone\\n## Acceptance criteria\\nTest."
        if mode=="expand":
            plan=plan.replace("None","B01")
    else:
        if role=="correction":
            assert task["required_corrections"][0]["id"]=="D1"
        path=Path("other" if mode=="outside" else "code")
        path.write_text(role if task["id"]=="A01" else task["id"])
    if mode=="partial":
        print(json.dumps(dict(type="error",message="usage_limit_reached")))
        sys.exit(1)
    if mode!="sandbox" and role!="planner":
        subprocess.run(["git","add",str(path)],check=True)
        subprocess.run(["git","commit","-qm",role],check=True)
    result=dict(status="verified",evidence="verified tests",limitations=[])
if role=="planner": result["specification"]=plan
if claude:
    print(json.dumps(dict(type="result",subtype="success",is_error=False,structured_output=result)))
else:
    print(json.dumps(dict(type="item.completed",item=dict(type="agent_message",text=json.dumps(result)))))
    print('{"type":"turn.completed"}')
"""
POLICY = """
timeout=8
overages_disabled=true
subscriptions=[{provider="codex",model="fake",effort="high"},{provider="claude",model="fake"}]
[roles]
worker=[{provider="codex",model="fake",effort="high"},{provider="claude",model="fake"}]
reviewer=[{provider="claude",model="fake"}]
planner=[{provider="codex",model="fake",effort="high"}]
correction=[{provider="codex",model="fake",effort="high"}]
[milestones]
M01=["A01","B01"]
"""
type Run = Callable[..., dict[str, Any]]


@pytest.fixture
def repo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    repo = tmp_path / "repo"
    repo.mkdir()
    monkeypatch.setenv("TMPDIR", str(tmp_path))
    monkeypatch.setenv("HOME", str(tmp_path))
    monkeypatch.setenv("PATH", str(tmp_path) + ":" + os.environ["PATH"])
    for key in list(os.environ):
        if key.startswith(("OPENAI_", "ANTHROPIC_", "CLAUDE_", "CODEX_", "GIT_")):
            monkeypatch.delenv(key)
    for name in ("codex", "claude"):
        path = tmp_path / name
        path.write_text(FAKE)
        path.chmod(0o700)
    (tmp_path / ".codex").mkdir()
    (tmp_path / ".codex/models_cache.json").write_text(
        '{"models":[{"slug":"fake","visibility":"list","supported_reasoning_levels":[{"effort":"high"}]}]}'
    )
    (tmp_path / "mode").write_text("ok")
    (tmp_path / "calls").touch()
    git(repo, "init", "-b", "main")
    git(repo, "config", "user.name", "fixture")
    git(repo, "config", "user.email", "fixture@example.invalid")
    git(repo, "config", "commit.gpgsign", "false")
    shutil.copy(ROOT / "mf-dev", repo)
    agents = repo / ".agents"
    shutil.copytree(
        ROOT / ".agents/orchestrator",
        agents / "orchestrator",
        ignore=shutil.ignore_patterns("test*", "__pycache__"),
    )
    for source in (
        "AGENTS.md",
        ".agents/tasks/.gitignore",
        ".agents/skills/tasks/references/architecture.md",
        *(f".agents/standards/{name}.md" for name in ("testing", "coding", "git")),
        *(
            f".agents/skills/{name}/SKILL.md"
            for name in ("tasks", "testing", "documentation", "git")
        ),
    ):
        path = repo / source
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / source, path)
    (agents / "design").mkdir()
    (agents / "design" / "example.md").write_text("## 1. Contract")
    tasks = agents / "tasks"
    (tasks / "ROADMAP.md").write_text(
        "| A01 | First | None |\n| B01 | Next | A01 |\n| M01 | Outcome |\n"
    )
    policy = POLICY
    for i, task in enumerate(("A01", "B01"), 1):
        folder = tasks / f"0{i}-example"
        folder.mkdir()
        (folder / "README.md").write_text(f"# Batch {i}\n[{task}](01-task.md)\n")
        (folder / "01-task.md").write_text(
            f"# {task} — Test\n[Design](../../design/example.md) §§1\n## Acceptance\nWorks."
        )
        policy += f'\n[tasks.{task}]\npaths=["code"]\nchecks=[["test","-s","code"]]\n'
    (tmp_path / "config").write_text(policy)
    git(repo, "add", ".")
    git(repo, "commit", "-m", "fixture")
    return repo


@pytest.fixture
def run(repo: Path) -> Run:
    def call(*args: str, code: int = 0) -> dict[str, Any]:
        argv = [str(repo / "mf-dev"), *args]
        if args[0] != "status":
            argv += ["--config", str(repo.parent / "config")]
        result = subprocess.run(argv, cwd=repo, capture_output=True, text=True, timeout=20)
        assert result.returncode == code, (result.stdout, result.stderr)
        return json.loads(result.stdout) if result.stdout else {}

    return call


def test_correction_then_acceptance(repo: Path, run: Run) -> None:
    (repo.parent / "mode").write_text("correct")
    result = run("run", "--task", "A01")
    assert result["status"] == "complete" and result["retries"] == 1
    assert (repo / "code").read_text() == "correction"
    assert result["review"]["commit"] == result["candidate"] != revision(repo)
    directory = repo / ".agents/tasks/01-example"
    assert "CORRECTIONS REQUIRED" in (directory / "REVIEW.md").read_text()
    assert "ACCEPTABLE" in (directory / "REVIEW.md").read_text()
    assert "-worker" in (directory / "REVISION.diff").read_text()
    assert "+correction" in (directory / "CHANGES.diff").read_text()
    assert "REVIEW.md" not in (directory / "CHANGES.diff").read_text()
    assert not git(repo, "status", "--short")
    assert list(result["done"]) == ["A01"]


@pytest.mark.parametrize(
    ("mode", "reason"),
    [
        ("stale", "stale review"),
        ("failed", "inconsistent verdict"),
        ("gap", "review needs"),
        ("bad", "malformed"),
        ("outside", "out-of-scope"),
        ("key", "authentication"),
        ("partial", "partial edits"),
    ],
)
def test_failure_never_integrates(repo: Path, run: Run, mode: str, reason: str) -> None:
    base = revision(repo)
    (repo.parent / "mode").write_text(mode)
    result = run("run", "--task", "A01", code=1)
    assert result["status"] == "paused" and reason in result["next_action"]
    if mode == "partial":
        run("resume", result["run"], code=1)
        assert (repo.parent / "calls").read_text().splitlines() == ["worker exec A01"]
    assert revision(repo) == base


def test_repeated_finding(repo: Path, run: Run) -> None:
    (repo.parent / "mode").write_text("repeat")
    assert run("run", "--task", "A01", code=1)["status"] == "exhausted"
    assert not (repo / "code").exists()


@pytest.mark.parametrize("mode", ["quota", "sandbox"])
def test_worker_routes(repo: Path, run: Run, mode: str) -> None:
    (repo.parent / "mode").write_text(mode)
    result = run("run", "--batch", "1")
    assert result["status"] == "complete"
    calls = (repo.parent / "calls").read_text()
    assert ("worker -p" in calls) == (mode == "quota")
    assert calls.endswith("reviewer -p A01\n")


def test_missing_reviewer_resume(repo: Path, run: Run) -> None:
    (repo.parent / "claude").write_text("#!/bin/sh\nexit 1\n")
    # Keep PATH isolated from any real Claude binary.
    result = run("run", "--task", "A01", code=1)
    assert result["phase"] == "reviewer" and result["status"] == "paused"
    (repo.parent / "claude").write_text(FAKE)
    assert run("resume", result["run"])["status"] == "complete"
    assert (repo.parent / "calls").read_text().count("worker") == 1


def test_scope_and_lock(repo: Path, run: Run) -> None:
    for args in [("--from", "1", "--until", "2"), ("--milestone", "M01"), ("--roadmap",)]:
        view = run("run", *args, "--dry-run")
        assert [x["id"] for x in view["manifest"]["tasks"]] == ["A01", "B01"]
    assert not (repo / ".git/mf-dev").exists()
    assert run("run", "--task", "B01", code=1)["remaining"] == {"B01": ["requires A01"]}
    with ownership(repo / ".git/mf-dev"):
        run("run", "--task", "A01", code=2)
    assert not (repo.parent / "calls").read_text()


def test_pause_and_continue(repo: Path, run: Run) -> None:
    result = run("run", "--roadmap", "--pause-every", "1", code=1)
    assert run("status", result["run"], code=1)["batches"] == [1]
    assert (repo / "code").read_text() == "worker"
    assert run("resume", result["run"])["batches"] == [1, 2]
    assert (repo / "code").read_text() == "B01"


@pytest.mark.parametrize("expand", [True, False])
def test_planning(repo: Path, run: Run, expand: bool) -> None:
    with (repo / ".agents/tasks/ROADMAP.md").open("a") as stream:
        stream.write("| C01 | New | None |\n")
    git(repo, "commit", "-am", "propose")
    with (repo.parent / "config").open("a") as stream:
        stream.write(
            '[tasks.C01]\nplan_batch=3\npaths=["code"]\ndesign=[".agents/design/example.md §1"]\nchecks=[["test","-s","code"]]\n'
        )
    assert run("run", "--task", "C01", code=1)["status"] == "blocked"
    if expand:
        (repo.parent / "mode").write_text("expand")
        assert "dependencies" in run("run", "--task", "C01", "--plan", code=1)["next_action"]
        assert (repo.parent / "calls").read_text().splitlines() == ["planner exec C01"]
        return
    assert run("run", "--task", "C01", "--plan")["status"] == "complete"
    assert (repo.parent / "calls").read_text().splitlines() == [
        "planner exec C01",
        "reviewer -p C01",
        "worker exec C01",
        "reviewer -p C01",
    ]


def test_audit(repo: Path, run: Run) -> None:
    git(repo, "rm", ".agents/tasks/.gitignore")
    git(repo, "commit", "-m", "old checkout")
    base = revision(repo)
    (repo / "code").write_text("existing")
    git(repo, "add", "code")
    git(repo, "commit", "-m", "existing candidate")
    candidate = revision(repo)
    assert run("audit", "--task", "A01", "--base", base)["review"]["commit"] == candidate
    assert revision(repo) == candidate and not git(repo, "status", "--short")
    assert not (repo / ".agents/tasks/01-example/REVIEW.md").exists()


def test_interrupted_worker_and_outstanding_owner(repo: Path, run: Run) -> None:
    (repo.parent / "mode").write_text("interrupt")
    paused = run("run", "--task", "A01", code=1)
    assert paused["next_action"] == "KeyboardInterrupt"
    record = repo / ".git/mf-dev" / (paused["run"] + ".json")
    state = json.loads(record.read_text())
    state["pid"] = os.getpgrp()
    record.write_text(json.dumps(state))
    (repo.parent / "mode").write_text("ok")
    assert "outstanding" in run("resume", paused["run"], code=1)["next_action"]
    state["pid"] = None
    record.write_text(json.dumps(state))
    assert run("resume", paused["run"])["status"] == "complete"


def test_reject_invalid_selectors(repo: Path, run: Run) -> None:
    for args in [
        ("--task", ""),
        ("--milestone", ""),
        ("--from", "2", "--until", "1"),
        ("--task", "B01", "--pause-every", "1"),
        ("--from", "1"),
        ("--milestone", "M99"),
    ]:
        run("run", *args, code=2)
    assert not (repo.parent / "calls").read_text()


@pytest.mark.parametrize(
    "key", ["ANTHROPIC_API_KEY", "OPENAI_API_KEY", "CODEX_API_KEY", "CLAUDE_CODE_USE_BEDROCK"]
)
def test_paid_override_refused(
    repo: Path, run: Run, key: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv(key, "private-fixture")
    result = run("run", "--task", "A01", code=1)
    assert "billing" in result["next_action"]
    assert not (repo.parent / "calls").read_text()
    assert "private-fixture" not in (repo / ".git/mf-dev" / (result["run"] + ".json")).read_text()


def test_no_fallback_on_rate_limit(repo: Path, run: Run) -> None:
    (repo.parent / "mode").write_text("throttle")
    assert run("run", "--task", "A01", code=1)["next_action"] == "provider failed"
    assert (repo.parent / "calls").read_text().splitlines() == ["worker exec A01"]


def test_preflight_capability(repo: Path, run: Run) -> None:
    (repo.parent / ".codex/models_cache.json").write_text('{"models":[]}')
    assert "unavailable Codex" in run("run", "--task", "A01", code=1)["next_action"]
    assert not (repo.parent / "calls").read_text()


def test_failed_check_blocks_review(repo: Path, run: Run) -> None:
    config = repo.parent / "config"
    config.write_text(config.read_text().replace('"-s"', '"-d"'))
    result = run("run", "--task", "A01", code=1)
    assert result["phase"] == "check" and "exit 1" in result["checks"][0]
    assert (repo.parent / "calls").read_text().splitlines() == ["worker exec A01"]


def test_preserve_main_and_frozen_scope(repo: Path, run: Run) -> None:
    other = repo / "unrelated"
    other.write_text("pending")
    git(repo, "add", "unrelated")
    paused = run("run", "--task", "A01", code=1)
    assert paused["phase"] == "integrate"
    assert git(repo, "diff", "--cached", "--name-only") == "unrelated"
    git(repo, "commit", "-m", "independent")
    assert "unexpected revision" in run("resume", paused["run"], code=1)["next_action"]
    assert other.read_text() == "pending" and not (repo / "code").exists()


def test_report_drift_never_accepted(repo: Path, run: Run) -> None:
    hook = repo / ".git/hooks/post-commit"
    hook.write_text("""#!/bin/sh
if git log -1 --pretty=%s | grep -q '^docs'; then
    echo injected >code
    git commit -qam 'drift'
fi
""")
    hook.chmod(0o700)
    assert "changed after audit" in run("run", "--task", "A01", code=1)["next_action"]
    assert not (repo / "code").exists()


def test_tracked_attachment_preserved(repo: Path, run: Run) -> None:
    old = repo / ".agents/tasks/01-example/REVISION.diff"
    old.write_text("original")
    git(repo, "add", "-f", str(old))
    git(repo, "commit", "-m", "old evidence")
    base = revision(repo)
    assert "unsafe attachment" in run("run", "--task", "A01", code=1)["next_action"]
    assert old.read_text() == "original" and revision(repo) == base
    assert not (repo.parent / "calls").read_text()


def test_no_worker_without_reviewer_policy(repo: Path, run: Run) -> None:
    config = repo.parent / "config"
    config.write_text(
        "\n".join(
            line for line in config.read_text().splitlines() if not line.startswith("reviewer=")
        )
    )
    run("run", "--task", "A01", code=2)
    assert not (repo.parent / "calls").read_text()


def test_comparison_fallback_keeps_errors_and_prior_evidence(repo: Path) -> None:
    base = revision(repo)
    folder = repo / ".agents/tasks/01-example"
    target = folder / "CHANGES.diff"
    target.write_text("previous")
    (repo / "code").write_text("new")
    git(repo, "add", "code")
    git(repo, "commit", "-m", "candidate")
    head = revision(repo)
    with pytest.raises(Stop, match="empty or failed"):
        attachment(repo, folder, target.name, "missing-revision", head, fallback_base=base)
    with pytest.raises(Stop, match="empty or failed"):
        attachment(repo, folder, target.name, head, head)
    assert target.read_text() == "previous"


def test_ignored_main_file_survives_fast_forward(repo: Path, run: Run) -> None:
    base = revision(repo)
    local = repo / "code"
    (repo / ".git/info/exclude").write_text("/code\n")
    local.write_text("local-only")
    # The reviewed candidate starts tracking a previously ignored file.
    worker = repo.parent / "codex"
    worker.write_text(FAKE.replace('"add",str(path)', '"add","-f",str(path)'))
    result = run("run", "--task", "A01", code=1)
    assert result["phase"] == "integrate" and result["status"] == "paused"
    assert revision(repo) == base and local.read_text() == "local-only"
    local.rename(repo.parent / "preserved")
    assert run("resume", result["run"])["status"] == "complete"
    assert local.read_text() == "worker"
    assert (repo.parent / "preserved").read_text() == "local-only"


@pytest.mark.parametrize("cancel", [False, True])
def test_batch_cumulative_and_cleanup(repo: Path, run: Run, cancel: bool) -> None:
    tasks = repo / ".agents/tasks"
    git(repo, "mv", str(tasks / "02-example/01-task.md"), str(tasks / "01-example/02-task.md"))
    git(repo, "rm", str(tasks / "02-example/README.md"))
    with (tasks / "01-example/README.md").open("a") as stream:
        stream.write("[B01](02-task.md)\n")
    if cancel:
        # A01 replaces this with "worker", B01 restores the original value.
        (repo / "code").write_text("B01")
        git(repo, "add", "code")
    git(repo, "commit", "-am", "combine")
    result = run("run", "--batch", "1")
    assert result["cleaned"] and not Path(result["workspace"]).exists()
    assert list(result["done"]) == ["A01", "B01"]
    diff = (tasks / "01-example/CHANGES.diff").read_text()
    assert "+B01" in diff and ("-worker" in diff) == cancel
    assert not git(repo, "status", "--short")
