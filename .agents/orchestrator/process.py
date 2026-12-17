"""One bounded process group per check or provider call."""

import os
import selectors
import signal
import subprocess
import tempfile
import time
from collections.abc import Callable
from contextlib import suppress
from pathlib import Path


class Stop(Exception):
    """A safe, public checkpoint reason. Never include subprocess output."""


def execute(
    argv: list[str],
    cwd: Path,
    env: dict[str, str],
    timeout: int,
    prompt: str = "",
    lock: int | None = None,
    started: Callable[[int], None] | None = None,
) -> tuple[int, bytes, bytes]:
    deadline = time.monotonic() + timeout
    with tempfile.TemporaryFile() as stdin, selectors.DefaultSelector() as streams:
        stdin.write(prompt.encode())
        stdin.seek(0)
        try:
            proc = subprocess.Popen(
                argv,
                cwd=cwd,
                env=env,
                stdin=stdin,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                start_new_session=True,
                pass_fds=() if lock is None else (lock,),
            )
        except OSError:
            raise Stop("executable unavailable") from None
        with proc:
            try:
                if started:
                    started(proc.pid)
                out, err = bytearray(), bytearray()
                assert proc.stdout and proc.stderr
                streams.register(proc.stdout, selectors.EVENT_READ, out)
                streams.register(proc.stderr, selectors.EVENT_READ, err)
                while streams.get_map():
                    ready = streams.select(max(0, deadline - time.monotonic()))
                    if not ready:
                        raise Stop("timeout")
                    for key, _ in ready:
                        block = os.read(key.fd, 65536)
                        if not block:
                            streams.unregister(key.fd)
                        else:
                            key.data.extend(block)
                            if len(out) + len(err) > 8 * 1024 * 1024:
                                raise Stop("output limit exceeded")
                code = proc.wait(timeout=max(0, deadline - time.monotonic()))
                return code, bytes(out), bytes(err)
            except subprocess.TimeoutExpired:
                raise Stop("timeout") from None
            finally:
                # A child which closed its pipes may still own the worktree.
                with suppress(ProcessLookupError):
                    os.killpg(proc.pid, signal.SIGKILL)
