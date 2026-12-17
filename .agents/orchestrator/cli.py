"""Local command boundary. Preview and status never acquire ownership or launch agents."""

import argparse
import json
import os
import re
import secrets
import subprocess
import sys
import tomllib
from pathlib import Path

from pydantic import ValidationError

from .coordinator import Coordinator, blockers
from .manifest import digest, freeze
from .models import Config, Manifest, State
from .process import Stop
from .repository import clean, git, ownership, revision


def arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="mf-dev", description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("run", "audit", "resume", "status"):
        cmd = sub.add_parser(name)
        if name in {"resume", "status"}:
            cmd.add_argument("run_id")
        if name != "status":
            cmd.add_argument("--config", type=Path, help="trusted local TOML role and check policy")
        if name in {"run", "audit"}:
            cmd.add_argument(
                "--dry-run", action="store_true", help="inspect frozen dispatch without running"
            )
        if name == "audit":
            cmd.add_argument("--task", required=True)
            cmd.add_argument("--base", required=True, help="original implementation baseline")
            cmd.add_argument("--candidate", default="HEAD")
        if name == "run":
            group = cmd.add_mutually_exclusive_group(required=True)
            group.add_argument("--task")
            group.add_argument("--batch", type=int)
            group.add_argument("--from", type=int, dest="start")
            group.add_argument("--milestone")
            group.add_argument("--roadmap", action="store_true")
            cmd.add_argument("--until", type=int)
            cmd.add_argument(
                "--plan",
                action="store_true",
                help="authorize missing specifications and independent plan review",
            )
            cmd.add_argument("--pause-every", type=int)
    args = parser.parse_args()
    if args.command == "run":
        if (args.start is None) != (args.until is None):
            parser.error("--from and --until are paired")
        if args.pause_every is not None and (not args.roadmap or args.pause_every < 1):
            parser.error("--pause-every requires --roadmap and a positive interval")
    return args


def project(root: Path, args: argparse.Namespace, config: Config, head: str) -> Manifest:
    if args.command == "audit":
        base = revision(root, args.base)
        git(root, "merge-base", "--is-ancestor", base, head)
        return freeze(root, head, config, task=args.task, audit_base=base)
    for commit in config.accepted.values():
        git(root, "merge-base", "--is-ancestor", commit, head)
    return freeze(
        root,
        head,
        config,
        task=args.task,
        batch=args.batch,
        start=args.start,
        until=args.until,
        milestone=args.milestone,
        pause_every=args.pause_every,
        plan=args.plan,
        roadmap_scope=args.roadmap,
    )


def load(record: Path) -> State:
    if not re.fullmatch(r"[a-f0-9]{16}\.json", record.name):
        raise Stop("invalid run ID")
    state = State.model_validate_json(record.read_bytes())
    if record.stem != state.run:
        raise Stop("invalid checkpoint")
    return state


def summary(state: State) -> int:
    info = state.model_dump(exclude={"manifest", "work"})
    info.update(
        scope=state.manifest.scope,
        remaining=blockers(state) if not state.manifest.audit_base else {},
    )
    print(json.dumps(info, indent=2))
    if state.status == "complete" and state.manifest.audit_base:
        return 0 if state.review and state.review.verdict == "ACCEPTABLE" else 1
    return 0 if state.status == "complete" else 1


def cleanup(root: Path, state: State) -> None:
    """Keep ambiguous caches and worktrees. Remove only fully preserved checkouts."""
    tree = Path(state.workspace)
    if state.cleaned or state.status not in {"complete", "blocked"}:
        return
    if tree != Path.home() / ".local/state/mf-dev" / state.run / "tree":
        return
    branch = "mf-dev/" + state.run
    try:
        clean(tree, state.head, branch)
        git(root, "merge-base", "--is-ancestor", state.head, "HEAD")
        # Worktree removal can discard ignored data. Only coordinator attachments
        # have a verified archived copy and may be disposed of automatically.
        ignored = git(
            tree, "ls-files", "--others", "--ignored", "--exclude-standard", "--directory"
        )
        known = {
            str(Path(t.source).with_name(name))
            for t in state.manifest.tasks
            for name in ("CHANGES.diff", "REVISION.diff")
        }
        if set(ignored.splitlines()) - known:
            return
        git(root, "worktree", "remove", str(tree))
        git(root, "branch", "-d", branch)
        tree.parent.rmdir()
        state.cleaned = True
    except (OSError, Stop):
        state.events.append("check retained worktree and branch manually")


def command(root: Path, args: argparse.Namespace) -> int:
    if any(os.getenv(k) for k in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR")):
        raise Stop("unset Git checkout overrides")
    storage = Path(git(root, "rev-parse", "--path-format=absolute", "--git-common-dir")) / "mf-dev"
    run = getattr(args, "run_id", None) or secrets.token_hex(8)
    if not re.fullmatch("[a-f0-9]{16}", run):
        raise Stop("invalid run ID")
    record = storage / (run + ".json")
    if args.command == "status":
        return summary(load(record))
    config = (
        Config.model_validate(tomllib.loads(args.config.read_text())) if args.config else Config()
    )
    fingerprint = digest(config.model_dump_json().encode())
    audit = args.command == "audit"
    head = revision(root, args.candidate if audit else "HEAD")
    if getattr(args, "dry_run", False):
        if revision(root) != head:
            raise Stop("preview from the candidate checkout")
        manifest = project(root, args, config, head)
        preview = State(
            run=run, manifest=manifest, config_hash=fingerprint, workspace="", head=head
        )
        print(
            json.dumps(
                dict(
                    manifest=manifest.model_dump(),
                    preview_has_local_edits=bool(
                        git(root, "status", "--porcelain", "--", "AGENTS.md", ".agents")
                    ),
                    remaining={} if audit else blockers(preview),
                    routes=config.model_dump()["roles"],
                    parallelism="sequential",
                ),
                indent=2,
            )
        )
        return 0
    with ownership(storage) as lock:
        for saved in storage.glob("*.json"):
            if saved != record:
                other = load(saved)
                if other.pid is not None:
                    try:
                        os.killpg(other.pid, 0)
                    except ProcessLookupError:
                        continue
                    raise Stop("another run still has outstanding processes")
        if args.command == "resume":
            state = load(record)
            if state.config_hash != fingerprint:
                raise Stop("supply the original frozen config")
        else:
            if not audit and git(root, "branch", "--show-current") != "main":
                raise Stop("launch from the main checkout")
            container = Path.home() / ".local/state/mf-dev" / run
            container.mkdir(mode=0o700, parents=True, exist_ok=False)
            workspace = container / "tree"
            branch = "mf-dev/" + run
            git(root, "worktree", "add", "-b", branch, str(workspace), head)
            try:
                manifest = project(workspace, args, config, head)
                state = State(
                    run=run,
                    manifest=manifest,
                    config_hash=fingerprint,
                    workspace=str(workspace),
                    head=head,
                )
                required = {"reviewer"}
                if not audit:
                    required.add("worker")
                    if config.retries:
                        required.add("correction")
                    if any(t.planning and not t.blockers for t in manifest.tasks):
                        required.add("planner")
                missing = required - config.roles.keys()
                if missing and (audit or any(not reasons for reasons in blockers(state).values())):
                    raise Stop("missing role definitions: " + ", ".join(sorted(missing)))
                if audit:
                    if manifest.tasks[0].planning:
                        raise Stop("no assignment to audit")
                    state.task = args.task
                    state.candidate = head
                    state.baseline = manifest.audit_base
                    state.phase = "reviewer"
            except Exception:
                git(root, "worktree", "remove", str(workspace))
                git(root, "branch", "-d", branch)
                container.rmdir()
                raise
            print(f"run {run}", file=sys.stderr, flush=True)
        coordinator = Coordinator(root, record, state, config, lock)
        coordinator.run()
        cleanup(root, state)
        coordinator.save()
        return summary(state)


def main() -> int:
    try:
        return command(Path(__file__).resolve().parents[2], arguments())
    except (ValidationError, tomllib.TOMLDecodeError):
        print(
            "invalid policy, manifest or checkpoint: check field names, types and subscription confirmations",
            file=sys.stderr,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        print(type(exc).__name__, file=sys.stderr)
    except (ValueError, Stop) as exc:
        print(str(exc), file=sys.stderr)
    return 2
