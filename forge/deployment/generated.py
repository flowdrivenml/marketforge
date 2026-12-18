"""Workstation-only packaging of pinned C06 diagnostics. No activation path."""

import json
import os
import re
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Literal

from . import ArtifactRequirements, Digest, Record, Token, canonical_json, from_manifest
from .release import digest, directory, read, sync, write


class Pins(Record):
    build: Digest
    executable: Digest
    assessment: Digest


class Assessment(Record):
    artifact: str
    compiled: Literal[True]
    composition: Literal["unverified"]
    selection: Digest
    plan: dict[str, object]


class Runtime(Record):
    loader: str
    libraries: tuple[str, ...]
    symbol_versions: tuple[str, ...]


class Bundle(Record):
    version: Literal[1] = 1
    kind: Literal["offline-diagnostic"] = "offline-diagnostic"
    binary: Token
    pins: Pins
    requirements: ArtifactRequirements
    selection: Digest
    build_manifest: Digest
    configuration: Digest
    runtime: Runtime
    composition: Literal["unverified"] = "unverified"

    @property
    def release(self) -> str:
        return digest(canonical_json(self))


def _runtime(path: Path) -> Runtime:
    # readelf inspects the dynamic section without loading or running the artifact.
    try:
        result = subprocess.run(
            ["/usr/bin/readelf", "-W", "-h", "-l", "-d", "-V", path],
            env={"LC_ALL": "C"},
            capture_output=True,
            check=True,
            timeout=5,
        )
        output = result.stdout.decode("ascii")
    except (subprocess.SubprocessError, UnicodeError) as exc:
        raise ValueError("Invalid generated executable.") from exc
    loaders = re.findall(r"Requesting program interpreter: ([^\]]+)", output)
    libraries = re.findall(r"\(NEEDED\)\s+Shared library: \[([a-zA-Z0-9._+-]+)\]", output)
    versions = re.findall(r"Name: ([A-Za-z0-9._+-]+)\s+Flags:", output)
    if (
        result.stderr
        or len(output) > 1024**2
        or not re.search(r"Machine:\s+Advanced Micro Devices X86-64\s", output)
        or loaders != ["/lib64/ld-linux-x86-64.so.2"]
        or "libc.so.6" not in libraries
        or output.count("(NEEDED)") != len(libraries)
        or "(RPATH)" in output
        or "(RUNPATH)" in output
        or not any(name.startswith("GLIBC_") for name in versions)
    ):
        raise ValueError("Unsupported Linux diagnostic runtime.")
    return Runtime(
        loader=loaders[0],
        libraries=tuple(sorted(libraries)),
        symbol_versions=tuple(sorted(set(versions))),
    )


def stage(
    store: Path,
    destination: Path,
    *,
    instance: str,
    pins: Pins,
    min_glibc: str,
    min_writable_bytes: int,
    trusted_cpu: dict[str, object] | None = None,
) -> Bundle:
    """Copy a committed Builder artifact into an inert, verifiable release directory."""
    pins = Pins.model_validate(pins)
    store = directory(store)
    destination = directory(destination)
    artifact = f"{pins.build}-{pins.executable}"
    source = directory(store / artifact)
    build = read(source / "manifest.json", limit=256 * 1024)
    requirements = from_manifest(
        build,
        build=pins.build,
        executable=pins.executable,
        instance=instance,
        min_glibc=min_glibc,
        min_writable_bytes=min_writable_bytes,
        trusted_cpu=trusted_cpu,
    )
    inputs = json.loads(build)["recipe"]["files"]
    if "Cargo.lock" not in inputs or "src/main.rs" not in inputs:
        raise ValueError("Missing source or dependency lock fingerprint.")
    receipt = read(store / f"assessment-{pins.assessment}.json", limit=1024**2)
    if digest(receipt) != pins.assessment:
        raise ValueError("Assessment pin mismatch.")
    assessment = Assessment.model_validate_json(receipt)
    plan = assessment.plan
    if (
        canonical_json(assessment) != receipt
        or assessment.artifact != artifact
        or plan.get("composition") != assessment.composition
        or plan.get("status") != "experimental"
        or plan.get("rejected") != []
        or not isinstance(plan.get("specification"), dict)
    ):
        raise ValueError("Inconsistent diagnostic assessment.")
    match plan.get("entry"):
        case "live_trades::run with diagnostics":
            binary = "generated-trades"
        case "live_depth::observe" | "live_depth::run":
            binary = "generated-depth"
        case _:
            raise ValueError("Unsupported diagnostic entry point.")
    if ("src/live_depth.rs" in inputs) != (binary == "generated-depth"):
        raise ValueError("Diagnostic entry and build family disagree.")
    executable = read(source / binary, 0o500, limit=64 * 1024**2)
    if digest(executable) != pins.executable:
        raise ValueError("Executable pin mismatch.")
    with TemporaryDirectory(dir=destination) as folder:
        staging = Path(folder)
        write(staging / binary, executable, 0o400)
        runtime = _runtime(staging / binary)
        floor = tuple(map(int, min_glibc.split(".")))
        if any(
            tuple(map(int, name[6:].split(".")[:2])) > floor
            for name in runtime.symbol_versions
            if name.startswith("GLIBC_")
        ):
            raise ValueError("Declared ABI floor below executable symbol requirements.")
        bundle = Bundle(
            binary=binary,
            pins=pins,
            requirements=requirements,
            selection=assessment.selection,
            build_manifest=digest(build),
            configuration=digest(
                json.dumps(plan["specification"], sort_keys=True, separators=(",", ":")).encode()
            ),
            runtime=runtime,
        )
        data = {
            "build.json": build,
            "assessment.json": receipt,
            "manifest.json": canonical_json(bundle),
        }
        if len(executable) + sum(map(len, data.values())) > min_writable_bytes:
            raise ValueError("Declared storage is smaller than the staged package.")
        for name, raw in data.items():
            write(staging / name, raw, 0o400)
        final = destination / bundle.release

        def verify(path: Path) -> None:
            directory(path)
            if (
                set(p.name for p in path.iterdir()) != {*data, binary}
                or any(
                    read(path / name, 0o400, limit=len(raw)) != raw for name, raw in data.items()
                )
                or digest(read(path / binary, 0o400, limit=len(executable))) != pins.executable
            ):
                raise ValueError("Corrupt staged package.")

        verify(staging)
        if not os.path.lexists(final):
            staging.rename(final)
            sync(destination)
        verify(final)
    return bundle
