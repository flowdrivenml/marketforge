"""Owned driver, discovery and compiler deadline controls. No Cargo invocation."""

import socket
import subprocess
import sys
from dataclasses import replace
from pathlib import Path

import pytest

from workshop.builder import inputs
from workshop.conformance import processes, trade_cases, trade_driver
from workshop.conformance.evidence import Outcome
from workshop.conformance.test_history import TRADE
from workshop.registry.catalog import Inventory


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


@pytest.mark.parametrize("role", ["comparison", "driver", "registry", "inputs"])
def test_deadline(tmp_path: Path, role: str, monkeypatch: pytest.MonkeyPatch) -> None:
    communicate = subprocess.Popen[str].communicate

    def shortened(
        process: subprocess.Popen[str], input: str | None = None, timeout: float | None = None
    ) -> tuple[str, str]:
        assert timeout == (90 if role == "comparison" else 300)
        return communicate(process, input, timeout=1)

    monkeypatch.setattr(subprocess.Popen, "communicate", shortened)
    monkeypatch.setenv("PATH", str(tmp_path))
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind("")
        listener.listen()
        listener.settimeout(2)
        tool = tmp_path / "cargo"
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
        if role == "comparison":
            sha = inputs.file_digest(tool)
            case = replace(TRADE, driver=sha, subject=replace(TRADE.subject, executable=sha))
            result = trade_cases.observe(case, tool, tool)
            assert result.outcome == Outcome.EXECUTION_ERROR and result.detail == "TimeoutExpired"
        else:
            with pytest.raises(subprocess.TimeoutExpired):
                if role == "driver":
                    trade_driver.driver_path()
                elif role == "registry":
                    Inventory(trades="{}")
                else:
                    inputs.current()
        with listener.accept()[0] as child:
            child.settimeout(2)
            assert child.recv(1) == b""
