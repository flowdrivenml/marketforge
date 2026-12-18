"""Owned driver, discovery and compiler deadline controls. No Cargo invocation."""

import socket
import subprocess
import sys
from pathlib import Path

import pytest

from workshop.conformance import processes


def test_checked_output(tmp_path: Path) -> None:
    script = (
        "import os, sys\n"
        "print(os.getcwd(), os.environ['VALUE'], sys.stdin.read())\n"
        "print('Error: invalid', file=sys.stderr)\n"
        "sys.exit(1)\n"
    )
    command = [sys.executable, "-c", script]
    for check in (True, False):
        try:
            result = processes.run(
                command,
                timeout=5,
                input="example",
                cwd=tmp_path,
                env={"VALUE": "data"},
                check=check,
            )
        except subprocess.CalledProcessError as exc:
            assert check and exc.returncode == 1
            assert exc.stdout == f"{tmp_path} data example\n"
            assert exc.stderr == "Error: invalid\n"
        else:
            assert not check and result.returncode == 1
            assert result.stdout == f"{tmp_path} data example\n"
            assert result.stderr == "Error: invalid\n"
    assert processes.output(sys.executable, "-c", "print(' ready ')") == "ready"


def test_deadline(tmp_path: Path) -> None:
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind("")
        listener.listen()
        listener.settimeout(2)
        tool = tmp_path / "driver"
        tool.write_text(
            f"#!{sys.executable}\n"
            "import os, signal, socket\n"
            "if os.fork() == 0:\n"
            "    peer = socket.socket(socket.AF_UNIX)\n"
            f"    peer.connect({listener.getsockname()!r})\n"
            "signal.alarm(15)\n"
            "signal.pause()\n"
        )
        tool.chmod(0o700)
        with pytest.raises(subprocess.TimeoutExpired):
            processes.run([tool], timeout=1)
        with listener.accept()[0] as child:
            child.settimeout(2)
            assert child.recv(1) == b""
