"""Verify the standalone executable outside the checkout."""

import json
import shutil
import subprocess
from pathlib import Path


def test_live_startup(tmp_path: Path) -> None:
    build = subprocess.run(
        [
            "cargo",
            "build",
            "--locked",
            "--offline",
            "--package",
            "marketforge-live",
            "--target-dir",
            str(tmp_path / "build"),
            "--message-format=json",
        ],
        cwd=Path(__file__).resolve().parents[3],
        check=True,
        capture_output=True,
        text=True,
        timeout=120,
    )
    artifacts = [json.loads(line) for line in build.stdout.splitlines()]
    # A fresh target directory exposes accidental dependencies even when
    # their code is eliminated from the final executable.
    (compiled,) = (item for item in artifacts if item["reason"] == "compiler-artifact")
    assert compiled["target"]["name"] == "marketforge-live"
    binary = Path(compiled["executable"])
    isolated = tmp_path / "isolated"
    isolated.mkdir()
    executable = shutil.copy2(binary, isolated)
    result = subprocess.run(
        [executable],
        cwd=isolated,
        env={},
        check=True,
        capture_output=True,
        text=True,
        timeout=5,
    )
    assert result.stdout == "MarketForge Live: offline startup complete\n"
    assert result.stderr == ""
