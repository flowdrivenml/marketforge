"""Locally committed generated Live binaries and independent plan assessments."""

import asyncio
import fcntl
import json
import os
import shutil
import subprocess
import tempfile
from collections.abc import AsyncGenerator
from contextlib import asynccontextmanager
from dataclasses import dataclass
from functools import partial
from ipaddress import IPv4Address, IPv6Address
from pathlib import Path
from uuid import uuid4

from workshop.builder import cpu as host_cpu
from workshop.builder.compile import (
    Compiler,
    Profile,
    Recipe,
    compile_release,
    fingerprints,
    prepare,
    profile_sources,
    workspace_files,
)
from workshop.builder.depth import Depth, DepthPair
from workshop.builder.generate import validate
from workshop.builder.generate_paper import PaperRobot
from workshop.builder.inputs import ROOT, current, file_digest
from workshop.builder.plan import Plan, Trades, resolve
from workshop.conformance import processes
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.conformance.sources import LoadedSource
from workshop.conformance.workers import run_owned
from workshop.registry.catalog import digest
from workshop.registry.store import Connection

SOURCE = LoadedSource(__file__)


def _check_loopback(peer: str) -> None:
    """Match the local executable's literal IPv4 or bracketed IPv6 peer."""
    host, _, port = peer.rpartition(":")
    if not (port.isascii() and port.isdecimal() and 0 < int(port) <= 65535):
        raise ValueError("Expected a nonzero loopback port")
    if host.startswith("[") and host.endswith("]"):
        local = IPv6Address(host[1:-1]) == IPv6Address("::1")
    else:
        local = IPv4Address(host).is_loopback
    if not local:
        raise ValueError("Expected a literal loopback peer")


@dataclass(frozen=True)
class Artifact:
    plan: Plan
    build: str
    executable: Path
    sha256: str
    assessment: Path
    reused: bool
    cpu: host_cpu.Cpu | None = None

    def command(self, peer: str, *, http: str | None = None) -> tuple[str, ...]:
        """Only an ordinary trade connection can select its catalog endpoint."""
        if self.cpu is not None:
            host_cpu.preflight(self.cpu)
        spec = self.plan.specification
        if peer != "catalog" or not isinstance(spec, Trades) or spec.loopback_only:
            _check_loopback(peer)
        if isinstance(spec, DepthPair):
            spec = DepthPair.model_validate(spec, strict=True).ordinary
        limit = "none" if spec.frame_limit is None else str(spec.frame_limit)
        if (
            self.executable.is_symlink()
            or not self.executable.is_file()
            or not os.access(self.executable, os.X_OK)
            or file_digest(self.executable) != self.sha256
        ):
            raise ValueError("Executable changed after validation")
        if (isinstance(spec, Depth) and spec.snapshot is not None) != (http is not None):
            raise ValueError("HTTP peer must match the selected recovery mode")
        if http is not None:
            _check_loopback(http)
        return (str(self.executable), peer, str(spec.ack_ms), limit, *([http] if http else []))


def _open_store(store: Path) -> int:
    if store.resolve() != store.absolute():
        raise ValueError("Expected private local artifact storage")
    store.mkdir(mode=0o700, parents=True, exist_ok=True)
    if store.stat().st_uid != os.getuid() or store.stat().st_mode & 0o077:
        raise ValueError("Artifact storage must be private")
    return os.open(store, os.O_DIRECTORY | os.O_NOFOLLOW)


@asynccontextmanager
async def store_writer(store: Path) -> AsyncGenerator[None]:
    fd = _open_store(store)
    try:
        async with asyncio.timeout(900):
            while True:
                try:
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    break
                except BlockingIOError:
                    await asyncio.sleep(0.05)
        yield
    finally:
        os.close(fd)


def _manifest(recipe: Recipe, sha: str) -> str:
    return canonical({"recipe": recipe.model_dump(), "build": recipe.identity, "executable": sha})


def validate_contents(folder: Path, recipe: Recipe) -> str:
    expected = {f"source/{p}": sha for p, sha in recipe.files.items()}
    if workspace_files(folder) != {*expected, recipe.binary, "manifest.json"}:
        raise ValueError("Incomplete artifact")
    binary = folder / recipe.binary
    sha = file_digest(binary)
    if (
        not os.access(binary, os.X_OK)
        or (folder / "manifest.json").read_text() != _manifest(recipe, sha)
        or any(file_digest(folder / p) != value for p, value in expected.items())
    ):
        raise ValueError("Invalid committed build contents")
    return sha


def _cache(store: Path, recipe: Recipe) -> Path:
    path = store / "intermediate" / digest(recipe.compiler.model_dump())
    if path.resolve() != path.absolute():
        raise ValueError("Expected private Cargo intermediates")
    return path


def _discard(item: Artifact) -> bool:
    folder = item.executable.parent
    manifest = folder / "manifest.json"
    if folder.is_symlink() or manifest.is_symlink() or not manifest.is_file():
        raise ValueError("Expected a committed artifact")
    recipe = Recipe.model_validate(json.loads(manifest.read_bytes())["recipe"])
    if (
        item.build != recipe.identity
        or item.executable.name != recipe.binary
        or folder.name != f"{item.build}-{item.sha256}"
        or validate_contents(folder, recipe) != item.sha256
    ):
        raise ValueError("Mismatched artifact for cache removal")
    cache = _cache(folder.parent, recipe)
    if not cache.exists():
        return False
    tag = cache / "CACHEDIR.TAG"
    if (
        cache.stat().st_uid != os.getuid()
        or tag.is_symlink()
        or not tag.is_file()
        or not tag.read_bytes().startswith(b"Signature: 8a477f597d28d172789f06886806bc55")
    ):
        raise ValueError("Unrecognized Cargo cache")
    # Detach first. A failed cleanup cannot leave a partial cache eligible for reuse.
    with tempfile.TemporaryDirectory(dir=folder.parent, prefix=".retired-") as directory:
        cache.rename(Path(directory) / "intermediate")
    return True


async def discard_intermediates(item: Artifact) -> bool:
    """Discard only the shared Cargo cache for this artifact's store and compiler."""
    async with store_writer(item.executable.parent.parent):
        return await run_owned(_discard, item)


def _stage(
    store: Path, staging: Path, plan: Plan | PaperRobot, *, profile: Profile = "release"
) -> tuple[Recipe, str, bool]:
    source = staging / "source"
    spec = plan if isinstance(plan, PaperRobot) else plan.specification
    recipe = prepare(source, spec, profile=profile)
    entries = list(store.glob(f"{recipe.identity}-*"))
    if entries:
        if len(entries) != 1:
            raise ValueError("Ambiguous artifact cache")
        entry = entries[0]
        sha = validate_contents(entry, recipe)
        if entry.name != f"{recipe.identity}-{sha}":
            raise ValueError("Mismatched cached binary")
        return recipe, sha, True

    # Private Cargo intermediates are never hard-linked into immutable artifacts.
    cache = _cache(store, recipe)
    binary = staging / recipe.binary
    shutil.copyfile(compile_release(source, recipe, cache), binary)
    binary.chmod(0o500)
    (staging / "manifest.json").write_text(_manifest(recipe, file_digest(binary)))
    sha = validate_contents(staging, recipe)
    if recipe.compiler.cpu is not None:
        host_cpu.preflight(recipe.compiler.cpu)
    probe = processes.run([binary], cwd=staging, env={}, timeout=10)
    usage = (
        "expected replay on stdin"
        if isinstance(plan, PaperRobot)
        else "expected PEER ACK_MS FRAME_LIMIT"
    )
    if probe.returncode != 1 or usage not in probe.stderr:
        raise ValueError("Unexpected generated entry point")
    return recipe, sha, False


def publish_new(source: Path, final: Path) -> None:
    if final.exists() or final.is_symlink():
        raise ValueError("Artifact already exists")
    source.rename(final)


def _prepare_commit(
    store: Path, staging: Path, plan: Plan, recipe: Recipe, sha: str, reused: bool, profile: Profile
) -> tuple[Artifact, Path | None]:
    spec = plan.specification
    expected = fingerprints(profile_sources(spec, profile))
    if isinstance(spec, DepthPair):
        spec = spec.ordinary
    inputs = (
        current(spec.features, analytics=spec.analytics != "none")
        if isinstance(spec, Depth)
        else current()
    )
    if (
        expected != {k: v for k, v in recipe.files.items() if k != "Cargo.lock"}
        or Compiler.host(staging / "source", profile) != recipe.compiler
        or inputs != plan.inputs
    ):
        raise ValueError("Compilation inputs changed during construction")
    folder = store / f"{recipe.identity}-{sha}"
    if validate_contents(folder if reused else staging, recipe) != sha:
        raise ValueError("Artifact changed before commitment")

    # Re-assessment never mutates the executable, manifest or any earlier finding.
    assessment = {
        "selection": plan.identity,
        "plan": plan.model_dump(mode="json"),
        "artifact": folder.name,
        "compiled": True,
        "composition": plan.composition,
    }
    receipt = store / f"assessment-{digest(assessment)}.json"
    contents = canonical(assessment)
    temp = None
    if receipt.exists():
        if receipt.is_symlink() or not receipt.is_file() or receipt.read_text() != contents:
            raise ValueError("Corrupt assessment")
    else:
        temp = staging.parent / "assessment.json"
        temp.write_text(contents)
    item = Artifact(
        plan, recipe.identity, folder / recipe.binary, sha, receipt, reused, recipe.compiler.cpu
    )
    return item, temp


async def build(
    plan: Plan,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    store: Path | None = None,
    profile: Profile = "release",
) -> Artifact:
    """Only return a binary in the context of a freshly accepted plan."""
    if store is None:
        kind = "depth" if isinstance(plan.specification, (Depth, DepthPair)) else "trades"
        store = ROOT / "target/workshop" / kind
    store = ROOT / store
    imported = plan.snapshot()
    async with store_writer(store):
        fresh = await resolve(plan.specification, db=db, catalog=catalog, imported=imported)
        if fresh.status != "experimental" or fresh.rejected:
            raise ValueError(f"Requirements unsatisfied: {fresh.rejected}")
        validate(fresh)
        with tempfile.TemporaryDirectory(dir=store, prefix=".pending-") as directory:
            staging = Path(directory) / "artifact"
            # Retire the staging worker before releasing its directory and the writer lock.
            stage = _stage if profile == "release" else partial(_stage, profile=profile)
            try:
                recipe, sha, reused = await run_owned(stage, store, staging, fresh)
            except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as exc:
                report = {
                    "plan": fresh.identity,
                    "profile": profile,
                    "bindings": {k: v.identity for k, v in fresh.nodes.items()},
                    "error": type(exc).__name__,
                    "diagnostic": str(exc.stderr)[-16384:],
                }
                (store / f"failure-{uuid4()}.json").write_text(canonical(report))
                raise
            checked = await resolve(fresh.specification, db=db, catalog=catalog, imported=imported)
            item, receipt = await run_owned(
                _prepare_commit, store, staging, checked, recipe, sha, reused, profile
            )
            # No suspension between publishing a complete binary and its assessment.
            if not reused:
                publish_new(staging, item.executable.parent)
            if receipt is not None:
                publish_new(receipt, item.assessment)
            return item


@dataclass(frozen=True)
class PaperArtifact:
    """A local diagnostic build. No Live verdict or deployment authorization."""

    executable: Path
    sha256: str
    recipe: Recipe
    reused: bool

    def command(self, peer: str | None = None) -> tuple[str, ...]:
        if peer is not None:
            _check_loopback(peer)
        if (
            self.executable.name != "generated-paper"
            or self.recipe.binary != self.executable.name
            or validate_contents(self.executable.parent, self.recipe) != self.sha256
        ):
            raise ValueError("Paper artifact changed after validation")
        mode = ("replay",) if peer is None else ("paper", peer)
        return (str(self.executable), *mode)


def _paper_stage(store: Path, staging: Path, spec: PaperRobot) -> PaperArtifact:
    lock = file_digest(ROOT / "Cargo.lock")
    recipe, sha, reused = _stage(store, staging, spec)
    expected = fingerprints(profile_sources(spec, "release"))
    folder = store / f"{recipe.identity}-{sha}"
    if (
        expected != {k: v for k, v in recipe.files.items() if k != "Cargo.lock"}
        or Compiler.host(staging / "source") != recipe.compiler
        or file_digest(ROOT / "Cargo.lock") != lock
        or validate_contents(folder if reused else staging, recipe) != sha
    ):
        raise ValueError("Paper build inputs or artifact changed during construction")
    return PaperArtifact(folder / recipe.binary, sha, recipe, reused)


async def build_paper(spec: PaperRobot, *, store: Path | None = None) -> PaperArtifact:
    """Build a statically bound, synthetic spot robot in a separate private store."""
    selected = PaperRobot.model_validate(spec, strict=True)
    store = ROOT / (store if store is not None else "target/workshop/paper")
    async with store_writer(store):
        with tempfile.TemporaryDirectory(dir=store, prefix=".pending-") as directory:
            staging = Path(directory) / "artifact"
            item = await run_owned(_paper_stage, store, staging, selected)
            if not item.reused:
                publish_new(staging, item.executable.parent)
            return item
