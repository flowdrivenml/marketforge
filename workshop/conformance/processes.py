"""Bound the lifetime of a local tool and the subprocesses it launches."""

import os
import signal
import subprocess
from collections.abc import Mapping, Sequence
from pathlib import Path

from workshop.conformance.sources import LoadedSource

SOURCE = LoadedSource(__file__)
_owner: int | None = None


def own_session() -> None:
    """Keep nested tools in a disposable session leader’s process group.

    Call only at child startup. A nested deadline terminates the whole session
    leader's group, including the calling driver, so no linker can outlive it.
    """
    global _owner
    if os.getsid(0) != os.getpid():
        raise ValueError("Expected a private session leader.")
    _owner = os.getpid()


def run(
    command: Sequence[str | Path],
    *,
    timeout: float,
    env: Mapping[str, str] | None = None,
    cwd: Path | None = None,
    input: str | None = None,
    check: bool = False,
) -> subprocess.CompletedProcess[str]:
    """Capture a text command, terminating its private process group on timeout."""
    nested = _owner == os.getpid()
    with subprocess.Popen(
        command,
        stdin=subprocess.PIPE if input is not None else None,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env=env,
        cwd=cwd,
        start_new_session=not nested,
    ) as process:
        try:
            stdout, stderr = process.communicate(input, timeout=timeout)
        except BaseException:
            # The driver may still have a generated peer, compiler or linker.
            # Signal before reaping the leader so its PID cannot be reused.
            if nested:
                os.killpg(os.getpid(), signal.SIGKILL)
            if process.returncode is None:
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            raise
        result = subprocess.CompletedProcess(command, process.returncode, stdout, stderr)
        if check:
            result.check_returncode()
        return result


def output(*args: str) -> str:
    """Capture Builder discovery output with its existing five-minute limit."""
    return run(args, timeout=300, check=True).stdout.strip()
