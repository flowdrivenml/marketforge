"""Git boundaries, durable run records and task-local attachments."""

import fcntl
import hashlib
import os
import shutil
import subprocess
import tempfile
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path

from .models import State, Task
from .process import Stop


def git(root: Path, *args: str) -> str:
    try:
        return (
            subprocess.run(
                ["git", *args],
                cwd=root,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
                stdin=subprocess.DEVNULL,
                timeout=60,
                check=True,
                env={**os.environ, "GIT_TERMINAL_PROMPT": "0"},
            )
            .stdout.decode()
            .rstrip("\n")
        )
    except subprocess.SubprocessError:
        raise Stop(f"git {args[0]} failed: inspect checkout and history") from None


def revision(root: Path, name: str = "HEAD") -> str:
    return git(root, "rev-parse", "--verify", "--end-of-options", name + "^{commit}")


def clean(root: Path, expected: str, branch: str | None = None) -> None:
    if revision(root) != expected or (branch and git(root, "branch", "--show-current") != branch):
        raise Stop(f"unexpected revision or branch in {root}")
    status = git(root, "status", "--porcelain", "--no-renames", "-z", "-uall")
    for entry in status.split("\0"):
        if not entry:
            continue
        if (
            entry.startswith("?? ")
            and Path(entry[3:]).match(".agents/tasks/*/*.diff")
            and Path(entry[3:]).name in {"CHANGES.diff", "REVISION.diff"}
        ):
            continue
        raise Stop(f"partial edits in {root}: reconcile manually")


def atomic(path: Path, data: bytes) -> None:
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as stream:
        tmp = Path(stream.name)
        try:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
            tmp.replace(path)
            fd = os.open(path.parent, os.O_DIRECTORY)
            try:
                os.fsync(fd)
            finally:
                os.close(fd)
        finally:
            tmp.unlink(missing_ok=True)


@contextmanager
def ownership(storage: Path) -> Generator[int, None, None]:
    storage.mkdir(mode=0o700, parents=True, exist_ok=True)
    with (storage / "owner").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise Stop("another coordinator or child still owns this repository") from None
        yield lock.fileno()


def allowed(task: Task, planning: bool, path: str) -> bool:
    if planning:
        return path == task.source
    return any(Path(path).is_relative_to(prefix) for prefix in task.policy.paths)


def candidate(root: Path, state: State, task: Task) -> str:
    """Accept worker commits, or mediate a sandboxed worker's Git write."""
    if git(root, "branch", "--show-current") != "mf-dev/" + state.run:
        raise Stop("worker changed branch")
    head = revision(root)
    git(root, "merge-base", "--is-ancestor", state.head, head)
    if git(root, "rev-list", "--merges", state.head + ".." + head):
        raise Stop("unexpected merge in worker history")
    paths = set(
        git(
            root, "log", "--format=", "--name-only", "--no-renames", "-z", state.head + ".." + head
        ).split("\0")
    )
    dirty = git(root, "status", "--porcelain=v1", "-z", "--no-renames", "-uall")
    pending = [line[3:] for line in dirty.split("\0") if line]
    paths.update(pending)
    paths.discard("")
    if not paths or any(
        not allowed(task, state.planning, p) or (root / p).is_symlink() for p in paths
    ):
        raise Stop("empty or out-of-scope worker change")
    if pending:
        git(root, "--literal-pathspecs", "add", "-A", "--", *pending)
        git(root, "commit", "-m", f"chore({task.id}): record sandboxed worker candidate")
        head = revision(root)
        committed = git(root, "diff", "--name-only", "--no-renames", "-z", state.head, head).split(
            "\0"
        )
        if any(p and not allowed(task, state.planning, p) for p in committed):
            raise Stop("unexpected files in mediated commit")
    clean(root, head, "mf-dev/" + state.run)
    return head


def destinations(root: Path, folder: Path) -> None:
    if folder.resolve() != folder or not folder.is_relative_to(root / ".agents/tasks"):
        raise Stop("unsafe attachment directory")
    for name in ("CHANGES.diff", "REVISION.diff"):
        path = folder / name
        if (
            path.is_symlink()
            or (path.exists() and not path.is_file())
            or git(root, "ls-files", "--", str(path.relative_to(root)))
        ):
            raise Stop("unsafe attachment destination")


def attachment(
    root: Path,
    folder: Path,
    name: str,
    base: str,
    head: str,
    *,
    fallback_base: str | None = None,
) -> None:
    path = folder / name
    destinations(root, folder)
    with tempfile.NamedTemporaryFile(dir=folder, delete=False) as output:
        tmp = Path(output.name)
        try:
            result = subprocess.run(
                [
                    "git",
                    "diff",
                    "--no-color",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--find-renames",
                    "--full-index",
                    "--unified=5",
                    base,
                    head,
                    "--",
                    ".",
                    f":(exclude){folder.relative_to(root)}/REVIEW.md",
                    f":(exclude){folder.relative_to(root)}/RESULT.md",
                ],
                cwd=root,
                stdout=output,
                stderr=subprocess.DEVNULL,
                timeout=60,
            )
            # Two accepted assignments may cancel each other. Keep the final
            # assignment's reviewed diff in that case. Never mask a Git failure.
            if not result.returncode and not output.tell() and fallback_base not in (None, base):
                attachment(root, folder, name, fallback_base, head)
                return
            if result.returncode or not output.tell():
                raise Stop("empty or failed cumulative comparison")
            tmp.replace(path)
        finally:
            tmp.unlink(missing_ok=True)


def report(root: Path, state: State, task: Task) -> str:
    assert state.review and state.work
    folder = root / Path(task.source).parent
    review = state.review
    context = f"\n## {task.id} {'plan' if state.planning else 'implementation'} at `{state.candidate}`\n\n"
    text = context + f"**{review.verdict}**\n\n{review.evidence}\n\n"
    for finding in review.findings:
        text += f"- {finding.id} ({finding.kind}) {finding.defect} — {finding.evidence}\n"
    text += "\nLimitations — " + ("; ".join(review.limitations) or "none reported") + "\n"
    result = (
        context
        + f"Original baseline `{state.baseline}`. Previous candidate `{state.previous}`.\n\n"
    )
    result += state.work.evidence + "\n\n" + "\n".join(f"- {check}" for check in state.checks)
    result += "\n\nLimitations — " + ("; ".join(state.work.limitations) or "none reported") + "\n"
    result += f"\nIndependent review — {review.verdict}. See local mf-dev status {state.run} for integration.\n"
    result += (
        "\nSkills — " + ", ".join(task.skills) + "\n\nDesign — " + ", ".join(task.design) + "\n"
    )
    result += "\nAttachments — CHANGES.diff" + (", REVISION.diff" if state.previous else "") + "\n"
    files = [folder / "RESULT.md", folder / "REVIEW.md"]
    for path, entry in zip(files, [result, text], strict=True):
        if path.is_symlink() or folder.resolve() != folder:
            raise Stop("unsafe report path")
        previous = path.read_text() if path.exists() else f"# {path.stem.title()}\n"
        atomic(path, (previous + entry).encode())
    git(root, "add", "--", *map(str, files))
    git(
        root,
        "commit",
        "--only",
        "-m",
        f"docs({task.id}): record candidate and independent verdict",
        "--",
        *map(str, files),
    )
    head = revision(root)
    check_reports(root, state.candidate, head, task)
    if revision(root, "HEAD^") != state.head:
        raise Stop("unexpected report parent")
    return head


def check_reports(root: Path, candidate: str | None, head: str, task: Task) -> None:
    if candidate is None:
        raise Stop("missing candidate")
    folder = Path(task.source).parent
    permitted = {str(folder / name) for name in ("RESULT.md", "REVIEW.md")}
    if (
        set(git(root, "diff", "--name-only", "--no-renames", candidate, head).splitlines())
        - permitted
    ):
        raise Stop("reviewed inputs changed after audit")


def preserve(path: Path, archive: Path) -> None:
    if path.is_symlink():
        raise Stop("unsafe attachment")
    if path.exists():
        with path.open("rb") as stream:
            checksum = hashlib.file_digest(stream, "sha256").hexdigest()
        archive.mkdir(mode=0o700, parents=True, exist_ok=True)
        copy = archive / (checksum + "-" + path.name)
        shutil.copyfile(path, copy)
        with copy.open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != checksum:
                raise Stop("attachment archive mismatch")
