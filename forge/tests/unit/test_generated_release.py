"""Offline diagnostic staging. Use a small native ELF surrogate, never execute it."""

import json
from pathlib import Path

import pytest

from forge.deployment.generated import Pins, stage
from forge.deployment.release import digest
from forge.tests.unit.test_deployment import canonical, receipt


@pytest.fixture
def store(tmp_path: Path) -> tuple[Path, Path, Pins]:
    builds = tmp_path / "store"
    dest = tmp_path / "output"
    dest.mkdir()
    elf = Path("/usr/bin/true").read_bytes()
    executable = digest(elf)
    manifest, _ = receipt()
    recipe = json.loads(manifest)["recipe"]
    recipe["files"]["Cargo.lock"] = "0" * 64
    build = digest(canonical(recipe))
    folder = builds / f"{build}-{executable}"
    folder.mkdir(parents=True)
    (folder / "manifest.json").write_bytes(
        canonical({"recipe": recipe, "build": build, "executable": executable})
    )
    binary = folder / "generated-trades"
    binary.write_bytes(elf)
    binary.chmod(0o500)
    assessment = canonical(
        {
            "artifact": folder.name,
            "composition": "unverified",
            "compiled": True,
            "selection": "b" * 64,
            "plan": {
                "entry": "live_trades::run with diagnostics",
                "status": "experimental",
                "rejected": [],
                "composition": "unverified",
                "specification": {"frame_limit": 3},
            },
        }
    )
    pins = Pins(build=build, executable=executable, assessment=digest(assessment))
    (builds / f"assessment-{pins.assessment}.json").write_bytes(assessment)
    return builds, dest, pins


def test_inert_package(store: tuple[Path, Path, Pins]) -> None:
    builds, dest, pins = store

    def package():
        return stage(
            builds, dest, instance="live", pins=pins, min_glibc="2.99", min_writable_bytes=2**24
        )

    bundle = package()
    assert bundle.composition == "unverified" and "libc.so.6" in bundle.runtime.libraries
    assert bundle.configuration == digest(canonical({"frame_limit": 3}))
    folder = dest / bundle.release
    assert digest((folder / "manifest.json").read_bytes()) == bundle.release
    staged = folder / bundle.binary
    assert digest(staged.read_bytes()) == pins.executable and not staged.stat().st_mode & 0o111
    assert package() == bundle
    (folder / "assessment.json").unlink()
    with pytest.raises(ValueError, match="Corrupt"):
        package()


@pytest.mark.parametrize("damage", ["pin", "binary", "space", "abi", "symlink"])
def test_failed_staging(store: tuple[Path, Path, Pins], damage: str) -> None:
    builds, dest, pins = store
    if damage == "pin":
        (builds / f"assessment-{pins.assessment}.json").write_bytes(b"{}")
    if damage == "binary":
        binary = builds / f"{pins.build}-{pins.executable}" / "generated-trades"
        binary.unlink()
        binary.write_bytes(b"wrong")
        binary.chmod(0o500)
    if damage == "symlink":
        (builds / "alias").symlink_to(dest)
        dest = builds / "alias"
    with pytest.raises(ValueError):
        stage(
            builds,
            dest,
            instance="live",
            pins=pins,
            min_glibc="2.0" if damage == "abi" else "2.99",
            min_writable_bytes=100 if damage == "space" else 2**24,
        )
    assert not list(dest.iterdir())
