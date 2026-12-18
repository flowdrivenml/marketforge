"""Identify the source and build inputs selected by the handwritten Live trade path."""

import hashlib
import os
import re
import stat
from pathlib import Path

from workshop.benchmarking.verify_cents import build_identity
from workshop.conformance.processes import output
from workshop.registry.catalog import Provenance, Record, digest

ROOT = Path(__file__).resolve().parents[2]


def file_digest(path: str | Path) -> str:
    """Hash a regular source, artifact or tool without waiting for a FIFO writer."""
    # Toolchain names can legitimately be symlinks. Check the opened target.
    with open(path, "rb", opener=lambda name, flags: os.open(name, flags | os.O_NONBLOCK)) as f:
        if not stat.S_ISREG(os.fstat(f.fileno()).st_mode):
            raise ValueError(f"Expected a regular file: {path}")
        return hashlib.file_digest(f, "sha256").hexdigest()


class Inputs(Record):
    source: str
    lock: str
    toolchain: str
    cargo: str
    settings: str
    graph: tuple[str, ...]

    @property
    def provenance(self) -> Provenance:
        return Provenance(
            source=self.source,
            dependencies=self.lock,
            features=digest(self.model_dump(exclude={"source", "lock"})),
        )


def current(features: str = "live-trades", *, analytics: bool = False) -> Inputs:
    """Hash checkout contents, including edits. Resolve normal/build features offline."""
    if Path.cwd() != ROOT:
        raise ValueError("Inspect plans from the repository root")
    graph = output(
        "cargo",
        "tree",
        "--offline",
        "--locked",
        "-p",
        "marketforge-live",
        "--features",
        features,
        "-e",
        "normal,build",
        "--prefix",
        "none",
        "--format",
        "{p} {f}",
    )
    paths = {Path("Cargo.toml")}
    roots = {Path("workshop/components/declarations"), Path("workshop/sdk/development")}
    if analytics:
        roots.add(Path("workshop/components/book-analytics"))
    for directory in re.findall(r"\((/[^)]+)\)", graph):
        roots.add(Path(directory).relative_to(ROOT))
    if Path("engine/src/live") not in roots:
        raise ValueError("Missing local Live dependency graph")
    for root in roots:
        paths.add(root / "Cargo.toml")
        paths.update(root.rglob("*.rs"))
    return Inputs(
        source=digest({str(p): file_digest(p) for p in paths}),
        lock=file_digest("Cargo.lock"),
        settings=build_identity(bench=False),
        toolchain=output("rustc", "-Vv"),
        cargo=output("cargo", "-V"),
        graph=tuple(graph.replace(str(ROOT) + "/", "").splitlines()),
    )
